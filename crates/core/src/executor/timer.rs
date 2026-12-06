/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use core::cell::UnsafeCell;
use core::future::Future;
use core::marker::PhantomPinned;
use core::pin::Pin;
use core::ptr;
use core::task::{Context, Poll, Waker};

use super::{Inner, current};
use crate::platform;
use crate::time::{Duration, Instant, deadline, micros};

/// In the future that waits. While it is linked, it belongs to the critical
/// section.
pub(super) struct Node {
    deadline: u64,
    waker: Option<Waker>,
    linked: bool,
    parent: *mut Node,
    children: [*mut Node; 2],
}

impl Node {
    const fn new() -> Self {
        Self {
            deadline: 0,
            waker: None,
            linked: false,
            parent: ptr::null_mut(),
            children: [ptr::null_mut(); 2],
        }
    }
}

/// A binary heap of linked nodes. It is as flat as one in an array, so what
/// it does is bounded by the logarithm of its size, without allocating. Only
/// accessed in the critical section.
pub(super) struct Timers {
    root: *mut Node,
    len: usize,
}

impl Timers {
    pub const fn new() -> Self {
        Self { root: ptr::null_mut(), len: 0 }
    }

    /// The maximum if there is none.
    pub fn next_deadline(&self) -> u64 {
        unsafe { self.root.as_ref() }.map_or(u64::MAX, |node| node.deadline)
    }

    /// Takes out the first timer if it is due.
    pub fn pop(&mut self, now: u64) -> Option<Waker> {
        if self.root.is_null() || self.next_deadline() > now {
            return None;
        }
        unsafe {
            let node = self.root;
            self.unlink(node);
            (*node).waker.take()
        }
    }

    /// The `index`th node, from 1, by levels, and that which links to it.
    unsafe fn slot(&mut self, index: usize) -> (*mut *mut Node, *mut Node) {
        let mut link = &raw mut self.root;
        let mut parent = ptr::null_mut();
        // After the highest one, the bits of the index are the way from the
        // root.
        for bit in (0..index.ilog2()).rev() {
            unsafe {
                parent = *link;
                link = &raw mut (*parent).children[index >> bit & 1];
            }
        }
        (link, parent)
    }

    unsafe fn link_to(&mut self, node: *mut Node) -> *mut *mut Node {
        unsafe {
            let parent = (*node).parent;
            if parent.is_null() {
                &raw mut self.root
            } else {
                &raw mut (*parent).children[((*parent).children[1] == node) as usize]
            }
        }
    }

    unsafe fn link(&mut self, node: *mut Node) {
        unsafe {
            self.len += 1;
            let (link, parent) = self.slot(self.len);
            *link = node;
            (*node).parent = parent;
            (*node).children = [ptr::null_mut(); 2];
            (*node).linked = true;
            self.sift_up(node);
        }
    }

    unsafe fn unlink(&mut self, node: *mut Node) {
        unsafe {
            let (link, _) = self.slot(self.len);
            let last = *link;
            *link = ptr::null_mut();
            self.len -= 1;
            (*node).linked = false;
            if last == node {
                return;
            }
            *self.link_to(node) = last;
            (*last).parent = (*node).parent;
            (*last).children = (*node).children;
            for child in (*last).children {
                if !child.is_null() {
                    (*child).parent = last;
                }
            }
            self.sift_up(last);
            self.sift_down(last);
        }
    }

    unsafe fn sift_up(&mut self, node: *mut Node) {
        unsafe {
            while !(*node).parent.is_null() && (*node).deadline < (*(*node).parent).deadline {
                self.swap_with_parent(node);
            }
        }
    }

    unsafe fn sift_down(&mut self, node: *mut Node) {
        unsafe {
            loop {
                let [left, right] = (*node).children;
                let child = if !right.is_null() && (*right).deadline < (*left).deadline { right } else { left };
                if child.is_null() || (*child).deadline >= (*node).deadline {
                    return;
                }
                self.swap_with_parent(child);
            }
        }
    }

