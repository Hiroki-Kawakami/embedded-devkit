/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use core::future::Future;
use core::mem::MaybeUninit;
use core::pin::Pin;
use core::task::{Context, Poll};

use super::Spinlock;
use super::queue::{Acquire, Gate, Outcome, Rights, Wake, acquire, wake};
use crate::time::{Duration, deadline};

/// Makes a channel that holds up to `capacity` values. They are moved in the
/// critical section, so keep `T` small. Panics if `capacity` is 0, or memory
/// runs out.
///
/// Threads and futures send and receive in the order of their priorities. What
/// does not wait may be called from any context.
pub fn channel<T: Send>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    assert!(capacity > 0, "channel capacity must be at least 1");
    let state = State {
        ring: Ring { values: Box::new_uninit_slice(capacity), first: 0, len: 0 },
        values: Rights::new(0),
        spaces: Rights::new(capacity as u32),
        senders: 1,
        receivers: 1,
    };
    let channel = Arc::new(Channel { state: Spinlock::new(state) });
    (Sender(channel.clone()), Receiver(channel))
}

struct Channel<T> {
    state: Spinlock<State<T>>,
}

struct State<T> {
    ring: Ring<T>,
    /// To take a value out of the ring. Each belongs to one, but not to a
    /// particular one.
    values: Rights,
    /// To put a value into the ring.
    spaces: Rights,
    senders: u32,
    receivers: u32,
}

struct Ring<T> {
    values: Box<[MaybeUninit<T>]>,
    first: usize,
    len: usize,
}

impl<T> Ring<T> {
    /// Panics if it is full.
    fn push(&mut self, value: T) {
        assert!(self.len < self.values.len());
        let mut last = self.first + self.len;
        if last >= self.values.len() {
            last -= self.values.len();
        }
        self.values[last].write(value);
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        let first = self.first;
        self.first = if first + 1 == self.values.len() { 0 } else { first + 1 };
        Some(unsafe { self.values[first].assume_init_read() })
    }
}

/// Threads that wait get and give their values directly. They would have to
/// run before anything else could be sent or received, if they only got a
/// right as futures do.
impl<T> State<T> {
    /// Gives a value to the first receiver if that is a thread, which takes no
    /// space. It gets the oldest one, as futures may have a right to others.
    fn hand_over(&mut self, value: T) -> Result<Option<Wake>, T> {
        let Some(slot) = self.values.first_data() else { return Err(value) };
        let oldest = match self.ring.pop() {
            Some(oldest) => {
                self.ring.push(value);
                oldest
            }
            None => value,
        };
        unsafe { slot.cast::<T>().write(oldest) };
        Ok(self.values.done())
    }

    fn try_send(&mut self, mut value: T) -> Result<Option<Wake>, T> {
        if self.receivers == 0 {
            return Err(value);
        }
        if !self.spaces.is_waited_for() {
            match self.hand_over(value) {
                Ok(receiver) => return Ok(receiver),
                Err(back) => value = back,
            }
        }
        if !self.spaces.take() {
            return Err(value);
        }
        self.ring.push(value);
        Ok(self.values.put())
    }

    /// With a right of `spaces`. Returns the value without a receiver, and
    /// otherwise the receiver and the sender to wake.
    fn finish_send(&mut self, value: T) -> Result<(Option<Wake>, Option<Wake>), T> {
        if self.receivers == 0 {
            return Err(value);
        }
        match self.hand_over(value) {
            Ok(receiver) => Ok((receiver, self.spaces.put())),
            Err(value) => {
                self.ring.push(value);
                Ok((self.values.put(), None))
            }
        }
    }

    /// With a right of `values`.
    fn pop(&mut self) -> Received<T> {
        let value = self.ring.pop();
        let sender = match self.spaces.first_data() {
            // With a receiver waiting, this could go on from one to the next,
            // for as long as the critical section must not take.
            Some(data) if !self.values.is_waited_for() => {
                self.ring.push(unsafe { data.cast::<T>().read() });
                self.values.put();
                self.spaces.done()
            }
            _ => self.spaces.put(),
        };
        Received { value, sender, finished: self.finished() }
    }

