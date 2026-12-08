/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Interrupts of the peripherals: the interrupt matrix of each core routes them
 * to one interrupt of its CLIC for each priority.
 */

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::code;
use devkit_core::reg::{RW, Reg};
use devkit_core::sync::critical;

pub use crate::regs::interrupt::Source;
use crate::config;
use crate::cores::{CORES, core};
use crate::regs::{INTERRUPT_CORE0, INTERRUPT_CORE1};

pub type Handler = unsafe fn(arg: *mut ());

/// The CLIC's interrupts of the sources of each priority, from 1. Those below
/// 16 are the core's own; mapping a source to 0 disables it.
const CPU_INTERRUPTS: [u32; 2] = [17, 18];
const DEFAULT_PRIORITY: u32 = 1;
const TOP_PRIORITY: u32 = 2;
/// The matrix has the status of these sources only.
const SOURCES: usize = 128;
const WORDS: usize = SOURCES / 32;

/// The CLIC of the calling core.
const CLIC_INT_THRESH: usize = 0x2080_0008;
const CLIC_INT_CTRL: usize = 0x2080_1000;
const CLIC_IE: u32 = 1 << 8;
const CLIC_MODE_MACHINE: u32 = 3 << 22;
/// The level is in the upper 3 bits of the 8 that each interrupt and the
/// threshold have, with the rest set.
const fn clic_level(level: u32) -> u32 {
    level << 5 | 0x1f
}

static CLAIMS: Claims<WORDS> = Claims::new();

/// The sources routed to each of `CPU_INTERRUPTS` of each core.
static ENABLED: [[[AtomicU32; WORDS]; 2]; CORES] = [const { [const { [const { AtomicU32::new(0) }; WORDS] }; 2] }; CORES];
/// The sources of the top priority.
static TOP: [AtomicU32; WORDS] = [const { AtomicU32::new(0) }; WORDS];

#[derive(Clone, Copy)]
struct Entry(Option<(Handler, *mut ())>);

unsafe impl Send for Entry {}

/// Without a lock: only changes while the source is claimed and disabled.
struct Table([UnsafeCell<Entry>; SOURCES]);

unsafe impl Sync for Table {}

static TABLE: Table = Table([const { UnsafeCell::new(Entry(None)) }; SOURCES]);

/// Which CLIC interrupt `source` goes to on `core`.
fn map(core: usize, source: usize) -> Reg<u32, RW> {
    let base = [INTERRUPT_CORE0.lp_rtc_int_map().address(), INTERRUPT_CORE1.lp_rtc_int_map().address()][core];
    unsafe { Reg::new(base + source * 4) }
}

#[code(kernel)]
fn status(core: usize, word: usize) -> u32 {
    if core == 0 { INTERRUPT_CORE0.intr_status_reg(word).read().0 } else { INTERRUPT_CORE1.intr_status_reg(word).read().0 }
}

fn clic_ctrl(interrupt: u32) -> Reg<u32, RW> {
    unsafe { Reg::new(CLIC_INT_CTRL + interrupt as usize * 4) }
}

/// Masks the interrupts of the calling core up to `level`. On revisions before
/// 3, the threshold is a register of the CLIC rather than a CSR, and only takes
/// effect once it is read back.
fn set_threshold(level: u32) {
    let thresh = unsafe { Reg::<u32, RW>::new(CLIC_INT_THRESH) };
    thresh.write_value(clic_level(level) << 24);
    thresh.read();
}

/// Routes `source` to `core` at the priority it has, or nowhere.
fn route(core: usize, source: usize, enable: bool) {
    let (word, bit) = (source / 32, 1 << (source % 32));
    critical(|| {
        let level = (TOP[word].load(Ordering::Relaxed) & bit != 0) as usize;
        map(core, source).write_value(if enable { CPU_INTERRUPTS[level] } else { 0 });
        for (i, enabled) in ENABLED[core].iter().enumerate() {
            if enable && i == level {
                enabled[word].fetch_or(bit, Ordering::Relaxed);
            } else {
                enabled[word].fetch_and(!bit, Ordering::Relaxed);
            }
        }
    });
}

fn is_enabled(core: usize, source: usize) -> bool {
    ENABLED[core].iter().any(|enabled| enabled[source / 32].load(Ordering::Relaxed) & 1 << (source % 32) != 0)
}

