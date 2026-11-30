/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The threads of the unit tests: those of the host.
 */

use std::cell::Cell;
use std::ptr::{self, NonNull};
use std::sync::Mutex;
use std::thread::{self, Thread};
use std::time::Duration;

use super::{Inheritance, ThreadId};
use crate::platform;
use crate::sync::critical;

struct Entry {
    thread: Thread,
    /// `None` once it has ended.
    inheritance: Option<Inheritance>,
    priority: u8,
    notified: u8,
}

// `Inheritance` is only accessed in the critical section.
unsafe impl Send for Entry {}

// Not reused, unlike the slots of real threads, so the generation holds the
// rest of the number.
static THREADS: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

struct Me(ThreadId);

impl Drop for Me {
    fn drop(&mut self) {
        critical(|| THREADS.lock().unwrap()[index(self.0)].inheritance = None);
    }
}

thread_local! {
    static ME: Me = {
        let mut threads = THREADS.lock().unwrap();
        let inheritance = Some(Inheritance::new(0));
        threads.push(Entry { thread: thread::current(), inheritance, priority: 0, notified: 0 });
        let n = threads.len() as u32 - 1;
        Me(ThreadId::new((n % 255) as u8, n / 255))
    };
    pub(crate) static IS_IDLE: Cell<bool> = const { Cell::new(false) };
    static EXECUTOR: Cell<*const ()> = const { Cell::new(ptr::null()) };
}

fn index(id: ThreadId) -> usize {
    (id.bits() >> 8) as usize * 255 + id.slot() as usize
}

pub(crate) fn current_id() -> ThreadId {
    ME.with(|me| me.0)
}

pub(crate) fn current_priority() -> u8 {
    priority_of(current_id())
}

pub(crate) fn priority_of(id: ThreadId) -> u8 {
    THREADS.lock().unwrap()[index(id)].priority
}

pub(crate) fn set_priority(id: ThreadId, priority: u8) {
    critical(|| {
        with_inheritance(id, |inheritance| inheritance.base = priority);
        unsafe { crate::sync::priority_changed(id) };
    });
}

pub(crate) fn with_inheritance<R>(id: ThreadId, f: impl FnOnce(&mut Inheritance) -> R) -> Option<R> {
    let mut threads = THREADS.lock().unwrap();
    threads.get_mut(index(id))?.inheritance.as_mut().map(f)
}

pub(crate) fn update_priority(id: ThreadId) -> Option<NonNull<()>> {
    let mut threads = THREADS.lock().unwrap();
    let entry = threads.get_mut(index(id))?;
    let inheritance = entry.inheritance.as_ref()?;
    let priority = inheritance.priority();
    if priority == entry.priority {
        return None;
    }
    entry.priority = priority;
    NonNull::new(inheritance.blocked)
}

pub(crate) fn is_idle() -> bool {
    IS_IDLE.get()
}

pub(crate) fn runs_elsewhere(_id: ThreadId) -> bool {
    true
}

pub(crate) fn wait(bits: u8, deadline: u64) -> u8 {
    assert!(platform::can_wait());
    loop {
        let taken = take_notified(bits);
        let left = deadline.saturating_sub(platform::now());
        if taken != 0 || left == 0 {
            return taken;
        }
        // Spurious wakeups are normal, and overflows are avoided.
        thread::park_timeout(Duration::from_micros(left.min(10_000_000)));
    }
}

pub(crate) fn take_notified(bits: u8) -> u8 {
    let id = current_id();
    let mut threads = THREADS.lock().unwrap();
    let entry = &mut threads[index(id)];
    let taken = entry.notified & bits;
    entry.notified &= !taken;
    taken
}

pub(crate) fn notify(id: ThreadId, bits: u8) {
    let mut threads = THREADS.lock().unwrap();
    let entry = &mut threads[index(id)];
    entry.notified |= bits;
    entry.thread.unpark();
}

pub(crate) fn executor() -> *const () {
    EXECUTOR.get()
}

pub(crate) fn set_executor(executor: *const ()) {
    EXECUTOR.set(executor);
}
