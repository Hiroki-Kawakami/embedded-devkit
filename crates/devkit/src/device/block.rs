/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Storage in blocks, on a medium that may come and go.
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::any::Any;
use core::future::{Future, poll_fn};
use core::pin::Pin;
use core::task::{Poll, Waker};

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, Error, Result};
use crate::sync::Mutex;
use crate::{IoBuffer, IoSlice, IoSliceMut};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Info {
    /// Whether the medium can be taken out.
    pub removable: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MediaInfo {
    /// In bytes.
    pub block_size: usize,
    pub blocks: u64,
    pub read_only: bool,
}

pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> &Info;

    /// Runs on the drivers' thread while the device is registered. Tells
    /// `medium` when one is inserted and removed.
    fn run(&self, medium: &Medium) -> impl Future<Output = ()> + Send;

    /// Whole blocks of the medium, one or more, at a multiple of
    /// `IoBuffer::ALIGN`. `Removed` if it finds the medium gone, which ends the
    /// session.
    fn read(&self, lba: u64, out: IoSliceMut<'_>) -> impl Future<Output = Result<()>> + Send;

    /// Returns once the medium keeps the data without power.
    fn write(&self, lba: u64, data: IoSlice<'_>) -> impl Future<Output = Result<()>> + Send;
}

type Operation<'a> = Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

pub trait DynDriver: Send + Sync {
    fn info(&self) -> &Info;

    fn as_any(&self) -> &dyn Any;

    fn medium(&self) -> &Medium;

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;

    fn read<'a>(&'a self, lba: u64, out: IoSliceMut<'a>) -> Operation<'a>;

    fn write<'a>(&'a self, lba: u64, data: IoSlice<'a>) -> Operation<'a>;
}

struct Bound<T> {
    driver: T,
    medium: Medium,
}

impl<T: Driver> DynDriver for Bound<T> {
    fn info(&self) -> &Info {
        self.driver.info()
    }

    fn as_any(&self) -> &dyn Any {
        &self.driver
    }

    fn medium(&self) -> &Medium {
        &self.medium
    }

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(self.driver.run(&self.medium))
    }

    fn read<'a>(&'a self, lba: u64, out: IoSliceMut<'a>) -> Operation<'a> {
        Box::pin(self.driver.read(lba, out))
    }

    fn write<'a>(&'a self, lba: u64, data: IoSlice<'a>) -> Operation<'a> {
        Box::pin(self.driver.write(lba, data))
    }
}

/// What a driver reports the medium through, given to its `run`.
pub struct Medium {
    state: Mutex<State>,
    /// Held during an operation.
    operation: Mutex<()>,
}

struct State {
    info: Option<MediaInfo>,
    /// Counts the media, so that a session tells its own from later ones.
    generation: u32,
    open: bool,
    waiting: Vec<Waker>,
}

impl State {
    fn end(&mut self) {
        if self.info.take().is_some() {
            self.generation = self.generation.wrapping_add(1);
            self.open = false;
        }
        self.wake();
    }

    fn wake(&mut self) {
        self.waiting.drain(..).for_each(Waker::wake);
    }

    fn wait(&mut self, waker: &Waker) {
        if !self.waiting.iter().any(|other| other.will_wake(waker)) {
            self.waiting.push(waker.clone());
        }
    }
}

impl Medium {
    fn new() -> Self {
        Self {
            state: Mutex::new(State { info: None, generation: 0, open: false, waiting: Vec::new() }),
            operation: Mutex::new(()),
        }
    }

    /// There is a medium, ready to read. After `removed`, if there was another.
    pub fn inserted(&self, info: MediaInfo) {
        let mut state = self.state.lock();
        state.end();
        state.info = Some(info);
    }

    /// The medium is gone. Returns once the driver's `read` and `write` are no
    /// longer called for it, so it must not be awaited in them, nor with a lock
    /// that they take.
    pub async fn removed(&self) {
        self.state.lock().end();
        drop(self.operation.lock_async().await);
    }

    fn is(&self, generation: u32) -> bool {
        self.state.lock().generation == generation
    }
}

pub enum BlockClass {}

impl DeviceClass for BlockClass {
    type Dyn = dyn DynDriver;
    type Info = Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }

    fn removed(driver: &Self::Dyn) {
        driver.medium().state.lock().end();
    }
}

