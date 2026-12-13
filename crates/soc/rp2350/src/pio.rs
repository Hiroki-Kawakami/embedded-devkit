/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PIO0, PIO1 and PIO2, of `driver_raspberrypi`'s PIO version 1.
 */

use devkit::hal::{self, Error};
use devkit::sync::Mutex;
use devkit_config::soc_rp2350::SYS_CLOCK_HZ;
use devkit_config::target::CORES;
use driver_raspberrypi::gpio::Pull;
use driver_raspberrypi::pio::{self as driver, Chip};
pub use driver_raspberrypi::pio::{Full, Instr, Irq, Label, Program, V0, V1, pio, pio_instr};

use crate::cores::core;
use crate::gpio::{Function, Pin, Reader};
use crate::interrupt::{DEFAULT_PRIORITY, Interrupt, Irq as InterruptIrq, PRIORITIES};
use crate::resets;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PioId {
    Pio0,
    Pio1,
    Pio2,
}

const IDS: [PioId; 3] = [PioId::Pio0, PioId::Pio1, PioId::Pio2];

static INTERRUPTS: Mutex<[[Option<Interrupt>; 2]; 3]> = Mutex::new([const { [const { None }; 2] }; 3]);

/// The PIOs of RP2350, as `driver_raspberrypi` sees them.
pub struct Rp2350;

pub type Builder<'a> = driver::Builder<'a, Rp2350>;
pub type StateMachine = driver::StateMachine<Rp2350>;
pub type Tx<'a> = driver::Tx<'a, Rp2350>;
pub type Rx<'a> = driver::Rx<'a, Rp2350>;
pub type HalfDuplexSpi = driver::HalfDuplexSpi<Rp2350>;

/// See `driver_raspberrypi::pio::claim_group`.
pub fn claim_group<const N: usize>(builders: [Builder<'_>; N]) -> hal::Result<[StateMachine; N]> {
    driver::claim_group(builders)
}

/// See `driver_raspberrypi::pio::start_in_sync`.
pub fn start_in_sync<const N: usize>(machines: [&mut StateMachine; N]) -> hal::Result<()> {
    driver::start_in_sync(machines)
}

impl Chip for Rp2350 {
    type Id = PioId;
    type Pin = Pin;
    type Reader = Reader;
    type Function = Function;

    const PIOS: &'static [usize] = &[0x5020_0000, 0x5030_0000, 0x5040_0000];
    #[cfg(rp2350_package = "qfn60")]
    const WINDOWS: &'static [u8] = &[0];
    #[cfg(rp2350_package = "qfn80")]
    const WINDOWS: &'static [u8] = &[0, 16];
    const PUBLIC_FLAGS: u8 = 0xff;
    const CLOCK_HZ: u32 = SYS_CLOCK_HZ;
    const DEFAULT_PRIORITY: u32 = DEFAULT_PRIORITY;

    fn id(index: usize) -> PioId {
        IDS[index]
    }

    fn index(id: PioId) -> usize {
        id as usize
    }

    fn function(index: usize) -> Function {
        [Function::Pio0, Function::Pio1, Function::Pio2][index]
    }

    fn core() -> u32 {
        core() as u32
    }

    fn reset(index: usize) {
        resets::cycle(|w| match index {
            0 => w.set_pio0(true),
            1 => w.set_pio1(true),
            _ => w.set_pio2(true),
        });
    }

    fn take_pin(gpio: usize) -> hal::Result<Pin> {
        Pin::new(gpio)
    }

    fn set_pull(pin: &mut Pin, pull: Pull) -> hal::Result<()> {
        pin.set_pull(pull)
    }

    fn connect(pin: &mut Pin, index: usize) {
        pin.set_function(Self::function(index));
    }

    fn read_pin(gpio: usize, pull: Option<Pull>) -> hal::Result<Reader> {
        Reader::new(gpio, pull)
    }

    unsafe fn listen(
        index: usize,
        line: usize,
        core: u32,
        priority: u32,
        handler: unsafe fn(*mut ()),
        arg: *mut (),
    ) -> hal::Result<()> {
        if core >= CORES || priority >= PRIORITIES {
            return Err(Error::InvalidArgument);
        }
        let irq = [
            [InterruptIrq::Pio00, InterruptIrq::Pio01],
            [InterruptIrq::Pio10, InterruptIrq::Pio11],
            [InterruptIrq::Pio20, InterruptIrq::Pio21],
        ][index][line];
        let interrupt = unsafe { Interrupt::new(irq, Some(core), handler, arg) }?;
        interrupt.set_priority(priority);
        interrupt.enable();
        INTERRUPTS.lock()[index][line] = Some(interrupt);
        Ok(())
    }

    fn unlisten(index: usize, line: usize) {
        INTERRUPTS.lock()[index][line] = None;
    }
}
