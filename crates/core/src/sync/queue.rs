/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::marker::PhantomPinned;
use core::mem;
use core::pin::Pin;
use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicU8, Ordering};
use core::task::{Context, Poll, Waker};

use crate::code;
use crate::thread::{self, ThreadId};

/// How to wake what waits: a thread in `wait_for_lock`, or a future.
pub(super) enum Wake {
    Thread(ThreadId),
    Waker(Option<Waker>),
}

impl Wake {
    /// Leaves nothing to drop in the critical section.
    pub fn take(&mut self) -> Self {
        match self {
            Self::Thread(id) => Self::Thread(*id),
            Self::Waker(waker) => Self::Waker(waker.take()),
        }
    }

    /// Outside the critical section.
    #[code(kernel)]
    pub fn wake(self) {
        match self {
            Self::Thread(id) => thread::wake_locker(id),
            Self::Waker(Some(waker)) => waker.wake(),
            Self::Waker(None) => {}
        }
    }
}

#[inline(always)]
pub(super) fn wake(wake: Option<Wake>) {
    if let Some(wake) = wake {
        wake.wake();
    }
}

const IDLE: u8 = 0;
const QUEUED: u8 = 1;
const GRANTED: u8 = 2;
const REFUSED: u8 = 3;
const DONE: u8 = 4;

/// How waiting for a right ends.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome {
    Granted,
    Refused,
    /// What the right is for was done with the waiter's data.
    Done,
}

/// Fields other than `state` belong to the critical section while queued.
struct Waiter {
    next: *mut Waiter,
    prev: *mut Waiter,
    /// Null for futures. Once they are woken, they may still be dropped, and
    /// what was done for them would be lost.
    data: *mut (),
    priority: u8,
    wake: Wake,
    state: AtomicU8,
}

impl Waiter {
    const fn new(data: *mut (), wake: Wake) -> Self {
        Self { next: ptr::null_mut(), prev: ptr::null_mut(), data, priority: 0, wake, state: AtomicU8::new(IDLE) }
    }

    fn outcome(&self) -> Option<Outcome> {
        match self.state.load(Ordering::Acquire) {
            GRANTED => Some(Outcome::Granted),
            REFUSED => Some(Outcome::Refused),
            DONE => Some(Outcome::Done),
            _ => None,
        }
    }
}

/// A number of rights to do something, and what waits for one, ordered by
/// priority when it began to, first come first within one. What waits gets
/// the right itself, so nothing can come before it once it is woken. Only
/// accessed in the critical section.
pub(super) struct Rights {
    /// 0 while anything waits.
    free: u32,
    head: *mut Waiter,
    tail: *mut Waiter,
}

unsafe impl Send for Rights {}

impl Rights {
    pub const fn new(free: u32) -> Self {
        Self { free, head: ptr::null_mut(), tail: ptr::null_mut() }
    }

    pub fn free(&self) -> u32 {
        self.free
    }

    pub fn take(&mut self) -> bool {
        let taken = self.free > 0;
        self.free -= taken as u32;
        taken
    }

    /// Adds a right, or gives it to the first that waits.
    #[code(kernel)]
    pub fn put(&mut self) -> Option<Wake> {
        let first = self.pop(GRANTED);
        self.free += first.is_none() as u32;
        first
    }

    /// Lets the first that waits go without one.
    pub fn refuse(&mut self) -> Option<Wake> {
        self.pop(REFUSED)
    }

    pub fn is_waited_for(&self) -> bool {
        !self.head.is_null()
    }

    /// The data of the first that waits, if that is a thread which has any.
    /// Once what it needs the right for is done with it, `done` has to follow.
    pub fn first_data(&self) -> Option<NonNull<()>> {
        NonNull::new(unsafe { self.head.as_ref() }?.data)
    }

    /// Lets the first that waits go without needing a right any more.
    pub fn done(&mut self) -> Option<Wake> {
        self.pop(DONE)
    }

    #[inline(always)]
    fn pop(&mut self, state: u8) -> Option<Wake> {
        let w = self.head;
        if w.is_null() {
            return None;
        }
        unsafe {
            self.unlink(w);
            let wake = (*w).wake.take();
            // `w` may be gone after this.
            (*w).state.store(state, Ordering::Release);
            Some(wake)
        }
    }