impl<T: Driver> Cast<Bound<T>> for BlockClass {
    fn cast(entry: Arc<Entry<Self, Bound<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move { entry.driver.run().await })
    }
}

/// Stays registered while there is no medium in it.
pub type BlockDevice = Device<BlockClass>;

impl BlockDevice {
    pub fn register<T: Driver>(driver: T) -> Self {
        registry::register(Bound { driver, medium: Medium::new() }, |_| {})
    }

    /// Waits until there is a medium, or the device is removed.
    pub async fn inserted(&self) {
        poll_fn(|cx| {
            let mut state = self.driver().medium().state.lock();
            if state.info.is_some() || self.is_removed() {
                return Poll::Ready(());
            }
            state.wait(cx.waker());
            Poll::Pending
        })
        .await
    }

    /// `NoMedia` if there is no medium, `InUse` if it is open already.
    pub fn open(&self) -> Result<Session> {
        let mut state = self.live()?.medium().state.lock();
        let info = state.info.ok_or(Error::NoMedia)?;
        if core::mem::replace(&mut state.open, true) {
            return Err(Error::InUse);
        }
        Ok(Session { device: self.clone(), generation: state.generation, info })
    }
}

/// The medium that is in a device, open for one to use until dropped. Once the
/// medium is removed its operations return `Removed`, even if it comes back.
pub struct Session {
    device: BlockDevice,
    generation: u32,
    info: MediaInfo,
}

impl Session {
    pub fn info(&self) -> &MediaInfo {
        &self.info
    }

    pub fn device(&self) -> &BlockDevice {
        &self.device
    }

    /// Reads blocks from `lba` on into all of `out`. `InvalidArgument` if that
    /// is not whole blocks of the medium, or starts at no multiple of
    /// `IoBuffer::ALIGN`. After another error, `out` may have changed.
    pub async fn read(&self, lba: u64, out: impl Into<IoSliceMut<'_>>) -> Result<()> {
        let out = out.into();
        self.check(lba, &out)?;
        if out.is_empty() {
            return Ok(());
        }
        self.run(self.device.driver().read(lba, out)).await
    }

    /// Writes all of `data` to blocks from `lba` on, as `read` reads.
    /// `Unsupported` if the medium is read-only. After another error, or if
    /// dropped, some of the blocks may have been written.
    pub async fn write(&self, lba: u64, data: impl Into<IoSlice<'_>>) -> Result<()> {
        let data = data.into();
        self.check(lba, &data)?;
        if self.info.read_only {
            return Err(Error::Unsupported);
        }
        if data.is_empty() {
            return Ok(());
        }
        self.run(self.device.driver().write(lba, data)).await
    }

    /// Waits until the medium is removed.
    pub async fn removed(&self) {
        poll_fn(|cx| {
            let mut state = self.medium().state.lock();
            if state.generation != self.generation {
                return Poll::Ready(());
            }
            state.wait(cx.waker());
            Poll::Pending
        })
        .await
    }

    fn medium(&self) -> &Medium {
        self.device.driver().medium()
    }

    fn check(&self, lba: u64, bytes: &[u8]) -> Result<()> {
        let blocks = (bytes.len() / self.info.block_size) as u64;
        let whole = bytes.len().is_multiple_of(self.info.block_size);
        let aligned = bytes.as_ptr().addr().is_multiple_of(IoBuffer::ALIGN);
        let inside = lba.checked_add(blocks).is_some_and(|end| end <= self.info.blocks);
        if whole && aligned && inside { Ok(()) } else { Err(Error::InvalidArgument) }
    }

    async fn run(&self, operation: Operation<'_>) -> Result<()> {
        let medium = self.medium();
        let _guard = medium.operation.lock_async().await;
        if !medium.is(self.generation) {
            return Err(Error::Removed);
        }
        let result = operation.await;
        if result == Err(Error::Removed) {
            let mut state = medium.state.lock();
            if state.generation == self.generation {
                state.end();
            }
        }
        if result.is_err() && !medium.is(self.generation) { Err(Error::Removed) } else { result }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let mut state = self.medium().state.lock();
        if state.generation == self.generation {
            state.open = false;
        }
    }
}

#[cfg(test)]
mod tests;