    unsafe fn swap_with_parent(&mut self, node: *mut Node) {
        unsafe {
            let parent = (*node).parent;
            *self.link_to(parent) = node;
            let side = ((*parent).children[1] == node) as usize;
            let sibling = (*parent).children[1 - side];
            let children = (*node).children;
            (*node).parent = (*parent).parent;
            (*node).children[side] = parent;
            (*node).children[1 - side] = sibling;
            (*parent).parent = node;
            (*parent).children = children;
            if !sibling.is_null() {
                (*sibling).parent = node;
            }
            for child in children {
                if !child.is_null() {
                    (*child).parent = parent;
                }
            }
        }
    }
}

enum Deadline {
    After(Duration),
    Aligned(Duration),
    At(u64),
}

/// Must be polled on an executor, or it panics. Lets others run at least once,
/// even if it is due.
pub struct Timer {
    deadline: Deadline,
    polled: bool,
    /// The one it waits on.
    executor: Option<Arc<Inner>>,
    node: UnsafeCell<Node>,
    _pinned: PhantomPinned,
}

unsafe impl Send for Timer {}

/// Waits for at least `d`, from when it is first polled.
pub fn sleep(d: Duration) -> Timer {
    Timer::new(Deadline::After(d))
}

pub fn sleep_until(time: Instant) -> Timer {
    Timer::new(Deadline::At(time.micros()))
}

/// Waits for at least `d`, and up to about a sixteenth longer, so that timers
/// of any length wake together. For work that does not need its intervals to
/// be even.
pub fn sleep_aligned(d: Duration) -> Timer {
    Timer::new(Deadline::Aligned(d))
}

/// Rounds `time` up to a multiple of the largest power of two that is at most
/// a sixteenth of `d`.
// Not to a multiple of `d`: the remainder of 64 bits is slow without a divide
// instruction.
fn align(time: u64, d: u64) -> u64 {
    let Some(grid) = (d >> 4).checked_ilog2() else {
        return time;
    };
    let mask = (1u64 << grid) - 1;
    time.checked_add(mask).map_or(u64::MAX, |time| time & !mask)
}

impl Timer {
    const fn new(deadline: Deadline) -> Self {
        let node = UnsafeCell::new(Node::new());
        Self { deadline, polled: false, executor: None, node, _pinned: PhantomPinned }
    }

    fn cancel(&mut self) {
        if let Some(executor) = self.executor.take() {
            drop(executor.unlink_timer(self.node.get()));
        }
    }
}

impl Future for Timer {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = unsafe { self.get_unchecked_mut() };
        let time = match this.deadline {
            Deadline::At(time) => time,
            Deadline::After(d) => deadline(d),
            Deadline::Aligned(d) => align(deadline(d), micros(d).unwrap_or(u64::MAX)),
        };
        this.deadline = Deadline::At(time);
        // Otherwise, a future that keeps waiting for too short a time would
        // never let others run.
        let polled = core::mem::replace(&mut this.polled, true);
        if polled && platform::now() >= time {
            this.cancel();
            return Poll::Ready(());
        }
        let executor = current();
        if !this.executor.as_ref().is_some_and(|old| Arc::ptr_eq(old, &executor)) {
            this.cancel();
        }
        let executor = this.executor.insert(executor);
        drop(executor.link_timer(this.node.get(), time, cx.waker().clone()));
        Poll::Pending
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// The time ran out before the future finished.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Elapsed;

/// Returns what `future` does unless `d` passes first, from when it is first
/// polled. Dropping this drops `future`.
pub fn timeout<F: Future>(d: Duration, future: F) -> Timeout<F> {
    Timeout { future, timer: sleep(d) }
}

// Not an async fn: its state would hold `future` twice, as the argument and
// as the pinned local, and every wrapper around it once more.
pub struct Timeout<F> {
    future: F,
    timer: Timer,
}

impl<F: Future> Future for Timeout<F> {
    type Output = Result<F::Output, Elapsed>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = unsafe { self.get_unchecked_mut() };
        if let Poll::Ready(output) = unsafe { Pin::new_unchecked(&mut this.future) }.poll(cx) {
            return Poll::Ready(Ok(output));
        }
        unsafe { Pin::new_unchecked(&mut this.timer) }.poll(cx).map(|()| Err(Elapsed))
    }
}

