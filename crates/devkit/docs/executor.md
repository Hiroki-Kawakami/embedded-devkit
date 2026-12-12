# Executor

An executor polls futures on one or more threads. It decides nothing about
priorities: those of its threads apply. There are no executors in interrupt
handlers. A task for something urgent belongs on a thread of a high priority.

| | |
|---|---|
| `block_on(future)` | a `LocalExecutor` for one future, and for what it spawns |
| `LocalExecutor` | one thread; tasks need not be `Send` |
| `Executor` | every thread that calls `run`; tasks have to be `Send`, and may move between them |

`LocalExecutor` is the usual choice. There is no function that starts an
`Executor` with a thread on each core. Each thread needs a stack of its own, so it
is up to the application which ones to make.

`spawner().await` is the spawner of the executor that polls the caller, and
`local_spawner().await` that of a `LocalExecutor`, for futures that are not
`Send`. A `Spawner` can be sent to other threads. After the executor is gone, what
it spawns does not run.

`join!(a, b, ...)` awaits several futures at once, within the future that
calls it, and returns their outputs as a tuple. Unlike tasks, they may borrow,
and nothing is allocated. All of them are polled whenever it is woken, and each
is dropped once it is done.

The executor that a thread is polling for is recorded in the thread, rather than
found through the waker, as futures may wrap wakers in their own. It is restored
when the inner one is done, so `block_on` can be nested. It then blocks the
outer executor.

## Tasks

A task is a single allocation: a header, and the future, which its output
replaces. The executor, `JoinHandle` and wakers count references to it. The
future is only polled and dropped on its executor. After it has finished, the
other references only keep memory, so wakers can be dropped anywhere.

- Waking a task while it is polled makes it run again afterwards, and waking one
  that is already queued does nothing.
- Awaiting a `JoinHandle` panics if the executor is dropped before the task has
  finished.
- `abort` has the future dropped on its executor, at the next turn of the task.
- Dropping an executor drops the futures of all tasks, on the thread that
  drops it.

## Waking

Wakers may be called from any context, including interrupt handlers. They only
change the state of the task, put it into the queue, and notify a thread. They do
not allocate.

Threads that run an executor and have nothing to do are in a list, whose nodes
are on their stacks. Waking a task notifies the first, which is the one that has
been there for the longest. Nothing is notified if all of them are busy, as they
look at the queue before they wait.

The waker of `block_on`'s own future contains the number of its thread instead
of a pointer. It is neither allocated nor counted, and it can be kept after the
thread has ended. This future and the tasks have separate notifications. A nested
`block_on` may take the one for the future of the outer one, so it repeats it when
it is done.

`LocalExecutor::run_ready(&Waker)` is for threads with a loop of their own. It
runs what is ready and returns the time of the next timer. The thread has to call
it again by that time, or once the waker is woken, whichever comes first. Any
`Waker` will do.

## What runs next

In each turn, an executor does the first of these that there is:

1. Wake what waits for one timer that is due.
2. Poll one task. Tasks are in the order in which they were woken.
3. Wait, until it is notified or the next timer is due.

The future of `block_on` or `run_until` is polled when it was woken, but not right
after a timer. All due timers and then one task come first, if there is one. If it
were polled together with a timer, a future that kept setting short timers could
keep the tasks from ever running.

Timers are pending at their first poll, even if they are due. Otherwise, a future
that keeps waiting for too short a time would never return to the executor, and
no other would run. This depends on how long it takes to compute a deadline, as
well as on the time itself, so it can also happen with times other than 0.
`timeout` polls its future first, so one that is ready does not take a detour
through the executor.

An executor cannot interrupt a future. One that never returns `Pending` keeps the
others from running.

## Timers

A `Timer` is a node in the future that waits. The nodes form a binary heap through
pointers, so nothing is allocated, and adding or removing one takes logarithmic
time. Dropping the future removes it.

An executor handles one due timer per critical section. Timers are for the
executor that polls them, and move if another one does. A new timer that is
earlier than all others notifies a waiting thread, which would otherwise wake too
late.

`sleep` and `timeout` start when they are polled first, not when they are created.

`sleep_aligned(d)` ends at a multiple of the largest power of two of
microseconds that is at most a sixteenth of `d`, at or after `d`. Timers of any
lengths that fall into the same step wake together, for every executor and
thread, so that the CPU wakes less often. Rounding to a power of two takes no
division, which armv6m does not have. It is for waits whose intervals need not
be even, such as polling while nothing happens: work that needs even intervals
uses `sleep_until`.

`Timeout` is a type of its own rather than an `async fn`. The state of that would
hold the future twice, as the argument and as the pinned local, and this would
double with each level.
