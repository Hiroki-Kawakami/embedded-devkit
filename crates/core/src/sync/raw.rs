/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::cell::UnsafeCell;
use core::marker::PhantomPinned;
use core::pin::Pin;
use core::ptr;
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use core::task::{Context, Poll, Waker};

use super::critical;
use crate::platform;
use crate::thread::{self, Donor, ThreadId};

// With WRITER, the bits from SHIFT are the owner. Without it, they count the
// readers.
const WRITER: u32 = 1;
// The flags change only inside the critical section; outside it the state
// changes only by taking or dropping WRITER and readers.
const PARKED: u32 = 2;
const WRITER_PARKED: u32 = 4;
const FLAGS: u32 = PARKED | WRITER_PARKED;
const SHIFT: u32 = 3;
const ONE_READER: u32 = 1 << SHIFT;
const READERS: u32 = !(ONE_READER - 1);

const SPIN_LIMIT: u32 = 1000;
// A waiter queued this long gets the lock handed to it instead of racing new
// lockers for it.
const HANDOFF_US: u64 = 1000;
const BATCH: usize = 4;
/// How far priorities are inherited, from the owner of one lock to that of
/// the lock it waits for, and so on. Also ends at deadlocks.
const MAX_CHAIN: usize = 8;

const WAITING: u8 = 0;
const RETRY: u8 = 1;
const GRANTED: u8 = 2;

const _: () = assert!(ThreadId::BITS + SHIFT <= u32::BITS);

const fn writer(owner: ThreadId) -> u32 {
    WRITER | owner.bits() << SHIFT
}

enum Wake {
    Thread(ThreadId),
    Waker(Option<Waker>),
}

impl Wake {
    fn wake(self) {
        match self {
            Wake::Thread(id) => thread::wake_locker(id),
            Wake::Waker(waker) => {
                if let Some(waker) = waker {
                    waker.wake();
                }
            }
        }
    }
}

/// Fields other than `state` belong to the critical section while linked.
struct Waiter {
    lock: *const RawLock,
    next: *mut Waiter,
    prev: *mut Waiter,
    linked: bool,
    shared: bool,
    /// Also has the priority by which it is queued.
    donor: Donor,
    since: u64,
    wake: Wake,
    state: AtomicU8,
}

impl Waiter {
    const fn new(lock: *const RawLock, shared: bool, wake: Wake) -> Self {
        Self {
            lock,
            next: ptr::null_mut(),
            prev: ptr::null_mut(),
            linked: false,
            shared,
            donor: Donor::new(),
            since: 0,
            wake,
            state: AtomicU8::new(WAITING),
        }
    }
}

/// Ordered by priority, first come first within one.
struct Queue {
    head: *mut Waiter,
    tail: *mut Waiter,
    /// Whose priority the owner inherits, or null.
    donor: *mut Waiter,
    waiters: u16,
    writers: u16,
}

/// Inside the critical section, after something a thread inherits from has
/// changed, or its own priority. Goes on to what the thread waits for.
///
/// # Safety
/// No lock may be half-changed.
pub(crate) unsafe fn priority_changed(mut id: ThreadId) {
    for _ in 0..MAX_CHAIN {
        let Some(blocked) = thread::update_priority(id) else { return };
        let w = blocked.cast::<Waiter>().as_ptr();
        let priority = thread::with_inheritance(id, |inheritance| inheritance.priority());
        unsafe {
            let lock = &*(*w).lock;
            lock.remove(w);
            (*w).donor.priority = priority.unwrap_or(0);
            lock.insert(w);
            // If they differ, one is `NONE`, as each owner calls `inherit` when
            // it releases the lock.
            let (before, now) = lock.choose_donor();
            id = if now == ThreadId::NONE { before } else { now };
        }
    }
}

pub(super) struct RawLock {
    state: AtomicU32,
    queue: UnsafeCell<Queue>,
}

unsafe impl Send for RawLock {}
unsafe impl Sync for RawLock {}

