/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;

use arch_armv6m::interrupt as nvic;
use devkit_core::claim::{Claim, Claims, InUse};
use devkit_core::code;
use devkit_core::platform::call_on;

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
            nvic::set_priority(irq as usize, 0);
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

    /// 0, the default, to 3. Handlers are preempted by interrupts of lower
    /// numbers.
    pub fn set_priority(&self, priority: u32) {
        call_on(self.core, || nvic::set_priority(self.irq as usize, priority));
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

#[code(kernel)]
#[unsafe(no_mangle)]
fn __devkit_interrupt(irq: usize) {
    match unsafe { *TABLE.0[irq].get() }.0 {
        Some((handler, arg)) => unsafe { handler(arg) },
        // Or it would happen again right away.
        None => nvic::disable(irq),
    }
}
