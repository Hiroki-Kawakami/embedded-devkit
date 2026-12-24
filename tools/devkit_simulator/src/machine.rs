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
use crate::devices::{Console, Control, Exit, Flash, FlashFile, Output, Random, System};
use crate::elf::Elf;
use crate::memory::Memory;
use crate::protocol::{ACLINT, CONSOLE, FLASH, PLIC, RANDOM, SYSTEM, WINDOW};
use crate::riscv::{Aclint, Hart, Isa, Plic, Signals, Stop};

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

pub struct Machine {
    isa: Isa,
    clock: Arc<Clock>,
    memory: Arc<Memory>,
    bus: Arc<Bus>,
    signals: Vec<Arc<Signals>>,
    aclint: Arc<Aclint>,
    control: Arc<Control>,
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

        let mut bus = Bus::default();
        bus.add(ACLINT, ACLINT_LEN, aclint.clone());
        bus.add(PLIC, PLIC_LEN, plic);
        bus.add(CONSOLE, WINDOW, Arc::new(Console::new(config.output.clone())));
        bus.add(SYSTEM, WINDOW, Arc::new(System::new(control.clone())));
        bus.add(RANDOM, WINDOW, Arc::new(Random::new()?));
        if let Some((start, file)) = &config.flash {
            bus.add(FLASH, WINDOW, Arc::new(Flash::new(file.clone(), memory.clone(), *start)));
        }
        Ok(Self { isa: config.isa, clock, memory, bus: Arc::new(bus), signals, aclint, control })
    }

    pub fn memory(&self) -> &Memory {
        &self.memory
    }

    pub fn control(&self) -> &Control {
        &self.control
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
        self.control.start(0, entry);
        thread::scope(|scope| {
            scope.spawn(|| self.aclint.run());
            for hart in 0..self.signals.len() {
                scope.spawn(move || self.run_hart(hart));
            }
            let exit = self.control.wait_end(timeout);
            // For the harts that were not started.
            self.control.end(exit.clone());
            self.signals.iter().for_each(|s| s.stop());
            self.aclint.stop();
            exit
        })
    }

    fn run_hart(&self, id: usize) {
        let Some(entry) = self.control.wait_start(id) else { return };
        let signals = &self.signals[id];
        signals.attach();
        let (memory, bus, clock) = (self.memory.clone(), self.bus.clone(), self.clock.clone());
        let mut hart = Hart::new(id as u32, self.isa, entry, memory, bus, signals.clone(), clock);
        if let Stop::NoHandler { cause, pc, value } = hart.run() {
            self.control.end(Exit::Fault(format!(
                "hart {id} has no trap handler: exception {cause} at {pc:#010x}, mtval {value:#010x}"
            )));
        }
    }
}
