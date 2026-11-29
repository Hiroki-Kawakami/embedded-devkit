/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::marker::PhantomData;

use arch_armv6m::interrupt as nvic;
use devkit_core::claim::{Claim, Claims, InUse};

pub use crate::regs::irq::Irq;

pub type Handler = unsafe fn(arg: *mut ());

static CLAIMS: Claims = Claims::new();

type Entry = Option<(Handler, *mut ())>;

/// Without a lock: only changes while the interrupt is claimed and disabled,
/// on the one core that enables it.
struct Table([UnsafeCell<Entry>; nvic::COUNT]);

unsafe impl Sync for Table {}

static TABLE: Table = Table([const { UnsafeCell::new(None) }; nvic::COUNT]);

/// An interrupt with a handler, disabled at first. It is handled on the core
/// that made it, and cannot leave it. Dropping it frees the interrupt.
pub struct Interrupt {
    irq: Irq,
    _claim: Claim,
    _not_send: PhantomData<*mut ()>,
}

impl Interrupt {
    /// # Safety
    /// `handler` must be safe to call with `arg` in interrupt context until
    /// this is dropped, which must not happen in an interrupt handler.
    pub unsafe fn new(irq: Irq, handler: Handler, arg: *mut ()) -> Result<Self, InUse> {
        let claim = CLAIMS.claim(irq as usize)?;
        nvic::disable(irq as usize);
        nvic::clear_pending(irq as usize);
        nvic::set_priority(irq as usize, 0);
        unsafe { *TABLE.0[irq as usize].get() = Some((handler, arg)) };
        Ok(Self { irq, _claim: claim, _not_send: PhantomData })
    }

    pub fn enable(&self) {
        unsafe { nvic::enable(self.irq as usize) };
    }

    /// The handler does not start after this.
    pub fn disable(&self) {
        nvic::disable(self.irq as usize);
    }

    /// 0, the default, to 3. Handlers are preempted by interrupts of lower
    /// numbers.
    pub fn set_priority(&self, priority: u32) {
        nvic::set_priority(self.irq as usize, priority);
    }

    /// Makes the interrupt happen, as soon as it is enabled.
    pub fn set_pending(&self) {
        nvic::set_pending(self.irq as usize);
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) {
        self.disable();
        unsafe { *TABLE.0[self.irq as usize].get() = None };
    }
}

#[unsafe(no_mangle)]
fn __devkit_interrupt(irq: usize) {
    match unsafe { *TABLE.0[irq].get() } {
        Some((handler, arg)) => unsafe { handler(arg) },
        // Or it would happen again right away.
        None => nvic::disable(irq),
    }
}
