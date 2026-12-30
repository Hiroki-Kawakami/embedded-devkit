/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use core::future::Future;
use core::pin::Pin;

use devkit::hal;
use devkit::hal::gpio::OutputPin;
use devkit::sync::{Mutex, OnceLock};

trait DynPin: Send {
    fn set(&mut self, high: bool) -> Pin<Box<dyn Future<Output = hal::Result<()>> + Send + '_>>;
}

struct Bound<P>(P);

impl<P: OutputPin> DynPin for Bound<P> {
    fn set(&mut self, high: bool) -> Pin<Box<dyn Future<Output = hal::Result<()>> + Send + '_>> {
        Box::pin(self.0.set(high))
    }
}

/// What switches the 5 V that a host gives to devices. Without a pin, nothing.
pub struct Supply(OnceLock<Mutex<Box<dyn DynPin>>>);

impl Supply {
    pub const fn new() -> Self {
        Self(OnceLock::new())
    }

    /// The 5 V are on while `pin` is high. Panics if there is one already.
    pub fn set(&self, pin: impl OutputPin) {
        assert!(self.0.set(Mutex::new(Box::new(Bound(pin)))).is_ok(), "the USB port has a supply already");
    }

    pub(super) async fn switch(&self, on: bool) -> hal::Result<()> {
        match self.0.get() {
            Some(pin) => pin.lock_async().await.set(on).await,
            None => Ok(()),
        }
    }
}

impl Default for Supply {
    fn default() -> Self {
        Self::new()
    }
}
