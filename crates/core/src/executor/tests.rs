/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::future::{Future, pending, poll_fn};
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use super::{
    Elapsed, Executor, Inner, LocalExecutor, Next, block_on, join, local_spawner, sleep, sleep_until, spawner, timeout,
};
use crate::heap::tests::Random;
use crate::sync::{Signal, channel};
use crate::time::Instant;

const MS: fn(u64) -> Duration = Duration::from_millis;

/// Pending until `set` is called from anywhere.
#[derive(Clone, Default)]
struct Flag(Arc<Mutex<(bool, Option<Waker>)>>);

impl Flag {
    fn set(&self) {
        let waker = {
            let mut state = self.0.lock().unwrap();
            state.0 = true;
            state.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn wait(&self) -> impl Future<Output = ()> + Send + 'static {
        let flag = self.clone();
        poll_fn(move |cx| {
            let mut state = flag.0.lock().unwrap();
            if state.0 {
                Poll::Ready(())
            } else {
                state.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        })
    }
}

struct DropCount(Arc<AtomicUsize>);

impl Drop for DropCount {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Lets every task that is ready run.
async fn yield_to_others() {
    let flag = Flag::default();
    let resume = flag.clone();
    spawner().await.spawn(async move { resume.set() });
    flag.wait().await;
}

#[test]
fn block_on_returns_the_output() {
    assert_eq!(block_on(async { 7 }), 7);
}

#[test]
fn spawn_and_join() {
    let out = block_on(async {
        let spawner = spawner().await;
        let a = spawner.spawn(async { 1 });
        let b = spawner.spawn(async { 2 });
        a.await + b.await
    });
    assert_eq!(out, 3);
}

#[test]
fn join_returns_the_outputs_in_order() {
    assert_eq!(block_on(async { join!(async { 1 }) }), (1,));
    assert_eq!(block_on(async { join!(async { 1 }, async { "b" }, async { 3.0 },) }), (1, "b", 3.0));
}

#[test]
fn join_awaits_the_futures_at_once() {
    let first = Flag::default();
    let second = Flag::default();
    let order = RefCell::new(Vec::new());
    block_on(async {
        join!(
            async {
                first.wait().await;
                order.borrow_mut().push(2);
                second.set();
            },
            async {
                order.borrow_mut().push(1);
                first.set();
                second.wait().await;
                order.borrow_mut().push(3);
            },
        )
    });
    assert_eq!(order.into_inner(), [1, 2, 3]);
}

#[test]
fn join_drops_each_future_when_it_is_done() {
    let drops = Arc::new(AtomicUsize::new(0));
    let flag = Flag::default();
    block_on(async {
        let count = DropCount(drops.clone());
        join!(
            async move {
                let _count = count;
            },
            async {
                assert_eq!(drops.load(Ordering::SeqCst), 1);
                yield_to_others().await;
                flag.set();
            },
            flag.wait(),
        )
    });
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn wake_from_another_thread() {
    let flag = Flag::default();
    let setter = flag.clone();
    let out = block_on(async move {
        let wait = flag.wait();
        let task = spawner().await.spawn(async move {
            wait.await;
            5
        });
        thread::spawn(move || {
            thread::sleep(MS(20));
            setter.set();
        });
        task.await
    });
    assert_eq!(out, 5);
}

#[test]
fn local_tasks_need_not_be_send() {
    let out = block_on(async {
        let shared = Rc::new(Cell::new(0));
        let local = local_spawner().await;
        let tasks: Vec<_> = (1..=4)
            .map(|i| {
                let shared = shared.clone();
                local.spawn_local(async move { shared.set(shared.get() + i) })
            })
            .collect();
        for task in tasks {
            task.await;
        }
        shared.get()
    });
    assert_eq!(out, 10);
}

#[test]
fn abort_drops_the_future() {
    let drops = Arc::new(AtomicUsize::new(0));
    block_on(async {
        let guard = DropCount(drops.clone());
        let wait = Flag::default().wait();
        let task = spawner().await.spawn(async move {
            let _guard = guard;
            wait.await;
        });
        yield_to_others().await;
        assert!(!task.is_finished());
        task.abort();
        yield_to_others().await;
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn detached_task_runs_on() {
    let done = Arc::new(AtomicBool::new(false));
    let flag = Flag::default();
    block_on(async {
        let (done, finished) = (done.clone(), flag.clone());
        drop(spawner().await.spawn(async move {
            done.store(true, Ordering::SeqCst);
            finished.set();
        }));
        flag.wait().await;
    });
    assert!(done.load(Ordering::SeqCst));
}

#[test]
fn dropping_the_executor_drops_pending_tasks() {
    let drops = Arc::new(AtomicUsize::new(0));
    let never = Flag::default();
    let executor = LocalExecutor::new();
    for _ in 0..3 {
        let guard = DropCount(drops.clone());
        let wait = never.wait();
        drop(executor.spawn_local(async move {
            let _guard = guard;
            timeout(MS(1_000_000), wait).await
        }));
    }
    executor.run_until(yield_to_others());
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    // Not yet started.
    let guard = DropCount(drops.clone());
    drop(executor.spawn_local(async move { drop(guard) }));
    let spawner = executor.spawner();
    let inner = Arc::downgrade(&executor.inner);
    drop(executor);
    assert_eq!(drops.load(Ordering::SeqCst), 4);
    never.set();

    let guard = DropCount(drops.clone());
    let late = spawner.spawn(async move { drop(guard) });
    assert!(late.is_finished() && drops.load(Ordering::SeqCst) == 5);
    drop((late, spawner));
    assert_eq!(inner.strong_count(), 0);
}

#[test]
fn spawn_from_another_thread_into_a_running_local_executor() {
    let executor = LocalExecutor::new();
    let spawner = executor.spawner();
    let out = executor.run_until(async move {
        let handle = thread::spawn(move || spawner.spawn(async { 9 })).join().unwrap();
        handle.await
    });
    assert_eq!(out, 9);
}

fn start(executor: &'static LazyLock<Executor>, threads: usize) {
    for _ in 0..threads {
        thread::spawn(|| -> () { executor.run() });
    }
}

#[test]
fn several_threads_share_the_work() {
    static EXECUTOR: LazyLock<Executor> = LazyLock::new(Executor::new);
    start(&EXECUTOR, 2);
    let seen = Arc::new(Mutex::new(HashSet::new()));
    let handles: Vec<_> = (0..200)
        .map(|n| {
            let seen = seen.clone();
            EXECUTOR.spawn(async move {
                seen.lock().unwrap().insert(thread::current().id());
                crate::time::spin(Duration::from_micros(200));
                n
            })
        })
        .collect();
    let total: usize = block_on(async move {
        let mut sum = 0;
        for handle in handles {
            sum += handle.await;
        }
        sum
    });
    assert_eq!(total, (0..200).sum());
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn many_wakes_from_many_threads() {
    let out = block_on(async {
        let spawner = spawner().await;
        let mut handles = Vec::new();
        for i in 0..50 {
            let flag = Flag::default();
            let setter = flag.clone();
            let wait = flag.wait();
            handles.push(spawner.spawn(async move {
                wait.await;
                i
            }));
            thread::spawn(move || setter.set());
        }
        let mut sum = 0;
        for handle in handles {
            sum += handle.await;
        }
        sum
    });
    assert_eq!(out, (0..50).sum());
}

#[test]
#[should_panic(expected = "not on a LocalExecutor")]
fn local_spawner_needs_a_local_executor() {
    let executor = Executor::new();
    drop(executor.spawn(async { drop(local_spawner().await) }));
    let _entered = super::Entered::new(&executor.inner);
    let (Next::Task(task), _) = executor.inner.next(false, |_| ()) else { panic!("no task") };
    executor.inner.run_task(task);
}

#[test]
#[should_panic(expected = "not on an executor")]
fn sleep_needs_an_executor() {
    let _ = pin!(sleep(MS(1))).poll(&mut Context::from_waker(Waker::noop()));
}

#[test]
fn sleep_waits_for_at_least_the_duration() {
    for us in [0, 1, 100, 5_000, 30_000] {
        let start = Instant::now();
        block_on(sleep(Duration::from_micros(us)));
        assert!(start.elapsed() >= Duration::from_micros(us));
    }
    let start = Instant::now();
    block_on(sleep_until(start + MS(10)));
    assert!(start.elapsed() >= MS(10));
    block_on(sleep_until(start));
}

#[test]
fn timers_fire_in_order() {
    let order = block_on(async {
        let spawner = spawner().await;
        let order = Arc::new(Mutex::new(Vec::new()));
        let handles: Vec<_> = [40, 10, 30, 20]
            .into_iter()
            .map(|ms| {
                let order = order.clone();
                spawner.spawn(async move {
                    sleep(MS(ms)).await;
                    order.lock().unwrap().push(ms);
                })
            })
            .collect();
        for handle in handles {
            handle.await;
        }
        Arc::try_unwrap(order).unwrap().into_inner().unwrap()
    });
    assert_eq!(order, [10, 20, 30, 40]);
}

#[test]
fn timeout_drops_a_late_future() {
    let drops = Arc::new(AtomicUsize::new(0));
    let guard = DropCount(drops.clone());
    let wait = Flag::default().wait();
    let result = block_on(timeout(MS(20), async move {
        let _guard = guard;
        wait.await;
    }));
    assert_eq!((result, drops.load(Ordering::SeqCst)), (Err(Elapsed), 1));
    let quick = async {
        sleep(MS(5)).await;
        3
    };
    assert_eq!(block_on(timeout(MS(2000), quick)), Ok(3));
    assert_eq!(block_on(timeout(Duration::MAX, async { 4 })), Ok(4));
}

#[test]
fn aborting_a_sleeper_leaves_other_timers_working() {
    block_on(async {
        let spawner = spawner().await;
        let sleeper = spawner.spawn(sleep(MS(1_000_000)));
        let short = spawner.spawn(sleep(MS(10)));
        sleep(MS(1)).await;
        sleeper.abort();
        short.await;
    });
}

#[test]
fn timers_on_several_threads() {
    static EXECUTOR: LazyLock<Executor> = LazyLock::new(Executor::new);
    start(&EXECUTOR, 2);
    let start = Instant::now();
    let handles: Vec<_> = (0..20).map(|i| EXECUTOR.spawn(sleep(MS(20 + i)))).collect();
    block_on(async move {
        for handle in handles {
            handle.await;
        }
    });
    assert!(start.elapsed() >= MS(39));
}

#[test]
fn an_idle_thread_learns_of_an_earlier_timer() {
    static EXECUTOR: LazyLock<Executor> = LazyLock::new(Executor::new);
    start(&EXECUTOR, 2);
    drop(EXECUTOR.spawn(sleep(MS(1_000_000))));
    thread::sleep(MS(20));
    let (tx, rx) = std::sync::mpsc::channel();
    let begin = Instant::now();
    // One keeps its thread busy, so the other has to fire the timer.
    drop(EXECUTOR.spawn(async move {
        let mut sleep = pin!(sleep(MS(20)));
        let other = poll_fn(|cx| {
            let _ = sleep.as_mut().poll(cx);
            Poll::Ready(cx.waker().clone())
        });
        struct Notify(Mutex<std::sync::mpsc::Sender<Duration>>, Instant);
        impl Wake for Notify {
            fn wake(self: Arc<Self>) {
                let _ = self.0.lock().unwrap().send(self.1.elapsed());
            }
        }
        drop(other.await);
        let mut second = pin!(super::sleep(MS(30)));
        let waker = Waker::from(Arc::new(Notify(Mutex::new(tx), begin)));
        assert!(second.as_mut().poll(&mut Context::from_waker(&waker)).is_pending());
        thread::sleep(MS(500));
    }));
    let fired = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(fired >= MS(30) && fired < MS(400), "{fired:?}");
}

/// Polls a future with a waker of its own, as those that combine several do.
struct Wrapped<F>(Pin<Box<F>>);

impl<F: Future> Future for Wrapped<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        struct Forward(Waker);
        impl Wake for Forward {
            fn wake(self: Arc<Self>) {
                self.0.wake_by_ref();
            }
        }
        let waker = Waker::from(Arc::new(Forward(cx.waker().clone())));
        self.0.as_mut().poll(&mut Context::from_waker(&waker))
    }
}

#[test]
fn works_with_the_wakers_of_others() {
    let start = Instant::now();
    let out = block_on(Wrapped(Box::pin(async {
        sleep(MS(10)).await;
        local_spawner().await.spawn_local(Wrapped(Box::pin(async {
            sleep(MS(10)).await;
            local_spawner().await.spawn_local(async { 6 }).await
        })))
        .await
    })));
    assert_eq!(out, 6);
    assert!(start.elapsed() >= MS(20));
}

#[test]
fn a_timer_moves_with_its_future() {
    let mut timer = Box::pin(sleep(MS(60)));
    let begin = Instant::now();
    let first = LocalExecutor::new();
    first.run_until(poll_fn(|cx| {
        assert!(timer.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    }));
    let inner: Arc<Inner> = first.inner.clone();
    assert!(inner.with(|shared| shared.timers.next_deadline()) < u64::MAX);
    thread::spawn(move || block_on(timer)).join().unwrap();
    assert!(begin.elapsed() >= MS(60) && begin.elapsed() < MS(2000));
    assert_eq!(inner.with(|shared| shared.timers.next_deadline()), u64::MAX);
}

#[test]
fn block_on_may_be_nested() {
    let flag = Flag::default();
    let outer = flag.clone();
    let out = block_on(async {
        let mut wait = pin!(outer.wait());
        poll_fn(|cx| {
            // Registers the outer waker, then lets the inner one take the
            // notification.
            if wait.as_mut().poll(cx).is_ready() {
                return Poll::Ready(());
            }
            let setter = outer.clone();
            let inner = Flag::default();
            let set_inner = inner.clone();
            let h = thread::spawn(move || {
                setter.set();
                thread::sleep(MS(10));
                set_inner.set();
            });
            block_on(async {
                spawner().await.spawn(sleep(MS(2))).await;
                inner.wait().await;
            });
            h.join().unwrap();
            Poll::Pending
        })
        .await;
        // It is the outer one again.
        spawner().await.spawn(async { 8 }).await
    });
    assert_eq!(out, 8);

    // In a task.
    let out = block_on(async {
        let task = spawner().await.spawn(async { block_on(async { spawner().await.spawn(sleep(MS(1))).await }) });
        task.await;
        sleep(MS(1)).await;
        2
    });
    assert_eq!(out, 2);
}

#[test]
fn a_future_that_wakes_itself_lets_tasks_run() {
    let done = Rc::new(Cell::new(false));
    block_on(async {
        let set = done.clone();
        local_spawner().await.spawn_local(async move {
            for _ in 0..3 {
                yield_to_others().await;
            }
            set.set(true);
        });
        poll_fn(|cx| {
            cx.waker().wake_by_ref();
            if done.get() { Poll::Ready(()) } else { Poll::Pending }
        })
        .await;
    });
}

#[test]
fn a_future_whose_timers_are_always_due_lets_tasks_run() {
    let done = Rc::new(Cell::new(false));
    block_on(async {
        let set = done.clone();
        local_spawner().await.spawn_local(async move { set.set(true) });
        let mut timer = None;
        let mut polls = 0;
        poll_fn(|cx| {
            if done.get() {
                return Poll::Ready(());
            }
            polls += 1;
            assert!(polls < 100, "the task never ran");
            let start = Instant::now();
            let timer = timer.insert(Box::pin(sleep(MS(1))));
            let _ = timer.as_mut().poll(cx);
            while start.elapsed() < MS(2) {}
            cx.waker().wake_by_ref();
            Poll::Pending
        })
        .await;
    });
}

#[test]
fn waiting_for_no_time_lets_tasks_run() {
    let past = Instant::now();
    block_on(async {
        for kind in 0..3 {
            let done = Rc::new(Cell::new(false));
            let set = done.clone();
            local_spawner().await.spawn_local(async move { set.set(true) });
            let mut waits = 0;
            while !done.get() {
                waits += 1;
                assert!(waits < 100, "the task never ran");
                match kind {
                    0 => sleep(Duration::ZERO).await,
                    1 => sleep_until(past).await,
                    _ => assert_eq!(timeout(Duration::ZERO, pending::<()>()).await, Err(Elapsed)),
                }
            }
        }
    });
}

struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn run_ready_runs_what_is_ready_and_wakes_for_the_rest() {
    let count = Arc::new(Count(AtomicUsize::new(0)));
    let waker = Waker::from(count.clone());
    let local = LocalExecutor::new();
    let flag = Flag::default();
    let steps = Rc::new(Cell::new(0));
    local.spawn_local({
        let (flag, steps) = (flag.clone(), steps.clone());
        async move {
            steps.set(1);
            flag.wait().await;
            steps.set(2);
            sleep(MS(20)).await;
            steps.set(3);
        }
    });
    assert_eq!(local.run_ready(&waker), None);
    assert_eq!((steps.get(), count.0.load(Ordering::SeqCst)), (1, 0));
    thread::spawn(move || flag.set()).join().unwrap();
    assert_eq!(count.0.load(Ordering::SeqCst), 1);
    let until = local.run_ready(&waker).expect("the sleep ends");
    assert_eq!(steps.get(), 2);
    thread::sleep(until - Instant::now());
    assert_eq!(local.run_ready(&waker), None);
    assert_eq!((steps.get(), count.0.load(Ordering::SeqCst)), (3, 1));
    // Once for several.
    let spawner = local.spawner();
    (0..3).for_each(|_| drop(spawner.spawn(async {})));
    assert_eq!(count.0.load(Ordering::SeqCst), 2);
    drop(local);
    assert_eq!(Arc::strong_count(&count), 2);
}

#[test]
fn random_operations() {
    static EXECUTOR: LazyLock<Executor> = LazyLock::new(Executor::new);
    start(&EXECUTOR, 3);
    let alive = Arc::new(AtomicUsize::new(0));
    let drops = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (1..5)
        .map(|seed| {
            let (alive, drops) = (alive.clone(), drops.clone());
            thread::spawn(move || {
                let mut random = Random(seed);
                let mut joined = 0;
                let local = LocalExecutor::new();
                for n in 0..1500usize {
                    let guard = DropCount(drops.clone());
                    alive.fetch_add(1, Ordering::SeqCst);
                    let signal = Arc::new(Signal::new());
                    let wait = signal.clone();
                    let (delay, kind) = (Duration::from_micros(random.below(300) as u64), random.below(4));
                    let future = async move {
                        let _guard = guard;
                        match kind {
                            0 => sleep(delay).await,
                            1 => wait.wait_async().await,
                            2 => drop(timeout(delay, wait.wait_async()).await),
                            _ => spawner().await.spawn(async move { wait.wait_async().await }).await,
                        }
                        n
                    };
                    let handle = if random.below(2) == 0 { EXECUTOR.spawn(future) } else { local.spawn_local(future) };
                    if random.below(2) == 0 {
                        thread::yield_now();
                    }
                    match random.below(4) {
                        0 => handle.abort(),
                        1 => {
                            signal.signal(());
                            drop(handle);
                        }
                        2 => {
                            signal.signal(());
                            let _ = local.run_until(timeout(delay, handle));
                        }
                        _ => {
                            signal.signal(());
                            assert_eq!(local.run_until(handle), n);
                            joined += 1;
                        }
                    }
                }
                joined
            })
        })
        .collect();
    let joined: usize = threads.into_iter().map(|h| h.join().unwrap()).sum();
    assert!(joined > 1000);
    let begin = Instant::now();
    while drops.load(Ordering::SeqCst) < alive.load(Ordering::SeqCst) {
        assert!(begin.elapsed() < Duration::from_secs(5), "{drops:?} of {alive:?} tasks dropped");
        thread::sleep(MS(1));
    }
    assert_eq!(drops.load(Ordering::SeqCst), 6000);
}

#[test]
fn channels_between_threads_and_tasks() {
    let (tx, rx) = channel::<usize>(3);
    let (out_tx, out_rx) = channel::<usize>(2);
    let threads: Vec<_> = (0..3)
        .map(|n| {
            let tx = tx.clone();
            thread::spawn(move || (0..300).for_each(|i| tx.send(n * 1000 + i).unwrap()))
        })
        .collect();
    drop(tx);
    let worker = thread::spawn(move || {
        block_on(async move {
            let spawner = spawner().await;
            let tasks: Vec<_> = (0..4)
                .map(|_| {
                    let (rx, out) = (rx.clone(), out_tx.clone());
                    spawner.spawn(async move {
                        while let Some(value) = rx.recv_async().await {
                            out.send_async(value).await.unwrap();
                        }
                    })
                })
                .collect();
            drop((rx, out_tx));
            for task in tasks {
                task.await;
            }
        })
    });
    let mut got = Vec::new();
    while let Some(value) = out_rx.recv() {
        got.push(value);
    }
    got.sort();
    assert!(got.into_iter().eq((0..3).flat_map(|n| (0..300).map(move |i| n * 1000 + i))));
    worker.join().unwrap();
    threads.into_iter().for_each(|h| h.join().unwrap());
}

#[test]
fn a_spawned_thread_runs_a_local_executor() {
    let spawner = crate::thread::Builder::new().name("executor").priority(7).spawn_local_executor(|_| {}).unwrap();
    let (tx, rx) = channel(1);
    spawner.spawn(async move {
        sleep(MS(5)).await;
        tx.send(crate::thread::current_priority()).unwrap();
    });
    assert_eq!(rx.recv_timeout(MS(1000)), Some(7));
    assert_eq!(crate::thread::spawn(|| 3).join(), 3);
}