    /// Nothing is left to receive, and nothing will be. Values that others
    /// have a right to count, as they may give it back.
    fn finished(&self) -> bool {
        self.senders == 0 && self.ring.len == 0
    }
}

struct Received<T> {
    value: Option<T>,
    sender: Option<Wake>,
    finished: bool,
}

impl<T> Channel<T> {
    fn try_send(&self, value: T) -> Result<(), T> {
        wake(self.state.with(|state| state.try_send(value))?);
        Ok(())
    }

    /// With a right of `spaces`.
    fn finish_send(&self, value: T) -> Result<(), T> {
        let (receiver, sender) = self.state.with(|state| state.finish_send(value))?;
        wake(receiver);
        wake(sender);
        Ok(())
    }

    fn send(&self, value: T, deadline: u64) -> Result<(), T> {
        let Err(value) = self.try_send(value) else { return Ok(()) };
        let mut value = MaybeUninit::new(value);
        // All accesses go through the pointer that others get.
        let pointer = value.as_mut_ptr();
        let outcome = acquire(&Spaces(self), pointer.cast(), deadline);
        if outcome == Some(Outcome::Done) {
            return Ok(());
        }
        let value = unsafe { pointer.read() };
        if outcome == Some(Outcome::Granted) { self.finish_send(value) } else { Err(value) }
    }

    fn try_receive(&self) -> Option<T> {
        let received = self.state.with(|state| state.values.take().then(|| state.pop()))?;
        self.received(received)
    }

    /// With a right of `values`.
    fn finish_receive(&self) -> Option<T> {
        let received = self.state.with(State::pop);
        self.received(received)
    }

    fn received(&self, Received { value, sender, finished }: Received<T>) -> Option<T> {
        wake(sender);
        if finished {
            self.refuse_receivers();
        }
        value
    }

    fn receive(&self, deadline: u64) -> Option<T> {
        if let Some(value) = self.try_receive() {
            return Some(value);
        }
        let mut slot = MaybeUninit::uninit();
        let pointer: *mut T = slot.as_mut_ptr();
        match acquire(&Values(self), pointer.cast(), deadline) {
            Some(Outcome::Done) => Some(unsafe { pointer.read() }),
            Some(Outcome::Granted) => self.finish_receive(),
            _ => None,
        }
    }

    // One at a time, to keep the critical section short. Nothing begins to
    // wait any more.
    fn refuse_receivers(&self) {
        while let Some(receiver) = self.state.with(|state| state.values.refuse()) {
            receiver.wake();
        }
    }

    fn drop_sender(&self) {
        let finished = self.state.with(|state| {
            state.senders -= 1;
            state.finished()
        });
        if finished {
            self.refuse_receivers();
        }
    }

    fn drop_receiver(&self) {
        let last = self.state.with(|state| {
            state.receivers -= 1;
            state.receivers == 0
        });
        if last {
            while let Some(sender) = self.state.with(|state| state.spaces.refuse()) {
                sender.wake();
            }
            while let Some(value) = self.state.with(|state| state.ring.pop()) {
                drop(value);
            }
        }
    }
}

struct Values<'a, T>(&'a Channel<T>);

impl<T> Gate for Values<'_, T> {
    fn with<R>(&self, f: impl FnOnce(&mut Rights, bool) -> R) -> R {
        self.0.state.with(|state| {
            let finished = state.finished();
            f(&mut state.values, finished)
        })
    }

    fn give_back(&self) {
        wake(self.with(|values, _| values.put()));
    }
}

struct Spaces<'a, T>(&'a Channel<T>);

impl<T> Gate for Spaces<'_, T> {
    fn with<R>(&self, f: impl FnOnce(&mut Rights, bool) -> R) -> R {
        self.0.state.with(|state| f(&mut state.spaces, state.receivers == 0))
    }

    fn give_back(&self) {
        wake(self.with(|spaces, _| spaces.put()));
    }
}