impl RawLock {
    pub(super) const fn new() -> Self {
        Self {
            state: AtomicU32::new(0),
            queue: UnsafeCell::new(Queue {
                head: ptr::null_mut(),
                tail: ptr::null_mut(),
                donor: ptr::null_mut(),
                waiters: 0,
                writers: 0,
            }),
        }
    }

    pub(super) fn try_write(&self) -> bool {
        let writer = writer(thread::current_id());
        let mut s = self.state.load(Ordering::Relaxed);
        loop {
            if s & (WRITER | READERS) != 0 {
                return false;
            }
            match self.state.compare_exchange_weak(s, s | writer, Ordering::Acquire, Ordering::Relaxed) {
                Ok(_) => break,
                Err(now) => s = now,
            }
        }
        if s & FLAGS != 0 {
            critical(|| unsafe { self.inherit() });
        }
        true
    }

    pub(super) fn try_read(&self) -> bool {
        let mut s = self.state.load(Ordering::Relaxed);
        loop {
            if s & (WRITER | WRITER_PARKED) != 0 {
                return false;
            }
            match self.state.compare_exchange_weak(s, s + ONE_READER, Ordering::Acquire, Ordering::Relaxed) {
                Ok(_) => return true,
                Err(now) => s = now,
            }
        }
    }

    fn try_lock(&self, shared: bool) -> bool {
        if shared { self.try_read() } else { self.try_write() }
    }

    pub(super) fn write(&self) {
        if !self.try_write() {
            self.wait(false);
        }
    }

    pub(super) fn read(&self) {
        if !self.try_read() {
            self.wait(true);
        }
    }

    pub(super) fn unlock_write(&self) {
        let s = self.state.load(Ordering::Relaxed);
        if s & FLAGS != 0 || self.state.compare_exchange(s, 0, Ordering::Release, Ordering::Relaxed).is_err() {
            self.release(true);
        }
    }

    pub(super) fn unlock_read(&self) {
        let prev = self.state.fetch_sub(ONE_READER, Ordering::Release);
        if prev & READERS == ONE_READER && prev & PARKED != 0 {
            self.release(false);
        }
    }

    fn unlock(&self, shared: bool) {
        if shared { self.unlock_read() } else { self.unlock_write() }
    }

    // Worth it only while the writer runs on another core: preempted, it
    // cannot let go before this thread blocks.
    fn spinnable(&self) -> bool {
        let s = self.state.load(Ordering::Relaxed);
        s & WRITER != 0 && thread::runs_elsewhere(ThreadId::from_bits(s >> SHIFT))
    }

    #[cold]
    fn wait(&self, shared: bool) {
        for _ in 0..SPIN_LIMIT {
            if !self.spinnable() {
                break;
            }
            core::hint::spin_loop();
            if self.try_lock(shared) {
                return;
            }
        }
        let waiter = UnsafeCell::new(Waiter::new(self, shared, Wake::Thread(thread::current_id())));
        let w = waiter.get();
        unsafe { (*w).since = platform::now() };
        loop {
            if critical(|| unsafe { self.enqueue(w) }) {
                return;
            }
            loop {
                match unsafe { (*w).state.load(Ordering::Acquire) } {
                    WAITING => _ = thread::wait_for_lock(u64::MAX),
                    GRANTED => return,
                    _ => break,
                }
            }
            unsafe { (*w).state.store(WAITING, Ordering::Relaxed) };
        }
    }

    /// Inside the critical section. Takes the lock if it is free for `w`,
    /// else queues `w`.
    unsafe fn enqueue(&self, w: *mut Waiter) -> bool {
        let shared = unsafe { (*w).shared };
        let flags = if shared { PARKED } else { FLAGS };
        let mut s = self.state.load(Ordering::Relaxed);
        loop {
            let free = if shared { s & (WRITER | WRITER_PARKED) == 0 } else { s & (WRITER | READERS) == 0 };
            let new = match (free, shared) {
                (true, true) => s + ONE_READER,
                (true, false) => s | writer(thread::current_id()),
                (false, _) => s | flags,
            };
            match self.state.compare_exchange_weak(s, new, Ordering::Acquire, Ordering::Relaxed) {
                Ok(_) if free => {
                    if !shared {
                        unsafe { self.inherit() };
                    }
                    return true;
                }
                Ok(_) => break,
                Err(now) => s = now,
            }
        }
        let queue = unsafe { &mut *self.queue.get() };
        queue.waiters += 1;
        if !shared {
            queue.writers += 1;
        }
        unsafe {
            (*w).donor.priority = thread::current_priority();
            (*w).linked = true;
            self.insert(w);
            if let Wake::Thread(id) = (*w).wake {
                thread::with_inheritance(id, |inheritance| inheritance.blocked = w.cast());
            }
            self.inherit();
        }
        false
    }

