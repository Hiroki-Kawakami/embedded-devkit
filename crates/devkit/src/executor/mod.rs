/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Runs futures on threads. A `LocalExecutor` uses one. An `Executor` uses as
 * many as call `run`, to run futures on several cores at a time.
 */

mod join;
mod task;
#[cfg(test)]
mod tests;
mod timer;

use alloc::sync::Arc;
use core::cell::UnsafeCell;
use core::future::Future;
use core::marker::PhantomData;
use core::mem;
use core::pin::pin;
use core::ptr;
use core::sync::atomic::Ordering;
use core::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use crate::code;
use crate::platform;
use crate::sync::critical;
use crate::thread::{self, BLOCK_ON, EXECUTOR, ThreadId};
use crate::time::Instant;

pub use crate::__join as join;
#[doc(hidden)]
pub use join::MaybeDone;
pub use task::JoinHandle;
use task::{ABORTED, COMPLETE, HANDLE, Header, RUNNING, SCHEDULED, TaskRef};
use timer::Timers;
pub use timer::{Elapsed, Timeout, Timer, sleep, sleep_aligned, sleep_until, timeout};

/// A thread that runs an executor, on its stack. Belongs to the critical
/// section.
struct Runner {
    thread: ThreadId,
    idle: bool,
    prev: *mut Runner,
    next: *mut Runner,
}

struct Shared {
    head: *const Header,
    tail: *const Header,
    all: *const Header,
    timers: Timers,
    /// Those that wait, the longest first. Always taking the first means that
    /// they take turns.
    first_idle: *mut Runner,
    last_idle: *mut Runner,
    /// What `run_ready` was last called with, until it is woken.
    waker: Option<Waker>,
    shut_down: bool,
}

pub(crate) struct Inner {
    local: bool,
    /// Only accessed in the critical section.
    shared: UnsafeCell<Shared>,
}

unsafe impl Send for Inner {}
unsafe impl Sync for Inner {}

impl Shared {
    /// The queue keeps the reference.
    unsafe fn push(&mut self, task: TaskRef) {
        let ptr = task.into_raw();
        unsafe {
            *(*ptr).queue_next.get() = ptr::null();
            if self.tail.is_null() {
                self.head = ptr;
            } else {
                *(*self.tail).queue_next.get() = ptr;
            }
        }
        self.tail = ptr;
    }

    unsafe fn pop(&mut self) -> Option<TaskRef> {
        let ptr = self.head;
        if ptr.is_null() {
            return None;
        }
        unsafe {
            self.head = *(*ptr).queue_next.get();
            if self.head.is_null() {
                self.tail = ptr::null();
            }
            Some(TaskRef::from_raw(ptr))
        }
    }

    /// `all` keeps the reference.
    unsafe fn register(&mut self, task: TaskRef) {
        let ptr = task.into_raw();
        unsafe {
            *(*ptr).all_next.get() = self.all;
            if !self.all.is_null() {
                *(*self.all).all_prev.get() = ptr;
            }
        }
        self.all = ptr;
    }

    /// Returns the reference that `all` had.
    unsafe fn unregister(&mut self, ptr: *const Header) -> TaskRef {
        unsafe {
            let prev = *(*ptr).all_prev.get();
            let next = *(*ptr).all_next.get();
            if prev.is_null() {
                self.all = next;
            } else {
                *(*prev).all_next.get() = next;
            }
            if !next.is_null() {
                *(*next).all_prev.get() = prev;
            }
            TaskRef::from_raw(ptr)
        }
    }

    unsafe fn add_idle(&mut self, runner: *mut Runner) {
        unsafe {
            (*runner).idle = true;
            (*runner).prev = self.last_idle;
            (*runner).next = ptr::null_mut();
            if self.last_idle.is_null() {
                self.first_idle = runner;
            } else {
                (*self.last_idle).next = runner;
            }
        }
        self.last_idle = runner;
    }

    unsafe fn remove_idle(&mut self, runner: *mut Runner) {
        unsafe {
            if !mem::replace(&mut (*runner).idle, false) {
                return;
            }
            let (prev, next) = ((*runner).prev, (*runner).next);
            *(if prev.is_null() { &raw mut self.first_idle } else { &raw mut (*prev).next }) = next;
            *(if next.is_null() { &raw mut self.last_idle } else { &raw mut (*next).prev }) = prev;
        }
    }

    /// Returns false if no thread is idle.
    unsafe fn notify_idle(&mut self) -> bool {
        let runner = self.first_idle;
        if runner.is_null() {
            return false;
        }
        unsafe {
            self.remove_idle(runner);
            thread::notify((*runner).thread, EXECUTOR);
        }
        true
    }

