/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The virtual SoC, from its start to its end or reset.
 */

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::bus::Bus;
use crate::clock::Clock;
use crate::devices::{
    Blitter, Console, Control, Display, Exit, Flash, FlashFile, Output, Random, System, Touch, display_protocol,
    touch_protocol,
};
use crate::elf::Elf;
use crate::memory::Memory;
use crate::protocol::{ACLINT, BLITTER, BLITTER_INTERRUPT, CONSOLE, FLASH, PLIC, RANDOM, SYSTEM, WINDOW};
use crate::riscv::{Aclint, Hart, Isa, Plic, Signals, Source, Stop};

const ACLINT_LEN: usize = 0xc000;
const PLIC_LEN: usize = 0x40_0000;

pub struct Config {
    pub isa: Isa,
    pub cores: usize,
    /// The addresses and sizes of the memories that programs can write to.
    pub ram: Vec<(u32, usize)>,
    /// Its address, and its contents.
    pub flash: Option<(u32, Arc<FlashFile>)>,
    pub output: Output,
}

/// What a user has of a machine.
#[derive(Clone)]
pub struct Panel {
    pub display: Arc<Display>,
    pub touch: Arc<Touch>,
    pub control: Arc<Control>,
}

pub struct Machine {
    isa: Isa,
    clock: Arc<Clock>,
    memory: Arc<Memory>,
    bus: Arc<Bus>,
    signals: Vec<Arc<Signals>>,
    aclint: Arc<Aclint>,
    blitter: Arc<Blitter>,
    panel: Panel,
}

impl Machine {
    pub fn new(config: &Config) -> Result<Self, String> {
        let mut memory = Memory::new();
        for &(start, len) in &config.ram {
            memory.add(start, len, true)?;
        }
        if let Some((start, file)) = &config.flash {
            memory.add(*start, file.len(), false)?;
            memory.write(*start, &file.read()?).ok_or("the flash is in no memory")?;
        }
        let memory = Arc::new(memory);

        let clock = Arc::new(Clock::new());
        let signals: Vec<Arc<Signals>> = (0..config.cores).map(|_| Arc::default()).collect();
        let aclint = Arc::new(Aclint::new(clock.clone(), signals.clone()));
        let plic = Arc::new(Plic::new(signals.clone()));
        let control = Arc::new(Control::new(config.cores));
        let line = |source| Box::new(Source::new(plic.clone(), source));
        let blitter = Arc::new(Blitter::new(memory.clone(), line(BLITTER_INTERRUPT)));
        let display = Arc::new(Display::new(memory.clone(), clock.clone(), line(display_protocol::INTERRUPT)));
        let touch = Arc::new(Touch::new(line(touch_protocol::INTERRUPT)));

        let mut bus = Bus::default();
        bus.add(ACLINT, ACLINT_LEN, aclint.clone());
        bus.add(PLIC, PLIC_LEN, plic.clone());
        bus.add(CONSOLE, WINDOW, Arc::new(Console::new(config.output.clone())));
        bus.add(SYSTEM, WINDOW, Arc::new(System::new(control.clone())));
        bus.add(RANDOM, WINDOW, Arc::new(Random::new()?));
        bus.add(BLITTER, WINDOW, blitter.clone());
        bus.add(display_protocol::ADDRESS, WINDOW, display.clone());
        bus.add(touch_protocol::ADDRESS, WINDOW, touch.clone());
        if let Some((start, file)) = &config.flash {
            bus.add(FLASH, WINDOW, Arc::new(Flash::new(file.clone(), memory.clone(), *start)));
        }
        let panel = Panel { display, touch, control };
        Ok(Self { isa: config.isa, clock, memory, bus: Arc::new(bus), signals, aclint, blitter, panel })
    }

    pub fn memory(&self) -> &Memory {
        &self.memory
    }

    pub fn panel(&self) -> &Panel {
        &self.panel
    }

    /// Copies the segments of `elf`, also to the flash, but not to its file.
    pub fn load(&self, elf: &Elf) -> Result<(), String> {
        for segment in elf.segments()? {
            let (start, len) = (segment.address, segment.data.len());
            self.memory
                .write(start, segment.data)
                .ok_or_else(|| format!("the segment of {len:#x} bytes at {start:#x} is in no memory"))?;
        }
        Ok(())
    }

    /// Starts hart 0 at `entry`, and stops all once the program ends.
    pub fn run(&self, entry: u32, timeout: Option<Duration>) -> Exit {
        let Panel { display, control, .. } = &self.panel;
        control.start(0, entry);
        thread::scope(|scope| {
            scope.spawn(|| self.aclint.run());
            scope.spawn(|| self.blitter.run());
            scope.spawn(|| display.run());
            for hart in 0..self.signals.len() {
                scope.spawn(move || self.run_hart(hart));
            }
            let exit = control.wait_end(timeout);
            // For the harts that were not started.
            control.end(exit.clone());
            self.signals.iter().for_each(|s| s.stop());
            self.aclint.stop();
            self.blitter.stop();
            display.stop();
            exit
        })
    }

    fn run_hart(&self, id: usize) {
        let control = &self.panel.control;
        let Some(entry) = control.wait_start(id) else { return };
        let signals = &self.signals[id];
        signals.attach();
        let (memory, bus, clock) = (self.memory.clone(), self.bus.clone(), self.clock.clone());
        let mut hart = Hart::new(id as u32, self.isa, entry, memory, bus, signals.clone(), clock);
        if let Stop::NoHandler { cause, pc, value } = hart.run() {
            control.end(Exit::Fault(format!(
                "hart {id} has no trap handler: exception {cause} at {pc:#010x}, mtval {value:#010x}"
            )));
        }
    }
}
