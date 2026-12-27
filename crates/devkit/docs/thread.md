# Threads

`thread/sched.rs` decides what runs where, without knowing the hardware: it
leaves requests for switches and alarms. `thread/kernel.rs` carries these out
with the [platform](../README.md#platform). `thread/spawn.rs` is the API. All of
the scheduler's state belongs to the critical section.

## Scheduling

There are 32 priorities. A core runs the thread with the highest one of those
ready that may run on it. The idle loop of a core runs if there is none, and is
below all priorities.

There is no periodic tick. A one-shot alarm on each core is only set when
something has to happen:

- **A slice ends.** Threads of the same priority take turns every 10 ms. The end
  of a slice is only set if another thread of that priority is waiting.
- **The deadline** of a waiting thread passes.

A thread that is preempted by one of a higher priority stays first in its queue,
and keeps what is left of its slice. After a full slice or `yield_now`, it goes
to the end, with a new one.

### Queues

Each priority has a queue for each core, of threads that are pinned to it, and
one for those that may run on any. A core only looks at its own and the latter,
and takes the thread that was queued first. It does not have to skip threads that
may not run on it, so the time to choose does not depend on how many there are.

Threads have numbers, from 0 to 254. A queue is a ring of these, and only its last
one is stored. For 2 cores, that takes 96 bytes, and the bits of the queues that
are not empty take 12 more. The tables of threads start with 8 and double when
they are full, up to 255. They only grow in `spawn`, so nothing else has to
allocate.

Deadlines are in a binary heap for each core, that of the core on which the
thread began to wait. The heaps contain thread numbers, and the deadlines
themselves are in the threads. Waking by deadline handles one at a time, to keep
critical sections short.

Numbers are used again. A `ThreadId` also has a generation of its number, so what
refers to a thread by its `ThreadId` does not mean a later one with the same
number. It can be kept after the thread has ended.

### Where a thread runs

When a thread becomes ready, `place` decides whether it preempts another one. Of
the cores that it may run on, it chooses the one with the lowest priority
running, which is an idle core if there is one. If there are several, it prefers
the one where the thread ran last, then the calling one. The thread only preempts
if its priority is higher. Otherwise, it waits, and `check` makes sure that a
slice ends if it has to take turns.

After each switch, `check` also looks at the other cores, as one may have to run
what this core left.

Decisions about preemption are all in `place`, `check` and `switch`.

## Switching

Switches only take place in an interrupt of the lowest priority, so never inside
other handlers or critical sections. Waiting, yielding and ending only record what
the thread wishes, and request a switch:

1. The registers are saved on the thread's stack. The rest runs on the stack for
   interrupts.
2. In a critical section, `Sched::switch` applies the wish and chooses the next
   thread. The alarm is set, and the guard is moved to the next thread's stack.
3. The registers of the next thread are restored.

A thread that waits is still `Running` until its registers are saved. If another
core notifies it before, it is not queued, and step 2 finds that it need not wait.
Otherwise, the other core could run it with registers that are not saved yet.

The guard is moved in the critical section: another core may run the previous
thread to its end, and its stack may be allocated for something that this core
accesses.

The reference that the scheduler has to a thread is dropped after its last
switch, in the interrupt handler, along with its stack. The heap
[frees both later](heap.md#freeing-anywhere).

## Waiting and notifying

Everything that waits uses `kernel::wait` and `notify`, with a bit for each
purpose: locks and other synchronization, `park`, `join`, executors, and the
future of `block_on`. `wait` only takes those bits that it was asked for, so one
purpose does not take the notification for another. What comes before `wait` is
kept. As notifications do not add up, and one of an earlier wait may still be
there, those that wait check their condition again.

## Cores

There are up to two cores, which run the same program and share all memory. The
kernel interrupts another core

- to make it switch threads or set its alarm,
- to run a function on it (`platform::call_on`), and
- to stop it for a panic or fault.

The interrupt itself has no contents; they are in memory. Several in a row may
arrive as one.

`call_on` runs its function at the lowest interrupt priority, so no handler of a
device is in the middle of its work on that core. This is how interrupts can be
disabled and freed from another core, without the handler still using its data.
It waits until the function is done. It panics in an interrupt handler or with
interrupts off, unless the function is for the same core.

## Priority inheritance

A thread has its own priority, and one that it may inherit from those that wait
for its locks. Its scheduling priority is the higher of both. Locks record their
owner in the same atomic operation that takes them, as its `ThreadId`. An owner
that has ended is not a problem, therefore, and the priority of a thread that has
already released the lock is not raised.

Each lock passes the priority of its first waiter on, and an owner goes by the
highest of its locks. If it waits for a lock itself, its place in that queue and
the priority of that lock's owner also change. This stops after 8 locks, which
also ends it for deadlocks. It only takes a critical section if there is
something that waits.

When a lock is released, those that wait are woken before the priority goes back.
Otherwise, a thread in between could preempt the owner before it wakes the one
with the higher priority.

Locks are not handed over at first. A waiter that is woken tries again, and others
may take the lock before it, which avoids a switch for each turn. After it has
waited for 1 ms, the lock is handed to it instead. While the owner runs on
another core, threads spin for a while before they wait.

## Stacks

Stacks come from the heap, with `INTERNAL` memory unless `stack_caps` is set. The
first 32 bytes of each are guarded, as the hardware allows: an MPU makes them
inaccessible, or a monitor of the stack pointer interrupts when it goes below
them. They start at a multiple of 32. The heap is not asked for that alignment, because it
could then not use [the memory of ended threads](heap.md#sizes) again. The guard is
placed inside the allocation instead, which costs up to 24 bytes. What the heap
rounds up is used for the stack.

Overflows are found in two ways:

- **The guard:** an access, or the stack pointer going into it, causes a fault,
  depending on the hardware. This is reported on the stack for
  interrupts, with the thread and, if its stack pointer is close to the limit, that
  the stack probably overflowed. If it is the stack for interrupts that
  overflows, nothing may be shown.
- **A pattern** that fills the stack. Each switch checks that it is still there
  right after the guard, and that the stack pointer is above it.

Where the guard is inaccessible memory, a function with a frame that skips it is
only found at the next switch, if at all. By then, other memory may already have been overwritten, including what
the report needs.

`stack_high_water_mark` uses the same pattern.

## Panics and faults

Both stop the other cores, and wait up to 1 ms until they have. A core that keeps
its interrupts off may go on. If several cores panic, only the first one shows its
message. The report has the registers and the stack, in which the host finds the
[calls](../../../docs/console.md#reports) that led there.
