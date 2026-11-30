/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::ptr;
use core::sync::atomic::{AtomicBool, Ordering};

use crate::thread::{self, ThreadId};

/// The threads that wait for something to be handed to them, ordered by their
/// priorities when they began to, first come first within one. Only accessed
/// in the critical section.
pub(super) struct WaitQueue {
    head: *mut Waiter,
}

unsafe impl Send for WaitQueue {}

pub(super) struct Waiter {
    next: UnsafeCell<*mut Waiter>,
    thread: ThreadId,
    priority: u8,
    /// Where what it waits for is, or goes to.
    data: *mut (),
    /// Once it is out of the queue, other than by `remove`.
    done: AtomicBool,
}

impl Waiter {
    pub fn new(data: *mut ()) -> Self {
        let (thread, priority) = (thread::current_id(), thread::current_priority());
        Self { next: UnsafeCell::new(ptr::null_mut()), thread, priority, data, done: AtomicBool::new(false) }
    }

    /// Returns false once it is `deadline`, unless `pop` has taken it, which
    /// may still happen until it is removed.
    pub fn wait(&self, deadline: u64) -> bool {
        while !self.done.load(Ordering::Acquire) {
            if !thread::wait_for_lock(deadline) {
                return self.done.load(Ordering::Acquire);
            }
        }
        true
    }
}

impl WaitQueue {
    pub const fn new() -> Self {
        Self { head: ptr::null_mut() }
    }

    /// # Safety
    /// `waiter` must stay where it is until it is out of the queue.
    pub unsafe fn push(&mut self, waiter: &Waiter) {
        unsafe {
            let mut link = &raw mut self.head;
            while !(*link).is_null() && (**link).priority >= waiter.priority {
                link = (**link).next.get();
            }
            *waiter.next.get() = *link;
            *link = ptr::from_ref(waiter).cast_mut();
        }
    }

    /// Takes out the first waiter and calls `hand_over` with its data. The
    /// returned thread has to be woken outside the critical section.
    pub fn pop(&mut self, hand_over: impl FnOnce(*mut ())) -> Option<ThreadId> {
        unsafe {
            let waiter = self.head.as_ref()?;
            self.head = *waiter.next.get();
            hand_over(waiter.data);
            let thread = waiter.thread;
            // `waiter` may be gone after this.
            waiter.done.store(true, Ordering::Release);
            Some(thread)
        }
    }

    /// Returns false if it was taken out before.
    pub fn remove(&mut self, waiter: &Waiter) -> bool {
        unsafe {
            let mut link = &raw mut self.head;
            while !(*link).is_null() {
                if ptr::eq(*link, waiter) {
                    *link = *waiter.next.get();
                    return true;
                }
                link = (**link).next.get();
            }
        }
        false
    }
}

pub(super) fn wake(thread: Option<ThreadId>) {
    if let Some(thread) = thread {
        thread::wake_locker(thread);
    }
}
