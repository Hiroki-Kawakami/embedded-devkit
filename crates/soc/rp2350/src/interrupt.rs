/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;

use arch_armv8m::interrupt as nvic;
use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::code;
use devkit_core::platform::call_on;

use crate::config;
use crate::cores::core;
pub use crate::regs::irq::Irq;

pub type Handler = unsafe fn(arg: *mut ());

/// How many interrupts there are.
pub const COUNT: usize = 52;
const WORDS: usize = COUNT.div_ceil(32);
const EXCEPTIONS: usize = 16;

static CLAIMS: Claims<WORDS> = Claims::new();

#[derive(Clone, Copy)]
struct Entry(Option<(Handler, *mut ())>);

unsafe impl Send for Entry {}

/// Without a lock: only changes while the interrupt is claimed and disabled,
/// on the one core that enables it.
struct Table([UnsafeCell<Entry>; COUNT]);

unsafe impl Sync for Table {}

static TABLE: Table = Table([const { UnsafeCell::new(Entry(None)) }; COUNT]);

impl Table {
    unsafe fn set(&self, irq: usize, entry: Entry) {
        unsafe { *self.0[irq].get() = entry };
    }

    fn handler(&self, irq: usize) -> Option<usize> {
        unsafe { *self.0[irq].get() }.0.map(|(handler, _)| handler as usize)
    }
}

/// An interrupt with a handler, disabled at first. It is always handled on the
/// same core. Handlers may only use those of their own core, and must not drop
/// any. With interrupts off, only those of the calling core may be used.
/// Dropping it frees the interrupt; the handler does not run after that.
pub struct Interrupt {
    irq: Irq,
    core: usize,
    _claim: Claim,
}

impl Interrupt {
    /// It is handled on `core`, or on the one this is called on if `None`.
    /// Panics if there is no such core.
    ///
    /// # Safety
    /// `handler` must be safe to call with `arg` in interrupt context, on that
    /// core, until this is dropped.
    pub unsafe fn new(irq: Irq, core: Option<u32>, handler: Handler, arg: *mut ()) -> Result<Self, InUse> {
        let claim = CLAIMS.claim(irq as usize)?;
        let core = core.map_or_else(self::core, |core| core as usize);
        let entry = Entry(Some((handler, arg)));
        call_on(core, move || {
            nvic::disable(irq as usize);
            nvic::clear_pending(irq as usize);
            nvic::set_priority(irq as usize, DEFAULT_PRIORITY);
            unsafe { TABLE.set(irq as usize, entry) };
        });
        Ok(Self { irq, core, _claim: claim })
    }

    /// The core it is handled on.
    pub fn core(&self) -> u32 {
        self.core as u32
    }

    pub fn enable(&self) {
        call_on(self.core, || unsafe { nvic::enable(self.irq as usize) });
    }

    /// The handler does not start after this.
    pub fn disable(&self) {
        call_on(self.core, || nvic::disable(self.irq as usize));
    }

    /// 0 to 3, 1 by default. Handlers are preempted by interrupts of lower
    /// numbers. Those of 0 are also handled while the flash is written, if
    /// their handlers are in RAM, with all they use; otherwise they wait.
    pub fn set_priority(&self, priority: u32) {
        let irq = self.irq as usize;
        if priority == TOP_PRIORITY && runs_from_flash() && !TABLE.handler(irq).is_some_and(in_ram) {
            devkit_log::error!("interrupt {irq} has its handler in flash, so it waits while the flash is written");
        }
        call_on(self.core, || nvic::set_priority(irq, priority));
    }

    /// Makes the interrupt happen, as soon as it is enabled.
    pub fn set_pending(&self) {
        call_on(self.core, || nvic::set_pending(self.irq as usize));
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        assert!(!nvic::is_handling(), "an Interrupt was dropped in a handler");
        call_on(self.core, || {
            nvic::disable(self.irq as usize);
            unsafe { TABLE.set(self.irq as usize, Entry(None)) };
        });
    }
}

/// Enables an interrupt that each core has its own of on the calling core as
/// well, with the handler of the `Interrupt` of another core.
///
/// # Safety
/// That `Interrupt` must never be dropped.
pub(crate) unsafe fn enable_here_too(irq: Irq, priority: u32) {
    let irq = irq as usize;
    nvic::disable(irq);
    nvic::clear_pending(irq);
    nvic::set_priority(irq, priority);
    unsafe { nvic::enable(irq) };
}

const TOP_PRIORITY: u32 = 0;
const DEFAULT_PRIORITY: u32 = 1;

fn in_ram(address: usize) -> bool {
    !config::XIP.iter().any(|xip| xip.contains(&address))
}

/// Whether code runs in place from the flash, as it does with `xip`.
pub(crate) fn runs_from_flash() -> bool {
    !in_ram(runs_from_flash as fn() -> bool as usize)
}

#[repr(C, align(512))]
struct Vectors([usize; EXCEPTIONS + COUNT]);

static mut VECTORS: Vectors = Vectors([0; EXCEPTIONS + COUNT]);

/// For core 0, which core 1 starts with the same.
pub(crate) fn move_vectors_to_ram() {
    unsafe { nvic::move_vectors_to_ram(&mut (*&raw mut VECTORS).0) };
}

/// Per core. More than a `usize` holds, so it stays here.
struct Held([UnsafeCell<[u32; WORDS]>; 2]);

unsafe impl Sync for Held {}

static HELD: Held = Held([const { UnsafeCell::new([0; WORDS]) }; 2]);

/// See `Platform::hold_interrupts`. Debug builds call functions in flash even
/// from code in RAM, so they hold all.
pub(crate) fn hold() -> usize {
    if !runs_from_flash() {
        return 0;
    }
    let entries = [
        __devkit_interrupt as fn(usize) as usize,
        devkit_core::platform::switch as unsafe extern "C" fn(usize) -> usize as usize,
    ];
    let can_keep = !cfg!(debug_assertions) && entries.into_iter().all(in_ram);
    let held = unsafe { &mut *HELD.0[core()].get() };
    for (n, held) in held.iter_mut().enumerate() {
        let enabled = nvic::enabled(n);
        let mut keep = 0;
        for irq in (32 * n..COUNT.min(32 * n + 32)).filter(|irq| enabled & 1 << (irq % 32) != 0) {
            if can_keep && nvic::priority(irq) == TOP_PRIORITY && TABLE.handler(irq).is_some_and(in_ram) {
                keep |= 1 << (irq % 32);
            }
        }
        *held = enabled & !keep;
        nvic::disable_mask(n, *held);
    }
    0
}

/// # Safety
/// See `Platform::release_interrupts`.
pub(crate) unsafe fn release(_held: usize) {
    if !runs_from_flash() {
        return;
    }
    let held = unsafe { &*HELD.0[core()].get() };
    for (n, &mask) in held.iter().enumerate() {
        unsafe { nvic::enable_mask(n, mask) };
    }
}

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_interrupt(irq: usize) {
    match unsafe { *TABLE.0[irq].get() }.0 {
        Some((handler, arg)) => unsafe { handler(arg) },
        // Or it would happen again right away.
        None => nvic::disable(irq),
    }
}
