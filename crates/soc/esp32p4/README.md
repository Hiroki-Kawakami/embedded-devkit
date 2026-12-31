# soc_esp32p4

ESP32-P4: two RISC-V cores (RV32IMAFC) at 360 MHz, 768 KB of L2MEM, part of
which is the L2 cache, 8 KB of TCM, and flash that the cache maps. Revisions
before 3 differ from later ones in many registers, and need programs of their
own; only those before 3 are supported so far. The LP core is not used yet. The
bootloader, the boot flash and the runners are those of
[`soc_esp`](../esp/README.md). Peripherals that other Espressif SoCs share are in
[`driver_espressif`](../../driver/ip/espressif/README.md), and those that
Espressif licenses from Synopsys in
[`driver_synopsys`](../../driver/ip/synopsys/README.md); this crate gives them
addresses, clocks, pins and interrupts.

## Support

| | | |
|---|---|---|
| Clocks | partly | the cores at 360 MHz from the CPLL; see [Clocks and time](#clocks-and-time) |
| Threads | yes | two cores |
| PIE | yes | see [PIE](#pie); in threads, for assembly |
| Time | yes | `Instant`; there is no API for the comparators that the kernel does not use |
| Interrupts | yes | `interrupt::Interrupt`, on either core |
| Stack guards | yes | by the stack pointer monitor of the Assist Debug module |
| GPIO | yes | see [GPIO](#gpio); pins 0 to 54 |
| I2C | partly | see [I2C](#i2c); I2C0 as a master, without DMA |
| I2S | partly | see [I2S](#i2s); I2S0 as a master that sends on one line, mono or stereo, and receives 2 or 4 slots on another |
| UART | partly | see [UART](#uart); UART0 and UART1, no DMA, flow control or other formats than 8N1 |
| USB Serial/JTAG | partly | transmitting on its serial port, for consoles |
| USB OTG | partly | see [USB OTG](#usb-otg); both controllers, each as a device or a host, without isochronous endpoints |
| Flash | yes | see [Flash](#flash); running code, reading, writing and erasing |
| TCM | yes | for [code](#code-placement) |
| PSRAM | yes | see [PSRAM](#psram); in the heap, at 20 or 200 MHz |
| Data caches | yes | see [Caches](#caches); writing back and dropping ranges, for DMA |
| LDOs | yes | see [LDOs](#ldos); VO1 to VO4 |
| LEDC | partly | see [LEDC](#ledc); PWM outputs from the crystal, without fades |
| MIPI DSI | partly | see [MIPI DSI](#mipi-dsi); video from memory in burst mode, and DCS commands |
| SD/MMC | partly | see [SD/MMC](#sdmmc); two slots of one or four data lines, up to 40 MHz |
| PPA | yes | see [PPA](#ppa); scaling, rotating, mirroring, blending and filling, without color keys |
| JPEG | partly | see [JPEG](#jpeg); decoding only |
| LP core, LP memory | no | |
| DMA of other peripherals, SPI, MIPI CSI, H.264 and others | no | |
| Low-power modes | no | an idle core waits for interrupts (WFI) |

`regs` defines the registers of the peripherals that this crate controls itself
or does not support yet, of the revision of the target, in `regs/v1/`; those of
`driver_espressif` are there, and those of `driver_synopsys` are not. GPIO, I2C, I2S, LEDC, MIPI DSI and SD/MMC implement the traits of
[the HAL](../../devkit/README.md#hal); the rest of the APIs here are specific to
this SoC and may change.

## Settings

Boards and applications choose them in their `devkit.ncl`
([configuration](../../../docs/configuration.md)).

| target | values | default | |
|---|---|---|---|
| `arch` | `rv32imafc` | `rv32imafc` | |
| `boot_mode` | `xip`, `lrun` | `xip` | `xip` runs from flash, `lrun` from SRAM; see [booting](../../../docs/boot.md) |
| `cores` | 1, 2 | 2 | |
| `programs.app.main_stack_size` | 1024 to 131072 | 8192 | the stack of `main`, in bytes |
| `programs.app.interrupt_stack_size` | 512 to 65536 | 2048 | the stack for interrupts of each core, in bytes |

| setting | values | default | |
|---|---|---|---|
| `soc.revision` | `v1` | `v1` | the revision of the chip: `v1` is those before 3; cfg `esp32p4_revision` |
| `soc.flash_type` | `generic` | `generic` | the flash is read as the boot ROM set it up |
| `soc.cpu_clock_hz` | 360000000 | 360000000 | the clock of the cores |
| `soc.psram_type` | `none`, `ap-hex` | `none` | the PSRAM in the package: `ap-hex` is AP Memory's, or compatible, with 16 data lines; cfg `esp32p4_psram_type` |
| `soc.psram_clock_hz` | 20000000, 200000000 | 200000000 | the clock of the PSRAM |

It fixes `riscv.clic` and `riscv.extra_registers` to `true`.

| `code` | default | |
|---|---|---|
| `kernel` | `ram` | see [code placement](../../../docs/code-placement.md) |
| `uart_isr` | `normal` | the interrupt handler of buffered UARTs, and what fills and empties their FIFOs |

## Memory

| | address | size |
|---|---|---|
| SRAM (`sram`) | `0x4ff40000` | 384 KB, up to `0x4ffa0000` |
| SRAM (`sram_low`) | `0x4ff00000` | 254.9 KB, up to `0x4ff3fba4` |
| TCM (`tcm`) | `0x30100000` | 8 KB |
| Flash | `0x40000000` | set by the board |
| PSRAM | `0x48000000` | read from the chip |
| Bootloader in flash | `0x40002000` | 52 KB |
| [Partition table](../../../docs/partitions.md) | `0x4000f000` | 4 KB |
| Bootloader in SRAM, while it runs | `0x4ff00000` | 64 KB |

L2MEM is `0x4ff00000` to `0x4ffc0000`. The L2 cache takes its end: 256 KB after
a reset, which the bootloader makes 128 KB, so that `sram` ends at
`0x4ffa0000`. Between the two parts, the boot ROM keeps data that its functions
need, from `0x4ff3fba4`, so nothing else uses it. Below that, from
`0x4ff296b8`, its download mode keeps its buffers and stacks, so nothing is
loaded there.

Programs are linked to `sram`. After `.bss`, the rest of it except for the two
stacks is the heap, and `sram_low` is added to it, where the bootloader was. Both
have `DEFAULT`, `INTERNAL` and `DMA`, with cache lines of 64 bytes, as L2MEM is
read and written through the L1 data cache. Core 1 starts on the boot ROM's stack
at the end of `sram_low`, so that part is only added once it runs on its own.

The MMU maps the flash in pages of 64 KB, each at its own offset from
`0x40000000`. Code and data read the same addresses. Partitions start at
`0x40010000`. Those of the application are aligned to pages, and others to 4 KB.

## Runners

| | `devkit flash` | `devkit run` |
|---|---|---|
| `usb` (default) | writes the flash with esptool | also resets the chip; with `lrun`, loads SRAM instead |

They are those of [`soc_esp`](../esp/README.md#runners), through the
USB Serial/JTAG controller. With `lrun`, the boot ROM loads the bootloader and
the program, which has to end before `0x4ff80000`: until the bootloader makes it
smaller, the L2 cache is there. Programs started from the flash with `lrun`, which
the bootloader loads, may use all of `sram`.

## Boot

The boot ROM loads the bootloader from `0x2000` of the flash into SRAM, as an image
of the boot ROM's format: a header for chip 18, revisions 0.0 to 1.99 and DIO at
40 MHz, the segments, a checksum and a SHA-256 hash. The
[bootloader](../esp/boot/README.md)

1. gives the USB PHYs back to [the USB Serial/JTAG controller](#usb-otg), and
   stops the watchdogs that the boot ROM started, and makes the super watchdog,
   which cannot be stopped, feed itself,
2. makes the L2 cache 128 KB,
3. starts the SYSTIMER, moves the cores to [their supply](#core-supply), and
   starts [the clocks](#clocks-and-time), also of [the flash](#flash), and the
   board's console,
4. sets up the [PSRAM](#psram) at its default clock, with `psram_type` set,
5. starts the application if the runner loaded it along with the bootloader,
6. maps all of the flash with the boot ROM's cache functions,
7. loads the application with [`devkit_boot`](../../lib/boot/README.md), writes back
   the L1 data cache and invalidates the instruction caches, so that the cores
   run what was copied.

`soc::init_early()` does the same for what `Reset` copied, before any of it runs.
`soc::init()` stops the watchdogs again, as a debugger may start a program
without the bootloader. For `lrun`, it also sets up the flash with the boot
ROM's functions, speeds it up, and maps it, which the download mode does not.

## Cores

Core 1 waits in the boot ROM for an address to jump to, which the boot ROM only
reads as the core leaves its reset. The kernel starts it by writing its entry
there, resetting it again, and letting it run. It then sets up its own
interrupts, alarm and stack guard. Once core 1 runs, the address is cleared:
otherwise a reset of the chip from USB starts core 1 there again, with the boot
ROM's trap handler, which reports an illegal instruction before the reset.

A critical section turns the interrupts of its core off and takes a lock in
SRAM, with the atomics of the cores.

## PIE

Threads may use PIE, the vector unit of each core, whose registers are the
[extra ones](../../arch/riscv/README.md#extra-registers) of the arch: q0 to q7,
QACC, XACC, UA_STATE, SAR, SAR_BYTES, FFT_BIT_WIDTH and CFG. An interrupt handler
that uses it faults. Any instruction of PIE makes its state Dirty, also those
that only read.

The assembler of Rust does not know its instructions.
`soc::pie_instructions!()`, as the first string of a `global_asm!`, defines those
that are used so far as macros with the names and operands of the manual:

```rust
core::arch::global_asm!(soc::pie_instructions!(), include_str!("loops.S"));
```

CFG and SAR keep what the thread last set, so code that depends on them, or on
memory that is not aligned, sets them first.

On revision 1, a scalar load right after a vector store can still see the old
contents; a `fence` between them prevents that. `esp.vadd.s32` and `esp.vsub.s32`
saturate.

## Core supply

The cores start on a regulator in the chip, which is too weak for both of them
at 360 MHz: once they are busy, what they read from the caches is wrong now and
then, in SRAM and the PSRAM alike. Before it raises the clocks, the bootloader
has the PMU turn on the external DCDC converter, at about 1.25 V, and turns that
regulator off, as ESP-IDF does. Until then, the regulator of the HP system has
the voltage that the eFuse has for the chip, and so has that of the LP system,
which stays on. `soc::init()` does the same if the registers have something
else. The PMU keeps this over resets, until the chip loses power.

From `soc::init()` on, the PVT monitor adjusts that voltage: it measures how fast
the logic of the chip is, which depends on the chip, its temperature and the load
on its supply, and has the PMU raise or lower the DCDC converter's voltage, and
that of the LP system along with it. The thresholds are those of ESP-IDF. Chips
whose eFuse is not calibrated for it stay at 1.25 V.

## Clocks and time

The boot ROM leaves the cores on the 40 MHz crystal. The bootloader powers up
the CPLL, sets it to 360 MHz unless it is, and runs the cores from it, with MEM
and SYS at 180 MHz and APB at 90 MHz, as ESP-IDF does: MEM may be 200 MHz at
most, and APB 100 MHz. `soc::init()` does the same if the registers have
something else. UARTs and I2C are clocked from the crystal, so their speeds do
not depend on the cores' clock.

`Instant` is unit 0 of the SYSTIMER, which counts at 16 MHz, from the crystal,
since the chip started. Comparator n is the alarm of the kernel on core n. The
SYSTIMER is [`driver_espressif`](../../driver/ip/espressif/README.md#systimer)'s.

`soc::init()` makes the random number generator of the LP system the source of
`devkit::random`.

## Floating point

The FPU is for `f32`. For additions, subtractions and multiplications of `f64`,
the compiler calls functions of the boot ROM, whose addresses `rom_float.x` gives
to the linker. They are faster than those of `compiler_builtins`, with the same
results ([math](../../../docs/math.md#measurements)). The others that the ROM has
are not. The addresses are for `revision` `v1`.

## Interrupts

Each core has an interrupt matrix and a CLIC. The matrix of a core routes every
source that is enabled on it to CLIC interrupt 17, or 18 for those of priority 2.
Their handler calls those of all sources that are pending there. The matrix has
the status of sources 0 to 127 only.

`Interrupt::new(source, core, handler, arg)` is unsafe: the handler must be safe
to call with `arg` until the `Interrupt` is dropped. It is handled on `core`, or
on the calling one for `None`. It starts disabled, with priority 1. Those of
priority 2 are handled first when both are pending, and also while the flash is
written, if their handlers are in RAM. Interrupts do not interrupt each other.
Handlers must not drop any.

The kernel takes `FromCpuIntr0` and `FromCpuIntr1` for switching threads on each
core, `FromCpuIntr2` and `FromCpuIntr3` for interrupting each core,
`SystimerTarget0` and `SystimerTarget1` for their alarms, and `AssistDebug` for
stack overflows, on both cores.

On revisions before 3, the threshold of the CLIC is a register of its own rather
than a CSR, which `hold_interrupts` sets.

The cores' `EXT_ILL` CSR, which tells what an illegal instruction was for, does
not report FLW and FSW as instructions of the FPU, so an FPU that is off cannot
be turned on lazily from that trap. The arch saves the FPU's registers when they
are Dirty instead.

## Stack guards

Instead of making the first 32 bytes of a stack inaccessible, the Assist Debug
module interrupts when the stack pointer of a core goes below them. That also
finds frames that skip the guard. The arch turns the monitor off while it moves
the stack pointer between stacks, with `__devkit_stack_monitor_off` and `_on` of
this crate: the stack for interrupts of core 1 comes from the heap, and may be
below a thread's. Both cores take the interrupt, and each reports only its own
overflow, with the PC where it happened.

## Code placement

`[code-memory]` has `tcm`, the TCM, which the cores reach without a cache. Groups
of code set to `tcm` are copied there by `Reset`, as those of `ram` are to SRAM.
None is by default.

## GPIO

```rust
let mut pin = Output::new(53, true)?;
pin.set(false).await?;
let mut touch = Input::new(23, Pull::Up)?;
touch.wait(Trigger::Falling).await?;
```

As on [the ESP32-C6](../esp32c6/README.md#gpio), with pins 0 to 54 and the
second version of the GPIO matrix of `driver_espressif`. The interrupt of all pins is
`GpioIntr0`. GPIO24 and GPIO25 are the USB Serial/JTAG controller's, which the
runners need.

Waiting for a pin has not been tested on hardware yet.

## I2C

```rust
let config = Config { sda: 31, scl: 32, pull_up: true, timeout: Duration::from_millis(20) };
let bus = I2c::new(&config)?;
```

As on [the ESP32-C6](../esp32c6/README.md#i2c), with I2C0, whose clock and
divider are in `HP_SYS_CLKRST`. It has been tested with targets that answer, and
with addresses that nothing acknowledges. Data that is not acknowledged has not
been tested yet.

## I2S

```rust
let config = Config { mclk: Some(30), bclk: 27, ws: 29, mclk_multiple: 256, slot_bits: 32 };
let bus = I2s::new(&config)?;
let output = Transmitter::new(&bus, 26)?;
let input = Receiver::new(&bus, 28)?;
```

`i2s::I2s` is a bus of [the HAL](../../devkit/README.md#hal) on I2S0, on any pins
through the GPIO matrix. It sends on one line, in the format of Philips with two
slots: samples of 16, 24 or 32 bits that fit the slots, stereo, or mono in both.
It receives samples of 16 bits on another line by the same BCLK and WS: 2 slots
that divide the frame, or 4 with `slot_bits` of 32, which is TDM with the frame of
Philips. I2S1, I2S2, sending TDM, and PDM are not supported yet.

- **Clocks.** MCLK is divided from the APLL, which runs while a line does: at
  98.304 MHz or 90.3168 MHz for rates that divide them, and near 125 MHz for
  others. Rates go from 8 kHz to 192 kHz, as far as MCLK stays within 62.5 MHz.
  On the Tab5, 11 rates from 8 to 96 kHz were within 0.003 % of the CPU's timer.
- **Starting and stopping.** The part that sends makes BCLK and WS, so it runs for
  as long as any line does, and sends zeros without data. A line starts and stops
  while it runs, which the other one does not notice. The DMA may only start and
  stop at one point of a frame, or left and right are swapped, or samples shifted
  by bytes: `start` and `stop` wait for WS, for a few frames, with interrupts off
  during a part of each. In 9036 starts from 8 to 192 kHz, all samples were right.
- **DMA.** Channels of the AHB GDMA, of which there are 3 for sending and 3 for
  receiving, go through a ring by up to 16 descriptors in internal memory, and
  interrupt after each block. One that is received has up to 4092 bytes.
- **Flash.** The interrupt handler runs from flash, so it waits while a sector is
  erased, and so do the threads that write. A ring runs out if that takes longer
  than what is queued, as when sectors are erased one after another. On the Tab5,
  with a ring of 30 ms, formatting a partition of 6 sectors, in 137 ms,
  interrupted the sound, and commits to NVS that erased nothing did not. Erasing
  a single sector while playing has not been tested yet.

## UART

As on [the ESP32-C6](../esp32c6/README.md#uart), with UART0 and UART1 at
`0x500ca000` and `0x500cb000`. Their clocks, resets and dividers are in
`HP_SYS_CLKRST`. UART1 has been tested with `loopback`, and UART0 as the
console of the Tab5 on its M5-Bus.

## USB Serial/JTAG

As on [the ESP32-C6](../esp32c6/README.md#usb-serialjtag), at `0x500d2000`.

## USB OTG

There are two controllers. Each is a `usb::UsbDevice`, a
`hal::usb::DeviceController`, or a `usb::UsbHost`, a `hal::usb::HostController`,
one at a time: the other is `InUse` until the first is dropped. Both roles are
[`driver_synopsys`](../../driver/ip/synopsys/README.md#dwc2) in buffer DMA mode.
Isochronous endpoints are not supported.

| | full speed | high speed |
|---|---|---|
| made by | `full_speed`, with the `Pins` | `high_speed` |
| address | `0x50040000` | `0x50000000` |
| PHY | one of the two full-speed ones | a UTMI one, with pins of its own |
| endpoints of a device besides EP0 | 1 to 6, four of them IN | 1 to 15, seven of them IN |
| internal memory of a device | 4 KB | 16 KB |
| channels of a host | 8 | 16 |

A device takes its memory from the heap until it is dropped. The chip does not
switch the 5 V that a host gives to devices: a host takes a `usb::Supply`, whose
pin, if the board gives it one, is high from `start` to `stop`.

The full-speed PHYs are on GPIO24 and GPIO25 and on GPIO26 and GPIO27. From
reset, the USB Serial/JTAG controller has the first one. With GPIO24 and GPIO25,
`connect` of a device and `start` of a host move the USB Serial/JTAG controller to
the other PHY, so that until `disconnect`, `stop` or the drop a PC there does not
see it: its console, `devkit flash` and the debugger are gone. All of them leave
the pads without a device for 100 ms, or the PC would not notice the change.

The setting of the PHYs, `LP_SYS.usb_ctrl`, stays through resets of the chip,
also by a watchdog. The bootloader therefore restores it, and after a reset
the port is back until the application connects again. An application that
hangs right after connecting, or that hangs with the device connected, cannot be
written over USB: hold the reset button to enter the download mode.

## Flash

As on [the ESP32-C6](../esp32c6/README.md#flash), through the L2 cache: the
routine that runs the boot ROM's functions suspends it, and invalidates what was
written in the L1 and L2 caches.

The boot ROM reads the flash at 20 MHz, from the crystal. The bootloader changes
that to 80 MHz, from the SPLL, as ESP-IDF does, and so does `soc::init()` for
`lrun`. Reads stay in DIO mode.

## PSRAM

With `psram_type` set, the bootloader sets up the PSRAM at 200 MHz, whatever
`psram_clock_hz` is. `soc::init()` changes it to `psram_clock_hz` if it runs at
another clock, sets it up if the bootloader did not, and adds all of it to the
heap, as `DEFAULT`, `EXTERNAL` and `DMA`, with cache lines of 64 bytes.
Allocations that name neither `INTERNAL` nor `EXTERNAL` take it for large sizes,
and SRAM for small ones; see [the heap](../../devkit/docs/heap.md#regions).

The PSRAM and the MPLL are powered by LDO VO2, which is off after power-on and is
turned on at 1.8 V first, with the calibration in the eFuse if it has one, or
else 0.9 V × 2. Other resets leave it on. `ldo` keeps it for good. The
reference and multiplier that `Ldo::new` would choose for 1.8 V, 0.8 V × 2.25,
kept the chip from starting after power-on.

The PSRAM has a controller of its own: MSPI2, which the L2 cache reads and writes
through, and MSPI3, for commands. Both are clocked from the MPLL, which is started
at 400 MHz and divided. Their clocks are on after a reset, but reading their
registers before the MPLL runs stops the CPU. Setting it up sets the latencies
of the chip for the clock, checks that a word written to it reads back, and
reads its size, 4 to
64 MB, from its mode registers. The MMU maps it from `0x48000000`, in pages of
64 KB. To change the clock, the latencies are set at the old one, which the new
ones may be too short for, and the rest as when it is set up.

At 200 MHz, it is tuned first: a pattern is written at 20 MHz, then read back at
200 MHz with each phase of the DQS inputs, and with each of 31 settings of the
delay lines, 100 times each. The middle of the longest run of settings that read
it correctly is used. If none do, setting it up panics, as it does when the chip
does not answer. 20 MHz needs no tuning.

On the Tab5, 31 MB were written and checked with three patterns, without errors,
at both clocks and in both boot modes, after power-on and after resets. A loop on
one core wrote 85 MB/s and read 97 MB/s at 200 MHz, and wrote 12 MB/s and read
33 MB/s at 20 MHz. With the cores on the crystal instead, MEM is too slow for
200 MHz: what the cache reads is shifted by 14 bytes.

## Caches

`devkit::cache` writes back and drops ranges of L2MEM through the L1 data
cache, and of the PSRAM through the L1 and the L2 caches, with the boot ROM's
functions. Elsewhere it does nothing. The caches take one operation at a time
from both cores, so a range is done 32 KB at a time, each in a critical section of up to 140 us.

## LDOs

`Ldo::new(channel, millivolts)` turns on VO1 to VO4 at 0.5 to 2.7 V until it is
dropped, as ESP-IDF chooses the reference and the multiplier, with the
calibration of VO3 and VO4 in the eFuse if it has one. `Ldo::pass(channel)`
gives the output the voltage of the LDOs' supply, 3.3 V. VO2 is the PSRAM's.

## LEDC

As on [the ESP32-C6](../esp32c6/README.md#ledc), with 8 channels at
`0x500d3000`, whose clock and reset are in `HP_SYS_CLKRST`. On the Tab5, the
duties set on GPIO22 read back from the pad within 1 per mille.

## MIPI DSI

```rust
let mut dsi = Dsi::new(Some(Ldo::new(3, 2500)?))?;
dsi.open(&Link { lanes: 2, lane_rate_hz: 800_000_000 }).await?;
dsi.write_dcs(0x11, &[]).await?;
let scanout = dsi.start_video(&video, buffer_address).await?;
```

`mipi_dsi::Dsi` is a host of [the HAL](../../devkit/README.md#hal), set up as
ESP-IDF's `esp_lcd` and `mipi_dsi_hal` do it. The host and its DMA controller
are those of [`driver_synopsys`](../../driver/ip/synopsys/README.md#mipi-dsi);
this crate clocks them and has the bridge that feeds the host pixels. It keeps
the LDO that powers the PHY, if the board gives it one.

- **Link.** `open` resets the host and the PHY, and sets the PHY's PLL from the
  20 MHz reference to the closest lane rate it makes, from 80 to 1500 Mb/s, on
  1 or 2 lanes. Commands go at low power, also between frames of video, and wait
  until they are sent; a read is `Unsupported` while video streams.
- **Video.** `start_video` divides the 240 MHz clock to the pixel clock, and
  makes up for the difference in the bridge's front porch, so that frames come at
  the rate asked for. The DW_GDMA copies each frame from memory to the bridge as
  one block; its interrupt starts the next from the address that `set_address`
  gave last, which `address` returns from then on, and wakes `wait_frame`. The
  block is described in internal memory, written through its address without the
  cache. Revisions before 3 send pixels in the format they are stored in: the
  bridge cannot convert them.
- **Underruns.** If the bridge runs out of pixels, which shows as wrong colors,
  it logs an error once for each video.

On the Tab5, video streamed at 61 frames per second with the ILI9881C at 75 MHz,
56 with the ST7121 at 77 MHz and 60 with the ST7123 at 74 MHz, in RGB565 and
RGB888, after power-on and after resets, with panels that reported their power
mode back over the link as on and out of sleep.

## 2D-DMA

The PPA and the JPEG codec reach memory through the 2D-DMA, which has 3 channels
that read and 2 that write. A transfer gets all the channels it needs at once,
and waits in line until they are free; one that waits for its engine lets those
of other engines pass. Only channel 0 can write what the JPEG codec decodes, so
the PPA takes channel 1 if it is free. Transfers start each other in the
interrupt of the channel that writes, and all of its code runs from flash.

## PPA

[`media_engine`](../../lib/media_engine/README.md) is the API for applications.
`ppa` takes the addresses and layouts of pictures: `submit` queues an operation
and returns a `Job` to await, and `chain` does so in interrupt context, with a
hook at its end. One engine scales, rotates and mirrors, the other blends and
fills, and both run at the same time.

- **Formats.** Before revision 3, the first engine reads and writes `Argb8888`,
  `Bgr888`, `Rgb565` and `Yuv420`. It reads `Rgb888` by exchanging red and blue,
  and `Yuv444` through the color converter of the 2D-DMA. Blending also takes a
  foreground in `A8`. No engine writes `Rgb888`.
- **Small last blocks.** If the last block of a picture is smaller than the FIFO
  of the 2D-DMA, a transfer in the order of the blocks never ends. The driver has
  the engine bypass the order for these, as ESP-IDF does.

On the Tab5, in PSRAM and in RGB565, filling 720x1280 took 8.2 ms, rotating
1280x720 by 90 degrees 35 ms, and blending 720x1280 of `A8` 21 ms. The smallest
fill took 64 us from `submit` to the end of `wait`.

## JPEG

[`media_engine`](../../lib/media_engine/README.md) is the API for applications, and
reads the headers of files. `jpeg::Decoding` decodes one frame at a time, as a
whole or in strips, into memory aligned to 64 bytes. `release_strip` gives the
buffer of a strip back, also in interrupt context, and links it to what the
2D-DMA writes next.

The codec does not notice when a file ends too early, so that only the timeout
ends such a frame. The end of the last strip may come without the interrupt of
its descriptor, only with that of the transfer.

On the Tab5, decoding 1280x720 in 4:2:0 to RGB565 in PSRAM took 18 ms, and 28 ms
while each strip of 16 rows in internal memory was rotated by 90 degrees into
PSRAM. 500 of the latter ran in a row while another thread used both engines of
the PPA, with 1 KB of the interrupt stack left.

## SD/MMC

```rust
let pins = Pins { clk: 12, cmd: 13, data: [11, 10, 9, 8] };
let host = Sdmmc::new(Config { slot0: None, slot1: Some(pins), pull_up: true })?;
let card = sdio::Card::init(&host, sdmmc::Config { slot: 1, width: Width::Four, frequency_hz: 40_000_000 }).await?;
```

`sdmmc::Sdmmc` is a host of [the HAL](../../devkit/README.md#hal), set up as
ESP-IDF's `sd_host_sdmmc` does it. The controller is the DW_mshc of
[`driver_synopsys`](../../driver/ip/synopsys/README.md#mobile-storage-host);
this crate clocks it, routes its pins and gives it its descriptors.

- **Slots.** Slot 0 is on its pins of the IO MUX, GPIO43 (CLK), GPIO44 (CMD) and
  GPIO39 to GPIO42 (DAT0 to DAT3), at the strongest drive; slot 1 is on any
  pins, through the GPIO matrix. Both have one or four data lines; eight, the
  switch to 1.8 V and the clocks of UHS-I are not supported yet, nor are card
  detection and write protection: a card is taken to be there, and writable.
  The pins of slot 0 have a supply of their own: `Slot0` takes the LDO, if one
  powers it, as `Ldo::pass(4)` for 3.3 V.
- **Clocks.** The controller runs at 40 MHz from the 160 MHz PLL, and each slot
  divides it for its card, so that the slots do not change each other's clock:
  40 MHz, 20 MHz, and from there down by even dividers, to 400 kHz for cards
  that start. A command sets the divider and the width of its slot when they
  change, and the time that data may take, 100 ms, which the slots share in
  cycles of their clocks.
- **Data.** Buffers are of internal memory or PSRAM that the DMA reaches, of up
  to 64 KB, through 16 descriptors in internal memory that are written through
  its address without the cache. Transfers of 4 KB and more wait for the
  interrupt; shorter ones, and commands, poll, as they end before the
  interrupt would wake a thread.
- **SDIO interrupts.** `CardInterrupt::wait` returns at once while DAT1 is low,
  and otherwise waits for the interrupt of its falling edge.

## Registers

`regs/v1` was generated from the register headers in
`components/soc/esp32p4/register/hw_ver1/soc` of ESP-IDF v6.1, and
`regs::interrupt` from `interrupts.h`, taking only facts. `write`
starts from 0, not from the reset value. A header without the address of its
peripheral in ESP-IDF has no module, and neither has one of a peripheral of
Synopsys.

## Revisions

What differs between revisions before 3 and from 3 on, in ESP-IDF v6.1:

- **Registers**: `hw_ver1` and `hw_ver3` have 48 headers alike and 139 that
  differ. Those of I2C, UART, GPIO, I2S, RMT and the MIPI host are the same or
  nearly; USB Serial/JTAG mostly has new names. The interrupt matrices, clocks
  and resets, PMU, caches, DMA, crypto and eFuse differ widely.
- **Boot ROM**: its functions are at other addresses (before 3,
  `esp32p4.rom.eco0_4*.ld`). What the boot ROM uses of L2MEM while it starts is
  `0x80000` higher from 3 on.
- **Memory**: the L2 cache is at the end of L2MEM before 3, at its start from 3
  on.
- **CLIC**: before 3, the threshold is memory-mapped and `mintstatus` is the
  non-standard CSR `0x346`; from 3 on, both are standard CSRs.
- **ISA**: Zcb, Zcmp and Zcmt are only there from 3 on.
- **Clocks**: the cores run at up to 360 MHz before 3, 400 MHz from 3 on.
- **Images**: the chip revisions that the image header allows are 0 to 199
  before 3, 300 to 399 from 3 on.
