/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The threads on an OS, for unit tests: those of the OS.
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

/// Never: a panic on an OS stops only its thread.
pub fn is_stopped() -> bool {
    false
}

pub fn can_wait() -> bool {
    platform::can_wait()
}

/// Waits for at least `d`.
pub fn sleep(d: crate::time::Duration) {
    wait(0, crate::time::deadline(d));
}

pub fn yield_now() {
    thread::yield_now();
}

pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    match Builder::new().spawn(f) {
        Ok(handle) => handle,
        Err(e) => panic!("failed to spawn thread: {e:?}"),
    }
}

/// Threads of the OS: the stack and the core are the OS's to choose, and a
/// priority only orders the waiters of locks.
#[derive(Clone)]
pub struct Builder {
    name: String,
    priority: u8,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self { name: "thread".into(), priority: super::DEFAULT_PRIORITY }
    }

    pub fn name(mut self, name: &str) -> Self {
        self.name = name.into();
        self
    }

    pub fn stack_size(self, _bytes: usize) -> Self {
        self
    }

    /// Panics unless `priority` is below 32.
    pub fn priority(mut self, priority: u32) -> Self {
        assert!(priority < super::sched::PRIORITIES, "no priority {priority}");
        self.priority = priority as u8;
        self
    }

    pub fn core(self, _core: Option<u32>) -> Self {
        self
    }

    pub fn stack_caps(self, _caps: crate::heap::Caps) -> Self {
        self
    }

    pub fn spawn<F, T>(self, f: F) -> Result<JoinHandle<T>, super::SpawnError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let (builder, f) = self.prepare(f);
        builder.spawn(f).map(JoinHandle).map_err(|_| super::SpawnError::NoMemory)
    }

    pub fn spawn_scoped<'scope, 'env, F, T>(
        self,
        scope: &'scope Scope<'scope, 'env>,
        f: F,
    ) -> Result<ScopedJoinHandle<'scope, T>, super::SpawnError>
    where
        F: FnOnce() -> T + Send + 'scope,
        T: Send + 'scope,
    {
        let (builder, f) = self.prepare(f);
        builder.spawn_scoped(&scope.0, f).map(ScopedJoinHandle).map_err(|_| super::SpawnError::NoMemory)
    }

    fn prepare<T>(self, f: impl FnOnce() -> T) -> (thread::Builder, impl FnOnce() -> T) {
        let priority = self.priority;
        let f = move || {
            set_priority(current_id(), priority);
            f()
        };
        (thread::Builder::new().name(self.name), f)
    }
}

pub struct JoinHandle<T>(thread::JoinHandle<T>);

impl<T> JoinHandle<T> {
    /// Panics where the thread panicked.
    pub fn join(self) -> T {
        self.0.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }

    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

#[repr(transparent)]
pub struct Scope<'scope, 'env: 'scope>(thread::Scope<'scope, 'env>);

pub struct ScopedJoinHandle<'scope, T>(thread::ScopedJoinHandle<'scope, T>);

impl<T> ScopedJoinHandle<'_, T> {
    /// Panics where the thread panicked.
    pub fn join(self) -> T {
        self.0.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }

    pub fn is_finished(&self) -> bool {
        self.0.is_finished()
    }
}

impl<'scope> Scope<'scope, '_> {
    pub fn spawn<F, T>(&'scope self, f: F) -> ScopedJoinHandle<'scope, T>
    where
        F: FnOnce() -> T + Send + 'scope,
        T: Send + 'scope,
    {
        match Builder::new().spawn_scoped(self, f) {
            Ok(handle) => handle,
            Err(e) => panic!("failed to spawn thread: {e:?}"),
        }
    }
}

/// Threads spawned on the scope may borrow from the caller; all of them have
/// finished when this returns.
pub fn scope<'env, F, T>(f: F) -> T
where
    F: for<'scope> FnOnce(&'scope Scope<'scope, 'env>) -> T,
{
    thread::scope(|scope| f(unsafe { &*ptr::from_ref(scope).cast() }))
}
