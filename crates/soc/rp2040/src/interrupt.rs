/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;

use arch_armv6m::interrupt as nvic;
use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::code;
use devkit_core::platform::call_on;

use crate::config;
use crate::cores::core;
pub use crate::regs::irq::Irq;

pub type Handler = unsafe fn(arg: *mut ());

static CLAIMS: Claims = Claims::new();

#[derive(Clone, Copy)]
struct Entry(Option<(Handler, *mut ())>);

unsafe impl Send for Entry {}

/// Without a lock: only changes while the interrupt is claimed and disabled,
/// on the one core that enables it.
struct Table([UnsafeCell<Entry>; nvic::COUNT]);

unsafe impl Sync for Table {}

static TABLE: Table = Table([const { UnsafeCell::new(Entry(None)) }; nvic::COUNT]);

impl Table {
    unsafe fn set(&self, irq: usize, entry: Entry) {
        unsafe { *self.0[irq].get() = entry };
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
            set_nvic_priority(irq as usize, DEFAULT_PRIORITY);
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
        assert!(priority < PRIORITIES, "no priority {priority}");
        let irq = self.irq as usize;
        if priority == TOP_PRIORITY && runs_from_flash() {
            let handler = unsafe { *TABLE.0[irq].get() }.0.map(|(handler, _)| handler as usize);
            if !handler.is_some_and(in_ram) {
                devkit_log::error!("interrupt {irq} has its handler in flash, so it waits while the flash is written");
            }
        }
        call_on(self.core, || set_nvic_priority(irq, priority));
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

/// How many priorities there are.
pub const PRIORITIES: u32 = 4;
pub(crate) const LOWEST_PRIORITY: u32 = PRIORITIES - 1;
const TOP_PRIORITY: u32 = 0;
const DEFAULT_PRIORITY: u32 = 1;
const PRIORITY_SHIFT: u32 = 8 - PRIORITIES.ilog2();

fn set_nvic_priority(irq: usize, priority: u32) {
    nvic::set_priority(irq, (priority << PRIORITY_SHIFT) as u8);
}

fn nvic_priority(irq: usize) -> u32 {
    (nvic::priority(irq) >> PRIORITY_SHIFT) as u32
}

fn in_ram(address: usize) -> bool {
    !config::XIP.iter().any(|xip| xip.contains(&address))
}

/// Whether code runs in place from the flash, as it does with `xip`.
pub(crate) fn runs_from_flash() -> bool {
    !in_ram(runs_from_flash as fn() -> bool as usize)
}

/// See `Platform::hold_interrupts`. Debug builds call functions in flash even
/// from code in RAM, so they hold all.
pub(crate) fn hold() -> usize {
    if !runs_from_flash() {
        return 0;
    }
    let enabled = nvic::enabled();
    let mut keep = 0;
    let entries = [
        __devkit_interrupt as fn(usize) as usize,
        devkit_core::platform::switch as unsafe extern "C" fn(usize) -> usize as usize,
    ];
    if !cfg!(debug_assertions) && entries.into_iter().all(in_ram) {
        for irq in (0..nvic::COUNT).filter(|irq| enabled & 1 << irq != 0) {
            let handler = unsafe { *TABLE.0[irq].get() }.0.map(|(handler, _)| handler as usize);
            if nvic_priority(irq) == TOP_PRIORITY && handler.is_some_and(in_ram) {
                keep |= 1 << irq;
            }
        }
    }
    let held = enabled & !keep;
    nvic::disable_mask(held);
    held as usize
}

/// # Safety
/// See `Platform::release_interrupts`.
pub(crate) unsafe fn release(held: usize) {
    unsafe { nvic::enable_mask(held as u32) };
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