pub struct Sender<T>(Arc<Channel<T>>);

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.0.state.with(|state| state.senders += 1);
        Self(self.0.clone())
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.0.drop_sender();
    }
}

/// What sends returns the value if there is no receiver left. Those that were
/// sent but not received are dropped with the last one.
impl<T: Send> Sender<T> {
    /// Blocks the calling thread while the channel is full.
    pub fn send(&self, value: T) -> Result<(), T> {
        self.0.send(value, u64::MAX)
    }

    /// Also returns the value if the channel is full.
    pub fn try_send(&self, value: T) -> Result<(), T> {
        self.0.try_send(value)
    }

    /// Also returns the value after `timeout`.
    pub fn send_timeout(&self, value: T, timeout: Duration) -> Result<(), T> {
        self.0.send(value, deadline(timeout))
    }

    /// The value is dropped with the future, unless it was sent.
    pub fn send_async(&self, value: T) -> ChannelSend<'_, T> {
        ChannelSend { acquire: Acquire::new(Spaces(&self.0)), value: Some(value) }
    }

    /// Whether there is no receiver left.
    pub fn is_closed(&self) -> bool {
        self.0.state.with(|state| state.receivers == 0)
    }
}

pub struct Receiver<T>(Arc<Channel<T>>);

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        self.0.state.with(|state| state.receivers += 1);
        Self(self.0.clone())
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.0.drop_receiver();
    }
}

impl<T: Send> Receiver<T> {
    /// Blocks the calling thread while the channel is empty. Returns `None`
    /// once it is closed.
    pub fn recv(&self) -> Option<T> {
        self.0.receive(u64::MAX)
    }

    /// `None` if the channel is empty or closed.
    pub fn try_recv(&self) -> Option<T> {
        self.0.try_receive()
    }

    /// Returns `None` after `timeout`, or once the channel is closed.
    pub fn recv_timeout(&self, timeout: Duration) -> Option<T> {
        self.0.receive(deadline(timeout))
    }

    /// As `recv`. No value is lost if the future is dropped.
    pub fn recv_async(&self) -> ChannelRecv<'_, T> {
        ChannelRecv(Acquire::new(Values(&self.0)))
    }

    /// Whether there is no sender left, and all values were received.
    pub fn is_closed(&self) -> bool {
        self.0.state.with(|state| state.finished())
    }
}

pub struct ChannelSend<'a, T> {
    acquire: Acquire<Spaces<'a, T>>,
    value: Option<T>,
}

impl<T: Send> Future for ChannelSend<'_, T> {
    type Output = Result<(), T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), T>> {
        let this = unsafe { self.get_unchecked_mut() };
        let channel = this.acquire.gate().0;
        let mut value = this.value.take().expect("polled after completion");
        if this.acquire.is_idle() {
            match channel.try_send(value) {
                Ok(()) => return Poll::Ready(Ok(())),
                Err(back) => value = back,
            }
        }
        match unsafe { Pin::new_unchecked(&mut this.acquire) }.poll_acquire(cx) {
            Poll::Ready(true) => Poll::Ready(channel.finish_send(value)),
            Poll::Ready(false) => Poll::Ready(Err(value)),
            Poll::Pending => {
                this.value = Some(value);
                Poll::Pending
            }
        }
    }
}

pub struct ChannelRecv<'a, T>(Acquire<Values<'a, T>>);

impl<T: Send> Future for ChannelRecv<'_, T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let acquire = unsafe { self.map_unchecked_mut(|this| &mut this.0) };
        let channel = acquire.gate().0;
        if acquire.is_idle()
            && let Some(value) = channel.try_receive()
        {
            return Poll::Ready(Some(value));
        }
        acquire.poll_acquire(cx).map(|granted| if granted { channel.finish_receive() } else { None })
    }
}
