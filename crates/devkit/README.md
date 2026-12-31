# devkit

What programs need whatever the hardware: threads, synchronization, an async
executor, time, a heap, the traits that drivers use the hardware through, and
the devices that applications use.

| module | |
|---|---|
| `thread` | preemptive threads with priorities, on all cores ([design](docs/thread.md)) |
| `sync` | locks, semaphores, channels and others, for threads and futures |
| `executor` | futures, tasks and timers ([design](docs/executor.md)) |
| `time` | `Instant`, in microseconds since boot, `Duration`, and the [time of day](#time-of-day) |
| `heap` | the global allocator, and memory with certain properties ([design](docs/heap.md)) |
| `hal` | I2C, I2S and SD buses, GPIO pins, PWMs, MIPI DSI hosts and USB device controllers for drivers, whatever implements them ([HAL](#hal)) |
| `device` | the devices of a board, such as LEDs, buttons and displays, whatever drives them ([design](docs/device.md)) |
| `cache` | memory that hardware reads or writes past the CPU's data caches ([caches](#caches)) |
| `partition` | the [partitions](../../docs/partitions.md) of the flash |
| `math` | the functions of `f32` that `core` lacks, approximations of some, and products of fixed-point numbers ([math](../../docs/math.md)) |
| `random` | random numbers from the source the SoC sets with `set_source` as it starts; `fill` panics without one, and on the host reads the OS's |
| `RingBuffer` | a queue of bytes |
| `IoBuffer` | bytes that devices read and write ([buffers](#buffers-for-devices)) |
| `claim` | which parts of the hardware are in use |
| `reg` | access to registers, and `reg_block!` and `reg_fields!` to define them |
| `platform` | what the arch and SoC crates implement, and `reset`, which starts the program again |
| `bitflags!`, `Zeroable` | sets of flags, and types that may be all zeros |
| `log`, `error!`, `warn!`, `info!`, `debug!`, `trace!` | [logging](#logging) |
| `entry!` | the entry point of a program: initializes the SoC and the board, starts the kernel and the [device](docs/device.md) thread, and awaits `board::init()` before `main` |
| `raw_entry!` | the entry point of a program without the kernel, such as a bootloader |
| `#[code]` | [code placement](../../docs/code-placement.md), from [`devkit_macros`](../macros/README.md) |

The setting `devkit.sched_stats` adds `thread::stats()`. Without it, nothing is
counted. `device.thread` is the [thread](../../docs/configuration.md#threads) of
the [devices](docs/device.md). On a target with an OS, such as the host of unit
tests, `devkit` has a platform of its own instead of the kernel: its threads are
those of the OS, without interrupts or priorities that preempt.
`thread::Builder` spawns them with the name and priority it is given, and leaves
the stack and the core to the OS. `devkit test <crate>` runs the tests of a crate
on it for each of its `test_targets` without a board.

## Where it may be used

| | in threads | in interrupt handlers, or with interrupts off |
|---|---|---|
| what may wait: `sleep`, `lock`, `take`, `recv`, `block_on` and others | yes | no; it panics once it has to wait |
| allocating or resizing memory | yes | no; debug builds panic |
| reading, writing and erasing the flash, and mapping it | yes | no |
| freeing memory | yes | yes |
| `unpark`, `give`, `signal`, `oneshot` `send`, waking a `Waker` of an executor | yes | yes |
| `try_*` of semaphores, channels and signals | yes | yes |
| `critical`, `critical_within`, `Spinlock` | yes | yes |

Waiting in a future, other than with `.await`, blocks its thread, and so all other
futures of its executor.

The kernel starts before `main`, so all of this works there. What runs before it,
such as `soc::init()`, must not wait.

## Threads

`devkit::thread` is much like `std::thread`: `spawn`, `scope`, `sleep`, `park` and
`Builder`. Dropping a `JoinHandle` lets its thread run on.

| `Builder` | default | |
|---|---|---|
| `priority` | 5 | 0 to 31; higher ones run first |
| `core` | any | the only core to run on |
| `stack_size` | 4096 | in bytes, of which up to 56 cannot be used |
| `stack_caps` | `INTERNAL` | which memory the stack is in |
| `name` | `thread` | up to 16 bytes are kept |
| `config` | | the stack size, priority and core of a [setting](../../docs/configuration.md#threads) |

Threads of the same priority take turns, every 10 ms. There can be up to 255.

`stack_size` is not checked. If it is too small for the registers that a new
thread starts with, `spawn` overwrites other memory.

A panic stops the whole program, with a message on the console. So does a stack
that overflows. Where the guard is inaccessible memory, functions whose frames
are so large that they skip the 32 guarded bytes can overwrite other memory first.

`thread::is_stopped` tells whether that happened, and `thread::others_halted`
whether the other cores have halted since. A core in a critical section halts
only once it leaves it. `thread::can_wait` tells whether the caller may wait:
whether it is a thread with interrupts on.

`thread::stats()` tells how often each thread started, was preempted, ended its
slice or changed its core, and how long it ran; and for each core, how often it
switched threads, how often it interrupted another one for the kernel, and how
long it was idle. Taking it before and after something measures what is between.

## Synchronization

Threads and futures can share all of these. What waits in a thread has an async
counterpart, which is safe to drop before it finishes.

| | for threads | for futures |
|---|---|---|
| `Mutex` | `lock` | `lock_async` |
| `RwLock` | `read`, `write` | `read_async`, `write_async` |
| `Semaphore` | `take` | `take_async` |
| `channel` | `send`, `recv` | `send_async`, `recv_async` |
| `Signal` | `wait` | `wait_async` |
| `oneshot` | `recv` | the `Receiver` is a future |
| `OnceLock`, `LazyLock` | when first used | |

Semaphores and channels can also wait with a timeout (`take_timeout`,
`send_timeout`, `recv_timeout`), and signals with `wait_timeout`. For futures,
`executor::timeout` applies to anything.

- **Order.** What waits is served by priority, and within one, first come, first
  served. A future has the priority of the thread that polled it when it began to
  wait. `RwLock` keeps new readers out while a writer waits. For `OnceLock` and
  `LazyLock`, the order is that of their `Mutex`.
- **Priority inheritance.** The owner of a `Mutex`, or of a `RwLock` for writing,
  runs at least at the priority of the highest that waits for it. That goes on to
  the owner of what it waits for itself, for up to 8 locks. There is none for
  readers, as they are not known. Of a lock taken with `lock_async` or
  `write_async`, the owner is the thread that polled the future. If tasks move
  between the threads of a shared `Executor`, or a guard is sent to another thread,
  the priority of the wrong thread may be raised. The lock itself still works.
- **`Signal`** holds the latest value, for one that waits. A second one that
  begins to wait takes the place of the first, which may then wait forever.
- **`oneshot`** is for a single value. `recv` returns `Err(Closed)` if the sender
  goes without sending, and `send` returns the value if the receiver has gone.

### Channels

`channel(capacity)` can have any number of senders and receivers. The capacity
is at least 1.

- `send` returns the value as an error once there is no receiver left, also while
  it waits.
- `recv` returns `None` once there is no sender left and all values were received.
- `try_*` and `*_timeout` do not tell "full" or "empty" from closed. `is_closed`
  does.
- Dropping the last receiver drops the values that are left.
- Values are moved in critical sections, so they should be small.

Waiting futures and threads are treated differently:

- **A future is given a right,** to take a value or to put one in, and uses it
  when it is polled next. It may be dropped between being woken and polled, and a
  value that it already had would be lost. If it is dropped, its right goes to the
  next one that waits.
- **A thread is given the value itself,** or its value is taken from it, before it
  is woken. It stays where it is while it waits. With only a right, it would have
  to run before anything else could be received or sent. That takes many more
  thread switches, and was several times to more than ten times slower in
  measurements.

A value or space that a future has a right to is reserved until it is polled or
dropped. `try_recv` can then return `None` although there are values, and the
whole channel can be stuck if it has a small capacity and an executor does not
get to poll the future.

Values leave the channel in the order they were sent. A thread that waits is
therefore given the oldest one, and the new one takes its place. A right is not
for a particular value, so a thread that began to wait later can still get an
older value than a future that has a right.

If a sender and a receiver both wait, the sender also only gets a right, even if it
is a thread. Otherwise, one critical section could go on from one to the next.

### Critical sections

`critical` runs a function with interrupts off and no other core in a critical
section. `Spinlock` holds data that is accessed in one. Both can be nested, but
the same `Spinlock` cannot: `with` panics, and `try_with` returns `None`. See
[the rules](../../docs/architecture.md#execution) for what may be done in them.
After a panic, `critical_within` and `try_with_within` give up once another core
keeps them out for a while, as one stuck in a critical section would, and
`with_unlocked` lets a report reach the data without the lock.

## Executor

`block_on` runs a future on the calling thread, along with the tasks it spawns.
`thread::Builder::spawn_local_executor` starts a thread that runs a
`LocalExecutor`. Its tasks stay on that thread, so their futures need not be
`Send`. For tasks on several cores, create an `Executor` and call its `run` in a
thread on each of them. This is for spreading futures, not for long computations,
for which threads are better.

```rust
let total = block_on(async {
    let task = spawner().await.spawn(async { 1 });
    sleep(Duration::from_millis(10)).await;
    task.await
});
```

- `sleep`, `sleep_until` and `timeout` have to be polled on an executor, or they
  panic.
- Awaiting a `JoinHandle` gives the output of the task. Dropping it lets the task
  run on, and `abort` drops the task's future some time later.
- `LocalExecutor::run_ready` runs what is ready and returns, for threads that have
  their own loop.
- A future that never returns `Pending` keeps others from running. Waiting for a
  timer always returns it at least once, even for no time.

## Time of day

```rust
UtcOffset::set_local(UtcOffset::from_minutes(9 * 60).unwrap());
let entered = DateTime { year: 2026, month: 12, day: 28, hour: 9, minute: 30, second: 0 };
if let Some(time) = entered.to_system_time(UtcOffset::local()) {
    SystemTime::set(time);
}

if let Some(now) = SystemTime::now() {
    let local = now.date_time(UtcOffset::local());
    devkit::info!("{}:{:02}", local.hour, local.minute);
}
```

- `SystemTime` is a point in time in UTC. `now` returns `None` until something
  calls `set`, and again after a reset.
- `set` changes neither `Instant` nor what sleeps or waits with a timeout.
- `DateTime` is what a calendar and a clock show, without where. Converting it
  takes the `UtcOffset` of the place.
- `UtcOffset::local` is UTC until `set_local`. It does not follow daylight saving
  time by itself.

## Logging

```rust
devkit::info!("count {count}");
```

```
   1.000708 INFO  my_app: count 1
```

| | |
|---|---|
| `error!`, `warn!`, `info!`, `debug!`, `trace!` | log with the time and the name of the module; the format is a literal |
| `log::set_max_level` | drops what is less severe; `Info` by default |

The level is for the whole program, and is checked when something is logged. The
code of all levels is in the program, but the text of the formats is only in its
ELF file, from which the [host](../../docs/console.md#format) takes it. With
`console.format = "text"`, the program has and formats all of it. Logs can come
from any context, and go to the [console](#console).

## Console

| | |
|---|---|
| `print!`, `println!`, `console::write` | the standard output |
| `console::read`, `read_line` | wait for the standard input |
| `#[console::command]`, `console::commands!`, `register` | [add commands](../../docs/console.md#adding-commands), which the host gives by their names |
| `console::Answer` | what a command with `data` returns: a text, and data for the host |
| `console::write_text` | text in no packet, for bootloaders and reports of a panic |
| `console::start_early`, `start` | for boards: what logs and all of these go through |
| `console::set_output` | the same for a bootloader, which only sends text |

[Console](../../docs/console.md) describes what the host does with them, and the
setting `console.format`.

Until there is an output, everything is dropped. The output is called with bytes,
which it takes as one piece before it returns, or not at all and returns false.
It may send them later. Panics and faults are reported through it as well, when
nothing else is meant to run any more, and what it took before has to come out
first then. It can be called in any context, also while another core or an
interrupted thread is using it. Only threads may wait for a lock, and after a
panic, nothing may wait for one that another core keeps.

What logs, `print!` and `write_text` go through uses nothing else of this crate
but the time, so that it works in all of those contexts; what an output needs,
such as a lock, is its own.

## Heap

`alloc` uses the heap. Memory with certain properties comes from `heap::Caps`:

```rust
let buffer = Vec::<u8, _>::with_capacity_in(512, Caps::DMA);
```

| `Caps` | |
|---|---|
| `DEFAULT` | what `alloc` uses |
| `INTERNAL`, `EXTERNAL` | inside or outside the chip |
| `DMA` | usable for DMA |
| `CACHE_ALIGNED` | shares no cache line with other allocations |
| `Caps::soc(n)` | up to 16 that a SoC defines |

`zeroed_box`, `zeroed_slice` and `try_vec` return an error if memory runs out.
`zeroed_box` does not need stack for the value. `free_size`, `minimum_free_size`,
`largest_free_block` and `total_size` tell how much there is. Boards can add
memory with `heap::add_region`.

## Buffers for devices

An `IoBuffer` is bytes that devices may read and write by themselves, such as
the blocks of a [block device](docs/device.md#block-devices):

```rust
let mut buffer = IoBuffer::new(4096)?;
session.read(0, &mut buffer).await?;
session.write(8, buffer.slice(..512)).await?;
```

It is used as a slice of bytes. Its memory suits every device; a driver whose
hardware needs more than that copies. `new_in` takes memory that also has other
[`Caps`](#heap), such as `INTERNAL`.

What takes one takes a part of it, an `IoSlice` to read from or an `IoSliceMut`
to write to, which `slice` and `slice_mut` cut, and `&buffer` and `&mut buffer`
are the whole. The part starts at a multiple of `IoBuffer::ALIGN`. It keeps the
memory allocated: a future that is dropped stops the hardware first, and one
that is leaked, as by `mem::forget`, keeps the memory for good, so that hardware
never uses memory that was freed. After such a leak, to use the bytes panics.

## HAL

Drivers take the traits of `hal`, so that they do not depend on a SoC. SoCs
implement them, and so can other drivers, such as one for an I/O expander. A
board makes the concrete types and hands them to the drivers.

- **A trait is a capability**, such as waiting for a pin to change. What one
  cannot do within a capability, such as a speed, fails at run time with
  `Error::Unsupported`. What only one implementation has is used through its
  concrete type, which a generic driver can reach with `Any`.
- **Errors.** `Error` is for what goes wrong with the hardware, also when a
  SoC's types are made: `InUse`, and `InvalidArgument` for a value out of its
  range or one that does not suit the others. Only mistakes that no value
  shows, such as calling in the wrong order, panic.
- **I2C.** An implementation has `i2c::Bus::transaction`. In a transaction,
  operations of the same kind follow each other directly, a repeated START
  comes where a write follows a read or a read a write, and a STOP ends it.
  The `new` of a bus returns it in an `i2c::SharedBus`, which lets targets share
  it, each as an `i2c::Device` with its address and speed. `SharedBus::lock`
  keeps the others out, for transactions in a row. An `i2c::Address` is always
  within its width: `seven` and `ten` are for constants, and fail the build in a
  `const`; `try_seven` and `try_ten` are for values from elsewhere.
- **SPI.** An implementation has `spi::Bus::transaction`: the operations in
  turn, most significant bit first, at the `Config`'s frequency and mode. A bus
  with a single data line writes and reads, and fails with `Unsupported` for a
  transfer. The `new` of a bus returns it in an `spi::SharedBus`, which lets
  devices share it, each as an `spi::Device` with its config and its chip
  select, a `SyncOutputPin` that is low while the device's transactions run, and
  high again if one is dropped.
- **I2S.** An implementation of `i2s::Bus` is a set of clocks with the data
  lines on them. The `new` of a bus returns it in an `i2s::SharedBus`, and each
  line that sends is an `i2s::Transmitter`. The first line to start sets the rate;
  others can join at the same one, and get `InUse` at another; the clocks stop
  with the last. Lines start on their own, so channels that have to stay in step
  go on one line. A line plays an `i2s::Ring`: blocks of internal memory, over
  and over, each silent again once it was played. `poll_write` fills it, and
  starts nearly a whole ring ahead when nothing is queued. A bus that also
  implements `i2s::ReceiveBus` has lines that receive by the same clocks, each an
  `i2s::Receiver`, which fills an `i2s::ReceiveRing`: `poll_read` takes whole
  frames from it, and those that come too late to be read are counted by `lost`.
- **GPIO.** `OutputPin`, `InputPin` and `WaitPin` are async, as pins of an I/O
  expander take a transaction. `WaitPin` is for pins that can wait without
  polling. A wait for a level ends at once if the pin is at it; an edge counts
  only after the call. Either ends even if the pin is back by the time the
  future runs again. `SyncOutputPin` is for outputs that are set at once from
  any thread without a lock, as a SoC's are with registers that set and clear
  pins one by one; drivers that can use it need no lock.
- **Flash.** An implementation of `flash::Flash` reads, programs whole pages and
  erases single sectors, by offsets from the start of the flash. One that can
  be read through the address space also implements `flash::MappedFlash`.
  `flash::SharedFlash` is what users take: `write` at any offset and length,
  which only clears bits, and `erase` of whole sectors. It splits them into
  pages and sectors, and the future returns `Pending` between them, so other
  tasks of its executor run in between. `map` returns a `Mapping`, a slice of
  the flash; while it lives, writing or erasing what it covers fails with
  `InUse`, and so does mapping what is being written. `SharedFlash::keep`
  protects a range for good. The SoC sets the flash it boots from with
  `flash::set_boot`, and [partitions](../../docs/partitions.md) use it.
- **PWM.** `pwm::Pwm` sets a duty from 0 to `max_duty`, which is always high;
  it takes effect by the next period.
- **MIPI DSI.** A `mipi_dsi::Host` brings up a `Link` of lanes at a rate, sends
  and reads DCS commands, and streams video of a `Timing` and a `Format` from
  memory, whose rows follow each other without gaps. `start_video` returns a
  `Scanout`, which changes the address that frames come from and waits for a
  frame to start: once it has, the memory of the one before is no longer read.
- **USB device.** A `usb::DeviceController` connects to the bus and reports
  resets, suspends, resumes and SETUP packets as `usb::Event`s, and hosts that
  are attached or gone if it can tell, as `is_attached` does. One task answers
  them on EP0: the data stage of a control read or write, then the status
  stage, or a stall; a SETUP or a reset that comes first ends the transfer with
  `Closed`. Other endpoints are opened by address, and `write` and `read` move
  whole transfers of packets, one at a time per endpoint, from any task. They
  end with `Closed` while the endpoint is not open, such as after a reset.
  Applications take one from a [USB port](docs/device.md#usb-ports), and the
  stack on top is [`devkit_usb`](../lib/usb/README.md).
- **USB host.** A `usb::HostController` has one port. It reports as
  `usb::HostEvent`s that a device came or went, resets the bus, and moves whole
  transfers through `Pipe`s, each of which is an endpoint of a device: `control`,
  `write` and `read` with slices of an `IoBuffer`. A transfer that is dropped is
  cancelled. The `split` of a pipe names the hub that a slower device is behind.
  Enumeration is up to the stack, which is the same crate.
- **SD buses.** An `sdmmc::Host` runs a `Command` on one of its slots, with
  the slot's `Config`: its width and frequency, which it sets up for each
  command, as slots may share a clock. Data is a part of an
  [`IoBuffer`](#buffers-for-devices), up to the host's `max_len`.
  `card_interrupt` waits for an SDIO card's
  interrupt without the host, while other commands run. The `new` of a host
  returns it in an `sdmmc::SharedHost`, which lets slots share it, each as an
  `sdmmc::Slot`. `sdio::Card` brings an SDIO card up on a slot, from 400 kHz on
  one data line to the width and frequency of its `Config`, with high speed
  above 25 MHz, and reads and writes its registers and its functions' data.
- **WLAN.** A `wlan::Mac` is a soft MAC: it powers the radio, tunes a
  2.4 GHz channel of 20 MHz, or of 40 MHz with a `Secondary` one, receives
  the frames that its `Filter` lets in, and sends MPDUs at a non-HT, HT or
  HE `Rate`, each without its FCS, at most at the power of `set_max_power`,
  contending as `set_contention` says. `capabilities` tells what it can do
  of 802.11n and 802.11ax, and `set_he` gives it its part in an HE BSS.
  Each received frame comes with the time it came in and its
  rate. Asleep, the radio keeps its channel, filter and keys, and draws
  little. The hardware fills the duration field and acknowledges frames to
  the station's address; a frame to a unicast address is sent again with
  the Retry bit, at the rates it is given, until it is acknowledged, and
  `Delivery` tells how it went. An A-MPDU goes once, and the Block Ack that
  answers it comes back as it is; the hardware also answers A-MPDUs with a
  Block Ack for the agreements added with `add_rx_block_ack`, and the
  station keeps the order of what they bring. With keys of `add_key`, the
  hardware encrypts frames to the peer that carry the cipher's header and
  space for its MIC, and decrypts those that come from it, without the MIC
  and with the header that holds the PN, for the station to check. One task receives and one
  transmits. The station on top is
  [`devkit_ieee80211`](../lib/ieee80211/README.md).
- **Dropping a future** stops what it does. Nothing touches its buffers after
  that, and the next call starts on hardware that is ready, or fails. An I2C
  transaction's buffers are not touched once its future is forgotten instead,
  either, though the bus stays locked.
- **Futures are `Send`**, so that they also run on a shared `Executor`.

## Caches

Hardware that reads or writes memory past the CPU's data caches, as DMA does,
needs them in step. `cache::writeback` writes what the CPU wrote of a range to
memory, for hardware to read; `cache::invalidate` drops what the caches hold of
it, for the CPU to read what hardware wrote, and loses what was not written back.
Both act on whole cache lines, so a range that shares a line with other data
affects it too: memory for DMA is allocated with `Caps::CACHE_ALIGNED`. The SoC
implements them in `Platform`; without such caches they do nothing. They may be
used anywhere.

## Platform

The SoC's crate implements `platform::Platform` with the arch's crate, and binds
it with `platform!`. `platform.rs` tells what each function has to do. The SoC
also calls these:

| | |
|---|---|
| `platform::start` | starts the kernel; `entry!` calls it |
| `platform::switch` | chooses the next thread, after the registers were saved |
| `platform::alarm` | the core's alarm has gone off |
| `platform::interrupted` | another core has interrupted this one |
| `platform::fault` | reports a fault, with the thread, whether its stack overflowed, and the stack |
| `platform::report_calls` | adds the registers and the stack to the report of a panic from now on; `entry!` calls it |
| `platform::call_on` | runs a short function on another core, which then runs no interrupt handler |
| `platform::without_flash` | runs a function, during which the flash may be unreadable |

`without_flash` is for threads. Other cores wait in RAM, the calling thread keeps
its core, and switching to another thread waits until the function returns.
Only interrupts that `Platform::hold_interrupts` leaves on are handled: those
of the top priority whose handlers are in RAM, or all if no code runs from the
flash. What runs while the flash is unreadable has to be in RAM, with all that
it calls: debug builds call helpers even for volatile accesses and atomics, so
SoCs write it in assembly, and hold all interrupts in debug builds.

Switching, alarms and interrupts from other cores must have the lowest interrupt
priority, so that they do not interrupt other handlers.

Time is in microseconds. Converting between `Instant` and `Duration` only takes
32-bit arithmetic for up to about 71 minutes, and no division of more than 64
bits for longer times, as 32-bit CPUs are slow at those.

Unit tests use a host implementation of the platform and of threads. The
scheduler itself (`thread/sched.rs`) does not depend on the hardware, and is
tested with random operations.
