/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * I2C0 and I2C1, DW_apb_i2cs, as buses of the HAL, from clk_peri.
 */

use alloc::sync::Arc;
use core::ptr;

use devkit::claim::{Claim, Claims};
use devkit::hal::i2c::{self, Address, Bus, Operation, SharedBus};
use devkit::hal::{self, Error};
use devkit::time::{Duration, Instant};
use devkit_config::target::CORES;
use driver_synopsys::dw_apb_i2c::{Controller, Timing, handler};

use crate::clocks::PERI_CLOCK_HZ;
use crate::gpio::{Function, Pin, Pull};
use crate::interrupt::{Interrupt, Irq, PRIORITIES};
use crate::regs::resets::Reset;
use crate::resets;

/// Enough for a target that holds SDA low in the middle of a byte to let go.
const RECOVERY_PULSES: u32 = 9;
const RECOVERY_HALF_PERIOD: Duration = Duration::from_micros(5);

static CLAIMS: Claims = Claims::new();
static CONTROLLERS: [Controller; 2] =
    unsafe { [Controller::new(0x4009_0000), Controller::new(0x4009_8000)] };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum I2cId {
    I2c0,
    I2c1,
}

impl I2cId {
    fn controller(self) -> &'static Controller {
        &CONTROLLERS[self as usize]
    }

    fn set_reset(self, w: &mut Reset) {
        match self {
            Self::I2c0 => w.set_i2c0(true),
            Self::I2c1 => w.set_i2c1(true),
        }
    }
}

pub struct Config {
    pub sda: usize,
    pub scl: usize,
    /// The internal pull-ups, which are weak: for short buses at low speeds,
    /// without resistors of their own.
    pub pull_up: bool,
    /// How long the bus may make no progress before a transaction fails with
    /// `Timeout`.
    pub timeout: Duration,
    /// The core that handles the interrupt, or the calling one if `None`.
    pub core: Option<u32>,
    /// The priority of the interrupt: 0, the highest, to 15.
    pub priority: u32,
}

/// A controller and its pins. It stops when dropped, which must be done in a
/// thread.
///
/// Transactions fail with `Unsupported` for an empty operation, which the
/// controller cannot do, and for frequencies above 1 MHz or too low for the
/// clock.
pub struct I2c {
    id: I2cId,
    sda: Pin,
    scl: Pin,
    timeout: Duration,
    /// What the controller is set up for.
    current: Option<(Address, u32)>,
    _interrupt: Interrupt,
    _claim: Claim,
}

impl I2c {
    /// The clocks must be set up. `InvalidArgument` if the pins do not suit
    /// this controller, or there is no such core or priority.
    pub fn new(id: I2cId, config: &Config) -> hal::Result<Arc<SharedBus<Self>>> {
        let index = id as usize;
        let sda = config.sda % 2 == 0 && config.sda / 2 % 2 == index;
        let scl = config.scl % 2 == 1 && config.scl / 2 % 2 == index;
        let core = config.core.is_none_or(|core| core < CORES);
        if !sda || !scl || !core || config.priority >= PRIORITIES {
            return Err(Error::InvalidArgument);
        }

        let claim = CLAIMS.claim(index)?;
        let mut sda = Pin::new(config.sda)?;
        let mut scl = Pin::new(config.scl)?;
        let irq = match id {
            I2cId::I2c0 => Irq::I2c0,
            I2cId::I2c1 => Irq::I2c1,
        };
        let arg = ptr::from_ref(id.controller()).cast_mut().cast();
        let interrupt = unsafe { Interrupt::new(irq, config.core, handler, arg) }?;

        resets::cycle(|w| id.set_reset(w));
        id.controller().init();
        let pull = if config.pull_up { Pull::Up } else { Pull::None };
        for pin in [&mut sda, &mut scl] {
            pin.set_pull(pull)?;
            pin.set_function(Function::I2c);
        }
        interrupt.set_priority(config.priority);
        interrupt.enable();
        let timeout = config.timeout;
        let bus = Self { id, sda, scl, timeout, current: None, _interrupt: interrupt, _claim: claim };
        Ok(SharedBus::new(bus))
    }

    fn configure(&mut self, config: &i2c::Config) -> hal::Result<()> {
        if self.current == Some((config.address, config.frequency_hz)) {
            return Ok(());
        }
        let timing = Timing::new(PERI_CLOCK_HZ, config.frequency_hz)?;
        self.id.controller().configure(config.address, &timing);
        self.current = Some((config.address, config.frequency_hz));
        Ok(())
    }

    /// Clocks SCL until a target that holds SDA low lets go, then ends with a
    /// STOP. Both lines are open drain meanwhile: driven low or let go. The
    /// controller is reset afterwards, as it is left with what it made of the
    /// lines while they were not its own.
    fn recover(&mut self) -> hal::Result<()> {
        resets::hold(|w| self.id.set_reset(w));
        self.current = None;
        let low = |pin: &Pin| pin.set_output_enable(true);
        let release = |pin: &Pin| pin.set_output_enable(false);
        for pin in [&self.sda, &self.scl] {
            release(pin);
            pin.set_level(false);
        }
        self.sda.set_function(Function::Sio);
        self.scl.set_function(Function::Sio);

        for _ in 0..RECOVERY_PULSES {
            if self.sda.is_high() {
                break;
            }
            low(&self.scl);
            delay(RECOVERY_HALF_PERIOD);
            release(&self.scl);
            delay(RECOVERY_HALF_PERIOD);
        }
        low(&self.scl);
        delay(RECOVERY_HALF_PERIOD);
        low(&self.sda);
        delay(RECOVERY_HALF_PERIOD);
        release(&self.scl);
        delay(RECOVERY_HALF_PERIOD);
        release(&self.sda);
        delay(RECOVERY_HALF_PERIOD);
        let free = self.sda.is_high() && self.scl.is_high();

        self.sda.set_function(Function::I2c);
        self.scl.set_function(Function::I2c);
        resets::release(|w| self.id.set_reset(w));
        self.id.controller().init();
        if free { Ok(()) } else { Err(Error::Bus) }
    }
}

impl Drop for I2c {
    fn drop(&mut self) {
        resets::hold(|w| self.id.set_reset(w));
    }
}

impl Bus for I2c {
    async fn transaction(&mut self, config: &i2c::Config, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        let empty = |op: &Operation<'_>| match op {
            Operation::Write(data) => data.is_empty(),
            Operation::Read(data) => data.is_empty(),
        };
        if operations.is_empty() || operations.iter().any(empty) {
            return Err(Error::Unsupported);
        }
        let controller = self.id.controller();
        let settled = controller.settle(self.timeout).await;
        if !settled || !self.sda.is_high() || !self.scl.is_high() {
            self.recover()?;
        }
        self.configure(config)?;
        let result = controller.transaction(operations, self.timeout).await;
        // The next transaction finds out whether the bus came free.
        if result == Err(Error::Timeout) {
            let _ = self.recover();
        }
        result
    }
}

fn delay(d: Duration) {
    let start = Instant::now();
    while start.elapsed() < d {}
}
