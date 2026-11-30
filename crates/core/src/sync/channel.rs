/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::mem::{ManuallyDrop, MaybeUninit};
use core::ptr;

use super::Spinlock;
use super::queue::{WaitQueue, Waiter, wake};
use crate::thread::ThreadId;
use crate::time::{Duration, deadline};

/// Makes a channel that holds up to `capacity` values. They are moved in the
/// critical section, so keep `T` small. Panics if `capacity` is 0, or memory
/// runs out.
///
/// Threads send and receive in the order of their priorities. What does not
/// wait may be called from any context.
pub fn channel<T: Send>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    assert!(capacity > 0, "channel capacity must be at least 1");
    let state = State {
        ring: Ring { values: Box::new_uninit_slice(capacity), first: 0, len: 0 },
        senders: WaitQueue::new(),
        receivers: WaitQueue::new(),
    };
    let channel = Arc::new(Channel { state: Spinlock::new(state) });
    (Sender(channel.clone()), Receiver(channel))
}

struct Channel<T> {
    state: Spinlock<State<T>>,
}

/// Senders only wait while the ring is full, and receivers while it is empty.
struct State<T> {
    ring: Ring<T>,
    senders: WaitQueue,
    receivers: WaitQueue,
}

struct Ring<T> {
    values: Box<[MaybeUninit<T>]>,
    first: usize,
    len: usize,
}

/// Values are moved out of and into pointers, so that what waits gets or gives
/// its value before it is let go.
impl<T> Ring<T> {
    unsafe fn push(&mut self, value: *const T) -> bool {
        if self.len == self.values.len() {
            return false;
        }
        let mut last = self.first + self.len;
        if last >= self.values.len() {
            last -= self.values.len();
        }
        unsafe { ptr::copy_nonoverlapping(value, self.values[last].as_mut_ptr(), 1) };
        self.len += 1;
        true
    }

    unsafe fn pop(&mut self, slot: *mut T) -> bool {
        if self.len == 0 {
            return false;
        }
        unsafe { ptr::copy_nonoverlapping(self.values[self.first].as_ptr(), slot, 1) };
        self.first = if self.first + 1 == self.values.len() { 0 } else { self.first + 1 };
        self.len -= 1;
        true
    }
}

/// The thread to wake, if any.
type Moved = Option<ThreadId>;

impl<T> State<T> {
    unsafe fn try_send(&mut self, value: *const T) -> Option<Moved> {
        unsafe {
            let receiver = self.receivers.pop(|slot| ptr::copy_nonoverlapping(value, slot.cast(), 1));
            (receiver.is_some() || self.ring.push(value)).then_some(receiver)
        }
    }

    unsafe fn try_receive(&mut self, slot: *mut T) -> Option<Moved> {
        unsafe {
            let received = self.ring.pop(slot);
            received.then(|| self.senders.pop(|value| _ = self.ring.push(value.cast())))
        }
    }
}

impl<T> Channel<T> {
    fn try_send(&self, value: T) -> Result<(), T> {
        let value = ManuallyDrop::new(value);
        match self.state.with(|state| unsafe { state.try_send(&*value) }) {
            Some(receiver) => {
                wake(receiver);
                Ok(())
            }
            None => Err(ManuallyDrop::into_inner(value)),
        }
    }

    fn send(&self, value: T, deadline: u64) -> Result<(), T> {
        let Err(value) = self.try_send(value) else { return Ok(()) };
        let value = ManuallyDrop::new(value);
        let waiter = Waiter::new((&raw const *value).cast_mut().cast());
        let sent = self.state.with(|state| unsafe {
            let sent = state.try_send(&*value);
            if sent.is_none() {
                state.senders.push(&waiter);
            }
            sent
        });
        match sent {
            Some(receiver) => wake(receiver),
            None if waiter.wait(deadline) => {}
            None if self.state.with(|state| state.senders.remove(&waiter)) => {
                return Err(ManuallyDrop::into_inner(value));
            }
            None => {}
        }
        Ok(())
    }

    fn try_receive(&self) -> Option<T> {
        let mut slot = MaybeUninit::uninit();
        let sender = self.state.with(|state| unsafe { state.try_receive(slot.as_mut_ptr()) })?;
        wake(sender);
        Some(unsafe { slot.assume_init() })
    }

    fn receive(&self, deadline: u64) -> Option<T> {
        if let Some(value) = self.try_receive() {
            return Some(value);
        }
        let mut slot = MaybeUninit::uninit();
        // All accesses go through the pointer that others get.
        let pointer: *mut T = slot.as_mut_ptr();
        let waiter = Waiter::new(pointer.cast());
        let received = self.state.with(|state| unsafe {
            let received = state.try_receive(pointer);
            if received.is_none() {
                state.receivers.push(&waiter);
            }
            received
        });
        match received {
            Some(sender) => wake(sender),
            None if waiter.wait(deadline) => {}
            None if self.state.with(|state| state.receivers.remove(&waiter)) => return None,
            None => {}
        }
        Some(unsafe { pointer.read() })
    }
}

impl<T> Drop for Channel<T> {
    fn drop(&mut self) {
        while let Some(value) = self.try_receive() {
            drop(value);
        }
    }
}

pub struct Sender<T>(Arc<Channel<T>>);

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Send> Sender<T> {
    /// Waits while the channel is full, even without a receiver.
    pub fn send(&self, value: T) {
        if self.0.send(value, u64::MAX).is_err() {
            unreachable!();
        }
    }

    pub fn try_send(&self, value: T) -> Result<(), T> {
        self.0.try_send(value)
    }

    /// Returns the value after `timeout`.
    pub fn send_timeout(&self, value: T, timeout: Duration) -> Result<(), T> {
        self.0.send(value, deadline(timeout))
    }
}

pub struct Receiver<T>(Arc<Channel<T>>);

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Send> Receiver<T> {
    /// Waits while the channel is empty, even without a sender.
    pub fn recv(&self) -> T {
        match self.0.receive(u64::MAX) {
            Some(value) => value,
            None => unreachable!(),
        }
    }

    pub fn try_recv(&self) -> Option<T> {
        self.0.try_receive()
    }

    /// Returns `None` after `timeout`.
    pub fn recv_timeout(&self, timeout: Duration) -> Option<T> {
        self.0.receive(deadline(timeout))
    }
}
