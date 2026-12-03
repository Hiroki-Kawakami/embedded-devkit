/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Interrupts of the peripherals, all through one CPU interrupt.
 */

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::code;
use devkit_core::reg::{RW, Reg};
use devkit_core::sync::critical;

pub use crate::regs::interrupt::Source;
use crate::regs::INTMTX;
use crate::regs::interrupt::COUNT;
use crate::rom;

pub type Handler = unsafe fn(arg: *mut ());

/// The CPU interrupt of all sources. 0 disables a source in the matrix.
const CPU_INTERRUPT: u32 = 1;
const LEVEL: i32 = 0;
const WORDS: usize = COUNT.div_ceil(32);

static CLAIMS: Claims<WORDS> = Claims::new();

/// The sources routed to `CPU_INTERRUPT`.
static ENABLED: [AtomicU32; WORDS] = [const { AtomicU32::new(0) }; WORDS];

#[derive(Clone, Copy)]
struct Entry(Option<(Handler, *mut ())>);

unsafe impl Send for Entry {}

/// Without a lock: only changes while the source is claimed and disabled.
struct Table([UnsafeCell<Entry>; COUNT]);

unsafe impl Sync for Table {}

static TABLE: Table = Table([const { UnsafeCell::new(Entry(None)) }; COUNT]);

/// Which CPU interrupt `source` goes to.
fn map(source: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(INTMTX.wifi_mac_intr_map().address() + source * 4) }
}

fn route(source: Source, enable: bool) {
    let (word, bit) = (source as usize / 32, 1 << (source as usize % 32));
    critical(|| {
        map(source as usize).write_value(if enable { CPU_INTERRUPT } else { 0 });
        if enable {
            ENABLED[word].fetch_or(bit, Ordering::Relaxed);
        } else {
            ENABLED[word].fetch_and(!bit, Ordering::Relaxed);
        }
    });
}

/// Routes no source anywhere, and makes `CPU_INTERRUPT` a level-triggered one
/// above the threshold.
pub(crate) fn init() {
    for source in 0..COUNT {
        map(source).write_value(0);
    }
    // The ROM's functions also set what the CPU itself takes, which the PLIC's
    // registers alone do not.
    unsafe {
        rom::esprv_intc_int_set_type(CPU_INTERRUPT as i32, LEVEL);
        rom::esprv_intc_int_set_priority(CPU_INTERRUPT as i32, 1);
        rom::esprv_intc_int_set_threshold(0);
        rom::esprv_intc_int_enable(1 << CPU_INTERRUPT);
    }
}

/// An interrupt source with a handler, disabled at first. Dropping it frees the
/// source; the handler does not run after that.
pub struct Interrupt {
    source: Source,
    _claim: Claim,
}

impl Interrupt {
    /// There is one core, which `core` may name.
    ///
    /// # Safety
    /// `handler` must be safe to call with `arg` in interrupt context until
    /// this is dropped.
    pub unsafe fn new(source: Source, core: Option<u32>, handler: Handler, arg: *mut ()) -> Result<Self, InUse> {
        assert!(core.unwrap_or(0) == 0, "there is no core {core:?}");
        let claim = CLAIMS.claim(source as usize)?;
        route(source, false);
        unsafe { *TABLE.0[source as usize].get() = Entry(Some((handler, arg))) };
        Ok(Self { source, _claim: claim })
    }

    /// The core it is handled on.
    pub fn core(&self) -> u32 {
        0
    }

    pub fn enable(&self) {
        route(self.source, true);
    }

    /// The handler does not start after this.
    pub fn disable(&self) {
        route(self.source, false);
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        assert!(!arch_rv32imac::thread::is_handling(), "an Interrupt was dropped in a handler");
        route(self.source, false);
        unsafe { *TABLE.0[self.source as usize].get() = Entry(None) };
    }
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_interrupt(_irq: usize) {
    for (word, enabled) in ENABLED.iter().enumerate() {
        let mut pending = INTMTX.int_status_reg(word).read().int_status() & enabled.load(Ordering::Relaxed);
        while pending != 0 {
            let source = word * 32 + pending.trailing_zeros() as usize;
            pending &= pending - 1;
            match unsafe { *TABLE.0[source].get() }.0 {
                Some((handler, arg)) => unsafe { handler(arg) },
                // Or it would happen again right away.
                None => map(source).write_value(0),
            }
        }
    }
}
