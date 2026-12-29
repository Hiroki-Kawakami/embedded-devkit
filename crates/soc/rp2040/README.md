# soc_rp2040

RP2040: two Cortex-M0+ cores, 264 KB of SRAM and external QSPI flash. The
bootloader and the runners are those of [`soc_rp2`](../rp2/README.md).

## Support

| | | |
|---|---|---|
| Clocks | yes | set up by the bootloader, changed at start; see [Clocks and time](#clocks-and-time) |
| Both cores, threads | yes | `cores` selects 1 or 2 |
| Time | yes | `Instant`; there is no API for the alarms that the kernel does not use |
| Interrupts | yes | `interrupt::Interrupt` |
| Hardware dividers | yes | for all divisions of integers and `f32`; see [Division](#division) |
| GPIO | yes | see [GPIO](#gpio); no synchronous input or groups of pins yet |
| I2C | partly | see [I2C](#i2c); controller only, without DMA |
| UART | partly | see [UART](#uart); no DMA, flow control or other formats than 8N1 |
| Flash | yes | see [Flash](#flash); running code, reading, writing and erasing |
| PIO | yes | see [PIO](#pio); without DMA |
| USB | partly | see [USB](#usb); device only |
| Reboot | yes | `reboot`: into the program in flash or BOOTSEL mode |
| DMA, SPI, ADC, PWM, RTC | no | |
| Low-power modes | no | idle cores wait for interrupts (WFI) |

`regs` defines the registers of all peripherals, including unsupported ones,
but those of shared IPs: the crystal oscillator, the PLLs, the timer, the GPIO
bank, the FIFOs between the cores, the PIOs and the USB controller are in
[`driver_raspberrypi`](../../driver/ip/raspberrypi/README.md), the UARTs are
PL011s of [`driver_arm`](../../driver/ip/arm/README.md), I2C and the SSI of the
flash DW_apb_i2cs and a DW_apb_ssi of
[`driver_synopsys`](../../driver/ip/synopsys/README.md). This crate gives them
addresses, clocks, pins and interrupts. The SPI
controllers, PL022s, have no registers here yet. Drivers share resets, pins and
interrupts through this crate. GPIO, I2C and USB
implement the traits of [the HAL](../../devkit/README.md#hal); the rest of the
APIs here are specific to this SoC and may change.

## Settings

Boards and applications choose them in their `devkit.ncl`
([configuration](../../../docs/configuration.md)).

| target | values | default | |
|---|---|---|---|
| `arch` | `armv6m` | `armv6m` | |
| `boot_mode` | `xip`, `lrun` | `xip` | `xip` runs from flash, `lrun` from SRAM; see [booting](../../../docs/boot.md) |
| `cores` | 1, 2 | 2 | how many cores run threads |
| `programs.app.main_stack_size` | 1024 to 131072 | 8192 | the stack of `main`, in bytes |
| `programs.app.interrupt_stack_size` | 512 to 65536 | 2048 | the stack for interrupts of each core, in bytes |

| setting | values | default | |
|---|---|---|---|
| `soc.flash_type` | `generic`, `w25q` | `generic` | how [the bootloader](../rp2/boot/README.md#rp2040-flash) sets up the flash; cfg `rp2040_flash_type` |
| `soc.sys_clock_hz` | 48000000 to 133000000 | 125000000 | the clock of the cores and peripherals |
| `soc.xosc_hz` | 1000000 to 15000000 | none | the crystal, which the board sets |

The build fails if the PLL cannot make `sys_clock_hz` exactly. `xosc_hz` has to be
a whole number of MHz, and at least 5 MHz for the PLL.

| `code` | default | |
|---|---|---|
| `division` | `ram` | [divisions of integers and `f32`](#division) |
| `float` | `ram` | [additions, subtractions and multiplications of `f32`](../../arch/armv6m/README.md#floating-point) |
| `kernel` | `ram` | see [code placement](../../../docs/code-placement.md) |
| `uart_isr` | `normal` | the interrupt handler of buffered UARTs, and what fills and empties their FIFOs |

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

They are those of [`soc_rp2`](../rp2/README.md#runners), with Raspberry Pi's
OpenOCD and `target/rp2040.cfg`.

## Clocks and time

clk_ref is the crystal. clk_sys is PLL_SYS, with those of the possible settings
that have the fastest VCO, for the least jitter. They are found at build time.
clk_peri, for UARTs, is clk_sys. clk_usb is 48 MHz from PLL_USB, which
`usb::Usb::new` starts.

The bootloader sets clk_sys to 125 MHz (`clocks::DEFAULT_SYS_CLOCK_HZ`), whatever
`sys_clock_hz` is. `soc::init()` changes it to `sys_clock_hz` if the registers
have something else, and leaves it otherwise. UARTs that are on, such as the
bootloader's console, first finish what they transmit, and keep their baud rate.
From then on, clk_peri is `clocks::PERI_CLOCK_HZ`.

`Instant` is the 64-bit microsecond timer, which starts at 0 in `soc::init()`. The
watchdog divides clk_ref for it. Alarm *n* is for the kernel on core *n*. An
alarm is at most 2^31 µs (about 36 minutes) away, as it only compares 32 bits. For
anything later, the kernel sets it again.

`soc::init()` makes the ring oscillator the source of `devkit::random`. As
pico-sdk's `pico_rand` does, its random bit is sampled every 10 µs; each 8 bytes
are 64 of them and the time, mixed by splitmix64, and take about 0.7 ms.

## Cores and locks

Core 1 is started with the boot ROM's protocol. The FIFOs between the cores then
only interrupt the other one, at the lowest priority; their contents mean
nothing. Applications must not use them. If a FIFO is full, the other core is
about to be interrupted anyway.

Two spinlocks of SIO are taken: 30 for atomics and 31 for critical sections. Both
are released at the start, as a reset of only the cores leaves them taken. While
a core waits for a critical section, its interrupts stay on if they were.

## Division

The Cortex-M0+ has no instruction to divide. For `/` and `%` of integers up to 64
bits, and for `/` of `f32`, the compiler calls functions that `divider.rs`
defines, with the divider that SIO has for each core. 64-bit divisions take
several on it, and those of `f32` three.

Interrupts are off for each use of the divider, about 20 cycles, so threads and
interrupt handlers can divide without saving its state. A division that takes
several lets them in between.

The boot ROM's functions of `f32` and `f64` are not used. They take numbers below
2^-126 for 0 and do not know NaN, so their results would not be those of the
other SoCs, and most of those of `f32` are slower than the ones here.
[Math](../../../docs/math.md#measurements) has the times.

## Interrupts

`Interrupt::new(irq, core, handler, arg)` is unsafe: the handler must be safe to
call with `arg` on that core until the `Interrupt` is dropped.

- It starts disabled, with priority 1, of 0 to 3. 0 is the highest, and is also handled
  while the flash is written, if its handler is in RAM. Alarms and interrupts
  between cores use 3.
- It is always handled on the same core, the calling one if `core` is `None`.
- It can be used from any core, by threads with interrupts on. The kernel
  [does this on its core](../../devkit/docs/thread.md#cores), so once `disable` has
  returned or the `Interrupt` is dropped, the handler is not running any more.
- Handlers, and code with interrupts off, can only use those of their own core.
  Handlers must not drop any.

## Registers and pins

`gpio::Pin::new` claims a pin. It fails with `InvalidArgument` if there is no
such pin, and with `InUse` if something else has it. It is connected to nothing
until `set_function`, and after it is dropped. `set_function` also ends the
overrides of the IO bank for the pin.

`gpio::Reader::new(number, pull)` reads a pin without owning it, as the PIOs do
with pins that they only read: any number of readers, and the pin's owner, can
have it, and its input stays on while they do. `set_pull` of a `Pin` and the
pull of a `Reader` are shared: one that differs from what others keep fails with
`InUse`. So do readers of a pin whose owner turned its input off with
`disable_input`, for analog use, and that call while there are readers.

`regs` was generated from `RP2040.svd` of pico-sdk 2.3.1, taking only facts. For
the peripherals that the bus has set and clear aliases
for, `AliasBits`, of `driver_raspberrypi`, changes single bits through them,
without a critical section. SIO, SSI and the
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

`Reader` reads a pin without owning it, whatever drives it, such as a state
machine of a PIO, and implements `InputPin` and `WaitPin`. Its first wait takes
`IoBank0` as the first `Input` does, or fails with `InUse`. A pin is waited for
by one `Input` or `Reader` at a time.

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
[`driver_synopsys`](../../driver/ip/synopsys/README.md#i2c), whose receive FIFO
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
those of [`driver_arm`](../../driver/ip/arm/README.md#pl011), keeping the `Uart`
and its interrupt. `BufferConfig` has the sizes of both buffers (256 bytes), the
core that handles the interrupt (the calling one), and its priority (1).

Fast transfers can lose data while **the other core reads a lot of flash**. The
handler's code then has to wait for the flash. At 1 Mbaud, `uart_isr = "ram"`
together with `kernel = "ram"` prevented this in the
[measurements](#measurements). Interrupt handlers that take long, and critical
sections, can still delay the handler.

## Flash

`init()` makes the flash the one the program boots from, a
[`SharedFlash`](../../devkit/README.md#hal) that can be mapped, for its partitions.
It is read where it runs in place. With `xip`, the partition that the program
runs from cannot be written.

Erasing takes sectors of 4 KB, and writing pages of 256 bytes, with the boot
ROM's functions. These leave the flash with slow 03h reads, so the routine of
the `flash_type` (`flash/<flash_type>.rs`) then sets up fast reads again, as
the bootloader does with it. Both are in assembly and in RAM, as nothing can
run from the flash in between, and debug builds would call helpers in flash
even from Rust in RAM.

`flash::unique_id()` is the number of the flash chip, as the RP2040 has none. It
is read in the same way.

Meanwhile, the other core waits in RAM, and only interrupts of priority 0 whose
handlers are in RAM are handled, or none in debug builds. For them, `init()`
copies the vector table to RAM with `xip`. The others wait for one sector or
page at a time; see [Measurements](#flash-1).

## PIO

```rust
use soc::pio::{Builder, PioId, Program, pio};

let mut sm = Builder::new(&PROGRAM).out_pin(2).pio(PioId::Pio1).claim()?;
sm.start();
```

PIO0 and PIO1, of PIO version 0, are those of
[`driver_raspberrypi`](../../driver/ip/raspberrypi/README.md#pio), which has the
syntax of `pio!` and what a `StateMachine` does. `pio` exports them for this
SoC: `Builder`, `StateMachine`, `Tx`, `Rx`, `claim_group`, `start_in_sync`,
`HalfDuplexSpi`, `PioId`, and `Rp2040`, the `Chip`.

- The state machines run from clk_sys, `sys_clock_hz`.
- They see GPIOs 0 to 29. Flags 0 to 3 can interrupt the system, so `public`
  names get those.
- The interrupts are `Pio00` to `Pio11`, which claims take when they first need
  them, with the `core` and `priority` of their `Builder`, or the calling core
  and priority 1. A PIO fails with `InUse` once both of its lines have other
  settings.
- A PIO is reset when it is first claimed.

Version 1 programs, `Program<V1>`, are build errors here.

## USB

`usb::Usb::new()` starts clk_usb, resets the controller and handles its
interrupt on the calling core. It is the
[`driver_raspberrypi`](../../driver/ip/raspberrypi/README.md#usb) controller as a
full-speed `DeviceController` of [the HAL](../../devkit/README.md#hal), for
[`usb_device`](../../lib/usb_device/README.md). It fails with `Unsupported` if
`sys_clock_hz` is below 52.8 MHz: the controller loses events unless clk_sys is
at least 10% faster than clk_usb (RP2040-E16). Dropping it disconnects and
resets the controller. RP2040-E5, a device that does not leave the reset state
on a busy bus, is only on RP2040B0 and B1, and is not worked around.

`reboot::into_bootsel(disabled)` reboots into the boot ROM's USB boot, without
its mass storage (`DISABLE_MASS_STORAGE`) or PICOBOOT (`DISABLE_PICOBOOT`)
interface if `disabled` says so. `reboot::into_application()` resets all but the
oscillators with the watchdog, which starts the program in flash.

## Measurements

All of them are at 125 MHz with two cores, with release builds and nightly
2026-11-26. They were taken with test applications that are not in this
repository. Times with code in flash depend on where the linker places it, as that
decides what shares the cache.

### Code in RAM

`kernel` took about 10.8 KB, and about 12.2 KB together with `uart_isr` (about
13.0 KB with `devkit.sched_stats`). What a program does not use is left out, so this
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

1 Mbaud with `loopback` and `devkit.sched_stats`, with the interrupt on core 0. There were
180 runs for each case and placement. With futures on core 0 and core 1 reading
a lot of flash, the number of runs that lost data was:

| all in flash | kernel in RAM | kernel and `uart_isr` in RAM |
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
| `Instant` + `Duration` | 0.7 µs for 200 µs, 1.8 µs for about 5,000 s |
| `Instant` - `Instant` | 0.9 µs for 200 µs, 3.1 µs for about 5,000 s |

### Division

Cycles, with the call. With `xip`, the calling code is in flash and `division` in
RAM, so each takes 12 more to get there than with `lrun`.

| | `lrun` | `xip` |
|---|---|---|
| `u32` | 29 | 41 |
| `i32` | 35 | 47 |
| `u64`, both less than 2^32 | 81 | 93 |
| `u64` by 1,000 | 173 | 185 |
| `u64` by 1,000,000 | 237 to 261 | 249 to 273 |
| `u64` by more than 2^32 | 367 | 379 |
| `i64` by 1,000,000 | 318 | 330 |

All of `division` is about 1.6 KB, 0.7 KB of which are for `f32`, and all of
`float` 0.4 KB. Only what a program uses is linked.

### Flash

On a Raspberry Pi Pico, whose flash is a W25Q16JV, with `flash_type = "w25q"`:

| | |
|---|---|
| erasing a sector of 4 KB | 31 to 34 ms |
| writing 256 bytes | 1.1 to 1.3 ms, and 0.66 ms with `lrun` |
| interrupts of 1 ms at priority 0, while erasing for 646 ms | none lost |
| the same at priority 1 | 20 handled |
| stack that writing with `block_on` adds to a thread | 0.6 KB, and 2.6 KB in a debug build |

[`devkit_nvs`](../../lib/nvs/README.md) in a partition of 6 blocks of 4 KB, committing
three keys of 4, 4 and 200 bytes each time:

| | |
|---|---|
| opening | 2 to 6 ms, and 40 to 47 ms after a reset during a compaction |
| the first `get` of a block | 1.2 ms |
| a commit, on average with compactions | 15 ms |
| the longest commit, with a compaction | 107 ms |
| 30 resets at random moments while committing | all commits whole |
