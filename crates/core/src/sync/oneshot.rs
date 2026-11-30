/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A channel for one value. Each side sees the other go.
 */

use alloc::sync::Arc;
use core::future::Future;
use core::mem;
use core::pin::Pin;
use core::task::{Context, Poll};

use super::Spinlock;
use super::queue::{Wake, wake};
use crate::thread;

/// Panics if memory runs out.
pub fn channel<T: Send>() -> (Sender<T>, Receiver<T>) {
    let shot = Arc::new(Spinlock::new(State { value: None, waiter: None, sender: true, receiver: true }));
    (Sender(shot.clone()), Receiver(shot))
}

struct State<T> {
    value: Option<T>,
    waiter: Option<Wake>,
    sender: bool,
    receiver: bool,
}

type Shot<T> = Arc<Spinlock<State<T>>>;

/// The sender went without sending.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Closed;

pub struct Sender<T>(Shot<T>);

impl<T: Send> Sender<T> {
    /// From any context. Returns the value if the receiver has gone.
    pub fn send(self, value: T) -> Result<(), T> {
        let waiter = self.0.with(|state| {
            if !state.receiver {
                return Err(value);
            }
            state.value = Some(value);
            Ok(state.waiter.take())
        })?;
        wake(waiter);
        Ok(())
    }

    /// Whether the receiver has gone.
    pub fn is_closed(&self) -> bool {
        self.0.with(|state| !state.receiver)
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        wake(self.0.with(|state| {
            state.sender = false;
            state.waiter.take()
        }));
    }
}

/// A future of the value.
pub struct Receiver<T>(Shot<T>);

impl<T: Send> Receiver<T> {
    /// Blocks the calling thread, and so every future of an executor it runs.
    pub fn recv(self) -> Result<T, Closed> {
        let me = thread::current_id();
        loop {
            if let Some(result) = self.take_or_wait(Wake::Thread(me)) {
                return result;
            }
            thread::wait_for_lock(u64::MAX);
        }
    }

    fn take_or_wait(&self, waiter: Wake) -> Option<Result<T, Closed>> {
        // What is replaced or not used is dropped outside the critical section.
        let mut waiter = Some(waiter);
        self.0.with(|state| match state.value.take() {
            Some(value) => Some(Ok(value)),
            None if !state.sender => Some(Err(Closed)),
            None => {
                mem::swap(&mut state.waiter, &mut waiter);
                None
            }
        })
    }
}

impl<T: Send> Future for Receiver<T> {
    type Output = Result<T, Closed>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<T, Closed>> {
        let waker = Wake::Waker(Some(cx.waker().clone()));
        self.take_or_wait(waker).map_or(Poll::Pending, Poll::Ready)
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let left = self.0.with(|state| {
            state.receiver = false;
            (state.value.take(), state.waiter.take())
        });
        drop(left);
    }
}
