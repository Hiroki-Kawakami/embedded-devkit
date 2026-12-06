/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An LED on an output pin.
 */

#![cfg_attr(not(test), no_std)]

use devkit_core::hal::gpio::{OutputPin, SyncOutputPin};
use devkit_core::sync::Mutex;
use devkit_core::device::led::{Color, Driver, Info, Values};
use devkit_core::device::{Error, Result};

const INFO: Info = Info { count: 1, color: Color::OnOff, grid: None };

/// Leaves the pin as it is until the first write.
pub struct GpioLed<P> {
    pin: P,
    active_low: bool,
}

/// A pin that is written under a lock.
pub struct Locked<P>(Mutex<P>);

/// A pin that is written at once.
pub struct Lockless<P>(P);

impl<P: OutputPin> GpioLed<Locked<P>> {
    pub fn new(pin: P, active_low: bool) -> Self {
        Self { pin: Locked(Mutex::new(pin)), active_low }
    }
}

impl<P: SyncOutputPin> GpioLed<Lockless<P>> {
    pub fn sync(pin: P, active_low: bool) -> Self {
        Self { pin: Lockless(pin), active_low }
    }
}

impl<P> GpioLed<P> {
    fn high(&self, values: Values<'_>) -> Result<bool> {
        match values {
            Values::Level(&[level]) => Ok((level != 0) != self.active_low),
            _ => Err(Error::Unsupported),
        }
    }
}

impl<P: OutputPin> Driver for GpioLed<Locked<P>> {
    fn info(&self) -> &Info {
        &INFO
    }

    async fn write(&self, _start: u16, values: Values<'_>) -> Result<()> {
        let high = self.high(values)?;
        self.pin.0.lock_async().await.set(high).await?;
        Ok(())
    }
}

impl<P: SyncOutputPin> Driver for GpioLed<Lockless<P>> {
    fn info(&self) -> &Info {
        &INFO
    }

    async fn write(&self, _start: u16, values: Values<'_>) -> Result<()> {
        self.pin.0.set(self.high(values)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex as StdMutex, Once};

    use devkit_core::executor::block_on;
    use devkit_core::hal;
    use devkit_core::device::{self, led::Led};

    use super::*;

    struct Pin(Arc<StdMutex<Vec<bool>>>);

    impl OutputPin for Pin {
        async fn set(&mut self, high: bool) -> hal::Result<()> {
            self.0.lock().unwrap().push(high);
            Ok(())
        }
    }

    impl SyncOutputPin for Pin {
        fn set(&self, high: bool) {
            self.0.lock().unwrap().push(high);
        }
    }

    fn started() {
        static START: Once = Once::new();
        START.call_once(|| device::start(device::Config::default()).unwrap());
    }

    fn check(register: impl Fn(Pin, bool) -> Led) {
        started();
        let levels = Arc::default();
        let high = register(Pin(Arc::clone(&levels)), false);
        block_on(high.set_on(0, true)).unwrap();
        block_on(high.clear()).unwrap();
        let low = register(Pin(Arc::clone(&levels)), true);
        block_on(low.set_on(0, true)).unwrap();
        assert_eq!(*levels.lock().unwrap(), [true, false, false]);
    }

    #[test]
    fn drives_the_pin_by_its_polarity_under_a_lock() {
        check(|pin, active_low| Led::register(GpioLed::new(pin, active_low)));
    }

    #[test]
    fn drives_the_pin_by_its_polarity_at_once() {
        check(|pin, active_low| Led::register(GpioLed::sync(pin, active_low)));
    }
}
