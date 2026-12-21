/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};

use devkit::device::netif::{self, Netif, Session, TransmitError};
use devkit::sync::Spinlock;

pub use devkit::device::netif::{Frame, Medium};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LinkInfo {
    pub medium: Medium,
    /// Ignored on `Medium::Ip`.
    pub mac: [u8; 6],
    /// Largest IP packet, without the Ethernet header.
    pub mtu: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TxError {
    Down,
    Busy,
}

/// A network interface that is not a device, added with `add_link`.
pub trait Link: Send + Sync {
    fn info(&self) -> LinkInfo;

    /// Called as its interface is enabled: frames and the link go to `rx`
    /// until `close`. The link starts down.
    fn open(&self, rx: LinkRx) -> crate::Result<()>;

    fn close(&self);

    /// Copies `frame` and returns without waiting. After `Busy`, a link that
    /// can tell calls `LinkRx::tx_ready` once it has room again; senders
    /// waiting on the others retry on a short timer.
    fn transmit(&self, frame: &[u8]) -> Result<(), TxError>;
}

pub(crate) const LINK: u8 = 1 << 0;
pub(crate) const RECONNECTED: u8 = 1 << 1;
pub(crate) const REMOVED: u8 = 1 << 2;

/// What a link reports and the stack's task picks up.
pub(crate) struct Events {
    pub flags: AtomicU8,
    pub up: AtomicBool,
    pub overflow: AtomicU32,
}

impl Events {
    pub fn new() -> Self {
        Self { flags: AtomicU8::new(0), up: AtomicBool::new(false), overflow: AtomicU32::new(0) }
    }
}

pub(crate) trait RxSink: Send + Sync {
    fn deliver(&self, frame: Frame) -> bool;
    fn tx_ready(&self);
    fn events(&self) -> &Events;
    fn kick(&self);
}

/// The stack's side of a link, for the link's own threads.
#[derive(Clone)]
pub struct LinkRx(Arc<dyn RxSink>);

impl LinkRx {
    pub(crate) fn new(sink: Arc<dyn RxSink>) -> Self {
        Self(sink)
    }

    /// Not from an interrupt. `false` when the stack's queue was full and the
    /// frame was dropped.
    pub fn deliver(&self, frame: Frame) -> bool {
        self.0.deliver(frame)
    }

    pub fn set_up(&self, up: bool) {
        self.0.events().up.store(up, Ordering::Release);
        self.flag(LINK);
    }

    /// While the link is up: it came back, maybe to another network.
    pub fn reconnected(&self) {
        self.flag(RECONNECTED);
    }

    /// Not from an interrupt. Cheap when nobody waits, so it may be called
    /// for every frame sent.
    pub fn tx_ready(&self) {
        self.0.tx_ready();
    }

    fn flag(&self, flag: u8) {
        self.0.events().flags.fetch_or(flag, Ordering::AcqRel);
        self.0.kick();
    }
}

/// A network interface of `devkit::device`, open while its interface is
/// enabled. The stack transmits and closes it under its lock only, so closing
/// finds no other holder of the session.
pub(crate) struct DeviceLink {
    netif: Netif,
    session: Spinlock<Option<Arc<Session>>>,
}

struct Receiver {
    netif: Netif,
    rx: LinkRx,
}

impl netif::Receiver for Receiver {
    fn receive(&self, frame: Frame) -> bool {
        self.rx.deliver(frame)
    }

    fn link_changed(&self, _up: bool) {
        self.rx.set_up(self.netif.is_up());
    }

    fn reconnected(&self) {
        self.rx.reconnected();
    }

    fn transmit_ready(&self) {
        self.rx.tx_ready();
    }

    fn removed(&self) {
        self.rx.flag(REMOVED);
    }
}

impl DeviceLink {
    pub fn new(netif: Netif) -> Self {
        Self { netif, session: Spinlock::new(None) }
    }
}

impl Link for DeviceLink {
    fn info(&self) -> LinkInfo {
        let info = self.netif.info();
        LinkInfo { medium: info.medium, mac: self.netif.mac().unwrap_or([0; 6]), mtu: usize::from(info.mtu) }
    }

    fn open(&self, rx: LinkRx) -> crate::Result<()> {
        let receiver = Arc::new(Receiver { netif: self.netif.clone(), rx });
        let session = self.netif.open(receiver).map_err(|error| match error {
            devkit::device::Error::InUse => crate::Error::InUse,
            devkit::device::Error::Removed => crate::Error::Removed,
            _ => crate::Error::Unsupported,
        })?;
        // Allocated and dropped outside the spinlock, in which waiting for the
        // heap's lock is not allowed.
        let session = Arc::new(session);
        let old = self.session.with(|slot| slot.replace(session));
        drop(old);
        Ok(())
    }

    fn close(&self) {
        let session = self.session.with(|slot| slot.take());
        drop(session);
    }

    fn transmit(&self, frame: &[u8]) -> Result<(), TxError> {
        let Some(session) = self.session.with(|slot| slot.clone()) else { return Err(TxError::Down) };
        session.transmit(frame).map_err(|error| match error {
            TransmitError::Busy => TxError::Busy,
            TransmitError::Down | TransmitError::Removed => TxError::Down,
        })
    }
}
