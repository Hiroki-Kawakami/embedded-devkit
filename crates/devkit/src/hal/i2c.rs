/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::future::Future;

use super::{Error, Result};
use crate::sync::{Mutex, MutexGuard};

/// Always within its width. `seven` and `ten` are for constants: one beyond
/// its width panics, which in a `const` fails the build. `try_seven` and
/// `try_ten` are for values that come in at run time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Address(Width);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Width {
    Seven(u8),
    Ten(u16),
}

impl Address {
    pub const fn seven(address: u8) -> Self {
        assert!(address <= 0x7f, "a 7-bit address beyond 0x7f");
        Self(Width::Seven(address))
    }

    pub const fn ten(address: u16) -> Self {
        assert!(address <= 0x3ff, "a 10-bit address beyond 0x3ff");
        Self(Width::Ten(address))
    }

    pub fn try_seven(address: u8) -> Result<Self> {
        if address <= 0x7f { Ok(Self(Width::Seven(address))) } else { Err(Error::InvalidArgument) }
    }

    pub fn try_ten(address: u16) -> Result<Self> {
        if address <= 0x3ff { Ok(Self(Width::Ten(address))) } else { Err(Error::InvalidArgument) }
    }

    pub fn value(self) -> u16 {
        match self.0 {
            Width::Seven(address) => address.into(),
            Width::Ten(address) => address,
        }
    }

    pub fn is_ten_bit(self) -> bool {
        matches!(self.0, Width::Ten(_))
    }
}

/// What a transaction is for: the target and the speed of the clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub address: Address,
    pub frequency_hz: u32,
}

pub enum Operation<'a> {
    Write(&'a [u8]),
    Read(&'a mut [u8]),
}

/// A controller of an I2C bus. What a target needs is in
/// [`Device`], which shares the bus with others.
pub trait Bus: Send + 'static {
    /// One transaction: a START, the operations, a repeated START where a
    /// write follows a read or a read a write, and a STOP. If the future is
    /// dropped, nothing touches the buffers any more, and the next
    /// transaction starts on a bus that is ready, or fails.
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

    /// Keeps the others out, for transactions in a row or what only the type
    /// of the bus can do. What is changed must be set back before the guard
    /// goes.
    pub async fn lock(&self) -> MutexGuard<'_, B> {
        self.bus.lock_async().await
    }
}

/// A target on a shared bus.
#[derive(Clone)]
pub struct Device<B> {
    bus: Arc<SharedBus<B>>,
    config: Config,
}

impl<B: Bus> Device<B> {
    pub fn new(bus: &Arc<SharedBus<B>>, config: Config) -> Self {
        Self { bus: bus.clone(), config }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn bus(&self) -> &Arc<SharedBus<B>> {
        &self.bus
    }

    pub async fn transaction(&self, operations: &mut [Operation<'_>]) -> Result<()> {
        let mut bus = self.bus.lock().await;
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
