/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::future::Future;

use super::Result;
use super::gpio::SyncOutputPin;
use crate::sync::{Mutex, MutexGuard};

/// The level of the clock at rest, and the edge that data is sampled on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Low at rest, sampled on the rising edge.
    Mode0,
    /// Low at rest, sampled on the falling edge.
    Mode1,
    /// High at rest, sampled on the falling edge.
    Mode2,
    /// High at rest, sampled on the rising edge.
    Mode3,
}

/// How a device is driven.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub frequency_hz: u32,
    pub mode: Mode,
}

pub enum Operation<'a> {
    Write(&'a [u8]),
    Read(&'a mut [u8]),
    /// Reads as many bytes as it writes: `InvalidArgument` if the lengths
    /// differ.
    Transfer { read: &'a mut [u8], write: &'a [u8] },
}

/// A controller of an SPI bus. What a device needs is in [`Device`], which
/// shares the bus with others.
pub trait Bus: Send + 'static {
    /// The operations in turn, most significant bit first, while the device is
    /// selected. A bus with a single data line reads and writes, but fails
    /// with `Unsupported` for a transfer. If the future is dropped, nothing
    /// touches the buffers any more, and the next transaction starts on a bus
    /// that is ready.
    fn transaction(
        &mut self,
        config: &Config,
        operations: &mut [Operation<'_>],
    ) -> impl Future<Output = Result<()>> + Send;
}

pub struct SharedBus<B> {
    bus: Mutex<B>,
}

impl<B: Bus> SharedBus<B> {
    pub fn new(bus: B) -> Arc<Self> {
        Arc::new(Self { bus: Mutex::new(bus) })
    }

    /// Keeps the others out, for what only the type of the bus can do. What
    /// is changed must be set back before the guard goes.
    pub async fn lock(&self) -> MutexGuard<'_, B> {
        self.bus.lock_async().await
    }
}

/// A device on a shared bus, with its chip select, which is low while the
/// device is selected.
pub struct Device<B, P> {
    bus: Arc<SharedBus<B>>,
    config: Config,
    select: P,
}

impl<B: Bus, P: SyncOutputPin> Device<B, P> {
    /// Deselects it.
    pub fn new(bus: &Arc<SharedBus<B>>, config: Config, select: P) -> Self {
        select.set(true);
        Self { bus: bus.clone(), config, select }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn bus(&self) -> &Arc<SharedBus<B>> {
        &self.bus
    }

    /// Selects the device for the operations, and deselects it after them,
    /// also if the future is dropped.
    pub async fn transaction(&self, operations: &mut [Operation<'_>]) -> Result<()> {
        let mut bus = self.bus.lock().await;
        self.select.set(false);
        let _selected = Selected(&self.select);
        bus.transaction(&self.config, operations).await
    }

    pub async fn write(&self, data: &[u8]) -> Result<()> {
        self.transaction(&mut [Operation::Write(data)]).await
    }

    pub async fn read(&self, data: &mut [u8]) -> Result<()> {
        self.transaction(&mut [Operation::Read(data)]).await
    }

    pub async fn write_read(&self, write: &[u8], read: &mut [u8]) -> Result<()> {
        self.transaction(&mut [Operation::Write(write), Operation::Read(read)]).await
    }
}

struct Selected<'a, P: SyncOutputPin>(&'a P);

impl<P: SyncOutputPin> Drop for Selected<'_, P> {
    fn drop(&mut self) {
        self.0.set(true);
    }
}
