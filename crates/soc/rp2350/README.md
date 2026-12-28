# soc_rp2350

RP2350: two Cortex-M33 cores, in the Secure state, or two Hazard3 RISC-V cores,
in machine mode, as `arch` selects, 520 KB of SRAM and external QSPI flash. The
bootloader and the runners are those of [`soc_rp2`](../rp2/README.md).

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
| PIO | yes | see [PIO](#pio); without DMA |
| USB | partly | see [USB](#usb); device only |
| Reboot | yes | `reboot`: into the program in flash or BOOTSEL mode |
| PSRAM, DMA, SPI, HSTX, ADC, PWM | no | |
| Non-secure state, TrustZone, security features | no | |
| User mode, Hazard3's bit manipulation and code size extensions | no | |
| Low-power modes | no | idle cores wait for interrupts (WFI) |

`regs` defines the registers of the peripherals, including unsupported ones,
but those of shared IPs: the crystal oscillator, the PLLs, the timers, the GPIO
bank, the FIFOs between the cores, the PIOs and the USB controller are in
[`driver_raspberrypi`](../../driver/ip/raspberrypi/README.md), the UARTs are
PL011s of [`driver_arm`](../../driver/ip/arm/README.md), I2C DW_apb_i2cs of
[`driver_synopsys`](../../driver/ip/synopsys/README.md). This crate gives them
addresses, clocks, pins and interrupts. The SPI controllers, PL022s, and the OTP
controller have no registers here, the TRNG only those its source of random
numbers uses, and neither have the Cortex-M33
registers (PPB) or the CSRs of the Hazard3s. Drivers share resets, pins and interrupts through this crate.
GPIO, I2C and USB implement the traits of [the HAL](../../devkit/README.md#hal); the rest
of the APIs here are specific to this SoC and may change.

## Settings

Boards and applications choose them in their `devkit.ncl`
([configuration](../../../docs/configuration.md)).

| target | values | default | |
|---|---|---|---|
| `arch` | `armv8m`, `rv32imac` | `armv8m` | the Cortex-M33s or the Hazard3s |
| `boot_mode` | `xip`, `lrun` | `xip` | `xip` runs from flash, `lrun` from SRAM; see [booting](../../../docs/boot.md) |
| `cores` | 1, 2 | 2 | how many cores run threads |
| `programs.app.main_stack_size` | 1024 to 131072 | 8192 | the stack of `main`, in bytes |
| `programs.app.interrupt_stack_size` | 512 to 65536 | 2048 | the stack for interrupts of each core, in bytes |

| setting | values | default | |
|---|---|---|---|
| `soc.package` | `qfn60`, `qfn80` | `qfn60` | 30 GPIOs (RP2350A) or 48 (RP2350B); cfg `rp2350_package` |
| `soc.sys_clock_hz` | 48000000 to 150000000 | 150000000 | the clock of the cores and peripherals |
| `soc.xosc_hz` | 1000000 to 15000000 | none | the crystal, which the board sets |

The build fails if the PLL cannot make `sys_clock_hz` exactly. `xosc_hz` has to be
a whole number of MHz, and at least 5 MHz for the PLL.

| `code` | default | |
|---|---|---|
| `float` | `normal` | with `rv32imac`, [arithmetic of `f32`](../../arch/riscv/README.md#fpu) |
| `kernel` | `ram` | see [code placement](../../../docs/code-placement.md) |
| `uart_isr` | `normal` | the interrupt handler of buffered UARTs, and what fills and empties their FIFOs |

## Memory

| | address | size |
|---|---|---|
| SRAM | `0x20000000` | 520 KB |
| Flash | `0x10000000` | set by the board |
| Bootloader in flash | `0x10000000` | 12 KB |
| [Partition table](../../../docs/partitions.md) | `0x10003000` | 4 KB |
| Bootloader in SRAM, while it runs | `0x2007c000` | 24 KB |

The rest of the flash is for the partitions, which are aligned to 4 KB. After
`.bss`, the rest of SRAM except for the two stacks is the heap, with `DEFAULT`,
`INTERNAL` and `DMA`.

## Runners

| | `devkit flash` | `devkit run` |
|---|---|---|
| `usb` (default) | writes the flash with picotool | also reboots the board |
| `swd` | writes the flash with OpenOCD | also resets the chip; with `lrun`, loads the bootloader and the application to SRAM instead |

They are those of [`soc_rp2`](../rp2/README.md#runners), with Raspberry Pi's
OpenOCD and `target/rp2350.cfg`, which is given all four cores. The runners
reach the chip through core 0 of whichever cores it runs, and before they reset
it, write `OTP.ARCHSEL` for the cores of `arch`. A watchdog reset keeps it, so
the boot ROM starts those cores. Through a Hazard3, they access memory over the
system bus of its debug module: a write through the hart that resets the chip
leaves the debug module busy for good.

The watchdog resets the chip a few milliseconds after the write that enables
it, not during it: if the reset interrupts an access through the Cortex-M33s
and the Hazard3s start, their access port waits for good, until the power is
cut. Before that, the halted core is resumed in a loop in SRAM, so that OpenOCD
writes back the registers it used while it was halted there, not into the
program that the reset starts. After the reset, the runner points OpenOCD's
flash driver at the cores of `arch`.

## Debugging

- A chip that no core answers on comes back with a rescue reset: OpenOCD
  started with `-c "set RESCUE 1"`, then `reset init`. The flash (from
  `0x10000020`) is only readable after `reset init`, whose script sets it up
  with the boot ROM. If the access port still waits, only cutting the power
  helps.
- While all cores are unavailable, memory read through the access port of the
  Cortex-M33s reads 0, whatever is there. The debug module of the Hazard3s can
  still be read with `riscv dmi_read`, also while examining them fails.
- `PSM.WDSEL` for a watchdog reset of all but the oscillators is `0x01fffff3`.
  The RP2040's value, `0x0001fffc`, resets only the oscillators and stops the
  cores.
- The triggers of the Hazard3s cannot be watchpoints for writes.

## Clocks and time

clk_ref is the crystal. clk_sys is PLL_SYS, with those of the possible settings
that have the fastest VCO, for the least jitter. They are found at build time.
clk_peri, for UARTs and I2C, is clk_sys. clk_usb is 48 MHz from PLL_USB, which
`usb::Usb::new` starts.

The bootloader sets clk_sys to 150 MHz (`clocks::DEFAULT_SYS_CLOCK_HZ`), whatever
`sys_clock_hz` is. `soc::init()` changes it to `sys_clock_hz` if the registers
have something else, and leaves it otherwise. UARTs that are on, such as the
bootloader's console, first finish what they transmit, and keep their baud rate.
From then on, clk_peri is `clocks::PERI_CLOCK_HZ`.

`Instant` is the 64-bit microsecond timer TIMER0, which starts at 0 in
`soc::init()`. A tick generator of TICKS divides clk_ref for it. Alarm *n* is for
the kernel on core *n*. An alarm is at most 2^31 µs (about 36 minutes) away, as
it only compares 32 bits. For anything later, the kernel sets it again. TIMER1 is
free.

`soc::init()` makes the TRNG the source of `devkit::random`. As pico-sdk's
`pico_rand` does, each 8 bytes come from 192 raw samples of its ring
oscillator, past its decorrelators and checks, mixed by splitmix64.

## Cores and locks

Core 1 is started with the boot ROM's protocol, at the vector table of core 0,
or with its `mtvec` on the Hazard3s. Then a doorbell of SIO interrupts the other
core, at the lowest priority.
Applications must not use doorbell 0. The FIFOs are free once core 1 runs.

The spinlocks of SIO are not used, as writes to some other registers of SIO also
release them (RP2350-E2). Critical sections take an atomic in SRAM instead. While a
core waits for a critical section, its interrupts stay on if they were.

Each Cortex-M33 sets `ACTLR.EXTEXCLALL` when it starts, as `soc::init_early()`
and the start of core 1 do. Without it, or MPU regions that mark SRAM shareable,
a core checks its exclusive accesses only against its own monitor, not the
global one, and atomics shared between the cores break. The Hazard3s always use
the global monitor.

## Interrupts

`Interrupt::new(irq, core, handler, arg)` is unsafe: the handler must be safe to
call with `arg` on that core until the `Interrupt` is dropped.

- It starts disabled, with priority 1, of 0 to 15. 0 is the highest, and is
  also handled while the flash is written, if its handler is in RAM. Alarms and
  interrupts between cores use 15.
- It is always handled on the same core, the calling one if `core` is `None`.
- It can be used from any core, by threads with interrupts on. The kernel
  [does this on its core](../../devkit/docs/thread.md#cores), so once `disable` has
  returned or the `Interrupt` is dropped, the handler is not running any more.
- Handlers, and code with interrupts off, can only use those of their own core.
  Handlers must not drop any.

Each core has its own of the interrupts of SIO, such as `SioBell`; the others
reach both cores.

On the Hazard3s, the external interrupts of Xh3irq go to the arch's trap, where
the handler takes each with `meinext`, which lets those of higher priorities
preempt it. `Spare0` is taken: the kernel forces it, at the lowest priority, to
make a trap to switch threads in. PMP region 0, applied to machine mode with
Xh3pmpm, is the guard of the stack in use.

## Registers and pins

`gpio::Pin::new` claims a pin. It fails with `InvalidArgument` if the package has
no such pin, and with `InUse` if something else has it. It is connected to
nothing until `set_function`, and after it is dropped. `set_function` also ends
the isolation of the pad, which the pads have after a reset.

`gpio::Reader`, and the pulls that pins and readers share, are as
[those of the RP2040](../rp2040/README.md#registers-and-pins). A reader also ends
the isolation of the pad.

`regs` was generated from `RP2350.svd` of pico-sdk 2.3.1, taking only facts. For
the peripherals that the bus has set and clear aliases
for, `AliasBits`, of `driver_raspberrypi`, changes single bits through them,
without a critical section. SIO and the PPB have
none. `write` starts from 0, not from the reset value.

## GPIO

As [that of the RP2040](../rp2040/README.md#gpio): `Output` and `Input`, which
implement `OutputPin`, `SyncOutputPin`, `InputPin` and `WaitPin`, and `Reader`,
which waits too. The first `Input`, or the first wait of a `Reader`, takes
`IoBank0` on the calling core for good. Pins from 32 on, of
`qfn80`, use the upper registers of SIO.

To make edges on a pin without wiring it, drive it with its output enable in
SIO. The pulls do not work for that: after a change to the pull-down, the pin
reads high (erratum RP2350-E9). The pad's `INOVER` does not reach interrupts.

## I2C

As [that of the RP2040](../rp2040/README.md#i2c). The pins follow the same
pattern, up to the last one of the package:

| | SDA pins | SCL pins |
|---|---|---|
| `I2c0` | 0, 4, 8, … , 44 | 1, 5, 9, … , 45 |
| `I2c1` | 2, 6, 10, … , 46 | 3, 7, 11, … , 47 |

Only a bus without targets has been tried on hardware, which answered `AddressNack`.

## UART

As [that of the RP2040](../rp2040/README.md#uart), with these pins:

| | TX pins | RX pins |
|---|---|---|
| `Uart0` | 0, 12, 16, 28, 32, 44 | 1, 13, 17, 29, 33, 45 |
| `Uart1` | 4, 8, 20, 24, 36, 40 | 5, 9, 21, 25, 37, 41 |

The UARTs on the pins of their CTS and RTS (`Function::UartAux`) are not
supported yet.

## Flash

`init()` makes the flash the one the program boots from, a
[`SharedFlash`](../../devkit/README.md#hal) that can be mapped, for its partitions.
It is read where it runs in place, in the mode that the boot ROM found when it
booted: it tries quad reads (EBh) and falls back to slower ones. With `xip`, the
partition that the program runs from cannot be written.

Erasing takes sectors of 4 KB, and writing pages of 256 bytes, with the boot
ROM's functions. Afterwards, the function that the boot ROM left in boot RAM sets
up the reads again. `init()` copies it to SRAM, as boot RAM cannot run code. Both
are in assembly and in RAM, as nothing can run from the flash in between.

Meanwhile, the other core waits in RAM, and only interrupts of priority 0 whose
handlers are in RAM are handled, or none in debug builds. For them, `init()`
copies the vector table of the Cortex-M33s to RAM with `xip`.

## PIO

PIO0, PIO1 and PIO2, of PIO version 1, are those of
[`driver_raspberrypi`](../../driver/ip/raspberrypi/README.md#pio), as
[on the RP2040](../rp2040/README.md#pio), with `PioId::Pio2` and `Rp2350`, the
`Chip`, and `HalfDuplexSpi`. Programs of both versions run here.

- The state machines run from clk_sys, `sys_clock_hz`.
- All 8 flags can interrupt the system. The interrupts are `Pio00` to `Pio21`,
  with priority 1 of 0 to 15 by default.
- With `qfn60`, the PIOs see GPIOs 0 to 29. With `qfn80`, a PIO sees GPIOs 0 to
  31 or 16 to 47, whichever the pins of its first claim fit, 0 to 31 if both;
  it keeps that window while it has state machines.
- `rx_register` and `set_rx_register` read and write the RX FIFO's entries.

## USB

`usb::Usb` and `reboot` are as [on the RP2040](../rp2040/README.md#usb), but for
the clock check: `Usb::new` takes any `sys_clock_hz`. Writing MAIN_CTRL in
`init` also clears its PHY_ISO, which isolates the PHY from reset.
`reboot::into_bootsel` calls the boot ROM's `reboot`, which reboots 10 ms later.
