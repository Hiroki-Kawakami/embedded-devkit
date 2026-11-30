/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::cell::UnsafeCell;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use super::kernel::{self, CORES, NewThread, TcbRef};
use super::sched::{ANY_CORE, NEVER, PRIORITIES};
use super::{DEFAULT_PRIORITY, JOIN, Name, PARK, SpawnError, ThreadId};
use crate::code;
use crate::heap::Caps;
use crate::time::{Duration, deadline};

const DEFAULT_STACK: usize = 4096;

/// Waits for at least `d`.
pub fn sleep(d: Duration) {
    kernel::wait(0, deadline(d));
}

/// Lets another thread of the same priority run, if one is ready.
pub fn yield_now() {
    kernel::yield_now();
}

/// Waits for `Thread::unpark` of this thread, unless it was called since the
/// last time.
pub fn park() {
    kernel::wait(PARK, NEVER);
}

/// `park` for at most `d`.
pub fn park_timeout(d: Duration) {
    kernel::wait(PARK, deadline(d));
}

/// In an interrupt handler, the thread that it interrupted.
pub fn current() -> Thread {
    Thread { tcb: kernel::current_ref() }
}

/// May be kept after the thread has ended.
#[derive(Clone)]
pub struct Thread {
    tcb: TcbRef,
}

impl Thread {
    pub fn name(&self) -> &str {
        self.tcb.name.as_str()
    }

    /// Without what it inherits while others wait for a lock that it has.
    pub fn priority(&self) -> u32 {
        self.tcb.base_priority() as u32
    }

    /// Panics unless `priority` is below 32. Does nothing if the thread has
    /// ended.
    pub fn set_priority(&self, priority: u32) {
        assert!(priority < PRIORITIES, "no priority {priority}");
        self.tcb.set_base_priority(priority as u8);
    }

    /// The core that it has to run on, if any.
    pub fn core_affinity(&self) -> Option<u32> {
        self.tcb.affinity()
    }

    /// The least that has been left of its stack, in bytes. 0 if the thread
    /// has ended.
    pub fn stack_high_water_mark(&self) -> usize {
        self.tcb.unused_stack()
    }

    /// Ends the thread's `park`, or else its next one. From any context.
    #[code(kernel)]
    pub fn unpark(&self) {
        kernel::notify(self.tcb.id(), PARK);
    }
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

#[derive(Clone)]
pub struct Builder {
    name: Name,
    stack_size: usize,
    stack_caps: Caps,
    priority: u8,
    affinity: u8,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self {
            name: Name::new("thread"),
            stack_size: DEFAULT_STACK,
            stack_caps: Caps::INTERNAL,
            priority: DEFAULT_PRIORITY,
            affinity: ANY_CORE,
        }
    }

    /// Up to 16 bytes are kept.
    pub fn name(mut self, name: &str) -> Self {
        self.name = Name::new(name);
        self
    }

    /// 4096 by default. Up to 56 of it cannot be used, to catch overflows.
    pub fn stack_size(mut self, bytes: usize) -> Self {
        self.stack_size = bytes;
        self
    }

    /// 5 by default. Panics unless `priority` is below 32.
    pub fn priority(mut self, priority: u32) -> Self {
        assert!(priority < PRIORITIES, "no priority {priority}");
        self.priority = priority as u8;
        self
    }

    /// The only core to run on, or `None` for any. Panics if there is no such
    /// core.
    pub fn core(mut self, core: Option<u32>) -> Self {
        assert!(core.is_none_or(|core| (core as usize) < CORES), "no core {core:?}");
        self.affinity = core.map_or(ANY_CORE, |core| core as u8);
        self
    }

    /// `INTERNAL` by default.
    pub fn stack_caps(mut self, caps: Caps) -> Self {
        self.stack_caps = caps;
        self
    }