impl Inner {
    /// Returns the replaced waker, to drop outside the critical section.
    fn link_timer(&self, node: *mut Node, deadline: u64, waker: Waker) -> Option<Waker> {
        self.with(|shared| unsafe {
            let old = (*node).waker.replace(waker);
            if !(*node).linked {
                (*node).deadline = deadline;
                let next = shared.timers.next_deadline();
                shared.timers.link(node);
                // One that waits for a later one would be late.
                if deadline < next {
                    shared.notify_idle();
                }
            }
            old
        })
    }

    fn unlink_timer(&self, node: *mut Node) -> Option<Waker> {
        self.with(|shared| unsafe {
            if (*node).linked {
                shared.timers.unlink(node);
            }
            (*node).waker.take()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::tests::Random;

    unsafe fn check(timers: &Timers) {
        unsafe fn visit(node: *mut Node, parent: *mut Node, index: usize, len: usize) -> usize {
            assert_eq!(node.is_null(), index > len, "not flat");
            if node.is_null() {
                return 0;
            }
            unsafe {
                assert!((*node).parent == parent && (*node).linked);
                assert!(parent.is_null() || (*parent).deadline <= (*node).deadline);
                let [left, right] = (*node).children;
                1 + visit(left, node, 2 * index, len) + visit(right, node, 2 * index + 1, len)
            }
        }
        assert_eq!(unsafe { visit(timers.root, ptr::null_mut(), 1, timers.len) }, timers.len);
    }

    #[test]
    fn aligns_to_a_power_of_two_of_a_sixteenth() {
        assert_eq!(align(1_000_001, 15), 1_000_001);
        assert_eq!(align(1_000_001, 32), 1_000_002);
        assert_eq!(align(1_000_000, 100_000), 1_003_520);
        assert_eq!(align(1_003_520, 100_000), 1_003_520);
        assert_eq!(align(1_000_000, 1_000_000), 1_015_808);
        assert_eq!(align(u64::MAX - 1, 1_000_000), u64::MAX);
        for d in [16, 1_000, 100_000, 1_000_000, 60_000_000] {
            for time in [0, 1, 12_345, 999_999_999] {
                let aligned = align(time, d);
                assert!(aligned >= time && aligned - time <= d / 16, "{time} {d}");
            }
        }
    }

    #[test]
    fn timers_of_different_lengths_wake_together() {
        assert_eq!(align(1_000_000, 100_000), align(1_002_000, 120_000));
    }

    #[test]
    fn heap_is_as_good_as_a_list() {
        for seed in 1..6 {
            let mut random = Random(seed);
            let mut timers = Timers::new();
            let mut nodes: Vec<Box<UnsafeCell<Node>>> = (0..60).map(|_| Box::new(UnsafeCell::new(Node::new()))).collect();
            let mut now = 0;
            for _ in 0..20_000 {
                let n = random.below(nodes.len());
                let node = nodes[n].get();
                unsafe {
                    match random.below(5) {
                        0..=2 if !(*node).linked => {
                            (*node).deadline = now + random.below(50) as u64;
                            (*node).waker = Some(Waker::noop().clone());
                            timers.link(node);
                        }
                        3 if (*node).linked => {
                            timers.unlink(node);
                            (*node).waker = None;
                        }
                        4 => now += random.below(4) as u64,
                        _ => {}
                    }
                    check(&timers);
                    let linked = || nodes.iter().map(|n| n.get()).filter(|&n| (*n).linked);
                    let first = linked().map(|n| (*n).deadline).min().unwrap_or(u64::MAX);
                    assert_eq!(timers.next_deadline(), first);
                    let before = linked().count();
                    assert_eq!(timers.pop(now).is_some(), first <= now);
                    assert_eq!(linked().count(), before - (first <= now) as usize);
                    check(&timers);
                }
            }
            nodes.clear();
        }
    }
}