/// Routes no source anywhere on the calling core, and makes its
/// `CPU_INTERRUPTS` level-triggered ones of their priority, without vectors.
pub(crate) fn init() {
    let core = core();
    for source in 0..SOURCES {
        map(core, source).write_value(0);
    }
    for (priority, interrupt) in (DEFAULT_PRIORITY..).zip(CPU_INTERRUPTS) {
        clic_ctrl(interrupt).write_value(clic_level(priority) << 24 | CLIC_MODE_MACHINE | CLIC_IE);
    }
    set_threshold(0);
}

/// Claims `source` for good, with a handler, for the kernel's own interrupts.
///
/// # Safety
/// `handler` must be safe to call with null in interrupt context, for good.
pub(crate) unsafe fn keep(source: Source, handler: Handler) {
    let source = source as usize;
    core::mem::forget(CLAIMS.claim(source).unwrap());
    unsafe { *TABLE.0[source].get() = Entry(Some((handler, core::ptr::null_mut()))) };
}

/// Routes a source that `keep` claimed to the calling core, at the default
/// priority. Several cores may take the same source.
pub(crate) fn route_here(source: Source) {
    route(core(), source as usize, true);
}

/// An interrupt source with a handler, disabled at first. Dropping it frees the
/// source; the handler does not run after that.
pub struct Interrupt {
    source: Source,
    core: usize,
    _claim: Claim,
}

impl Interrupt {
    /// Handled on `core`, or on the calling one if `None`.
    ///
    /// # Safety
    /// `handler` must be safe to call with `arg` in interrupt context until
    /// this is dropped.
    pub unsafe fn new(source: Source, core: Option<u32>, handler: Handler, arg: *mut ()) -> Result<Self, InUse> {
        let core = core.map_or_else(crate::cores::core, |core| core as usize);
        assert!(core < CORES, "there is no core {core}");
        assert!((source as usize) < SOURCES, "source {source:?} has no status in the interrupt matrix");
        let claim = CLAIMS.claim(source as usize)?;
        route(core, source as usize, false);
        TOP[source as usize / 32].fetch_and(!(1 << (source as usize % 32)), Ordering::Relaxed);
        unsafe { *TABLE.0[source as usize].get() = Entry(Some((handler, arg))) };
        Ok(Self { source, core, _claim: claim })
    }

    /// The core it is handled on.
    pub fn core(&self) -> u32 {
        self.core as u32
    }

    pub fn enable(&self) {
        route(self.core, self.source as usize, true);
    }

    /// The handler does not start after this.
    pub fn disable(&self) {
        route(self.core, self.source as usize, false);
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
        if is_enabled(self.core, source) {
            route(self.core, source, true);
        }
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        assert!(!arch_rv32imafc::thread::is_handling(), "an Interrupt was dropped in a handler");
        route(self.core, self.source as usize, false);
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

/// See `Platform::hold_interrupts`: raises the threshold of the calling core to
/// the default priority, or to all if handlers of the top priority cannot run.
/// Debug builds call functions in flash even from code in RAM, so they hold
/// all.
pub(crate) fn hold() -> usize {
    if !runs_from_flash() {
        return 0;
    }
    let entries = [
        __devkit_interrupt as fn(usize) as usize,
        devkit_core::platform::switch as unsafe extern "C" fn(usize) -> usize as usize,
    ];
    let level = if !cfg!(debug_assertions) && entries.into_iter().all(in_ram) { DEFAULT_PRIORITY } else { TOP_PRIORITY };
    set_threshold(level);
    1
}

/// # Safety
/// See `Platform::release_interrupts`.
pub(crate) unsafe fn release(held: usize) {
    if held != 0 {
        set_threshold(0);
    }
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_interrupt(irq: usize) {
    let core = core();
    let level = (irq == CPU_INTERRUPTS[1] as usize) as usize;
    for (word, enabled) in ENABLED[core][level].iter().enumerate() {
        let mut pending = status(core, word) & enabled.load(Ordering::Relaxed);
        // Bit by bit, not with `trailing_zeros`: without an instruction for it,
        // that reads a table in flash, which this runs without.
        let mut source = word * 32;
        while pending != 0 {
            if pending & 1 != 0 {
                match unsafe { *TABLE.0[source].get() }.0 {
                    Some((handler, arg)) => unsafe { handler(arg) },
                    // Or it would happen again right away.
                    None => map(core, source).write_value(0),
                }
            }
            pending >>= 1;
            source += 1;
        }
    }
}