    pub fn spawn<F, T>(self, f: F) -> Result<JoinHandle<T>, SpawnError>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        unsafe { self.spawn_unchecked(f, None) }
    }

    pub fn spawn_scoped<'scope, 'env, F, T>(
        self,
        scope: &'scope Scope<'scope, 'env>,
        f: F,
    ) -> Result<ScopedJoinHandle<'scope, T>, SpawnError>
    where
        F: FnOnce() -> T + Send + 'scope,
        T: Send + 'scope,
    {
        scope.data.running.fetch_add(1, Ordering::Relaxed);
        match unsafe { self.spawn_unchecked(f, Some(scope.data.clone())) } {
            Ok(inner) => Ok(ScopedJoinHandle { inner, _scope: PhantomData }),
            Err(e) => {
                scope.data.finish();
                Err(e)
            }
        }
    }

    // The caller keeps whatever `f` and `T` borrow alive until the thread ends.
    unsafe fn spawn_unchecked<F, T>(self, f: F, scope: Option<Arc<ScopeData>>) -> Result<JoinHandle<T>, SpawnError>
    where
        F: FnOnce() -> T + Send,
        T: Send,
    {
        let packet = Packet { result: UnsafeCell::new(None), state: AtomicU32::new(RUNNING) };
        let packet = Arc::try_new(packet).map_err(|_| SpawnError::NoMemory)?;
        let start = Start { f, packet: packet.clone(), scope };
        let start = Box::into_raw(Box::try_new(start).map_err(|_| SpawnError::NoMemory)?);
        let new = NewThread {
            name: self.name,
            stack_size: self.stack_size,
            stack_caps: self.stack_caps,
            priority: self.priority,
            affinity: self.affinity,
            entry: entry::<F, T>,
            arg: start.cast(),
        };
        match unsafe { kernel::spawn(new) } {
            Ok(tcb) => Ok(JoinHandle { packet, thread: Thread { tcb } }),
            Err(e) => {
                drop(unsafe { Box::from_raw(start) });
                Err(e)
            }
        }
    }
}

const RUNNING: u32 = ThreadId::NONE.bits();
const FINISHED: u32 = RUNNING + 1;

struct Packet<T> {
    result: UnsafeCell<Option<T>>,
    /// `RUNNING`, `FINISHED` or the thread that waits for it to finish.
    state: AtomicU32,
}

unsafe impl<T: Send> Send for Packet<T> {}
unsafe impl<T: Send> Sync for Packet<T> {}

struct Start<F, T> {
    f: F,
    packet: Arc<Packet<T>>,
    scope: Option<Arc<ScopeData>>,
}

extern "C" fn entry<F, T>(arg: *mut ()) -> !
where
    F: FnOnce() -> T,
{
    run::<F, T>(arg);
    kernel::exit();
}

// Everything owned is dropped before the thread exits.
#[inline(never)]
fn run<F, T>(arg: *mut ())
where
    F: FnOnce() -> T,
{
    let Start { f, packet, scope } = *unsafe { Box::from_raw(arg.cast::<Start<F, T>>()) };
    let value = f();
    unsafe { *packet.result.get() = Some(value) };
    let joiner = packet.state.swap(FINISHED, Ordering::AcqRel);
    drop(packet);
    if joiner != RUNNING {
        kernel::notify(ThreadId::from_bits(joiner), JOIN);
    }
    if let Some(scope) = scope {
        scope.finish();
    }
}

pub struct JoinHandle<T> {
    packet: Arc<Packet<T>>,
    thread: Thread,
}

impl<T> JoinHandle<T> {
    pub fn join(self) -> T {
        let state = &self.packet.state;
        let me = kernel::current_id().bits();
        if state.compare_exchange(RUNNING, me, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            while state.load(Ordering::Acquire) != FINISHED {
                kernel::wait(JOIN, NEVER);
            }
        }
        match unsafe { (*self.packet.result.get()).take() } {
            Some(value) => value,
            None => unreachable!(),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.packet.state.load(Ordering::Acquire) == FINISHED
    }

    pub fn thread(&self) -> &Thread {
        &self.thread
    }
}

struct ScopeData {
    running: AtomicUsize,
    owner: ThreadId,
}

impl ScopeData {
    fn finish(&self) {
        if self.running.fetch_sub(1, Ordering::AcqRel) == 1 {
            kernel::notify(self.owner, JOIN);
        }
    }
}

pub struct Scope<'scope, 'env: 'scope> {
    data: Arc<ScopeData>,
    _scope: PhantomData<&'scope mut &'scope ()>,
    _env: PhantomData<&'env mut &'env ()>,
}

pub struct ScopedJoinHandle<'scope, T> {
    inner: JoinHandle<T>,
    _scope: PhantomData<&'scope ()>,
}

impl<T> ScopedJoinHandle<'_, T> {
    pub fn join(self) -> T {
        self.inner.join()
    }

    pub fn is_finished(&self) -> bool {
        self.inner.is_finished()
    }

    pub fn thread(&self) -> &Thread {
        self.inner.thread()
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
    let data = Arc::new(ScopeData { running: AtomicUsize::new(0), owner: kernel::current_id() });
    let scope = Scope { data, _scope: PhantomData, _env: PhantomData };
    let value = f(&scope);
    while scope.data.running.load(Ordering::Acquire) != 0 {
        kernel::wait(JOIN, NEVER);
    }
    value
}