    /// Makes something run the task that was just queued, if nothing does. The
    /// waker has to be woken outside the critical section.
    unsafe fn call(&mut self) -> Option<Waker> {
        if unsafe { self.notify_idle() } { None } else { self.waker.take() }
    }
}

enum Next {
    Timer(Waker),
    Task(TaskRef),
    /// There is nothing to do until this time.
    Idle(u64),
    Main,
}

impl Inner {
    fn new(local: bool) -> Arc<Self> {
        Arc::new(Self {
            local,
            shared: UnsafeCell::new(Shared {
                head: ptr::null(),
                tail: ptr::null(),
                all: ptr::null(),
                timers: Timers::new(),
                first_idle: ptr::null_mut(),
                last_idle: ptr::null_mut(),
                waker: None,
                shut_down: false,
            }),
        })
    }

    fn with<R>(&self, f: impl FnOnce(&mut Shared) -> R) -> R {
        critical(|| f(unsafe { &mut *self.shared.get() }))
    }

    fn spawn<F: Future + 'static>(self: &Arc<Self>, future: F) -> JoinHandle<F::Output> {
        let task = TaskRef::new(future, self.clone(), SCHEDULED | HANDLE);
        let handle = JoinHandle::new(task.clone());
        let registered = task.clone();
        let spawned = self.with(|shared| unsafe {
            if shared.shut_down {
                return Err((task, registered));
            }
            shared.register(registered);
            shared.push(task);
            Ok(shared.call())
        });
        match spawned {
            Ok(Some(waker)) => waker.wake(),
            Ok(None) => {}
            Err((task, _)) => {
                task.header().state.fetch_or(COMPLETE, Ordering::Release);
                unsafe { task.drop_stage() };
            }
        }
        handle
    }

    /// What to do next. If that is nothing, calls `idle` before anything can
    /// be added. With `main`, also takes whether the future of `run_until` was
    /// woken.
    fn next(&self, main: bool, idle: impl FnOnce(&mut Shared)) -> (Next, bool) {
        self.with(|shared| {
            // Not together with the future, whose timers could then always
            // come before the tasks.
            if let Some(waker) = shared.timers.pop(platform::now()) {
                return (Next::Timer(waker), false);
            }
            let woken = main && thread::take_notified(BLOCK_ON) != 0;
            let next = if let Some(task) = unsafe { shared.pop() } {
                Next::Task(task)
            } else if woken {
                Next::Main
            } else {
                idle(shared);
                Next::Idle(shared.timers.next_deadline())
            };
            (next, woken)
        })
    }

    /// Does one thing, or waits until there is something to do. Returns
    /// whether the future of `run_until` was woken, if `main`.
    fn turn(&self, runner: &RunnerGuard, main: bool) -> bool {
        let (next, woken) = self.next(main, |shared| unsafe { shared.add_idle(runner.runner.get()) });
        match next {
            Next::Timer(waker) => waker.wake(),
            Next::Task(task) => self.run_task(task),
            Next::Main => {}
            Next::Idle(deadline) => {
                let bits = if main { EXECUTOR | BLOCK_ON } else { EXECUTOR };
                let notified = thread::wait(bits, deadline);
                self.with(|shared| unsafe { shared.remove_idle(runner.runner.get()) });
                return notified & BLOCK_ON != 0;
            }
        }
        woken
    }

    fn run_task(&self, task: TaskRef) {
        let header = task.header();
        let start = |s| (s & !SCHEDULED) | RUNNING;
        let prev = header.state.update(Ordering::AcqRel, Ordering::Acquire, start);
        if prev & COMPLETE != 0 {
            return;
        }
        let finished = if prev & ABORTED != 0 {
            unsafe { task.drop_stage() };
            true
        } else {
            let waker = task.waker();
            unsafe { task.poll(&mut Context::from_waker(&waker)) }
        };
        if finished {
            self.finish(&task);
            return;
        }
        let prev = header.state.fetch_and(!RUNNING, Ordering::AcqRel);
        if prev & SCHEDULED != 0 {
            enqueue(task);
        }
    }

    fn finish(&self, task: &TaskRef) {
        let header = task.header();
        let (handle, waker, registered) = self.with(|shared| unsafe {
            let finish = |s| (s & !(RUNNING | SCHEDULED)) | COMPLETE;
            let prev = header.state.update(Ordering::AcqRel, Ordering::Acquire, finish);
            (prev & HANDLE != 0, (*header.join_waker.get()).take(), shared.unregister(task.as_ptr()))
        });
        if !handle {
            unsafe { task.drop_stage() };
        }
        if let Some(waker) = waker {
            waker.wake();
        }
        drop(registered);
    }

    fn shut_down(&self) {
        let (mut queue, mut all, waker) = self.with(|shared| {
            shared.shut_down = true;
            shared.tail = ptr::null();
            (mem::take(&mut shared.head), mem::take(&mut shared.all), shared.waker.take())
        });
        drop(waker);
        while !queue.is_null() {
            let task = unsafe { TaskRef::from_raw(queue) };
            queue = unsafe { *task.header().queue_next.get() };
        }
        while !all.is_null() {
            let task = unsafe { TaskRef::from_raw(all) };
            let header = task.header();
            all = unsafe { *header.all_next.get() };
            let waker = critical(|| {
                header.state.fetch_or(COMPLETE, Ordering::AcqRel);
                unsafe { (*header.join_waker.get()).take() }
            });
            unsafe { task.drop_stage() };
            drop(waker);
        }
    }
}

