/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Interrupts: those of the core itself, and those of the devices, through the
 * PLIC.
 */

use core::arch::asm;
use core::cell::UnsafeCell;

use devkit::claim::{Claim, Claims, InUse};
use devkit::code;
use devkit::sync::critical;

use crate::cores::{self, CORES, core};
use crate::regs::{plic_claim, plic_enable, plic_priority};
use crate::time;

pub type Handler = unsafe fn(arg: *mut ());

const SOFTWARE: usize = 3;
const TIMER: usize = 7;
const EXTERNAL: usize = 11;

const DEFAULT_PRIORITY: u32 = 1;
const TOP_PRIORITY: u32 = 7;
/// Those that the PLIC has, though none is 0.
const SOURCES: usize = 32;

static CLAIMS: Claims<1> = Claims::new();

#[derive(Clone, Copy)]
struct Entry(Option<(Handler, *mut ())>);

unsafe impl Send for Entry {}

/// Without a lock: only changes while the source is claimed and disabled.
struct Table([UnsafeCell<Entry>; SOURCES]);

unsafe impl Sync for Table {}

static TABLE: Table = Table([const { UnsafeCell::new(Entry(None)) }; SOURCES]);

/// Lets the interrupts of the calling core in, once `mstatus.MIE` is on.
pub(crate) fn init_core() {
    let enabled = 1 << SOFTWARE | 1 << TIMER | 1 << EXTERNAL;
    unsafe { asm!("csrw mie, {}", in(reg) enabled, options(nostack, preserves_flags)) };
}

/// The interrupt line of a device with a handler, disabled at first. Dropping
/// it frees the line; the handler does not run after that.
pub struct Interrupt {
    source: usize,
    core: usize,
    _claim: Claim,
}

impl Interrupt {
    /// Handled on `core`, or on the calling one if `None`.
    ///
    /// # Safety
    /// `handler` must be safe to call with `arg` in interrupt context until
    /// this is dropped.
    pub unsafe fn new(source: usize, core: Option<u32>, handler: Handler, arg: *mut ()) -> Result<Self, InUse> {
        let core = core.map_or_else(cores::core, |core| core as usize);
        assert!(core < CORES, "there is no core {core}");
        assert!((1..SOURCES).contains(&source), "there is no interrupt source {source}");
        let claim = CLAIMS.claim(source)?;
        plic_priority(source).write_value(DEFAULT_PRIORITY);
        unsafe { *TABLE.0[source].get() = Entry(Some((handler, arg))) };
        Ok(Self { source, core, _claim: claim })
    }

    /// The core it is handled on.
    pub fn core(&self) -> u32 {
        self.core as u32
    }

    pub fn enable(&self) {
        self.set_enabled(true);
    }

    /// The handler does not start after this.
    pub fn disable(&self) {
        self.set_enabled(false);
    }

    /// From 1, the default, to 7. Of the interrupts that are pending at once,
    /// the highest is handled first; handlers are not preempted.
    pub fn set_priority(&self, priority: u32) {
        assert!((DEFAULT_PRIORITY..=TOP_PRIORITY).contains(&priority), "no priority {priority}");
        plic_priority(self.source).write_value(priority);
    }

    fn set_enabled(&self, on: bool) {
        let bit = 1 << self.source;
        critical(|| plic_enable(self.core).modify(|w| if on { *w |= bit } else { *w &= !bit }));
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        assert!(!arch::thread::is_handling(), "an Interrupt was dropped in a handler");
        self.disable();
        unsafe { *TABLE.0[self.source].get() = Entry(None) };
    }
}

#[code(kernel)]
fn handle_devices() {
    let claim = plic_claim(core());
    loop {
        let source = claim.read();
        if source == 0 {
            return;
        }
        if let Some((handler, arg)) = unsafe { *TABLE.0[source as usize].get() }.0 {
            unsafe { handler(arg) };
        }
        cores::barrier();
        claim.write_value(source);
    }
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_interrupt(irq: usize) {
    match irq {
        SOFTWARE => cores::handle_software_interrupt(),
        TIMER => {
            time::set_alarm(u64::MAX);
            devkit::platform::alarm();
        }
        EXTERNAL => handle_devices(),
        _ => {}
    }
}
