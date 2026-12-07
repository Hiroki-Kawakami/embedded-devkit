/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Interrupts of the peripherals, through one CPU interrupt for each priority.
 */

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::code;
use devkit_core::reg::{RW, Reg};
use devkit_core::sync::critical;

pub use crate::regs::interrupt::Source;
use crate::config;
use crate::regs::INTMTX;
use crate::regs::interrupt::COUNT;
use crate::rom;

pub type Handler = unsafe fn(arg: *mut ());

/// The CPU interrupts of the sources of each priority, from 1. 0 disables a
/// source in the matrix.
const CPU_INTERRUPTS: [u32; 2] = [1, 2];
const DEFAULT_PRIORITY: u32 = 1;
const TOP_PRIORITY: u32 = 2;
const LEVEL: i32 = 0;
const WORDS: usize = COUNT.div_ceil(32);

static CLAIMS: Claims<WORDS> = Claims::new();

/// The sources routed to each of `CPU_INTERRUPTS`.
static ENABLED: [[AtomicU32; WORDS]; 2] = [const { [const { AtomicU32::new(0) }; WORDS] }; 2];
/// The sources of the top priority.
static TOP: [AtomicU32; WORDS] = [const { AtomicU32::new(0) }; WORDS];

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

fn route(source: usize, enable: bool) {
    let (word, bit) = (source / 32, 1 << (source % 32));
    critical(|| {
        let level = (TOP[word].load(Ordering::Relaxed) & bit != 0) as usize;
        map(source).write_value(if enable { CPU_INTERRUPTS[level] } else { 0 });
        for (i, enabled) in ENABLED.iter().enumerate() {
            if enable && i == level {
                enabled[word].fetch_or(bit, Ordering::Relaxed);
            } else {
                enabled[word].fetch_and(!bit, Ordering::Relaxed);
            }
        }
    });
}

fn is_enabled(source: usize) -> bool {
    ENABLED.iter().any(|enabled| enabled[source / 32].load(Ordering::Relaxed) & 1 << (source % 32) != 0)
}

/// Routes no source anywhere, and makes `CPU_INTERRUPTS` level-triggered ones
/// above the threshold.
pub(crate) fn init() {
    for source in 0..COUNT {
        map(source).write_value(0);
    }
    // The ROM's functions also set what the CPU itself takes, which the PLIC's
    // registers alone do not.
    unsafe {
        for (priority, interrupt) in (DEFAULT_PRIORITY..).zip(CPU_INTERRUPTS) {
            rom::esprv_intc_int_set_type(interrupt as i32, LEVEL);
            rom::esprv_intc_int_set_priority(interrupt as i32, priority as i32);
        }
        rom::esprv_intc_int_set_threshold(0);
        rom::esprv_intc_int_enable(CPU_INTERRUPTS.iter().fold(0, |mask, i| mask | 1 << i));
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
        route(source as usize, false);
        TOP[source as usize / 32].fetch_and(!(1 << (source as usize % 32)), Ordering::Relaxed);
        unsafe { *TABLE.0[source as usize].get() = Entry(Some((handler, arg))) };
        Ok(Self { source, _claim: claim })
    }

    /// The core it is handled on.
    pub fn core(&self) -> u32 {
        0
    }

    pub fn enable(&self) {
        route(self.source as usize, true);
    }

    /// The handler does not start after this.
    pub fn disable(&self) {
        route(self.source as usize, false);
    }

    /// 1, the default, or 2. Of the interrupts that are pending at once, those
    /// of 2 are handled first; handlers are not preempted. Those of 2 are also
    /// handled while the flash is written, if their handlers are in RAM, with
    /// all they use; otherwise they wait.
    pub fn set_priority(&self, priority: u32) {
        assert!((DEFAULT_PRIORITY..=TOP_PRIORITY).contains(&priority), "no priority {priority}");
        let source = self.source as usize;
        let handler = unsafe { *TABLE.0[source].get() }.0.map(|(handler, _)| handler as usize);
        let top = priority == TOP_PRIORITY && (!runs_from_flash() || handler.is_some_and(in_ram));
        if priority == TOP_PRIORITY && !top {
            devkit_log::error!("source {source} has its handler in flash, so it waits while the flash is written");
        }
        let (word, bit) = (source / 32, 1 << (source % 32));
        if top {
            TOP[word].fetch_or(bit, Ordering::Relaxed);
        } else {
            TOP[word].fetch_and(!bit, Ordering::Relaxed);
        }
        if is_enabled(source) {
            route(source, true);
        }
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        assert!(!arch_rv32imac::thread::is_handling(), "an Interrupt was dropped in a handler");
        route(self.source as usize, false);
        unsafe { *TABLE.0[self.source as usize].get() = Entry(None) };
    }
}

fn in_ram(address: usize) -> bool {
    !config::XIP.iter().any(|xip| xip.contains(&address))
}

/// Whether code runs in place from the flash, as it does with `xip`.
pub(crate) fn runs_from_flash() -> bool {
    !in_ram(runs_from_flash as fn() -> bool as usize)
}

/// See `Platform::hold_interrupts`: raises the threshold above the default
/// priority, or above all if handlers of the top priority cannot run. Those of
/// the threshold itself are still taken. Debug builds call functions in flash
/// even from code in RAM, so they hold all.
pub(crate) fn hold() -> usize {
    if !runs_from_flash() {
        return 0;
    }
    let entries = [
        __devkit_interrupt as fn(usize) as usize,
        devkit_core::platform::switch as unsafe extern "C" fn(usize) -> usize as usize,
    ];
    let threshold = if !cfg!(debug_assertions) && entries.into_iter().all(in_ram) { TOP_PRIORITY } else { TOP_PRIORITY + 1 };
    unsafe { rom::esprv_intc_int_set_threshold(threshold as i32) };
    1
}

/// # Safety
/// See `Platform::release_interrupts`.
pub(crate) unsafe fn release(held: usize) {
    if held != 0 {
        unsafe { rom::esprv_intc_int_set_threshold(0) };
    }
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_interrupt(irq: usize) {
    let level = (irq == CPU_INTERRUPTS[1] as usize) as usize;
    for (word, enabled) in ENABLED[level].iter().enumerate() {
        let mut pending = INTMTX.int_status_reg(word).read().int_status() & enabled.load(Ordering::Relaxed);
        // Bit by bit, not with `trailing_zeros`: without an instruction for it,
        // that reads a table in flash, which this runs without.
        let mut source = word * 32;
        while pending != 0 {
            if pending & 1 != 0 {
                match unsafe { *TABLE.0[source].get() }.0 {
                    Some((handler, arg)) => unsafe { handler(arg) },
                    // Or it would happen again right away.
                    None => map(source).write_value(0),
                }
            }
            pending >>= 1;
            source += 1;
        }
    }
}
