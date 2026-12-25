/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The virtual SoC, from its start to its end or reset.
 */

use std::sync::Arc;
use std::thread;

use crate::bus::{Bus, Line};
use crate::clock::Clock;
use crate::control::{Control, Exit, System};
use crate::elf::Elf;
use crate::image::Image;
use crate::memory::Memory;
use crate::part::{Board, Slot};
use crate::protocol::{ACLINT, PLIC, SYSTEM, WINDOW};
use crate::riscv::{Aclint, Hart, Isa, Plic, Signals, Source, Stop};

const ACLINT_LEN: usize = 0xc000;
const PLIC_LEN: usize = 0x40_0000;

struct Unconnected;

impl Line for Unconnected {
    fn set(&self, _: bool) {}
}

pub struct Machine {
    isa: Isa,
    entry: u32,
    clock: Arc<Clock>,
    memory: Arc<Memory>,
    bus: Arc<Bus>,
    signals: Vec<Arc<Signals>>,
    control: Arc<Control>,
}

impl Machine {
    /// Copies the segments of the program, also to the flash, but not to what
    /// keeps its contents.
    pub fn new(image: &Image, slots: &[Slot], clock: Clock) -> Result<Self, String> {
        let mut memory = Memory::new();
        for &(start, len) in &image.ram {
            memory.add(start, len, true)?;
        }
        if let Some(flash) = &image.flash {
            memory.add(flash.start, flash.len, false)?;
        }
        let memory = Arc::new(memory);

        let clock = Arc::new(clock);
        let signals: Vec<_> = (0..image.cores).map(|_| Arc::new(Signals::new(clock.clone()))).collect();
        let plic = Arc::new(Plic::new(signals.clone()));
        let control = Arc::new(Control::new(signals.clone()));

        let mut bus = Bus::default();
        bus.add(ACLINT, ACLINT_LEN, Arc::new(Aclint::new(clock.clone(), signals.clone())));
        bus.add(PLIC, PLIC_LEN, plic.clone());
        bus.add(SYSTEM, WINDOW, Arc::new(System::new(control.clone())));
        for slot in slots {
            let line: Box<dyn Line> = match slot.interrupt {
                Some(source) => Box::new(Source::new(plic.clone(), source)),
                None => Box::new(Unconnected),
            };
            let board = Board { memory: memory.clone(), clock: clock.clone(), line };
            bus.add(slot.address, WINDOW, slot.part.start(board)?);
        }

        let elf = Elf::parse(&image.elf)?;
        for segment in elf.segments()? {
            let (start, len) = (segment.address, segment.data.len());
            memory
                .write(start, segment.data)
                .ok_or_else(|| format!("the segment of {len:#x} bytes at {start:#x} is in no memory"))?;
        }
        Ok(Self { isa: image.isa, entry: elf.entry, clock, memory, bus: Arc::new(bus), signals, control })
    }

    pub fn memory(&self) -> &Memory {
        &self.memory
    }

    pub fn clock(&self) -> &Arc<Clock> {
        &self.clock
    }

    pub fn control(&self) -> &Arc<Control> {
        &self.control
    }

    /// Starts hart 0, and stops all once the program ends.
    pub fn run(&self) -> Exit {
        self.control.start(0, self.entry);
        thread::scope(|scope| {
            for device in self.bus.devices() {
                scope.spawn(|| device.run());
            }
            for hart in 0..self.signals.len() {
                scope.spawn(move || self.run_hart(hart));
            }
            let exit = self.control.wait_end();
            self.signals.iter().for_each(|s| s.stop());
            self.bus.devices().for_each(|d| d.stop());
            exit
        })
    }

    fn run_hart(&self, id: usize) {
        let signals = &self.signals[id];
        signals.waiter().attach();
        let Some(entry) = self.control.wait_start(id) else { return };
        let (memory, bus, clock) = (self.memory.clone(), self.bus.clone(), self.clock.clone());
        let mut hart = Hart::new(id as u32, self.isa, entry, memory, bus, signals.clone(), clock);
        if let Stop::NoHandler { cause, pc, value } = hart.run() {
            self.control.end(Exit::Fault(format!(
                "hart {id} has no trap handler: exception {cause} at {pc:#010x}, mtval {value:#010x}"
            )));
        }
    }
}