/// Queues a task that is not running.
#[code(kernel)]
fn enqueue(task: TaskRef) {
    let executor = Arc::as_ptr(&task.header().executor);
    // The executor may be gone after the critical section, as the task may.
    let (waker, rejected) = critical(|| unsafe {
        let shared = &mut *(*executor).shared.get();
        if shared.shut_down {
            return (None, Some(task));
        }
        shared.push(task);
        (shared.call(), None)
    });
    drop(rejected);
    if let Some(waker) = waker {
        waker.wake();
    }
}

#[inline(always)]
fn wake(task: TaskRef) {
    let prev = task.header().state.fetch_or(SCHEDULED, Ordering::AcqRel);
    if prev & (SCHEDULED | RUNNING | COMPLETE) == 0 {
        enqueue(task);
    }
}

struct RunnerGuard<'a> {
    executor: &'a Inner,
    runner: UnsafeCell<Runner>,
}

impl<'a> RunnerGuard<'a> {
    fn new(executor: &'a Inner) -> Self {
        let (prev, next) = (ptr::null_mut(), ptr::null_mut());
        let runner = Runner { thread: thread::current_id(), idle: false, prev, next };
        Self { executor, runner: UnsafeCell::new(runner) }
    }
}

impl Drop for RunnerGuard<'_> {
    fn drop(&mut self) {
        self.executor.with(|shared| unsafe { shared.remove_idle(self.runner.get()) });
    }
}

/// Makes the executor that of what the calling thread polls, until it is
/// dropped. Not found by the waker, as other code may wrap that in its own.
struct Entered(*const ());

impl Entered {
    fn new(executor: &Arc<Inner>) -> Self {
        let outer = thread::executor();
        thread::set_executor(Arc::as_ptr(executor).cast());
        Self(outer)
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        thread::set_executor(self.0);
        if !self.0.is_null() {
            // The inner `run_until` may have taken this from the outer one.
            thread::notify(thread::current_id(), BLOCK_ON);
        }
    }
}

fn current() -> Arc<Inner> {
    let executor = thread::executor().cast::<Inner>();
    assert!(!executor.is_null(), "not on an executor");
    unsafe {
        Arc::increment_strong_count(executor);
        Arc::from_raw(executor)
    }
}

/// The data is the number of the thread, so this is neither allocated nor
/// counted, and may be kept after the thread has ended.
static THREAD_VTABLE: RawWakerVTable = RawWakerVTable::new(
    |data| RawWaker::new(data, &THREAD_VTABLE),
    wake_thread,
    wake_thread,
    |_| {},
);

#[code(kernel)]
fn wake_thread(data: *const ()) {
    thread::notify(ThreadId::from_bits(data.addr() as u32), BLOCK_ON);
}

/// Runs on one thread, so its futures need not be `Send`. Dropping it drops
/// the tasks that have not finished.
pub struct LocalExecutor {
    inner: Arc<Inner>,
    _local: PhantomData<*const ()>,
}

impl LocalExecutor {
    /// Panics if memory runs out.
    pub fn new() -> Self {
        Self { inner: Inner::new(true), _local: PhantomData }
    }

    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send,
    {
        self.inner.spawn(future)
    }