    /// Inside the critical section. `inherit` has to follow.
    unsafe fn unlink(&self, w: *mut Waiter) {
        unsafe {
            if (*self.queue.get()).donor == w {
                // Before `w` is gone.
                let to = self.remove_donor();
                priority_changed(to);
            }
            self.remove(w);
            (*w).linked = false;
            if let Wake::Thread(id) = (*w).wake {
                thread::with_inheritance(id, |inheritance| inheritance.blocked = ptr::null_mut());
            }
            let queue = &mut *self.queue.get();
            queue.waiters -= 1;
            if !(*w).shared {
                queue.writers -= 1;
            }
        }
    }

    /// Inside the critical section. Only changes the list.
    unsafe fn insert(&self, w: *mut Waiter) {
        unsafe {
            let queue = &mut *self.queue.get();
            let mut after = queue.tail;
            while !after.is_null() && (*after).donor.priority < (*w).donor.priority {
                after = (*after).prev;
            }
            let before = if after.is_null() { queue.head } else { (*after).next };
            (*w).prev = after;
            (*w).next = before;
            if after.is_null() {
                queue.head = w;
            } else {
                (*after).next = w;
            }
            if before.is_null() {
                queue.tail = w;
            } else {
                (*before).prev = w;
            }
        }
    }

    /// Inside the critical section. Only changes the list.
    unsafe fn remove(&self, w: *mut Waiter) {
        unsafe {
            let queue = &mut *self.queue.get();
            let (prev, next) = ((*w).prev, (*w).next);
            if prev.is_null() {
                queue.head = next;
            } else {
                (*prev).next = next;
            }
            if next.is_null() {
                queue.tail = prev;
            } else {
                (*next).prev = prev;
            }
        }
    }

    /// Inside the critical section, after the first waiter or the owner may
    /// have changed. Nothing inherits from readers, as they are not known.
    unsafe fn inherit(&self) {
        unsafe {
            let (before, now) = self.choose_donor();
            if before != now {
                priority_changed(before);
            }
            priority_changed(now);
        }
    }

    /// Inside the critical section. Returns who inherited from a waiter and
    /// who does now, if any, whose priorities have yet to be changed.
    unsafe fn choose_donor(&self) -> (ThreadId, ThreadId) {
        let s = self.state.load(Ordering::Relaxed);
        let owner = if s & WRITER != 0 { ThreadId::from_bits(s >> SHIFT) } else { ThreadId::NONE };
        unsafe {
            let first = (*self.queue.get()).head;
            let donor = (*self.queue.get()).donor;
            if donor == first && !donor.is_null() && (*donor).donor.to() == owner {
                return (owner, owner);
            }
            let before = self.remove_donor();
            if first.is_null() || owner == ThreadId::NONE {
                return (before, ThreadId::NONE);
            }
            let added = thread::with_inheritance(owner, |inheritance| {
                Donor::add(&raw mut (*first).donor, owner, inheritance);
            });
            // Unless the owner has ended.
            if added.is_none() {
                return (before, ThreadId::NONE);
            }
            (*self.queue.get()).donor = first;
            (before, owner)
        }
    }

    /// Inside the critical section. Returns who inherited from the donor.
    unsafe fn remove_donor(&self) -> ThreadId {
        unsafe {
            let w = core::mem::replace(&mut (*self.queue.get()).donor, ptr::null_mut());
            if w.is_null() {
                return ThreadId::NONE;
            }
            let donor = &raw mut (*w).donor;
            let to = (*donor).to();
            if thread::with_inheritance(to, |inheritance| Donor::remove(donor, Some(inheritance))).is_none() {
                Donor::remove(donor, None);
            }
            to
        }
    }

