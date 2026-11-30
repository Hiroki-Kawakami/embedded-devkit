/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::cell::UnsafeCell;
use core::future::Future;
use core::marker::PhantomData;
use core::mem::ManuallyDrop;
use core::pin::Pin;
use core::ptr;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use core::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use super::Inner;
use crate::code;
use crate::sync::critical;

pub(super) const SCHEDULED: u32 = 1 << 0;
pub(super) const RUNNING: u32 = 1 << 1;
pub(super) const COMPLETE: u32 = 1 << 2;
pub(super) const ABORTED: u32 = 1 << 3;
pub(super) const HANDLE: u32 = 1 << 4;

pub(super) struct VTable {
    /// Returns true once the future has finished, and its output is stored.
    poll: unsafe fn(*const Header, &mut Context<'_>) -> bool,
    drop_stage: unsafe fn(*const Header),
    /// Moves the output to a `*mut Option<T>`.
    take_output: unsafe fn(*const Header, *mut ()),
    dealloc: unsafe fn(*const Header),
}

/// The links and the join waker belong to the critical section.
#[repr(C)]
pub(super) struct Header {
    pub state: AtomicU32,
    refs: AtomicUsize,
    vtable: &'static VTable,
    pub executor: Arc<Inner>,
    pub queue_next: UnsafeCell<*const Header>,
    pub all_prev: UnsafeCell<*const Header>,
    pub all_next: UnsafeCell<*const Header>,
    pub join_waker: UnsafeCell<Option<Waker>>,
}

unsafe impl Send for Header {}
unsafe impl Sync for Header {}

enum Stage<F: Future> {
    Running(F),
    Finished(F::Output),
    Consumed,
}

#[repr(C)]
struct Task<F: Future> {
    header: Header,
    stage: UnsafeCell<Stage<F>>,
}

/// May be dropped in any context: what is left by then is only memory.
pub(super) struct TaskRef(*const Header);

unsafe impl Send for TaskRef {}

impl TaskRef {
    pub fn new<F: Future>(future: F, executor: Arc<Inner>, state: u32) -> Self {
        let task = Box::new(Task {
            header: Header {
                state: AtomicU32::new(state),
                refs: AtomicUsize::new(1),
                vtable: &VTableOf::<F>::VTABLE,
                executor,
                queue_next: UnsafeCell::new(ptr::null()),
                all_prev: UnsafeCell::new(ptr::null()),
                all_next: UnsafeCell::new(ptr::null()),
                join_waker: UnsafeCell::new(None),
            },
            stage: UnsafeCell::new(Stage::Running(future)),
        });
        Self(Box::into_raw(task).cast())
    }

    /// Adopts a reference that `into_raw` gave up.
    pub unsafe fn from_raw(ptr: *const Header) -> Self {
        Self(ptr)
    }

    pub fn into_raw(self) -> *const Header {
        ManuallyDrop::new(self).0
    }

    pub fn as_ptr(&self) -> *const Header {
        self.0
    }

    pub fn header(&self) -> &Header {
        unsafe { &*self.0 }
    }

    /// Only on the executor that owns the future.
    pub unsafe fn poll(&self, cx: &mut Context<'_>) -> bool {
        unsafe { (self.header().vtable.poll)(self.0, cx) }
    }

    /// Drops what is left of the future or its output. Only on the executor
    /// that owns it.
    pub unsafe fn drop_stage(&self) {
        unsafe { (self.header().vtable.drop_stage)(self.0) }
    }

    /// Only valid as long as this is, as it has no reference of its own.
    pub fn waker(&self) -> ManuallyDrop<Waker> {
        ManuallyDrop::new(unsafe { Waker::from_raw(RawWaker::new(self.0.cast(), &WAKER_VTABLE)) })
    }
}

impl Clone for TaskRef {
    fn clone(&self) -> Self {
        Self(acquire(self.0))
    }
}

impl Drop for TaskRef {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { release(self.0) };
    }
}

fn acquire(ptr: *const Header) -> *const Header {
    unsafe { &*ptr }.refs.fetch_add(1, Ordering::Relaxed);
    ptr
}

#[inline(always)]
unsafe fn release(ptr: *const Header) {
    let header = unsafe { &*ptr };
    if header.refs.fetch_sub(1, Ordering::Release) == 1 {
        core::sync::atomic::fence(Ordering::Acquire);
        unsafe { (header.vtable.dealloc)(ptr) };
    }
}

