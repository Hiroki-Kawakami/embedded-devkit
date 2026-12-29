/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::future::Future;

use super::Result;
use crate::sync::{Mutex, MutexGuard};
use crate::{IoSlice, IoSliceMut};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    One,
    Four,
    Eight,
}

/// How a slot of a host is driven.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub slot: u8,
    pub width: Width,
    pub frequency_hz: u32,
}

/// The response a command has, by the names of the SD specifications.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Response {
    None,
    R1,
    /// R1, then busy on DAT0 until the card is done.
    R1b,
    /// 128 bits, the lowest 32 first.
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Command {
    pub index: u8,
    pub argument: u32,
    pub response: Response,
}

/// The data of a command, in blocks of `block_size`, which its length is a
/// multiple of.
pub struct Data<'a> {
    pub bytes: Bytes<'a>,
    pub block_size: usize,
}

/// Where data goes, or comes from.
pub enum Bytes<'a> {
    Read(IoSliceMut<'a>),
    Write(IoSlice<'a>),
}

impl Bytes<'_> {
    pub fn len(&self) -> usize {
        match self {
            Self::Read(slice) => slice.len(),
            Self::Write(slice) => slice.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A controller of SD buses, with one or more slots. A command to a slot runs
/// with its `Config`. The first command to a slot, and each CMD0, follows 74
/// clocks for the card to start.
pub trait Host: Send + 'static {
    type CardInterrupt: CardInterrupt;

    /// The most bytes of a transfer.
    fn max_len(&self) -> usize;

    /// The response, in `[0]` unless it is `R2`. `Timeout` if the card does
    /// not respond, `Bus` for a CRC error.
    fn command(&mut self, config: &Config, command: &Command) -> impl Future<Output = Result<[u32; 4]>> + Send;

    /// A command with data. `InvalidArgument` for no data, data that is not
    /// whole blocks, starts at no multiple of `IoBuffer::ALIGN` or is longer
    /// than `max_len`.
    fn transfer(
        &mut self,
        config: &Config,
        command: &Command,
        data: Data<'_>,
    ) -> impl Future<Output = Result<[u32; 4]>> + Send;

    /// Waits for the interrupts of the SDIO card in `slot`.
    fn card_interrupt(&mut self, slot: u8) -> Result<Self::CardInterrupt>;
}

/// Waits without the host, so that commands go on meanwhile.
pub trait CardInterrupt: Clone + Send + Sync + 'static {
    /// Returns once the card holds DAT1 low for an interrupt, at once if it
    /// does already.
    fn wait(&self) -> impl Future<Output = Result<()>> + Send;
}

pub struct SharedHost<H> {
    host: Mutex<H>,
    max_len: usize,
}

impl<H: Host> SharedHost<H> {
    pub fn new(host: H) -> Arc<Self> {
        let max_len = host.max_len();
        Arc::new(Self { host: Mutex::new(host), max_len })
    }

    pub fn max_len(&self) -> usize {
        self.max_len
    }

    pub async fn lock(&self) -> MutexGuard<'_, H> {
        self.host.lock_async().await
    }
}

/// A slot of a shared host, with how it is driven.
pub struct Slot<H> {
    host: Arc<SharedHost<H>>,
    config: Config,
}

impl<H: Host> Slot<H> {
    pub fn new(host: &Arc<SharedHost<H>>, config: Config) -> Self {
        Self { host: host.clone(), config }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn set_width(&mut self, width: Width) {
        self.config.width = width;
    }

    pub fn set_frequency(&mut self, frequency_hz: u32) {
        self.config.frequency_hz = frequency_hz;
    }

    pub fn host(&self) -> &Arc<SharedHost<H>> {
        &self.host
    }

    pub async fn command(&self, command: &Command) -> Result<[u32; 4]> {
        self.host.lock().await.command(&self.config, command).await
    }

    pub async fn transfer(&self, command: &Command, data: Data<'_>) -> Result<[u32; 4]> {
        self.host.lock().await.transfer(&self.config, command, data).await
    }

    pub async fn card_interrupt(&self) -> Result<H::CardInterrupt> {
        self.host.lock().await.card_interrupt(self.config.slot)
    }
}
