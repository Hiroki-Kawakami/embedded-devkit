/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * SD memory cards in a slot of an SD host, as a block device.
 */

#![cfg_attr(not(test), no_std)]

extern crate alloc;

mod card;

use alloc::sync::Arc;
use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::Poll;

use devkit::device::block::{Driver, Info, Kind, Medium};
use devkit::device::{self, Error};
use devkit::executor::sleep;
use devkit::hal;
use devkit::hal::gpio::{Trigger, WaitPin};
use devkit::hal::sdmmc::{Config, Host, SharedHost};
use devkit::sync::{Mutex, Signal};
use devkit::time::Duration;
use devkit::{IoSlice, IoSliceMut, info, warn};

use card::Card;

/// How often the driver looks for a card, and whether it is still there,
/// without a detection pin.
pub const POLL_PERIOD: Duration = Duration::from_secs(1);
/// From when the detection pin tells of a card until it has settled.
const SETTLE: Duration = Duration::from_millis(50);

/// How the driver learns that a card is inserted or removed.
pub trait Detect: Send + Sync + 'static {
    /// Returns once there may be a card.
    fn inserted(&self) -> impl Future<Output = hal::Result<()>> + Send;

    /// Returns once the card may be gone, and whether it surely is.
    fn removed(&self) -> impl Future<Output = hal::Result<bool>> + Send;
}

/// Asks the card every `POLL_PERIOD`.
pub struct NoDetect;

impl Detect for NoDetect {
    async fn inserted(&self) -> hal::Result<()> {
        Ok(())
    }

    async fn removed(&self) -> hal::Result<bool> {
        sleep(POLL_PERIOD).await;
        Ok(false)
    }
}

/// Waits for a pin that the slot drives.
pub struct Pin<P> {
    pin: Mutex<P>,
    inserted: Trigger,
    removed: Trigger,
}

impl<P: WaitPin> Detect for Pin<P> {
    async fn inserted(&self) -> hal::Result<()> {
        self.pin.lock_async().await.wait(self.inserted).await?;
        sleep(SETTLE).await;
        Ok(())
    }

    async fn removed(&self) -> hal::Result<bool> {
        self.pin.lock_async().await.wait(self.removed).await?;
        Ok(true)
    }
}

pub struct SdCard<H, D = NoDetect> {
    host: Arc<SharedHost<H>>,
    config: Config,
    detect: D,
    info: Info,
    card: Mutex<Option<Card<H>>>,
    /// An operation found that the card is gone.
    lost: Signal<()>,
}

impl<H: Host> SdCard<H> {
    /// `config` has the most width and frequency to use.
    pub fn new(host: &Arc<SharedHost<H>>, config: Config) -> Self {
        let info = Info { kind: Kind::SdCard, removable: true };
        Self { host: host.clone(), config, detect: NoDetect, info, card: Mutex::new(None), lost: Signal::new() }
    }

    /// `pin` is at the level of `active_high` while a card is in the slot.
    pub fn with_detect<P: WaitPin>(self, pin: P, active_high: bool) -> SdCard<H, Pin<P>> {
        let (inserted, removed) = if active_high { (Trigger::High, Trigger::Low) } else { (Trigger::Low, Trigger::High) };
        SdCard {
            host: self.host,
            config: self.config,
            detect: Pin { pin: Mutex::new(pin), inserted, removed },
            info: self.info,
            card: self.card,
            lost: self.lost,
        }
    }
}

impl<H: Host, D: Detect> SdCard<H, D> {
    /// Returns once the card is gone.
    async fn watch(&self) {
        let mut lost = pin!(self.lost.wait_async());
        loop {
            let mut removed = pin!(self.detect.removed());
            let sure = poll_fn(|cx| {
                if lost.as_mut().poll(cx).is_ready() {
                    return Poll::Ready(Ok(true));
                }
                removed.as_mut().poll(cx)
            })
            .await;
            let sure = match sure {
                Ok(sure) => sure,
                Err(error) => {
                    warn!("SD card: the detection pin: {error:?}");
                    sleep(POLL_PERIOD).await;
                    false
                }
            };
            if sure {
                return;
            }
            match &*self.card.lock_async().await {
                Some(card) if card.is_present().await => {}
                _ => return,
            }
        }
    }

    /// What an operation returns, `Removed` if it failed as the card is gone.
    async fn result(&self, card: &Card<H>, result: hal::Result<()>) -> device::Result<()> {
        match result {
            Ok(()) => Ok(()),
            Err(hal::Error::InvalidArgument) => Err(Error::InvalidArgument),
            Err(error) => {
                if card.is_present().await {
                    return Err(error.into());
                }
                self.lost.signal(());
                Err(Error::Removed)
            }
        }
    }
}

impl<H: Host, D: Detect> Driver for SdCard<H, D> {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn run(&self, medium: &Medium) {
        let mut failing = false;
        loop {
            let found = match self.detect.inserted().await {
                Ok(()) => Card::init(&self.host, &self.config).await,
                Err(error) => Err(error),
            };
            match found {
                Ok(Some(card)) => {
                    failing = false;
                    let media = card.media();
                    self.lost.try_take();
                    *self.card.lock_async().await = Some(card);
                    medium.inserted(media);
                    self.watch().await;
                    info!("SD card: removed");
                    medium.removed().await;
                    *self.card.lock_async().await = None;
                    continue;
                }
                Ok(None) => failing = false,
                Err(error) => {
                    if !failing {
                        warn!("SD card: {error:?} as it starts");
                    }
                    failing = true;
                }
            }
            sleep(POLL_PERIOD).await;
        }
    }

    async fn read(&self, lba: u64, out: IoSliceMut<'_>) -> device::Result<()> {
        let mut card = self.card.lock_async().await;
        let Some(card) = card.as_mut() else { return Err(Error::Removed) };
        let result = card.read(lba, out).await;
        self.result(card, result).await
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> device::Result<()> {
        let mut card = self.card.lock_async().await;
        let Some(card) = card.as_mut() else { return Err(Error::Removed) };
        let result = card.write(lba, data).await;
        self.result(card, result).await
    }
}

#[cfg(test)]
mod tests;
