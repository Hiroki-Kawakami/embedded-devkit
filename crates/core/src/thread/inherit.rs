/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where a thread inherits its priority from. Only accessed in the critical
 * section.
 */

use core::ptr;

use super::ThreadId;

pub(crate) struct Inheritance {
    /// The priority it has by itself.
    pub base: u8,
    donors: *mut Donor,
    /// What it waits for a lock with, or null.
    pub blocked: *mut (),
}

/// The first to wait for a lock that a thread owns. Kept by what waits, so
/// there can be any number.
pub(crate) struct Donor {
    pub priority: u8,
    /// `NONE` if it does not donate. The thread may have ended.
    to: ThreadId,
    next: *mut Donor,
    prev: *mut Donor,
}

impl Inheritance {
    pub const fn new(base: u8) -> Self {
        Self { base, donors: ptr::null_mut(), blocked: ptr::null_mut() }
    }

    pub fn priority(&self) -> u8 {
        let mut priority = self.base;
        let mut donor = self.donors;
        while let Some(next) = unsafe { donor.as_ref() } {
            priority = priority.max(next.priority);
            donor = next.next;
        }
        priority
    }
}

impl Donor {
    pub const fn new() -> Self {
        Self { priority: 0, to: ThreadId::NONE, next: ptr::null_mut(), prev: ptr::null_mut() }
    }

    pub fn to(&self) -> ThreadId {
        self.to
    }

    /// # Safety
    /// It must not donate already, and stay valid until it is removed. `to` is
    /// the thread of `inheritance`.
    pub unsafe fn add(this: *mut Self, to: ThreadId, inheritance: &mut Inheritance) {
        unsafe {
            (*this).to = to;
            (*this).prev = ptr::null_mut();
            (*this).next = inheritance.donors;
            if let Some(next) = inheritance.donors.as_mut() {
                next.prev = this;
            }
        }
        inheritance.donors = this;
    }

    /// # Safety
    /// It must donate, to the thread of `inheritance`, which is `None` if that
    /// has ended.
    pub unsafe fn remove(this: *mut Self, inheritance: Option<&mut Inheritance>) {
        unsafe {
            let (next, prev) = ((*this).next, (*this).prev);
            if let Some(next) = next.as_mut() {
                next.prev = prev;
            }
            if let Some(prev) = prev.as_mut() {
                prev.next = next;
            } else if let Some(inheritance) = inheritance {
                inheritance.donors = next;
            }
            (*this).to = ThreadId::NONE;
        }
    }
}