struct VTableOf<F>(PhantomData<F>);

impl<F: Future> VTableOf<F> {
    const VTABLE: VTable = VTable {
        poll: Self::poll,
        drop_stage: Self::drop_stage,
        take_output: Self::take_output,
        dealloc: Self::dealloc,
    };

    unsafe fn stage(ptr: *const Header) -> *mut Stage<F> {
        unsafe { (*ptr.cast::<Task<F>>()).stage.get() }
    }

    unsafe fn poll(ptr: *const Header, cx: &mut Context<'_>) -> bool {
        let stage = unsafe { &mut *Self::stage(ptr) };
        let Stage::Running(future) = stage else { return true };
        match unsafe { Pin::new_unchecked(future) }.poll(cx) {
            Poll::Ready(output) => {
                *stage = Stage::Finished(output);
                true
            }
            Poll::Pending => false,
        }
    }

    unsafe fn drop_stage(ptr: *const Header) {
        unsafe { *Self::stage(ptr) = Stage::Consumed };
    }

    unsafe fn take_output(ptr: *const Header, out: *mut ()) {
        let stage = unsafe { &mut *Self::stage(ptr) };
        match core::mem::replace(stage, Stage::Consumed) {
            Stage::Finished(output) => unsafe { *out.cast::<Option<F::Output>>() = Some(output) },
            _ => panic!("the executor of a task was dropped before it finished"),
        }
    }

    unsafe fn dealloc(ptr: *const Header) {
        drop(unsafe { Box::from_raw(ptr.cast::<Task<F>>().cast_mut()) });
    }
}

static WAKER_VTABLE: RawWakerVTable = RawWakerVTable::new(
    |data| RawWaker::new(acquire(data.cast()).cast(), &WAKER_VTABLE),
    wake,
    wake_by_ref,
    |data| unsafe { release(data.cast()) },
);

#[code(kernel)]
unsafe fn wake(data: *const ()) {
    super::wake(unsafe { TaskRef::from_raw(data.cast()) });
}

#[code(kernel)]
unsafe fn wake_by_ref(data: *const ()) {
    super::wake(TaskRef(acquire(data.cast())));
}

/// A future of the output of a spawned task. Dropping it lets the task run on.
/// It panics if the executor is dropped before the task has finished.
pub struct JoinHandle<T> {
    task: Option<TaskRef>,
    _output: PhantomData<T>,
}

impl<T> JoinHandle<T> {
    pub(super) fn new(task: TaskRef) -> Self {
        Self { task: Some(task), _output: PhantomData }
    }

    pub fn is_finished(&self) -> bool {
        self.task.as_ref().is_none_or(|t| t.header().state.load(Ordering::Acquire) & COMPLETE != 0)
    }

    /// Drops the future where it waits, on its executor, some time later.
    pub fn abort(mut self) {
        let Some(task) = self.task.take() else { return };
        let header = task.header();
        let prev = header.state.fetch_or(ABORTED | SCHEDULED, Ordering::AcqRel);
        if prev & (SCHEDULED | RUNNING | COMPLETE) == 0 {
            super::enqueue(task.clone());
        }
        detach(task);
    }
}

fn detach(task: TaskRef) {
    let header = task.header();
    let (drop_output, waker) = critical(|| {
        let prev = header.state.fetch_and(!HANDLE, Ordering::AcqRel);
        (prev & COMPLETE != 0, unsafe { (*header.join_waker.get()).take() })
    });
    drop(waker);
    if drop_output {
        unsafe { task.drop_stage() };
    }
}

impl<T> Unpin for JoinHandle<T> {}

impl<T> Future for JoinHandle<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let task = self.task.as_ref().expect("polled after completion");
        let header = task.header();
        let is_complete = || header.state.load(Ordering::Acquire) & COMPLETE != 0;
        if !is_complete() {
            let mut waker = Some(cx.waker().clone());
            let complete = critical(|| {
                let complete = is_complete();
                if !complete {
                    unsafe { ptr::swap(header.join_waker.get(), &mut waker) };
                }
                complete
            });
            drop(waker);
            if !complete {
                return Poll::Pending;
            }
        }
        let mut out: Option<T> = None;
        unsafe { (header.vtable.take_output)(task.as_ptr(), (&raw mut out).cast()) };
        let task = self.task.take().unwrap();
        detach(task);
        Poll::Ready(out.unwrap())
    }
}

impl<T> Drop for JoinHandle<T> {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            detach(task);
        }
    }
}