    /// `None` if `w` has to wait, for which it is queued.
    unsafe fn acquire(&mut self, w: *mut Waiter, closed: bool) -> Option<Outcome> {
        if self.take() {
            return Some(Outcome::Granted);
        }
        if closed {
            return Some(Outcome::Refused);
        }
        unsafe {
            (*w).priority = thread::current_priority();
            let mut after = self.tail;
            while !after.is_null() && (*after).priority < (*w).priority {
                after = (*after).prev;
            }
            let before = if after.is_null() { self.head } else { (*after).next };
            (*w).prev = after;
            (*w).next = before;
            *(if after.is_null() { &raw mut self.head } else { &raw mut (*after).next }) = w;
            *(if before.is_null() { &raw mut self.tail } else { &raw mut (*before).prev }) = w;
            (*w).state.store(QUEUED, Ordering::Relaxed);
        }
        None
    }

    unsafe fn unlink(&mut self, w: *mut Waiter) {
        unsafe {
            let (prev, next) = ((*w).prev, (*w).next);
            *(if prev.is_null() { &raw mut self.head } else { &raw mut (*prev).next }) = next;
            *(if next.is_null() { &raw mut self.tail } else { &raw mut (*next).prev }) = prev;
        }
    }

    /// Stops waiting, unless it is already over.
    unsafe fn cancel(&mut self, w: *mut Waiter) -> Option<Outcome> {
        unsafe {
            if (*w).state.load(Ordering::Relaxed) == QUEUED {
                self.unlink(w);
                (*w).state.store(IDLE, Ordering::Relaxed);
            }
            (*w).outcome()
        }
    }
}

/// Where rights are kept.
pub(super) trait Gate {
    /// Runs `f` in the critical section. It also gets whether what does not
    /// find a right is refused, rather than waits. Once it is, what waits has
    /// to be refused, too.
    fn with<R>(&self, f: impl FnOnce(&mut Rights, bool) -> R) -> R;

    /// Takes back a right that was not used.
    fn give_back(&self);
}

/// Makes the calling thread wait for a right, or until what it is for is done
/// with `data`, unless that is null. Returns `None` at `deadline`.
pub(super) fn acquire(gate: &impl Gate, data: *mut (), deadline: u64) -> Option<Outcome> {
    let waiter = UnsafeCell::new(Waiter::new(data, Wake::Thread(thread::current_id())));
    let w = waiter.get();
    let mut outcome = gate.with(|rights, closed| unsafe { rights.acquire(w, closed) });
    while outcome.is_none() {
        if !thread::wait_for_lock(deadline) {
            return gate.with(|rights, _| unsafe { rights.cancel(w) });
        }
        outcome = unsafe { (*w).outcome() };
    }
    outcome
}

/// The async side of `acquire`. A right it gets but does not return is given
/// back when it is dropped.
pub(super) struct Acquire<G: Gate> {
    gate: G,
    waiter: UnsafeCell<Waiter>,
    _pinned: PhantomPinned,
}

unsafe impl<G: Gate + Send> Send for Acquire<G> {}

impl<G: Gate> Acquire<G> {
    pub const fn new(gate: G) -> Self {
        let waiter = Waiter::new(ptr::null_mut(), Wake::Waker(None));
        Self { gate, waiter: UnsafeCell::new(waiter), _pinned: PhantomPinned }
    }

    pub fn gate(&self) -> &G {
        &self.gate
    }

    fn state(&self) -> &AtomicU8 {
        unsafe { &(*self.waiter.get()).state }
    }

    /// Whether it waits for nothing, as before the first poll.
    pub fn is_idle(&self) -> bool {
        self.state().load(Ordering::Relaxed) == IDLE
    }

    /// False if it is refused. May be polled again for another right.
    pub fn poll_acquire(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        let this = self.into_ref().get_ref();
        let w = this.waiter.get();
        let mut outcome = unsafe { (*w).outcome() };
        if outcome.is_none() {
            // Cloned and dropped outside the critical section, where neither
            // may be allowed.
            let mut waker = Some(cx.waker().clone());
            outcome = this.gate.with(|rights, closed| unsafe {
                let outcome = (*w).outcome();
                if outcome.is_none()
                    && let Wake::Waker(slot) = &mut (*w).wake
                {
                    mem::swap(slot, &mut waker);
                }
                if this.is_idle() { rights.acquire(w, closed) } else { outcome }
            });
            drop(waker);
        }
        match outcome {
            Some(outcome) => {
                this.state().store(IDLE, Ordering::Relaxed);
                Poll::Ready(outcome == Outcome::Granted)
            }
            None => Poll::Pending,
        }
    }
}

impl<G: Gate> Drop for Acquire<G> {
    fn drop(&mut self) {
        if self.is_idle() {
            return;
        }
        let outcome = self.gate.with(|rights, _| unsafe { rights.cancel(self.waiter.get()) });
        if outcome == Some(Outcome::Granted) {
            self.gate.give_back();
        }
    }
}
