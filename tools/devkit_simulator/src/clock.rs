/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The time of the machine, and waiting for it.
 */

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

/// Waits until it is woken.
pub const FOREVER: u64 = u64::MAX;

#[derive(Default)]
struct Party {
    /// `None` while it has something to do.
    until: Option<u64>,
    thread: Option<Thread>,
}

pub struct Clock {
    start: Instant,
    /// In nanoseconds.
    skipped: AtomicU64,
    /// Every `Waiter`, if time is to be skipped. Locked last.
    parties: Option<Mutex<Vec<Party>>>,
}

impl Clock {
    /// With `skip_idle`, time goes on to when the next `Waiter` waits for, once
    /// all of them wait. Else it is real time.
    pub fn new(skip_idle: bool) -> Self {
        Self { start: Instant::now(), skipped: AtomicU64::new(0), parties: skip_idle.then(Mutex::default) }
    }

    /// Microseconds since the machine started.
    pub fn now(&self) -> u64 {
        self.nanoseconds() / 1000
    }

    pub fn nanoseconds(&self) -> u64 {
        self.start.elapsed().as_nanos() as u64 + self.skipped.load(Ordering::Acquire)
    }

    fn skip(&self, parties: &mut [Party]) {
        // `None`, of one that is busy, is less than any time.
        let Some(Some(next)) = parties.iter().map(|p| p.until).min() else { return };
        // Neither for `FOREVER` nor for what the clock cannot count to.
        let Some(end) = next.checked_mul(1000) else { return };
        let left = end.saturating_sub(self.nanoseconds());
        self.skipped.fetch_add(left, Ordering::AcqRel);
        for party in parties.iter_mut().filter(|p| p.until == Some(next)) {
            party.until = None;
            party.thread.iter().for_each(Thread::unpark);
        }
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new(false)
    }
}

/// A thread of the machine that does something until it waits for a time or
/// for others. Whoever gives it something to do calls `wake` after that, and
/// before waiting itself, so that no time is skipped in between.
pub struct Waiter {
    clock: Arc<Clock>,
    id: usize,
    thread: OnceLock<Thread>,
}

impl Waiter {
    /// Has something to do until its first wait.
    pub fn new(clock: Arc<Clock>) -> Self {
        let id = clock.parties.as_ref().map_or(0, |parties| {
            let mut parties = parties.lock().unwrap();
            parties.push(Party::default());
            parties.len() - 1
        });
        Self { clock, id, thread: OnceLock::new() }
    }

    /// Of the calling thread, which is the only one to wait. `wake` has no
    /// effect before.
    pub fn attach(&self) {
        self.thread.get_or_init(thread::current);
    }

    /// Waits for `wake` or `until`, or for nothing at times. `state` is what
    /// others change before they call `wake`.
    pub fn wait<T>(&self, state: MutexGuard<T>, until: u64) {
        self.attach();
        self.begin(until, || false);
        drop(state);
        self.park(until);
    }

    /// As `wait`, for `wake` alone. Does not wait if `ready`, which is what
    /// others change before they call `wake`.
    pub fn wait_unless(&self, ready: impl Fn() -> bool) {
        self.attach();
        if !self.begin(FOREVER, ready) {
            self.park(FOREVER);
        }
    }

    pub fn wake(&self) {
        self.set_busy();
        if let Some(thread) = self.thread.get() {
            thread.unpark();
        }
    }

    fn begin(&self, until: u64, ready: impl Fn() -> bool) -> bool {
        let Some(parties) = &self.clock.parties else { return ready() };
        let mut parties = parties.lock().unwrap();
        // With the lock, so that a `wake` after this comes after the below.
        if ready() {
            return true;
        }
        parties[self.id] = Party { until: Some(until), thread: self.thread.get().cloned() };
        self.clock.skip(&mut parties);
        false
    }

    fn park(&self, until: u64) {
        if until == FOREVER {
            thread::park();
        } else {
            thread::park_timeout(Duration::from_micros(until.saturating_sub(self.clock.now())));
        }
        self.set_busy();
    }

    fn set_busy(&self) {
        if let Some(parties) = &self.clock.parties {
            parties.lock().unwrap()[self.id].until = None;
        }
    }
}

impl Default for Waiter {
    fn default() -> Self {
        Self::new(Arc::default())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use super::*;

    const HOUR: u64 = 3_600_000_000;

    /// Returns when it was over.
    fn wait_for(waiter: &Waiter, until: u64) -> u64 {
        let state = Mutex::new(());
        while waiter.clock.now() < until {
            waiter.wait(state.lock().unwrap(), until);
        }
        waiter.clock.now()
    }

    #[test]
    fn time_goes_on_to_the_next_that_is_waited_for() {
        let clock = Arc::new(Clock::new(true));
        let [a, b, forever] = [(); 3].map(|()| Waiter::new(clock.clone()));
        let order = Mutex::new(Vec::new());
        let over = AtomicBool::new(false);
        let run = |waiter: &Waiter, hours: &[u64]| {
            for &hour in hours {
                let end = wait_for(waiter, hour * HOUR);
                assert!((hour * HOUR..(hour + 1) * HOUR).contains(&end));
                order.lock().unwrap().push(hour);
            }
            while !over.load(Ordering::Acquire) {
                waiter.wait_unless(|| over.load(Ordering::Acquire));
            }
        };
        thread::scope(|scope| {
            scope.spawn(|| run(&a, &[1, 4, 5]));
            scope.spawn(|| run(&b, &[2, 3, 6]));
            scope.spawn(|| run(&forever, &[]));
            while order.lock().unwrap().len() < 6 {
                thread::yield_now();
            }
            over.store(true, Ordering::Release);
            [&a, &b, &forever].into_iter().for_each(Waiter::wake);
        });
        assert_eq!(*order.lock().unwrap(), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn no_time_is_skipped_while_one_is_busy() {
        let clock = Arc::new(Clock::new(true));
        let [sleeper, worker] = [(); 2].map(|()| Waiter::new(clock.clone()));
        let work = Mutex::new(0);
        thread::scope(|scope| {
            scope.spawn(|| {
                for _ in 0..1000 {
                    *work.lock().unwrap() += 1;
                    worker.wake();
                    wait_for(&sleeper, clock.now() + HOUR);
                    assert_eq!(*work.lock().unwrap(), 0);
                }
                *work.lock().unwrap() = -1;
                worker.wake();
            });
            loop {
                let state = work.lock().unwrap();
                match *state {
                    0 => worker.wait(state, FOREVER),
                    -1 => break,
                    _ => {
                        drop(state);
                        thread::yield_now();
                        *work.lock().unwrap() = 0;
                    }
                }
            }
        });
        assert!(clock.now() > 1000 * HOUR);
    }

    #[test]
    fn real_time_is_not_skipped() {
        let waiter = Waiter::default();
        assert!(wait_for(&waiter, 20_000) >= 20_000);
        assert!(waiter.clock.start.elapsed() >= Duration::from_millis(20));
        waiter.wait_unless(|| true);
    }
}
