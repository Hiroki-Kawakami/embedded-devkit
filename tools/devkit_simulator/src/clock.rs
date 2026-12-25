/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The time of the machine, and waiting for it.
 */

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

/// Waits until it is woken.
pub const FOREVER: u64 = u64::MAX;

const NOT_PAUSED: u64 = u64::MAX;

#[derive(Default)]
struct Party {
    /// `None` while it has something to do. Only kept if time is to be skipped.
    until: Option<u64>,
    /// `None` until it is attached.
    thread: Option<Thread>,
}

pub struct Clock {
    start: Instant,
    skip_idle: bool,
    /// In nanoseconds, wrapping: less than 0 if it was paused for longer.
    skipped: AtomicU64,
    /// The time while it is paused, or `NOT_PAUSED`.
    paused: AtomicU64,
    is_over: AtomicBool,
    /// Of each `Waiter`, by its id, or `None` for the next one. Locked last.
    parties: Mutex<Vec<Option<Party>>>,
}

impl Clock {
    /// With `skip_idle`, time goes on to when the next `Waiter` waits for, once
    /// all of them wait. Else it is real time.
    pub fn new(skip_idle: bool) -> Self {
        Self {
            start: Instant::now(),
            skip_idle,
            skipped: AtomicU64::new(0),
            paused: AtomicU64::new(NOT_PAUSED),
            is_over: AtomicBool::new(false),
            parties: Mutex::default(),
        }
    }

    /// The machine has ended, and nothing is to wait for its time any more.
    pub fn end(&self) {
        self.is_over.store(true, Ordering::Release);
        self.wake_all();
    }

    /// Stops the time. No hart may run, as time could go back a little for it.
    pub fn pause(&self) {
        self.paused.store(self.nanoseconds(), Ordering::Release);
    }

    pub fn resume(&self) {
        let paused = self.paused.load(Ordering::Acquire);
        if paused != NOT_PAUSED {
            self.skipped.store(paused.wrapping_sub(self.elapsed()), Ordering::Release);
            self.paused.store(NOT_PAUSED, Ordering::Release);
            self.wake_all();
        }
    }

    fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Acquire) != NOT_PAUSED
    }

    fn wake_all(&self) {
        self.parties.lock().unwrap().iter().flatten().filter_map(|p| p.thread.as_ref()).for_each(Thread::unpark);
    }

    pub fn is_over(&self) -> bool {
        self.is_over.load(Ordering::Acquire)
    }

    /// Microseconds since the machine started.
    pub fn now(&self) -> u64 {
        self.nanoseconds() / 1000
    }

    pub fn nanoseconds(&self) -> u64 {
        match self.paused.load(Ordering::Acquire) {
            NOT_PAUSED => self.elapsed().wrapping_add(self.skipped.load(Ordering::Acquire)),
            paused => paused,
        }
    }

    fn elapsed(&self) -> u64 {
        self.start.elapsed().as_nanos() as u64
    }

    fn skip(&self, parties: &mut [Option<Party>]) {
        // `None`, of one that is busy, is less than any time.
        let Some(Some(next)) = parties.iter().flatten().map(|p| p.until).min() else { return };
        // Neither for `FOREVER` nor for what the clock cannot count to.
        let Some(end) = next.checked_mul(1000) else { return };
        let left = end.saturating_sub(self.nanoseconds());
        self.skipped.fetch_add(left, Ordering::AcqRel);
        for party in parties.iter_mut().flatten().filter(|p| p.until == Some(next)) {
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

/// A thread of the machine, or one that acts on it, that does something until
/// it waits for a time or for others. Whoever gives it something to do calls
/// `wake` after that, and before waiting itself, so that no time is skipped in
/// between.
pub struct Waiter {
    clock: Arc<Clock>,
    id: usize,
    thread: OnceLock<Thread>,
}

impl Waiter {
    /// Has something to do until its first wait.
    pub fn new(clock: Arc<Clock>) -> Self {
        let mut parties = clock.parties.lock().unwrap();
        let id = parties.iter().position(Option::is_none).unwrap_or(parties.len());
        if id == parties.len() {
            parties.push(None);
        }
        parties[id] = Some(Party::default());
        drop(parties);
        Self { clock, id, thread: OnceLock::new() }
    }

    pub fn clock(&self) -> &Arc<Clock> {
        &self.clock
    }

    /// Of the calling thread, which is the only one to wait. `wake` has no
    /// effect before.
    pub fn attach(&self) {
        self.thread.get_or_init(|| {
            let thread = thread::current();
            self.change(|party| party.thread = Some(thread.clone()));
            thread
        });
    }

    /// Waits for `wake` or `until`, or for nothing at times. `state` is what
    /// others change before they call `wake`.
    pub fn wait<T>(&self, state: MutexGuard<T>, until: u64) {
        self.attach();
        self.begin(until, || false);
        drop(state);
        self.park(until);
    }

    /// As `wait`, but does not wait if `ready`, which is what others change
    /// before they call `wake`.
    pub fn wait_unless(&self, ready: impl Fn() -> bool, until: u64) {
        self.attach();
        if !self.begin(until, ready) {
            self.park(until);
        }
    }

    pub fn wake(&self) {
        self.set_busy();
        if let Some(thread) = self.thread.get() {
            thread.unpark();
        }
    }

    fn begin(&self, until: u64, ready: impl Fn() -> bool) -> bool {
        if !self.clock.skip_idle {
            return ready();
        }
        let mut parties = self.clock.parties.lock().unwrap();
        // With the lock, so that a `wake` after this comes after the below.
        if ready() {
            return true;
        }
        parties[self.id].as_mut().unwrap().until = Some(until);
        self.clock.skip(&mut parties);
        false
    }

    fn park(&self, until: u64) {
        // `resume` wakes it.
        if until == FOREVER || self.clock.is_paused() {
            thread::park();
        } else {
            thread::park_timeout(Duration::from_micros(until.saturating_sub(self.clock.now())));
        }
        self.set_busy();
    }

    fn set_busy(&self) {
        if self.clock.skip_idle {
            self.change(|party| party.until = None);
        }
    }

    fn change(&self, change: impl FnOnce(&mut Party)) {
        change(self.clock.parties.lock().unwrap()[self.id].as_mut().unwrap());
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        let mut parties = self.clock.parties.lock().unwrap();
        parties[self.id] = None;
        if self.clock.skip_idle {
            // It may have been the only one that was busy.
            self.clock.skip(&mut parties);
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
                waiter.wait_unless(|| over.load(Ordering::Acquire), FOREVER);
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
        waiter.wait_unless(|| true, FOREVER);
    }

    #[test]
    fn time_is_skipped_once_a_busy_waiter_is_gone() {
        let clock = Arc::new(Clock::new(true));
        let [sleeper, busy] = [(); 2].map(|()| Waiter::new(clock.clone()));
        thread::scope(|scope| {
            let sleep = scope.spawn(|| wait_for(&sleeper, HOUR));
            thread::sleep(Duration::from_millis(20));
            assert!(clock.now() < HOUR);
            drop(busy);
            assert!(sleep.join().unwrap() >= HOUR);
        });
        assert_eq!(Waiter::new(clock).id, 1);
    }

    #[test]
    fn nobody_waits_for_less_while_it_is_paused() {
        let clock = Arc::new(Clock::new(false));
        let waiter = Waiter::new(clock.clone());
        clock.pause();
        let paused = clock.nanoseconds();
        thread::scope(|scope| {
            let wait = scope.spawn(|| wait_for(&waiter, paused / 1000 + 20_000));
            thread::sleep(Duration::from_millis(40));
            assert!(!wait.is_finished());
            assert_eq!(clock.nanoseconds(), paused);
            clock.resume();
            wait.join().unwrap();
        });
        assert!(clock.start.elapsed() >= Duration::from_millis(60));
    }

    #[test]
    fn the_end_of_the_machine_ends_waiting() {
        for skip_idle in [false, true] {
            let clock = Arc::new(Clock::new(skip_idle));
            let [waiter, _busy] = [(); 2].map(|()| Waiter::new(clock.clone()));
            thread::scope(|scope| {
                scope.spawn(|| {
                    while !clock.is_over() {
                        waiter.wait_unless(|| clock.is_over(), HOUR);
                    }
                });
                thread::sleep(Duration::from_millis(5));
                clock.end();
            });
        }
    }
}
