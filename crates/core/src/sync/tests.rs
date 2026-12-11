/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

use super::raw::RawLock;
use super::{
    LazyLock, Mutex, OnceLock, RwLock, Semaphore, Signal, Spinlock, channel, critical, critical_within, oneshot,
};
use crate::heap::tests::Random;
use crate::thread::{ThreadId, current_id, priority_of, set_priority};

fn wait_for_waiters(raw: &RawLock, n: usize) {
    while raw.waiters() != n {
        thread::sleep(Duration::from_micros(100));
    }
}

struct Count(AtomicUsize, Thread);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
        self.1.unpark();
    }
}

fn counter() -> (Arc<Count>, Waker) {
    let count = Arc::new(Count(AtomicUsize::new(0), thread::current()));
    (count.clone(), Waker::from(count))
}

fn block_on<F: Future>(future: F) -> F::Output {
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
            return v;
        }
        thread::park();
    }
}

#[test]
fn critical_within_gives_up_while_another_thread_is_in_one() {
    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let holder = thread::spawn(move || {
        critical(|| {
            entered_tx.send(()).unwrap();
            release_rx.recv().unwrap();
        })
    });
    entered_rx.recv().unwrap();
    let lock = Spinlock::new(5);
    assert_eq!(critical_within(Duration::from_millis(20), || 1), None);
    assert_eq!(lock.try_with_within(Duration::from_millis(20), |v| *v), None);
    release_tx.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(critical_within(Duration::from_millis(20), || 1), Some(1));
    assert_eq!(lock.try_with_within(Duration::from_millis(20), |v| *v), Some(5));
}

