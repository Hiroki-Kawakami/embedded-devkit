/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The touch panel of the simulator.
 */

#![no_std]

use core::ptr::null_mut;

use devkit::device::display::Size;
use devkit::device::input::{Contact, Driver, Info, Kind, Mapping, Reports, Surface};
use devkit::hal::Result;
use devkit::reg::{R, Reg, W};
use devkit::sync::Signal;
use devkit::time::Instant;
use soc::interrupt::Interrupt;

mod protocol;

const fn reg<A>(offset: usize) -> Reg<u32, A> {
    unsafe { Reg::new(protocol::ADDRESS + offset) }
}

const fn finger<A>(finger: usize, offset: usize) -> Reg<u32, A> {
    reg(protocol::FINGERS + finger * protocol::FINGER_STRIDE + offset)
}

const WIDTH: Reg<u32, W> = reg(protocol::WIDTH);
const HEIGHT: Reg<u32, W> = reg(protocol::HEIGHT);
const INTERRUPT_ENABLE: Reg<u32, W> = reg(protocol::INTERRUPT_ENABLE);
const SAMPLES: Reg<u32, R> = reg(protocol::SAMPLES);
const NEXT: Reg<u32, W> = reg(protocol::NEXT);
const COUNT: Reg<u32, R> = reg(protocol::COUNT);

static READY: Signal<()> = Signal::new();

pub struct SimTouch {
    surface: Surface,
    _interrupt: Interrupt,
}

impl SimTouch {
    /// `InUse` if there is one already.
    pub fn new(size: Size, display: Option<Mapping>) -> Result<Self> {
        let interrupt = unsafe { Interrupt::new(protocol::INTERRUPT, None, samples_ready, null_mut()) }?;
        WIDTH.write_value(size.width.into());
        HEIGHT.write_value(size.height.into());
        interrupt.enable();
        Ok(Self { surface: Surface { size, max_contacts: protocol::MAX_FINGERS as u8, display }, _interrupt: interrupt })
    }
}

impl Driver for SimTouch {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Touch, surface: Some(self.surface), grid: None, elements: &() }
    }

    async fn run(&self, reports: &Reports) {
        let mut contacts = [Contact::default(); protocol::MAX_FINGERS];
        loop {
            while SAMPLES.read() != 0 {
                let time = Instant::now();
                let count = (COUNT.read() as usize).min(contacts.len());
                for (i, contact) in contacts[..count].iter_mut().enumerate() {
                    let read = |offset| finger::<R>(i, offset).read();
                    *contact = Contact {
                        x: read(protocol::FINGER_X) as u16,
                        y: read(protocol::FINGER_Y) as u16,
                        id: read(protocol::FINGER_ID) as u8,
                    };
                }
                NEXT.write_value(1);
                reports.contacts(&contacts[..count], time);
            }
            INTERRUPT_ENABLE.write_value(1);
            READY.wait_async().await;
        }
    }
}

/// Off until all samples are read, as the line stays on until then.
unsafe fn samples_ready(_: *mut ()) {
    INTERRUPT_ENABLE.write_value(0);
    READY.signal(());
}
