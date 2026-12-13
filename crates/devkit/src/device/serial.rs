/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::any::Any;
use core::fmt::{self, Arguments, Write};

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass};
use crate::sync::Mutex;
use crate::thread;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Info {}

/// A port that sends bytes as they are.
pub trait Driver: Any + Send + Sync {
    fn info(&self) -> &Info;

    /// From a thread, one at a time. Returns once `bytes` are taken, waiting
    /// for room.
    fn write(&self, bytes: &[u8]);

    fn polled(&self) -> Option<&dyn WritePolled> {
        None
    }

    fn after_stop(&self) -> Option<&dyn WriteAfterStop> {
        None
    }
}

/// Writing from interrupt handlers and with interrupts off, without waiting
/// for them.
pub trait WritePolled {
    fn write_polled(&self, bytes: &[u8]);
}

/// Writing after `thread::is_stopped`, to report a panic or a fault.
pub trait WriteAfterStop {
    fn write_after_stop(&self, bytes: &[u8]);
}

pub struct Port<T: ?Sized> {
    threads: Mutex<()>,
    driver: T,
}

pub enum SerialClass {}

impl DeviceClass for SerialClass {
    type Dyn = Port<dyn Driver>;
    type Info = Info;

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

    /// From a thread. Returns once `bytes` are taken, waiting for room.
    pub fn write(&self, bytes: &[u8]) {
        let port = self.driver();
        let _thread = port.threads.lock();
        port.driver.write(bytes);
    }

    /// Text from anywhere, such as a log. Threads wait for room, and the text
    /// of one is not mixed with that of others. Elsewhere, it is dropped if the
    /// driver cannot write there.
    pub fn write_text(&self, text: Arguments) {
        let port = self.driver();
        // Fails only if formatting an argument does.
        let _ = if thread::is_stopped() {
            match port.driver.after_stop() {
                Some(driver) => Bytes(|bytes| driver.write_after_stop(bytes)).write_fmt(text),
                None => Ok(()),
            }
        } else if thread::can_wait() {
            let _thread = port.threads.lock();
            Bytes(|bytes| port.driver.write(bytes)).write_fmt(text)
        } else {
            match port.driver.polled() {
                Some(driver) => Bytes(|bytes| driver.write_polled(bytes)).write_fmt(text),
                None => Ok(()),
            }
        };
    }
}

struct Bytes<F: FnMut(&[u8])>(F);

impl<F: FnMut(&[u8])> Write for Bytes<F> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        (self.0)(s.as_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests;