#[test]
fn mutex_excludes_threads() {
    static M: Mutex<u64> = Mutex::new(0);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            thread::spawn(|| {
                for _ in 0..20_000 {
                    *M.lock() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(*M.lock(), 80_000);
}

#[test]
fn mutex_excludes_threads_and_futures() {
    let m = Arc::new(Mutex::new(0u64));
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let m = m.clone();
            thread::spawn(move || {
                for _ in 0..10_000 {
                    if i % 2 == 0 {
                        *m.lock() += 1;
                    } else {
                        *block_on(m.lock_async()) += 1;
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(Arc::try_unwrap(m).ok().unwrap().into_inner(), 40_000);
}

#[test]
fn try_lock_get_mut_and_default() {
    let mut m = Mutex::<u32>::default();
    let guard = m.try_lock().unwrap();
    assert!(m.try_lock().is_none());
    drop(guard);
    *m.get_mut() = 3;
    assert_eq!(*m.try_lock().unwrap(), 3);
}

#[test]
fn guard_unlocks_from_another_thread() {
    let m = Arc::new(Mutex::new(1));
    let guard = m.lock();
    thread::scope(|s| {
        s.spawn(move || drop(guard));
    });
    assert!(m.try_lock().is_some());
}

#[test]
fn waiters_wake_in_priority_order() {
    let m = Arc::new(Mutex::new(Vec::new()));
    let guard = m.lock();
    let handles: Vec<_> = [1, 3, 2]
        .into_iter()
        .enumerate()
        .map(|(i, priority)| {
            let shared = m.clone();
            let h = thread::spawn(move || {
                set_priority(current_id(), priority);
                shared.lock().push(priority);
            });
            wait_for_waiters(&m.raw, i + 1);
            h
        })
        .collect();
    drop(guard);
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(*m.lock(), [3, 2, 1]);
}

#[test]
fn long_waiter_gets_the_lock_handed_over() {
    let m = Arc::new(Mutex::new(()));
    let guard = m.lock();
    let (_, release, h) = lock_on_thread(&m, 0);
    wait_for_waiters(&m.raw, 1);
    thread::sleep(Duration::from_millis(3));
    drop(guard);
    assert!(m.try_lock().is_none());
    release.give();
    h.join().unwrap();
    assert!(m.try_lock().is_some());
}

#[test]
fn async_lock_waits_and_wakes() {
    let m = Mutex::new(5);
    let (count, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let guard = m.lock();
    let mut lock = pin!(m.lock_async());
    assert!(lock.as_mut().poll(&mut cx).is_pending());
    assert!(lock.as_mut().poll(&mut cx).is_pending());
    drop(guard);
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    let Poll::Ready(guard) = lock.as_mut().poll(&mut cx) else { panic!("not ready") };
    assert_eq!(*guard, 5);
}

#[test]
fn dropped_lock_future_passes_the_lock_on() {
    let m = Mutex::new(0);
    let (first_count, first) = counter();
    let (second_count, second) = counter();
    let guard = m.lock();
    let mut a = Box::pin(m.lock_async());
    let mut b = Box::pin(m.lock_async());
    assert!(a.as_mut().poll(&mut Context::from_waker(&first)).is_pending());
    assert!(b.as_mut().poll(&mut Context::from_waker(&second)).is_pending());
    thread::sleep(Duration::from_millis(3));
    drop(guard);
    assert_eq!(first_count.0.load(Ordering::SeqCst), 1);
    drop(a);
    assert_eq!(second_count.0.load(Ordering::SeqCst), 1);
    assert!(b.as_mut().poll(&mut Context::from_waker(&second)).is_ready());
}

#[test]
fn queued_future_dropped_leaves_the_queue() {
    let m = Mutex::new(0);
    let (_, waker) = counter();
    let guard = m.lock();
    let mut a = Box::pin(m.lock_async());
    assert!(a.as_mut().poll(&mut Context::from_waker(&waker)).is_pending());
    assert_eq!(m.raw.waiters(), 1);
    drop(a);
    assert_eq!(m.raw.waiters(), 0);
    drop(guard);
    assert!(m.try_lock().is_some());
}

#[test]
fn readers_share_and_writers_exclude() {
    let l = Arc::new(RwLock::new(0u64));
    let r1 = l.read();
    let r2 = l.try_read().unwrap();
    assert!(l.try_write().is_none());
    drop((r1, r2));
    let handles: Vec<_> = (0..4)
        .map(|i| {
            let l = l.clone();
            thread::spawn(move || {
                for _ in 0..10_000 {
                    if i == 0 {
                        let mut w = l.write();
                        *w += 1;
                        *w += 1;
                    } else if i == 1 {
                        let mut w = block_on(l.write_async());
                        *w += 2;
                    } else {
                        let r = if i == 2 { l.read() } else { block_on(l.read_async()) };
                        assert_eq!(*r % 2, 0);
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(*l.read(), 40_000);
}

#[test]
fn waiting_writer_keeps_new_readers_out() {
    let l = Arc::new(RwLock::new(0));
    let reader = l.read();
    let h = {
        let l = l.clone();
        thread::spawn(move || *l.write() = 1)
    };
    wait_for_waiters(&l.raw, 1);
    assert!(l.try_read().is_none());
    drop(reader);
    h.join().unwrap();
    assert_eq!(*l.read(), 1);
}

#[test]
fn writer_release_wakes_every_queued_reader() {
    let l = Arc::new(RwLock::new(0));
    let writer = l.write();
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let l = l.clone();
            thread::spawn(move || *l.read())
        })
        .collect();
    wait_for_waiters(&l.raw, 6);
    drop(writer);
    for h in handles {
        assert_eq!(h.join().unwrap(), 0);
    }
}

#[test]
fn owner_is_the_thread_that_has_the_lock() {
    let l = Arc::new(RwLock::new(()));
    assert_eq!(l.raw.owner(), None);
    let reader = l.read();
    assert_eq!(l.raw.owner(), None);
    drop(reader);
    let guard = l.write();
    assert_eq!(l.raw.owner(), Some(current_id()));

    // Queued, and handed the lock.
    let h = {
        let l = l.clone();
        thread::spawn(move || {
            let _guard = l.write();
            assert_eq!(l.raw.owner(), Some(current_id()));
        })
    };
    wait_for_waiters(&l.raw, 1);
    assert_eq!(l.raw.owner(), Some(current_id()));
    thread::sleep(Duration::from_millis(3));
    drop(guard);
    h.join().unwrap();
    assert_eq!(l.raw.owner(), None);
}

#[test]
fn future_handed_the_lock_owns_it_once_polled() {
    let m = Mutex::new(());
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let guard = m.lock();
    let mut lock = pin!(m.lock_async());
    assert!(lock.as_mut().poll(&mut cx).is_pending());
    thread::sleep(Duration::from_millis(3));
    drop(guard);
    assert_eq!(m.raw.owner(), Some(ThreadId::NONE));
    let Poll::Ready(guard) = lock.as_mut().poll(&mut cx) else { panic!("not ready") };
    assert_eq!(m.raw.owner(), Some(current_id()));
    drop(guard);
    assert_eq!(m.raw.owner(), None);
}

/// A thread of `priority` that locks `m`, and has it until `release` is given.
fn lock_on_thread(m: &Arc<Mutex<()>>, priority: u8) -> (ThreadId, Arc<Semaphore>, thread::JoinHandle<()>) {
    let release = Arc::new(Semaphore::new(0, 1));
    let (tx, rx) = std::sync::mpsc::channel();
    let handle = {
        let (m, release) = (m.clone(), release.clone());
        thread::spawn(move || {
            set_priority(current_id(), priority);
            tx.send(current_id()).unwrap();
            let guard = m.lock();
            release.take();
            drop(guard);
        })
    };
    (rx.recv().unwrap(), release, handle)
}

#[test]
fn owner_inherits_the_highest_priority_until_it_unlocks() {
    let m = Arc::new(Mutex::new(()));
    let me = current_id();
    set_priority(me, 2);
    let guard = m.lock();
    let mut waiters = Vec::new();
    for (n, (priority, inherited)) in [(1, 2), (5, 5), (4, 5), (9, 9)].into_iter().enumerate() {
        waiters.push(lock_on_thread(&m, priority));
        wait_for_waiters(&m.raw, n + 1);
        assert_eq!(priority_of(me), inherited);
    }
    set_priority(me, 7);
    assert_eq!(priority_of(me), 9);
    drop(guard);
    assert_eq!(priority_of(me), 7);
    waiters.iter().for_each(|w| assert!(w.1.give()));
    waiters.into_iter().for_each(|w| w.2.join().unwrap());
    assert!(m.try_lock().is_some());
}

#[test]
fn each_lock_gives_its_own_priority() {
    let (a, b) = (Arc::new(Mutex::new(())), Arc::new(RwLock::new(())));
    let me = current_id();
    let (guard_a, guard_b) = (a.lock(), b.write());
    let (_, release, on_a) = lock_on_thread(&a, 6);
    wait_for_waiters(&a.raw, 1);
    let on_b = {
        let b = b.clone();
        thread::spawn(move || {
            set_priority(current_id(), 8);
            drop(b.read());
        })
    };
    wait_for_waiters(&b.raw, 1);
    assert_eq!(priority_of(me), 8);
    drop(guard_b);
    assert_eq!(priority_of(me), 6);
    drop(guard_a);
    assert_eq!(priority_of(me), 0);
    release.give();
    on_a.join().unwrap();
    on_b.join().unwrap();
}

#[test]
fn priorities_are_inherited_along_chains() {
    let locks: Vec<_> = (0..4).map(|_| Arc::new(Mutex::new(()))).collect();
    let me = current_id();
    let first = locks[0].lock();
    // Each has one lock, and waits for the one before.
    let links: Vec<_> = (1..4)
        .map(|n| {
            let (before, own) = (locks[n - 1].clone(), locks[n].clone());
            let (tx, rx) = std::sync::mpsc::channel();
            let h = thread::spawn(move || {
                set_priority(current_id(), 1);
                let _own = own.lock();
                tx.send(current_id()).unwrap();
                drop(before.lock());
            });
            let id = rx.recv().unwrap();
            wait_for_waiters(&locks[n - 1].raw, 1);
            (id, h)
        })
        .collect();
    assert_eq!(priority_of(me), 1);
    let (last, release, handle) = lock_on_thread(&locks[3], 9);
    wait_for_waiters(&locks[3].raw, 1);
    assert_eq!(links.iter().map(|l| priority_of(l.0)).collect::<Vec<_>>(), [9, 9, 9]);
    assert_eq!(priority_of(me), 9);

    // A change while it waits goes the same way.
    set_priority(last, 4);
    assert_eq!((priority_of(links[1].0), priority_of(me)), (4, 4));
    set_priority(links[1].0, 6);
    assert_eq!((priority_of(links[2].0), priority_of(links[0].0), priority_of(me)), (4, 6, 6));

    drop(first);
    release.give();
    links.into_iter().for_each(|l| l.1.join().unwrap());
    handle.join().unwrap();
    assert_eq!(priority_of(me), 0);
}

#[test]
fn a_waiter_moves_up_as_its_priority_rises() {
    let m = Arc::new(Mutex::new(Vec::new()));
    let guard = m.lock();
    let mut ids = Vec::new();
    let handles: Vec<_> = (0..3)
        .map(|n| {
            let shared = m.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            let h = thread::spawn(move || {
                set_priority(current_id(), 3);
                tx.send(current_id()).unwrap();
                shared.lock().push(n);
            });
            ids.push(rx.recv().unwrap());
            wait_for_waiters(&m.raw, n + 1);
            h
        })
        .collect();
    set_priority(ids[2], 5);
    set_priority(ids[0], 1);
    assert_eq!(priority_of(current_id()), 5);
    thread::sleep(Duration::from_millis(3));
    drop(guard);
    handles.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(*m.lock(), [2, 1, 0]);
}

#[test]
fn a_future_that_waits_gives_its_priority() {
    let m = Arc::new(Mutex::new(()));
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let (owner, release, handle) = lock_on_thread(&m, 1);
    while m.raw.owner() != Some(owner) {
        thread::yield_now();
    }
    set_priority(current_id(), 7);
    let mut lock = Box::pin(m.lock_async());
    assert!(lock.as_mut().poll(&mut cx).is_pending());
    assert_eq!(priority_of(owner), 7);
    drop(lock);
    assert_eq!(priority_of(owner), 1);

    // Handed over, it inherits once it is polled.
    let mut lock = Box::pin(m.lock_async());
    assert!(lock.as_mut().poll(&mut cx).is_pending());
    let (waiter, release_waiter, waiting) = lock_on_thread(&m, 5);
    wait_for_waiters(&m.raw, 2);
    set_priority(current_id(), 2);
    thread::sleep(Duration::from_millis(3));
    release.give();
    handle.join().unwrap();
    assert_eq!((m.raw.owner(), priority_of(current_id())), (Some(ThreadId::NONE), 2));
    let Poll::Ready(guard) = lock.as_mut().poll(&mut cx) else { panic!("not ready") };
    assert_eq!(priority_of(current_id()), 5);
    drop(guard);
    assert_eq!(priority_of(current_id()), 2);
    release_waiter.give();
    waiting.join().unwrap();
    assert!(waiter != current_id());
}

#[test]
fn the_priority_is_given_back_after_waking() {
    struct Record(ThreadId, AtomicUsize);

    impl Wake for Record {
        fn wake(self: Arc<Self>) {
            self.1.store(priority_of(self.0) as usize, Ordering::SeqCst);
        }
    }

    for handed_over in [false, true] {
        let m = Mutex::new(());
        let me = current_id();
        let record = Arc::new(Record(me, AtomicUsize::new(0)));
        let waker = Waker::from(record.clone());
        let guard = m.lock();
        set_priority(me, 7);
        let mut lock = Box::pin(m.lock_async());
        assert!(lock.as_mut().poll(&mut Context::from_waker(&waker)).is_pending());
        set_priority(me, 1);
        assert_eq!(priority_of(me), 7);
        if handed_over {
            thread::sleep(Duration::from_millis(3));
        }
        drop(guard);
        assert_eq!((record.1.load(Ordering::SeqCst), priority_of(me)), (7, 1));
    }
}

#[test]
fn the_owner_may_end_before_the_lock_is_released() {
    let m = Arc::new(Mutex::new(()));
    let leaked: &'static Mutex<()> = unsafe { &*Arc::as_ptr(&m) };
    let (go, gone) = (Arc::new(Semaphore::new(0, 1)), std::sync::mpsc::channel());
    let owner = {
        let go = go.clone();
        thread::spawn(move || {
            gone.0.send(leaked.lock()).unwrap();
            go.take();
            current_id()
        })
    };
    let guard = gone.1.recv().unwrap();
    let (_, release, first) = lock_on_thread(&m, 4);
    wait_for_waiters(&m.raw, 1);
    let (_, release_second, second) = lock_on_thread(&m, 3);
    wait_for_waiters(&m.raw, 2);
    go.give();
    let owner = owner.join().unwrap();
    assert_eq!(m.raw.owner(), Some(owner));
    let (_, release_third, third) = lock_on_thread(&m, 6);
    wait_for_waiters(&m.raw, 3);
    drop(guard);
    [release, release_second, release_third].iter().for_each(|r| assert!(r.give()));
    [first, second, third].into_iter().for_each(|h| h.join().unwrap());
    assert!(m.try_lock().is_some());
}

#[test]
fn every_priority_is_given_back() {
    let locks: Arc<Vec<Mutex<u32>>> = Arc::new((0..4).map(|_| Mutex::new(0)).collect());
    let rw: Arc<RwLock<u32>> = Arc::new(RwLock::new(0));
    let handles: Vec<_> = (1..7)
        .map(|seed| {
            let (locks, rw) = (locks.clone(), rw.clone());
            thread::spawn(move || {
                let mut random = Random(seed);
                for _ in 0..1500 {
                    let base = random.below(30) as u8;
                    set_priority(current_id(), base);
                    // In order, so that there is no deadlock.
                    let mut guards = Vec::new();
                    for lock in locks.iter() {
                        match random.below(4) {
                            0 => guards.push(lock.lock()),
                            1 => guards.push(block_on(lock.lock_async())),
                            2 => guards.extend(lock.try_lock()),
                            _ => {}
                        }
                    }
                    guards.iter_mut().for_each(|g| **g += 1);
                    if random.below(2) == 0 {
                        guards.reverse();
                    }
                    match random.below(4) {
                        0 => *rw.write() += 1,
                        1 => *block_on(rw.write_async()) += 1,
                        _ => _ = *rw.read(),
                    }
                    assert!(priority_of(current_id()) >= base);
                    if random.below(20) == 0 {
                        thread::sleep(Duration::from_micros(1200));
                    }
                    drop(guards);
                    assert_eq!(priority_of(current_id()), base);
                }
            })
        })
        .collect();
    handles.into_iter().for_each(|h| h.join().unwrap());
    assert!(locks.iter().all(|l| l.raw.waiters() == 0 && l.raw.owner().is_none()));
}

#[test]
fn semaphore_counts_up_to_its_maximum() {
    let s = Semaphore::new(1, 2);
    assert!(s.give());
    assert!(!s.give());
    assert_eq!(s.count(), 2);
    assert!(s.try_take() && s.try_take() && !s.try_take());
    let start = std::time::Instant::now();
    assert!(!s.take_timeout(Duration::from_millis(5)));
    assert!(start.elapsed() >= Duration::from_millis(5));
    assert!(!s.take_deadline(crate::time::Instant::now() + Duration::from_millis(1)));
    s.give();
    assert!(s.take_timeout(Duration::MAX));
    assert!(std::panic::catch_unwind(|| Semaphore::new(2, 1)).is_err());
}

#[test]
fn semaphore_hands_over_by_priority() {
    let s = Arc::new(Semaphore::new(0, 10));
    let order = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<_> = [1, 3, 2, 3]
        .into_iter()
        .enumerate()
        .map(|(n, priority)| {
            let (s, order) = (s.clone(), order.clone());
            let h = thread::spawn(move || {
                set_priority(current_id(), priority);
                s.take();
                order.lock().push(n);
            });
            thread::sleep(Duration::from_millis(20));
            h
        })
        .collect();
    for n in 1..=4 {
        assert!(s.give());
        assert!(s.count() == 0 && !s.try_take());
        while order.lock().len() < n {
            thread::yield_now();
        }
    }
    handles.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(*order.lock(), [1, 3, 2, 0]);
}

#[test]
fn semaphore_loses_nothing_to_timeouts() {
    let s = Arc::new(Semaphore::new(0, 1_000_000));
    let taken = Arc::new(AtomicUsize::new(0));
    let takers: Vec<_> = (0..4)
        .map(|n| {
            let (s, taken) = (s.clone(), taken.clone());
            thread::spawn(move || {
                while taken.load(Ordering::SeqCst) < 10_000 {
                    if s.take_timeout(Duration::from_micros(n * 20)) {
                        taken.fetch_add(1, Ordering::SeqCst);
                    }
                }
            })
        })
        .collect();
    let mut given = 0;
    while taken.load(Ordering::SeqCst) < 10_000 {
        given += s.give() as usize;
        if given % 64 == 0 {
            thread::yield_now();
        }
    }
    takers.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(taken.load(Ordering::SeqCst) + s.count() as usize, given);
}

#[test]
fn channel_keeps_the_order_and_waits() {
    let (tx, rx) = channel(2);
    assert_eq!(rx.try_recv(), None);
    assert_eq!(rx.recv_timeout(Duration::from_millis(2)), None);
    tx.send(Box::new(1)).unwrap();
    assert!(tx.try_send(Box::new(2)).is_ok());
    assert_eq!(tx.try_send(Box::new(3)), Err(Box::new(3)));
    assert_eq!(tx.send_timeout(Box::new(4), Duration::from_millis(2)), Err(Box::new(4)));
    let h = {
        let tx = tx.clone();
        thread::spawn(move || (5..10).for_each(|n| tx.send(Box::new(n)).unwrap()))
    };
    thread::sleep(Duration::from_millis(10));
    let got: Vec<_> = (0..7).map(|_| *rx.recv().unwrap()).collect();
    assert_eq!(got, [1, 2, 5, 6, 7, 8, 9]);
    h.join().unwrap();

    let h = thread::spawn(move || *rx.recv().unwrap());
    thread::sleep(Duration::from_millis(10));
    assert!(tx.try_send(Box::new(11)).is_ok());
    assert_eq!(h.join().unwrap(), 11);
}

#[test]
fn senders_get_the_value_back_without_a_receiver() {
    let (tx, rx) = channel(1);
    let value = Arc::new(());
    tx.send(value.clone()).unwrap();
    let waiting: Vec<_> = (0..3)
        .map(|n| {
            let (tx, value) = (tx.clone(), value.clone());
            thread::spawn(move || if n == 0 { block_on(tx.send_async(value)) } else { tx.send(value) })
        })
        .collect();
    thread::sleep(Duration::from_millis(20));
    let other = rx.clone();
    drop(rx);
    assert!(!tx.is_closed() && waiting.iter().all(|h| !h.is_finished()));
    drop(other);
    assert!(waiting.into_iter().all(|h| h.join().unwrap().is_err()));
    assert!(tx.is_closed());
    assert!(tx.send(value.clone()).is_err() && tx.try_send(value.clone()).is_err());
    assert!(block_on(tx.send_async(value.clone())).is_err());
    assert!(tx.send_timeout(value.clone(), Duration::MAX).is_err());
    // Also that which was sent.
    assert_eq!(Arc::strong_count(&value), 1);
}

#[test]
fn receivers_get_what_is_left_without_a_sender() {
    let (tx, rx) = channel(2);
    tx.send(1).unwrap();
    tx.send(2).unwrap();
    drop(tx.clone());
    drop(tx);
    assert!(!rx.is_closed());
    assert_eq!((rx.recv(), rx.is_closed(), block_on(rx.recv_async())), (Some(1), false, Some(2)));
    assert!(rx.is_closed());
    assert_eq!((rx.recv(), rx.try_recv(), block_on(rx.recv_async())), (None, None, None));
    assert_eq!(rx.recv_timeout(Duration::MAX), None);

    let (tx, rx) = channel::<u8>(2);
    let waiting: Vec<_> = (0..3)
        .map(|n| {
            let rx = rx.clone();
            thread::spawn(move || if n == 0 { block_on(rx.recv_async()) } else { rx.recv() })
        })
        .collect();
    thread::sleep(Duration::from_millis(20));
    drop(tx);
    assert!(waiting.into_iter().all(|h| h.join().unwrap().is_none()));
}

#[test]
fn a_dropped_receive_passes_its_value_on() {
    let (tx, rx) = channel(2);
    let (first_count, first) = counter();
    let (second_count, second) = counter();
    let mut a = Box::pin(rx.recv_async());
    let mut b = Box::pin(rx.recv_async());
    assert!(a.as_mut().poll(&mut Context::from_waker(&first)).is_pending());
    assert!(b.as_mut().poll(&mut Context::from_waker(&second)).is_pending());
    tx.send(1).unwrap();
    assert_eq!((first_count.0.load(Ordering::SeqCst), second_count.0.load(Ordering::SeqCst)), (1, 0));
    // The value is the first one's, and may still be given back, so the
    // channel is not finished for the second one.
    assert_eq!(rx.try_recv(), None);
    drop(tx);
    assert_eq!(second_count.0.load(Ordering::SeqCst), 0);
    assert!(b.as_mut().poll(&mut Context::from_waker(&second)).is_pending() && !rx.is_closed());
    drop(a);
    assert_eq!(second_count.0.load(Ordering::SeqCst), 1);
    assert_eq!(b.as_mut().poll(&mut Context::from_waker(&second)), Poll::Ready(Some(1)));
    assert!(rx.is_closed());
}

#[test]
fn the_last_value_taken_ends_the_wait_of_others() {
    let (tx, rx) = channel(1);
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let mut a = Box::pin(rx.recv_async());
    let mut b = Box::pin(rx.recv_async());
    assert!(a.as_mut().poll(&mut cx).is_pending() && b.as_mut().poll(&mut cx).is_pending());
    tx.send(1).unwrap();
    drop(tx);
    assert!(b.as_mut().poll(&mut cx).is_pending());
    assert_eq!(a.as_mut().poll(&mut cx), Poll::Ready(Some(1)));
    assert_eq!(b.as_mut().poll(&mut cx), Poll::Ready(None));
}

#[test]
fn a_dropped_send_passes_its_space_on() {
    let (tx, rx) = channel(1);
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    tx.send(1).unwrap();
    let mut a = Box::pin(tx.send_async(2));
    let mut b = Box::pin(tx.send_async(3));
    assert!(a.as_mut().poll(&mut cx).is_pending() && b.as_mut().poll(&mut cx).is_pending());
    assert_eq!(rx.recv(), Some(1));
    assert_eq!((tx.try_send(4), rx.try_recv()), (Err(4), None));
    drop(a);
    assert_eq!(b.as_mut().poll(&mut cx), Poll::Ready(Ok(())));
    assert_eq!((rx.recv(), rx.try_recv()), (Some(3), None));
    drop(b);
    assert_eq!((tx.try_send(5), rx.recv()), (Ok(()), Some(5)));
}

#[test]
fn a_dropped_take_passes_the_count_on() {
    let s = Semaphore::new(0, 1);
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let mut a = Box::pin(s.take_async());
    let mut b = Box::pin(s.take_async());
    let mut c = Box::pin(s.take_async());
    assert!(a.as_mut().poll(&mut cx).is_pending() && b.as_mut().poll(&mut cx).is_pending());
    assert!(c.as_mut().poll(&mut cx).is_pending());
    assert!(s.give());
    assert!(!s.try_take() && s.count() == 0);
    drop(b);
    drop(a);
    assert!(c.as_mut().poll(&mut cx).is_ready());
    assert_eq!(s.count(), 0);

    // It does not go beyond the maximum.
    let mut a = Box::pin(s.take_async());
    assert!(a.as_mut().poll(&mut cx).is_pending());
    assert!(s.give() && s.give() && !s.give());
    drop(a);
    assert_eq!(s.count(), 1);
    assert!(Box::pin(s.take_async()).as_mut().poll(&mut cx).is_ready());
}

#[test]
fn futures_and_threads_wait_by_priority() {
    let s = Arc::new(Semaphore::new(0, 10));
    let order = Arc::new(Mutex::new(Vec::new()));
    let handles: Vec<_> = [1, 3, 2, 3]
        .into_iter()
        .enumerate()
        .map(|(n, priority)| {
            let (s, order) = (s.clone(), order.clone());
            let h = thread::spawn(move || {
                set_priority(current_id(), priority);
                if n % 2 == 0 { block_on(s.take_async()) } else { s.take() }
                order.lock().push(n);
            });
            thread::sleep(Duration::from_millis(20));
            h
        })
        .collect();
    for n in 1..=4 {
        assert!(s.give());
        while order.lock().len() < n {
            thread::yield_now();
        }
    }
    handles.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(*order.lock(), [1, 3, 2, 0]);
}

/// Polls `future` up to `polls` times, and drops it if it is not done then.
fn poll_some<F: Future>(future: F, polls: usize) -> Option<F::Output> {
    let (_, waker) = counter();
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    for n in 0..polls {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return Some(output);
        }
        thread::park_timeout(Duration::from_micros(n as u64 * 20));
    }
    None
}

#[test]
fn nothing_is_lost_or_doubled_when_waits_are_dropped() {
    const SENT: usize = 3_000;
    for capacity in [1, 3] {
        let (tx, rx) = channel(capacity);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let receivers: Vec<_> = (0..4)
            .map(|n| {
                let (rx, seen) = (rx.clone(), seen.clone());
                thread::spawn(move || {
                    let mut random = Random(n + 1);
                    while !rx.is_closed() {
                        let value = match random.below(5) {
                            0 => rx.recv(),
                            1 => rx.try_recv(),
                            2 => rx.recv_timeout(Duration::from_micros(random.below(60) as u64)),
                            3 => poll_some(rx.recv_async(), random.below(4)).flatten(),
                            _ => block_on(rx.recv_async()),
                        };
                        seen.lock().extend(value);
                    }
                })
            })
            .collect();
        let senders: Vec<_> = (0..4)
            .map(|n| {
                let tx = tx.clone();
                thread::spawn(move || {
                    let mut random = Random(n as u64 + 100);
                    let mut sent = Vec::new();
                    for i in 0..SENT {
                        let value = n * SENT + i;
                        let done = match random.below(5) {
                            0 => tx.send(value).is_ok(),
                            1 => tx.try_send(value).is_ok(),
                            2 => tx.send_timeout(value, Duration::from_micros(random.below(60) as u64)).is_ok(),
                            3 => poll_some(tx.send_async(value), random.below(4)).is_some(),
                            _ => block_on(tx.send_async(value)).is_ok(),
                        };
                        if done {
                            sent.push(value);
                        }
                    }
                    sent
                })
            })
            .collect();
        drop((tx, rx));
        let mut sent: Vec<_> = senders.into_iter().flat_map(|h| h.join().unwrap()).collect();
        receivers.into_iter().for_each(|h| h.join().unwrap());
        let mut seen = Arc::try_unwrap(seen).ok().unwrap().into_inner();
        sent.sort();
        seen.sort();
        assert!(sent.len() > SENT && sent == seen, "{} sent, {} received", sent.len(), seen.len());
    }
}

#[test]
fn no_count_is_lost_when_takes_are_dropped() {
    let s = Arc::new(Semaphore::new(3, 3));
    let held = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..6)
        .map(|seed| {
            let (s, held) = (s.clone(), held.clone());
            thread::spawn(move || {
                let mut random = Random(seed + 1);
                for _ in 0..3000 {
                    let taken = match random.below(4) {
                        0 => {
                            s.take();
                            true
                        }
                        1 => s.take_timeout(Duration::from_micros(random.below(40) as u64)),
                        2 => poll_some(s.take_async(), random.below(4)).is_some(),
                        _ => {
                            block_on(s.take_async());
                            true
                        }
                    };
                    if taken {
                        assert!(held.fetch_add(1, Ordering::SeqCst) < 3);
                        held.fetch_sub(1, Ordering::SeqCst);
                        assert!(s.give());
                    }
                }
            })
        })
        .collect();
    handles.into_iter().for_each(|h| h.join().unwrap());
    assert_eq!(s.count(), 3);
}

#[test]
fn signal_keeps_the_latest_value() {
    let signal = Arc::new(Signal::new());
    signal.signal(1);
    signal.signal(2);
    assert_eq!((signal.try_take(), signal.try_take()), (Some(2), None));
    assert_eq!(signal.wait_timeout(Duration::from_millis(2)), None);
    for n in 0..100 {
        let h = {
            let signal = signal.clone();
            thread::spawn(move || if n % 2 == 0 { signal.wait() } else { block_on(signal.wait_async()) })
        };
        if n % 3 == 0 {
            thread::sleep(Duration::from_micros(200));
        }
        signal.signal(n);
        assert_eq!(h.join().unwrap(), n);
    }

    // Dropping what waits loses nothing.
    let (count, waker) = counter();
    let mut wait = Box::pin(signal.wait_async());
    assert!(wait.as_mut().poll(&mut Context::from_waker(&waker)).is_pending());
    signal.signal(7);
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    drop(wait);
    assert_eq!(signal.wait(), 7);
}

#[test]
fn oneshot_delivers_or_reports_the_other_side_gone() {
    let (tx, rx) = oneshot::channel();
    assert!(!tx.is_closed());
    tx.send(5).unwrap();
    assert_eq!(rx.recv(), Ok(5));

    let (tx, rx) = oneshot::channel();
    drop(rx);
    assert!(tx.is_closed());
    assert_eq!(tx.send(5), Err(5));

    for n in 0..4 {
        let (tx, rx) = oneshot::channel::<u8>();
        let h = thread::spawn(move || if n % 2 == 0 { rx.recv() } else { block_on(rx) });
        thread::sleep(Duration::from_millis(5));
        if n < 2 {
            tx.send(n).unwrap();
            assert_eq!(h.join().unwrap(), Ok(n));
        } else {
            drop(tx);
            assert_eq!(h.join().unwrap(), Err(oneshot::Closed));
        }
    }

    let value = Arc::new(());
    let (tx, rx) = oneshot::channel();
    tx.send(value.clone()).unwrap();
    drop(rx);
    assert_eq!(Arc::strong_count(&value), 1);
}

#[test]
fn channel_loses_nothing_and_drops_what_is_left() {
    let value = Arc::new(());
    let (tx, rx) = channel(3);
    let received = Arc::new(AtomicUsize::new(0));
    thread::scope(|s| {
        let senders: Vec<_> = (0..3)
            .map(|n| {
                let (tx, value) = (tx.clone(), value.clone());
                s.spawn(move || {
                    for i in 0..4000 {
                        let mut item = (n, i, value.clone());
                        while let Err(back) = tx.send_timeout(item, Duration::from_micros(n * 15)) {
                            assert_eq!((back.0, back.1), (n, i));
                            item = back;
                        }
                    }
                })
            })
            .collect();
        for n in 0..3 {
            let (rx, received) = (rx.clone(), received.clone());
            s.spawn(move || {
                let mut last = [-1; 3];
                while received.load(Ordering::SeqCst) < 12_000 {
                    if let Some((from, i, _value)) = rx.recv_timeout(Duration::from_micros(n * 25)) {
                        received.fetch_add(1, Ordering::SeqCst);
                        assert!(std::mem::replace(&mut last[from as usize], i) < i);
                    }
                }
            });
        }
        senders.into_iter().for_each(|h| h.join().unwrap());
    });
    assert_eq!(Arc::strong_count(&value), 1);
    tx.send((0, 0, value.clone())).unwrap();
    tx.send((0, 1, value.clone())).unwrap();
    drop((tx, rx));
    assert_eq!(Arc::strong_count(&value), 1);
}

#[test]
fn once_lock_initializes_once() {
    let once = Arc::new(OnceLock::new());
    let calls = Arc::new(AtomicUsize::new(0));
    assert_eq!(once.get(), None);
    assert_eq!(once.get_or_try_init(|| Err::<usize, _>("no")), Err("no"));
    let handles: Vec<_> = (0..4)
        .map(|n| {
            let (once, calls) = (once.clone(), calls.clone());
            thread::spawn(move || {
                *once.get_or_init(|| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(5));
                    n
                })
            })
        })
        .collect();
    let got: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(got.iter().all(|n| Some(n) == once.get()));
    assert_eq!(once.set(9), Err(9));

    let mut once = Arc::try_unwrap(once).unwrap();
    assert_eq!(format!("{once:?}"), format!("OnceLock({})", got[0]));
    *once.get_mut().unwrap() = 7;
    assert_eq!((once.take(), once.take(), once.set(8)), (Some(7), None, Ok(())));
    assert_eq!(once.into_inner(), Some(8));
    let value = Arc::new(());
    let once = OnceLock::new();
    assert!(once.set(value.clone()).is_ok());
    drop(once);
    assert_eq!(Arc::strong_count(&value), 1);
}

#[test]
fn lazy_lock_initializes_when_used() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static LAZY: LazyLock<Vec<usize>> = LazyLock::new(|| vec![CALLS.fetch_add(1, Ordering::SeqCst); 3]);
    assert_eq!(format!("{LAZY:?}"), "LazyLock(<uninit>)");
    let handles: Vec<_> = (0..3).map(|_| thread::spawn(|| LAZY.len())).collect();
    assert!(handles.into_iter().all(|h| h.join().unwrap() == 3));
    assert_eq!((LAZY[0], CALLS.load(Ordering::SeqCst)), (0, 1));
}
