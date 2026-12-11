# soc-rp2040

RP2040: two Cortex-M0+ cores, 264 KB of SRAM and external QSPI flash. The
bootloader is in [`boot`](boot/README.md).

## Support

| | | |
|---|---|---|
| Clocks | yes | set up by the bootloader, changed at start; see [Clocks and time](#clocks-and-time) |
| Both cores, threads | yes | `cores` selects 1 or 2 |
| Time | yes | `Instant`; there is no API for the alarms that the kernel does not use |
| Interrupts | yes | `interrupt::Interrupt` |
| GPIO | yes | see [GPIO](#gpio); no synchronous input or groups of pins yet |
| I2C | partly | see [I2C](#i2c); controller only, without DMA |
| UART | partly | see [UART](#uart); no DMA, flow control or other formats than 8N1 |
| Flash | yes | see [Flash](#flash); running code, reading, writing and erasing |
| DMA, SPI, PIO, USB, ADC, PWM, RTC | no | |
| Low-power modes | no | idle cores wait for interrupts (WFI) |

`regs` defines the registers of all peripherals, including unsupported ones,
but those of IPs that Raspberry Pi licenses: the UARTs are PL011s of
[`driver-arm`](../../driver/ip/arm/README.md), I2C and the SSI of the flash
DW_apb_i2cs and a DW_apb_ssi of [`driver-synopsys`](../../driver/ip/synopsys/README.md),
which this crate gives addresses, clocks, pins and interrupts. The SPI
controllers, PL022s, have no registers here yet. Drivers share resets, pins and
interrupts through this crate. GPIO and I2C
implement the traits of [the HAL](../../core/README.md#hal); the rest of the
APIs here are specific to this SoC and may change.

## Settings

| `config` | values | default | |
|---|---|---|---|
| `boot-mode` | `xip`, `lrun` | `xip` | `xip` runs from flash, `lrun` from SRAM; see [booting](../../../docs/boot.md) |
| `cores` | 1, 2 | 2 | how many cores run threads |
| `main-stack-size` | 1024 to 131072 | 8192 | the stack of `main`, in bytes |
| `interrupt-stack-size` | 512 to 65536 | 2048 | the stack for interrupts of each core, in bytes |
| `flash-type` | `generic`, `w25q` | `generic` | how [the bootloader](boot/README.md#flash) sets up the flash |
| `sys-clock-hz` | 48000000 to 133000000 | 125000000 | the clock of the cores and peripherals |
| `xosc-hz` | 1000000 to 15000000 | none | the crystal, which the board sets |

The build fails if the PLL cannot make `sys-clock-hz` exactly. `xosc-hz` has to be
a whole number of MHz, and at least 5 MHz for the PLL.

| `code` | default | |
|---|---|---|
| `kernel` | `ram` | see [code placement](../../../docs/code-placement.md) |
| `uart-isr` | `normal` | the interrupt handler of buffered UARTs, and what fills and empties their FIFOs |

## Memory

| | address | size |
|---|---|---|
| SRAM | `0x20000000` | 264 KB |
| Flash | `0x10000000` | set by the board |
| Bootloader in flash | `0x10000000` | 12 KB |
| [Partition table](../../../docs/partitions.md) | `0x10003000` | 4 KB |
| Bootloader in SRAM, while it runs | `0x2003c000` | 24 KB |

The rest of the flash is for the partitions, which are aligned to 4 KB. After `.bss`, the rest of SRAM
except for the two stacks is the heap, with `DEFAULT`, `INTERNAL` and `DMA`.

## Runners

| | `devkit flash` | `devkit run` |
|---|---|---|
| `usb` (default) | writes the flash with picotool | also reboots the board |
| `swd` | writes the flash with OpenOCD | also resets the chip; with `lrun`, loads the bootloader and the application to SRAM instead |

- **`usb`** needs the board in BOOTSEL mode: hold its BOOTSEL button while
  connecting it to USB.
- **`swd`** works with any CMSIS-DAP adapter, such as a Pico with Raspberry Pi's
  debugprobe firmware. It uses 5 MHz. This is the only one that can run `lrun`
  without writing the application to the flash.

### How `swd` works

OpenOCD erases blocks of 64 KB. The runner therefore first reads the blocks that
it writes only partly, and writes back what it does not change. Otherwise,
erasing for one file could erase what was already written of another, or a data
partition without an image.

OpenOCD's `reset` leaves clocks and peripherals as the last program set them, so
`devkit run` resets everything but the oscillators through the watchdog. This
interrupts the access that starts it. OpenOCD therefore prints a failed memory
write, which is expected. `devkit flash` leaves the cores halted until the next
reset.

For `lrun`, the boot ROM must not start what is in flash. It is told through the
watchdog's scratch registers to start an endless loop in SRAM, where the runner
halts it. A breakpoint on the reset would not work, as the reset clears it. The
runner then loads the bootloader, with the application's entry point in
`PRELOADED_ENTRY`, and the application, and starts the bootloader, which sets
up the clocks and the console before it starts the application.

If a chip is locked up, resetting it this way may fail. `reset halt` in OpenOCD
brings it back.

## Clocks and time

clk_ref is the crystal. clk_sys is PLL_SYS, with those of the possible settings
that have the fastest VCO, for the least jitter. They are found at build time.
clk_peri, for UARTs, is clk_sys.

The bootloader sets clk_sys to 125 MHz (`clocks::DEFAULT_SYS_CLOCK_HZ`), whatever
`sys-clock-hz` is. `soc::init()` changes it to `sys-clock-hz` if the registers
have something else, and leaves it otherwise. UARTs that are on, such as the
bootloader's console, first finish what they transmit, and keep their baud rate.
From then on, clk_peri is `clocks::PERI_CLOCK_HZ`.

`Instant` is the 64-bit microsecond timer, which starts at 0 in `soc::init()`. The
watchdog divides clk_ref for it. Alarm *n* is for the kernel on core *n*. An
alarm is at most 2^31 µs (about 36 minutes) away, as it only compares 32 bits. For
anything later, the kernel sets it again.

## Cores and locks

Core 1 is started with the boot ROM's protocol. The FIFOs between the cores then
only interrupt the other one, at the lowest priority; their contents mean
nothing. Applications must not use them. If a FIFO is full, the other core is
about to be interrupted anyway.

Two spinlocks of SIO are taken: 30 for atomics and 31 for critical sections. Both
are released at the start, as a reset of only the cores leaves them taken. While
a core waits for a critical section, its interrupts stay on if they were.

## Interrupts

`Interrupt::new(irq, core, handler, arg)` is unsafe: the handler must be safe to
call with `arg` on that core until the `Interrupt` is dropped.

- It starts disabled, with priority 1. 0 is the highest, and is also handled
  while the flash is written, if its handler is in RAM. Alarms and interrupts
  between cores use 3.
- It is always handled on the same core, the calling one if `core` is `None`.
- It can be used from any core, by threads with interrupts on. The kernel
  [does this on its core](../../core/docs/thread.md#cores), so once `disable` has
  returned or the `Interrupt` is dropped, the handler is not running any more.
- Handlers, and code with interrupts off, can only use those of their own core.
  Handlers must not drop any.

## Registers and pins

`gpio::Pin::new` claims a pin. It fails with `InvalidArgument` if there is no
such pin, and with `InUse` if something else has it. It is connected to nothing
until `set_function`, and after it is dropped. `set_function` also ends the
overrides of the IO bank for the pin.

`regs` was generated from `RP2040.svd` of pico-sdk 2.3.1, taking only facts. For
the peripherals that the bus has atomic accesses for,
`AtomicBits` changes single bits without a critical section. SIO, SSI and the
Cortex-M0+ registers (PPB) have none. `write` starts from 0, not from the reset
value.

## GPIO

```rust
let mut led = Output::new(25, false)?;
led.set(true).await?;
let mut button = Input::new(14, Pull::Up)?;
button.wait(Trigger::Falling).await?;
```

`Output` drives a pin until it is dropped. `Input` reads one, with a pull, and
can wait for it. They implement `OutputPin` and `SyncOutputPin`, through the
SIO's set and clear registers, and `InputPin` and `WaitPin`.

When testing with the pad's overrides, `INOVER` changes only what peripherals
read: interrupts come through `IRQOVER`, so a wait needs that one, too.

The first `Input` takes the interrupt of all pins, `IoBank0`, on the calling core,
and keeps it for good. Making one fails with `InUse` if something else has it. A
wait turns the pin's interrupt on, and the handler turns it off when it comes.

## I2C

```rust
let config = Config { sda: 6, scl: 7, pull_up: true, timeout: Duration::from_millis(20), core: None, priority: 1 };
let bus = SharedBus::new(I2c::new(I2cId::I2c1, &config)?);
let target = Device::new(bus, i2c::Config { address: Address::seven(0x38), frequency_hz: 400_000 });
target.write_read(&[0x02], &mut data).await?;
```

| | SDA pins | SCL pins |
|---|---|---|
| `I2c0` | 0, 4, 8, 12, 16, 20, 24, 28 | 1, 5, 9, 13, 17, 21, 25, 29 |
| `I2c1` | 2, 6, 10, 14, 18, 22, 26 | 3, 7, 11, 15, 19, 23, 27 |

An `I2c` owns the controller, both pins and its interrupt. It fails with
`InvalidArgument` if the pins do not suit it, or there is no such core or
priority, and with `InUse` if something is taken. It is an `i2c::Bus` as a
controller, without DMA; there is no target mode.

- **Speeds** are from about 1.2 kHz, at 125 MHz, up to 1 MHz. Others, and
  operations without bytes, which the controller cannot do, fail with
  `Unsupported`. Addresses of 7 and 10 bits work.
- **`timeout`** is how long the bus may make no progress. Then the transaction
  fails with `Timeout`, the controller is reset, and the bus recovered.
- **Recovery.** If SDA or SCL is low before a transaction, the pins become
  GPIOs, SCL is clocked up to 9 times until SDA is let go, and a STOP follows.
  The controller is reset afterwards. If a line stays low, it fails with `Bus`.
- **Dropping** a transaction aborts it. The next one waits until the controller
  is done, which is at the end of the byte on the bus.

The controller is that of
[`driver-synopsys`](../../driver/ip/synopsys/README.md#i2c), whose receive FIFO
has 16 bytes here.

Transfers to a target that answers have not been tested on hardware yet.

## UART

```rust
let config = Config { tx: 4, rx: 5, baud_rate: 115_200, loopback: false };
let uart = Uart::new(UartId::Uart1, &config)?;
let (mut tx, mut rx) = uart.buffered(&BufferConfig::default())?;
```

| | TX pins | RX pins |
|---|---|---|
| `Uart0` | 0, 12, 16, 28 | 1, 13, 17, 29 |
| `Uart1` | 4, 8, 20, 24 | 5, 9, 21, 25 |

A `Uart` owns the peripheral and both pins. It fails with `InvalidArgument` if
they do not suit it or the baud rate is out of range, and with `InUse` if
something is taken. It always uses 8N1. `loopback` receives what is transmitted instead of the RX pin.

`UartId` transmits by polling without owning the UART, for consoles. There must
be a `Uart`, or `configure` has started it and its TX pin without owning them,
for the console of a bootloader. A `Uart` made later takes them over.
`is_enabled` tells whether it is on. Receiving needs `buffered`, whose halves are
those of [`driver-arm`](../../driver/ip/arm/README.md#pl011), keeping the `Uart`
and its interrupt. `BufferConfig` has the sizes of both buffers (256 bytes), the
core that handles the interrupt (the calling one), and its priority (1).

Fast transfers can lose data while **the other core reads a lot of flash**. The
handler's code then has to wait for the flash. At 1 Mbaud, `uart-isr = "ram"`
together with `kernel = "ram"` prevented this in the
[measurements](#measurements). Interrupt handlers that take long, and critical
sections, can still delay the handler.

## Flash

`init()` makes the flash the one the program boots from, a
[`SharedFlash`](../../core/README.md#hal) that can be mapped, for its partitions.
It is read where it runs in place. With `xip`, the partition that the program
runs from cannot be written.

Erasing takes sectors of 4 KB, and writing pages of 256 bytes, with the boot
ROM's functions. These leave the flash with slow 03h reads, so the routine of
the `flash-type` (`flash/<flash-type>.rs`) then sets up fast reads again, as
the bootloader does with it. Both are in assembly and in RAM, as nothing can
run from the flash in between, and debug builds would call helpers in flash
even from Rust in RAM.

Meanwhile, the other core waits in RAM, and only interrupts of priority 0 whose
handlers are in RAM are handled, or none in debug builds. For them, `init()`
copies the vector table to RAM with `xip`. The others wait for one sector or
page at a time; see [Measurements](#flash-1).

## Measurements

All of them are at 125 MHz with two cores, with release builds and nightly
2026-11-26. They were taken with test applications that are not in this
repository. Times with code in flash depend on where the linker places it, as that
decides what shares the cache.

### Code in RAM

`kernel` took about 10.8 KB, and about 12.2 KB together with `uart-isr` (about
13.0 KB with `sched-stats`). What a program does not use is left out, so this
varies.

### Channels

Microseconds per value, or per round trip. Each is the median of 9 runs of 2,000
values or 1,000 round trips, without starting and ending the threads. For `xip`,
it is also the median over 6 different layouts, with the range in brackets where
it matters. "Kernel in RAM" is the default.

| | `lrun` | `xip`, all in flash | `xip`, kernel in RAM |
|---|---|---|---|
| send and receive without waiting | 5.7 | 5.7 | 6.2 |
| round trip, same core | 57.4 | 74.4 [57–107] | 59.9 [60–66] |
| round trip, across cores | 62.2 | 85.4 [64–136] | 63.4 [63–68] |
| thread to thread, same core, capacity 1 | 21.8 | 31.9 [23–48] | 22.9 [23–24] |
| thread to thread, same core, capacity 16 | 8.4 | 10.2 | 9.1 |
| future to future, one thread each, same core, capacity 1 | 73.4 | 100.8 | 78.8 |
| future to future, one thread each, same core, capacity 16 | 11.9 | 14.4 | 13.2 |
| receiver of a higher priority, capacity 1 | 36.6 | 46.5 | 37.8 |
| 4 to 4 threads, capacity 1 | 23.1 | 32.0 | 23.6 |
| 4 to 4 threads, capacity 3 | 18.3 | 23.0 | 18.8 |
| 4 to 4 threads, capacity 16 | 9.9 | 12.7 | 10.3 |
| tasks of one `LocalExecutor`, capacity 1 | 38.5 | 49.3 | 43.3 |
| tasks of one `LocalExecutor`, capacity 16 | 9.8 | 10.9 | 11.0 |

### UART

1 Mbaud with `loopback` and `sched-stats`, with the interrupt on core 0. There were
180 runs for each case and placement. With futures on core 0 and core 1 reading
a lot of flash, the number of runs that lost data was:

| all in flash | kernel in RAM | kernel and `uart-isr` in RAM |
|---|---|---|
| 180 of 180 | 180 of 180 | 0 of 180 |

The five other cases, such as without that load, lost nothing with any placement.

### Others

With the kernel in RAM and the rest in flash:

| | |
|---|---|
| switching between tasks of an executor | 9.7 µs |
| from a pin's level to the end of its `wait`, including a task that ends | 55 to 60 µs, and 140 µs the first time |
| stack that 10 I2C transactions with `block_on` added to a thread | 360 bytes, and 2.4 KB in a debug build |
| `Instant` + `Duration` | 1.5 µs for 200 µs, 2.9 µs for about 5,000 s |
| `Instant` - `Instant` | 0.5 µs for 200 µs, 4.2 µs for about 5,000 s |

### Flash

On a Raspberry Pi Pico, whose flash is a W25Q16JV, with `flash-type = "w25q"`:

| | |
|---|---|
| erasing a sector of 4 KB | 31 to 34 ms |
| writing 256 bytes | 1.1 to 1.3 ms, and 0.66 ms with `lrun` |
| interrupts of 1 ms at priority 0, while erasing for 646 ms | none lost |
| the same at priority 1 | 20 handled |
| stack that writing with `block_on` adds to a thread | 0.6 KB, and 2.6 KB in a debug build |

[`devkit-nvs`](../../nvs/README.md) in a partition of 6 blocks of 4 KB, committing
three keys of 4, 4 and 200 bytes each time:

| | |
|---|---|
| opening | 2 to 6 ms, and 40 to 47 ms after a reset during a compaction |
| the first `get` of a block | 1.2 ms |
| a commit, on average with compactions | 15 ms |
| the longest commit, with a compaction | 107 ms |
| 30 resets at random moments while committing | all commits whole |