    pub fn spawn_local<F: Future + 'static>(&self, future: F) -> JoinHandle<F::Output> {
        self.inner.spawn(future)
    }

    pub fn spawner(&self) -> Spawner {
        Spawner { inner: self.inner.clone() }
    }

    pub fn run(&self) -> ! {
        run(&self.inner)
    }

    /// Runs the tasks until `future`, which the calling thread polls, is done.
    pub fn run_until<F: Future>(&self, future: F) -> F::Output {
        let _entered = Entered::new(&self.inner);
        let runner = RunnerGuard::new(&self.inner);
        let data = ptr::without_provenance(thread::current_id().bits() as usize);
        let waker = unsafe { Waker::from_raw(RawWaker::new(data, &THREAD_VTABLE)) };
        let mut cx = Context::from_waker(&waker);
        let mut future = pin!(future);
        let mut woken = true;
        loop {
            if woken && let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
                return output;
            }
            woken = self.inner.turn(&runner, true);
        }
    }

    /// Runs the tasks that are ready, for threads that wait for something
    /// else. This has to be called again once `waker` is woken, and by the
    /// returned time, if there is one.
    pub fn run_ready(&self, waker: &Waker) -> Option<Instant> {
        let _entered = Entered::new(&self.inner);
        // What is woken from here on will be run anyway.
        let mut waker = Some(match self.inner.with(|shared| shared.waker.take()) {
            Some(old) if old.will_wake(waker) => old,
            _ => waker.clone(),
        });
        loop {
            match self.inner.next(false, |shared| mem::swap(&mut shared.waker, &mut waker)).0 {
                Next::Timer(waker) => waker.wake(),
                Next::Task(task) => self.inner.run_task(task),
                Next::Idle(u64::MAX) | Next::Main => return None,
                Next::Idle(deadline) => return Some(Instant::from_micros(deadline)),
            }
        }
    }
}

impl Default for LocalExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for LocalExecutor {
    fn drop(&mut self) {
        self.inner.shut_down();
    }
}

/// Runs on every thread that calls `run`. Dropping it drops the tasks that
/// have not finished.
pub struct Executor {
    inner: Arc<Inner>,
}

impl Executor {
    /// Panics if memory runs out.
    pub fn new() -> Self {
        Self { inner: Inner::new(false) }
    }

    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send,
    {
        self.inner.spawn(future)
    }

    pub fn spawner(&self) -> Spawner {
        Spawner { inner: self.inner.clone() }
    }

    pub fn run(&self) -> ! {
        run(&self.inner)
    }
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Executor {
    fn drop(&mut self) {
        self.inner.shut_down();
    }
}

fn run(executor: &Arc<Inner>) -> ! {
    let _entered = Entered::new(executor);
    let runner = RunnerGuard::new(executor);
    loop {
        executor.turn(&runner, false);
    }
}

/// Spawns onto an executor from any thread.
#[derive(Clone)]
pub struct Spawner {
    inner: Arc<Inner>,
}

impl Spawner {
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send,
    {
        self.inner.spawn(future)
    }
}

/// Also spawns futures that are not `Send`, onto the `LocalExecutor` that it
/// is from.
#[derive(Clone)]
pub struct LocalSpawner {
    inner: Arc<Inner>,
    _local: PhantomData<*const ()>,
}

impl LocalSpawner {
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send,
    {
        self.inner.spawn(future)
    }

    pub fn spawn_local<F: Future + 'static>(&self, future: F) -> JoinHandle<F::Output> {
        self.inner.spawn(future)
    }
}

/// For the executor that polls the caller. Panics without one.
pub async fn spawner() -> Spawner {
    Spawner { inner: current() }
}

/// For the executor that polls the caller. Panics if it is not a
/// `LocalExecutor`.
pub async fn local_spawner() -> LocalSpawner {
    let inner = current();
    assert!(inner.local, "not on a LocalExecutor");
    LocalSpawner { inner, _local: PhantomData }
}

/// Runs `future` on the calling thread, with a `LocalExecutor` for what it
/// spawns, which is dropped when this returns. In a future, it blocks every
/// other one of the executor.
pub fn block_on<F: Future>(future: F) -> F::Output {
    LocalExecutor::new().run_until(future)
}

impl thread::Builder {
    /// Spawns a thread that runs a `LocalExecutor` for good. Before that, it
    /// calls `setup`, which may spawn futures that are not `Send`.
    pub fn spawn_local_executor<F>(self, setup: F) -> Result<Spawner, thread::SpawnError>
    where
        F: FnOnce(&LocalExecutor) + Send + 'static,
    {
        let (tx, rx) = crate::sync::oneshot::channel();
        self.spawn(move || {
            let executor = LocalExecutor::new();
            // The receiver waits for it.
            let _ = tx.send(executor.spawner());
            setup(&executor);
            executor.run()
        })?;
        match rx.recv() {
            Ok(spawner) => Ok(spawner),
            Err(_) => unreachable!(),
        }
    }
}