    /// Inside the critical section; the flags the queue calls for.
    fn flags(&self) -> u32 {
        let queue = unsafe { &*self.queue.get() };
        match (queue.waiters, queue.writers) {
            (0, _) => 0,
            (_, 0) => PARKED,
            _ => FLAGS,
        }
    }

    /// Drops WRITER when `clear`, then wakes whoever may take the lock now.
    #[cold]
    fn release(&self, clear: bool) {
        let mut clear = clear;
        let mut owner = ThreadId::NONE;
        loop {
            let mut wakes = [const { None }; BATCH];
            let more = critical(|| unsafe { self.grant(&mut clear, &mut owner, &mut wakes) });
            for wake in wakes.into_iter().flatten() {
                wake.wake();
            }
            if !more {
                break;
            }
        }
        // Not earlier: with its own priority, this thread may be preempted
        // before it wakes those of higher ones.
        if owner != ThreadId::NONE {
            critical(|| unsafe { priority_changed(owner) });
        }
    }

    /// Inside the critical section. A queued writer goes first; otherwise up
    /// to `BATCH` readers, and true when more readers are left. Sets `owner`
    /// to a thread that inherited until now, whose priority has yet to be
    /// changed.
    unsafe fn grant(&self, clear: &mut bool, owner: &mut ThreadId, wakes: &mut [Option<Wake>; BATCH]) -> bool {
        let now = platform::now();
        let queue = unsafe { &mut *self.queue.get() };
        let mut picked = [ptr::null_mut::<Waiter>(); BATCH];
        let mut handoff = [false; BATCH];
        let mut s = self.state.load(Ordering::Relaxed);
        let count = loop {
            let held = if *clear { s & FLAGS } else { s };
            let mut count = 0;
            let mut granted = 0;
            let mut writers = queue.writers;
            if writers > 0 {
                if held & (WRITER | READERS) == 0 {
                    let mut w = queue.head;
                    while unsafe { (*w).shared } {
                        w = unsafe { (*w).next };
                    }
                    picked[0] = w;
                    handoff[0] = now - unsafe { (*w).since } >= HANDOFF_US;
                    if handoff[0] {
                        granted = writer(match unsafe { &(*w).wake } {
                            Wake::Thread(id) => *id,
                            // Until it is polled.
                            Wake::Waker(_) => ThreadId::NONE,
                        });
                    }
                    count = 1;
                    writers -= 1;
                }
            } else if held & WRITER == 0 {
                let mut w = queue.head;
                while !w.is_null() && count < BATCH {
                    picked[count] = w;
                    handoff[count] = now - unsafe { (*w).since } >= HANDOFF_US;
                    if handoff[count] {
                        granted += ONE_READER;
                    }
                    count += 1;
                    w = unsafe { (*w).next };
                }
            }
            let flags = match (queue.waiters as usize - count, writers) {
                (0, _) => 0,
                (_, 0) => PARKED,
                _ => FLAGS,
            };
            let new = ((held & !FLAGS) + granted) | flags;
            match self.state.compare_exchange_weak(s, new, Ordering::AcqRel, Ordering::Relaxed) {
                Ok(_) => break count,
                Err(now) => s = now,
            }
        };
        *clear = false;
        let before = unsafe { self.remove_donor() };
        if before != ThreadId::NONE {
            *owner = before;
        }
        for i in 0..count {
            let w = picked[i];
            unsafe {
                self.unlink(w);
                wakes[i] = Some(match &mut (*w).wake {
                    Wake::Thread(id) => Wake::Thread(*id),
                    Wake::Waker(waker) => Wake::Waker(waker.take()),
                });
                // `w` may be gone after this.
                (*w).state.store(if handoff[i] { GRANTED } else { RETRY }, Ordering::Release);
            }
        }
        unsafe {
            self.inherit();
            let queue = &*self.queue.get();
            count == BATCH && !queue.head.is_null() && queue.writers == 0
        }
    }

