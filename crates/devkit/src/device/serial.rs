/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;
use core::future::poll_fn;
use core::task::{Context, Poll};

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass};
use crate::sync::Mutex;
use crate::thread;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Info {}

/// A port that sends bytes as they are, and may receive them.
pub trait Driver: Any + Send + Sync {
    fn info(&self) -> &Info;

    /// From a thread, one at a time. Returns once `bytes` are taken, waiting
    /// for room, or false if they are dropped, as nothing takes them. What fits
    /// in the driver's buffer is taken as one piece, with nothing of the others
    /// in between.
    fn write(&self, bytes: &[u8]) -> bool;

    fn at_once(&self) -> Option<&dyn WriteAtOnce> {
        None
    }

    fn after_stop(&self) -> Option<&dyn WriteAfterStop> {
        None
    }

    fn reader(&self) -> Option<&dyn Read> {
        None
    }
}

/// Writing from anywhere, without waiting.
pub trait WriteAtOnce {
    /// Takes all of `bytes` as one piece, or none and returns false.
    fn try_write(&self, bytes: &[u8]) -> bool;
}

/// Writing after `thread::is_stopped`, to report a panic or a fault.
pub trait WriteAfterStop {
    fn write_after_stop(&self, bytes: &[u8]);
}

pub trait Read: Sync {
    /// How much of `buffer`, which is not empty, was filled. Only one future
    /// may read at a time. What was damaged or lost is left out.
    fn poll_read(&self, cx: &mut Context, buffer: &mut [u8]) -> Poll<usize>;
}

pub struct Port<T: ?Sized> {
    threads: Mutex<()>,
    driver: T,
}

pub enum SerialClass {}

impl DeviceClass for SerialClass {
    type Dyn = Port<dyn Driver>;
    type Info<'a> = &'a Info;

    fn info(port: &Self::Dyn) -> &Info {
        port.driver.info()
    }

    fn as_any(port: &Self::Dyn) -> &dyn Any {
        &port.driver
    }
}

impl<T: Driver> Cast<Port<T>> for SerialClass {
    fn cast(entry: Arc<Entry<Self, Port<T>>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(_entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async {})
    }
}

pub type Serial = Device<SerialClass>;

impl Serial {
    pub fn register<T: Driver>(driver: T) -> Self {
        registry::register(Port { threads: Mutex::new(()), driver }, |_| {})
    }

    /// From anywhere. Threads wait for room. Elsewhere, or if nothing takes
    /// them, all of `bytes` are dropped if there is none, or the driver cannot
    /// write there, and it returns false.
    pub fn write(&self, bytes: &[u8]) -> bool {
        let port = self.driver();
        if thread::is_stopped() {
            let Some(driver) = port.driver.after_stop() else { return false };
            driver.write_after_stop(bytes);
            true
        } else if thread::can_wait() {
            let _thread = port.threads.lock();
            port.driver.write(bytes)
        } else {
            port.driver.at_once().is_some_and(|driver| driver.try_write(bytes))
        }
    }

    /// As `write`, for futures, which do not keep the thread while they wait.
    /// `None` if the driver cannot do it.
    pub fn try_write(&self, bytes: &[u8]) -> Option<bool> {
        Some(self.driver().driver.at_once()?.try_write(bytes))
    }

    pub fn can_read(&self) -> bool {
        self.driver().driver.reader().is_some()
    }

    /// Waits for bytes, and returns how much of `buffer` they filled: 0 if it
    /// is empty, or if the driver cannot receive. Only one may read at a time.
    pub async fn read(&self, buffer: &mut [u8]) -> usize {
        let Some(reader) = self.driver().driver.reader().filter(|_| !buffer.is_empty()) else { return 0 };
        poll_fn(|cx| reader.poll_read(cx, buffer)).await
    }
}

#[cfg(test)]
mod tests;