    /// Makes the calling thread the owner, for a lock handed to a future.
    fn adopt(&self) {
        let writer = writer(thread::current_id());
        critical(|| {
            let _ = self.state.try_update(Ordering::Relaxed, Ordering::Relaxed, |s| Some(s & FLAGS | writer));
            unsafe { self.inherit() };
        });
    }

    #[cfg(test)]
    pub(super) fn waiters(&self) -> usize {
        critical(|| unsafe { (*self.queue.get()).waiters as usize })
    }

    #[cfg(test)]
    pub(super) fn owner(&self) -> Option<ThreadId> {
        let s = self.state.load(Ordering::Relaxed);
        (s & WRITER != 0).then(|| ThreadId::from_bits(s >> SHIFT))
    }
}

/// The async side of `RawLock::read`/`write`.
pub(super) struct LockWait<'a> {
    lock: &'a RawLock,
    waiter: UnsafeCell<Waiter>,
    queued: bool,
    started: bool,
    _pinned: PhantomPinned,
}

unsafe impl Send for LockWait<'_> {}

impl<'a> LockWait<'a> {
    pub(super) const fn new(lock: &'a RawLock, shared: bool) -> Self {
        Self {
            lock,
            waiter: UnsafeCell::new(Waiter::new(lock, shared, Wake::Waker(None))),
            queued: false,
            started: false,
            _pinned: PhantomPinned,
        }
    }

    pub(super) fn poll_lock(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = unsafe { self.get_unchecked_mut() };
        let lock = this.lock;
        let w = this.waiter.get();
        let shared = unsafe { (*w).shared };
        if this.queued {
            loop {
                match unsafe { (*w).state.load(Ordering::Acquire) } {
                    GRANTED => {
                        this.queued = false;
                        if !shared {
                            lock.adopt();
                        }
                        return Poll::Ready(());
                    }
                    RETRY => {
                        this.queued = false;
                        unsafe { (*w).state.store(WAITING, Ordering::Relaxed) };
                        break;
                    }
                    _ => {}
                }
                // Cloned and dropped outside the critical section, where
                // neither may be allowed.
                let mut new = Some(cx.waker().clone());
                let linked = critical(|| unsafe {
                    if (*w).linked
                        && let Wake::Waker(slot) = &mut (*w).wake
                    {
                        core::mem::swap(slot, &mut new);
                    }
                    (*w).linked
                });
                drop(new);
                if linked {
                    return Poll::Pending;
                }
            }
        }
        if lock.try_lock(shared) {
            return Poll::Ready(());
        }
        unsafe {
            if !this.started {
                this.started = true;
                (*w).since = platform::now();
            }
            (*w).wake = Wake::Waker(Some(cx.waker().clone()));
        }
        if critical(|| unsafe { lock.enqueue(w) }) {
            unsafe { (*w).wake = Wake::Waker(None) };
            return Poll::Ready(());
        }
        this.queued = true;
        Poll::Pending
    }
}

impl Drop for LockWait<'_> {
    fn drop(&mut self) {
        if !self.queued {
            return;
        }
        let lock = self.lock;
        let w = self.waiter.get();
        let shared = unsafe { (*w).shared };
        let mut old = None;
        let unlinked = critical(|| unsafe {
            if !(*w).linked {
                return false;
            }
            lock.unlink(w);
            let flags = lock.flags();
            lock.state.fetch_and(!FLAGS | flags, Ordering::Relaxed);
            lock.inherit();
            if let Wake::Waker(slot) = &mut (*w).wake {
                old = slot.take();
            }
            true
        });
        drop(old);
        // Passed what was meant for this waiter on: the lock handed to it, the
        // wakeup it would have retried on, or the readers a writer held back.
        if unlinked {
            if !shared {
                lock.release(false);
            }
            return;
        }
        match unsafe { (*w).state.load(Ordering::Acquire) } {
            GRANTED => lock.unlock(shared),
            _ => lock.release(false),
        }
    }
}
