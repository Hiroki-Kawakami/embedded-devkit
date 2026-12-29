# soc_esp32c6

ESP32-C6: one RISC-V core (RV32IMAC) at up to 160 MHz, 512 KB of SRAM and flash
that the cache maps. The low-power core, Bluetooth and 802.15.4 are not used;
`wifi` is the Wi-Fi MAC as a soft MAC. The
bootloader, the boot flash and the runners are those of
[`soc_esp`](../esp/README.md). Peripherals that other Espressif SoCs share are in
[`driver_espressif`](../../driver/ip/espressif/README.md); this crate gives them
addresses, clocks, pins and interrupts.

## Support

| | | |
|---|---|---|
| Clocks | partly | see [Clocks and time](#clocks-and-time) |
| Threads | yes | one core |
| Time | yes | `Instant`; there is no API for the comparators that the kernel does not use |
| Interrupts | yes | `interrupt::Interrupt` |
| Stack guards | yes | by the stack pointer monitor of the Assist Debug module |
| GPIO | yes | see [GPIO](#gpio); pins 0 to 30 |
| I2C | partly | see [I2C](#i2c); the HP controller as a master, without DMA |
| UART | partly | see [UART](#uart); UART0 and UART1, no DMA, flow control or other formats than 8N1 |
| USB Serial/JTAG | partly | transmitting on its serial port, for consoles |
| Flash | yes | see [Flash](#flash); running code, reading, writing and erasing |
| LEDC | partly | see [LEDC](#ledc); PWM outputs from the crystal, without fades |
| Modem | partly | see [Modem](#modem); what Wi-Fi needs |
| Wi-Fi | partly | see [Wi-Fi](#wi-fi); a soft MAC on 2.4 GHz at legacy and HT rates, as a station |
| LP core, LP memory, Bluetooth, 802.15.4 | no | |
| DMA, SPI, RMT, ADC, TWAI and others | no | |
| Low-power modes | no | an idle core waits for interrupts (WFI) |

`regs` defines the registers of the peripherals that this crate controls itself
or does not support yet; those of `driver_espressif` are there. GPIO, I2C, LEDC
and Wi-Fi implement the traits of [the HAL](../../devkit/README.md#hal); the rest of the
APIs here are specific to this SoC and may change.

## Settings

Boards and applications choose them in their `devkit.ncl`
([configuration](../../../docs/configuration.md)).

| target | values | default | |
|---|---|---|---|
| `arch` | `rv32imac` | `rv32imac` | |
| `boot_mode` | `xip`, `lrun` | `xip` | `xip` runs from flash, `lrun` from SRAM; see [booting](../../../docs/boot.md) |
| `cores` | 1 | 1 | |
| `programs.app.main_stack_size` | 1024 to 131072 | 8192 | the stack of `main`, in bytes |
| `programs.app.interrupt_stack_size` | 512 to 65536 | 2048 | the stack for interrupts, in bytes |

| setting | values | default | |
|---|---|---|---|
| `soc.flash_type` | `generic` | `generic` | the flash is read in DIO mode at 40 MHz |
| `soc.cpu_clock_hz` | 80000000, 160000000 | 160000000 | the clock of the core |
| `soc.wireless` | `true`, `false` | `false` | the [Wi-Fi](#wi-fi), which the board registers; cfg `esp32c6_wireless` |

| `code` | default | |
|---|---|---|
| `kernel` | `ram` | see [code placement](../../../docs/code-placement.md) |
| `uart_isr` | `normal` | the interrupt handler of buffered UARTs, and what fills and empties their FIFOs |

## Memory

| | address | size |
|---|---|---|
| SRAM | `0x40800000` | 505.5 KB, up to `0x4087e610` |
| Flash | `0x42000000` | set by the board |
| Bootloader in flash | `0x42000000` | 60 KB |
| [Partition table](../../../docs/partitions.md) | `0x4200f000` | 4 KB |
| Bootloader in SRAM, while it runs | `0x40866d08` | 16 KB |

Above `0x4087e610`, the boot ROM keeps its `.bss` and `.data`, which its
functions need, so nothing else uses it. From `0x4086ad08`, its download mode
keeps its buffers and stack, so nothing is loaded there; the bootloader is just
below. `lrun` programs have to end before the bootloader, whichever way they are
loaded.

The MMU maps the flash in pages of 64 KB, each at its own offset from
`0x42000000`. Code and data read the same addresses. Partitions start at
`0x42010000`. Those of the application are aligned to pages, and others to 4 KB. After `.bss`, the rest of
SRAM except for the two stacks is the heap, with `DEFAULT`, `INTERNAL` and `DMA`.

## Runners

| | `devkit flash` | `devkit run` |
|---|---|---|
| `usb` (default) | writes the flash with esptool | also resets the chip; with `lrun`, loads SRAM instead |

Both work through the USB Serial/JTAG controller, which the boot ROM can always
be reached through: esptool resets the chip into the boot ROM's download mode
with DTR and RTS. An application that turns the controller off, or uses its pins
for something else, needs the BOOT button held at reset instead.

With `lrun`, the boot ROM loads the program along with the bootloader, which
starts it ([booting](../../../docs/boot.md#boot-modes)). The runners of all
Espressif SoCs are in [`soc_esp`](../esp/README.md#runners). esptool
leaves the port without resetting the chip then. Closing it
with both DTR and RTS low would still reset it, so the runner gives esptool a
reset sequence that ends with both high.

For the same reason, a terminal that opens the port with DTR and RTS low resets
the chip. Most open it with both high, which does not.

## Boot

The boot ROM loads the bootloader from the start of the flash into SRAM, as an
image of the boot ROM's format: a header for chip 13 and DIO at 40 MHz, the
segments, a checksum and a SHA-256 hash. The CLI makes it from the bootloader's
ELF file. The [bootloader](../esp/boot/README.md)

1. stops the watchdogs that the boot ROM started, and makes the super watchdog,
   which cannot be stopped, feed itself,
2. sets the core's clock to its default, starts the SYSTIMER and sets up the
   board's console,
3. starts the application if the runner loaded it along with the bootloader,
4. maps all of the flash with the boot ROM's cache functions,
5. loads the application with [`devkit_boot`](../../lib/boot/README.md).

`soc::init()` stops the watchdogs again, as a debugger may start a program
without the bootloader. It then turns off the filters of the access permission
management, which after a reset let only the CPU reach memory, not DMA, and
sets up the PMU's power modes, the regulators' voltages from eFuse and the
bandgap's offset code from eFuse, as ESP-IDF does. For `lrun`, it also sets up the flash with the boot ROM's
`esp_rom_spiflash_attach`, for slow reads, and maps it, which the download mode
does not.

## Clocks and time

After a power-on reset, the boot ROM runs the core from the 40 MHz crystal;
after other resets, it may run it from the 480 MHz PLL. The bootloader divides
the PLL down to 160 MHz (`clocks::DEFAULT_CPU_CLOCK_HZ`) if the core is on it,
and leaves the crystal alone. `soc::init()` starts the PLL again from the
crystal and calibrates it, as ESP-IDF does, since the boot ROM's calibration is
off enough for the radio to receive nothing, then runs the core from it at
`cpu_clock_hz` and tells the boot ROM's functions that frequency. The flash's
clock follows the PLL with the divider the boot ROM set. UARTs and I2C are
clocked from the 40 MHz crystal, so their speeds do not depend on the core's
clock.

It also stores the crystal's frequency where the boot ROM's functions read it.

`Instant` is unit 0 of the SYSTIMER, which counts at 16 MHz, from the crystal,
since the chip started. Comparator 0 is the kernel's alarm. The SYSTIMER is
[`driver_espressif`](../../driver/ip/espressif/README.md#systimer)'s.

## Floating point

The core has no FPU. For additions, subtractions and multiplications of `f32` and
`f64`, and comparisons of `f64`, the compiler calls functions of the boot ROM, whose
addresses `rom_float.x` gives to the linker. They are faster than those of
`compiler_builtins` and [`arch_riscv`](../../arch/riscv/README.md#fpu), with the same
results ([math](../../../docs/math.md#measurements)). The others that the ROM has
are not.

## Modem

`modem` has what a driver of the radio needs of the SoC:

| | |
|---|---|
| `enable(module)`, `disable(module)` | the clocks of the modem that `Wifi`, `Phy`, `PhyCalibration`, `Coexistence` or `Etm` needs, counted per user, from any context; the first also keeps the modem's clock domains running while the chip is active |
| `set_wifi_initialized` | once set, the MAC and baseband of Wi-Fi keep their clocks when disabled |
| `clock_bits`, `reset_wifi_mac` | the clocks that are on, and a reset of the MAC |
| `mac_address(index)` | from eFuse: the station's, the access point's and Bluetooth's |
| `random()`, `fill_random` | random only while the radio is on; `fill_random` is the source of `devkit::random` |
| `slow_clock_period()` | the low-power clock's period, measured against the crystal in about 8 ms, also stored for the boot ROM's functions |

## Wi-Fi

`wifi::Wifi::new()` is the Wi-Fi MAC, once; `InUse` after that. It implements
`hal::wlan::Mac`, for the station's interface, with the address of eFuse:

- **Start** turns on the modem's clocks, the PHY and the MAC, tunes channel 1,
  and takes the `WifiMac` interrupt. The first start of each boot calibrates
  the PHY in full, and takes about 55 ms; later starts wake it with the results kept
  in RAM. Nothing is stored. The PHY tracks the temperature every second while
  the radio runs, from a task of the executor that started it. `stop` turns all
  of it off.
- **Receiving** goes through 12 buffers of 1700 bytes, which the frames are
  copied out of and given back at once. While none is free, frames are lost.
  Frames that the hardware reports with an error are dropped.
- **Filters** are those of the station's interface: `Scan` lets in management
  frames of any BSS, `Bss` the frames of one, and `Monitor` turns off the
  checks of addresses and acknowledgements of the sniffer's interface.
- **Transmitting** uses queue 0, one PPDU at a time, at the power of the
  PHY's table for the rate and width, as are the acknowledgements and CTS
  that it sends, both at most `set_max_power`. Each try is programmed again,
  with the AIFSN of `set_contention` and a backoff from a window that doubles
  from its smallest to its largest; by default AIFSN 2 and 3 to 63 slots. A
  try that does not end within 100 ms fails with `Timeout`. A Block Ack
  Request waits for a Block Ack.
- **HT**: MCS 0 to 7, one stream, BCC, 20 or 40 MHz, long or short guard
  interval. An A-MPDU is a chain of the MPDUs' buffers, with the delimiters
  and padding that the hardware adds and as many zero-length delimiters as
  the receiver's MPDU start spacing needs; it holds up to 64 MPDUs, as long as
  the MCS allows (6490 to 65535 bytes at 40 MHz, half at 20 MHz). At 40 MHz,
  one longer than the 20 MHz limit has a shorter length for 20 MHz too, which
  the hardware falls back to; the MPDUs after that point then count as not
  sent. The Block Ack comes back as the hardware received it.
- **Block Ack as recipient**: 4 agreements, by address and TID, for which the
  hardware answers A-MPDUs and Block Ack Requests, with a window of 64.
  Agreements are written while the MAC is awake, and again after a reset.
- **Capabilities**: 40 MHz, short guard interval at both widths, RX STBC of
  one stream, A-MPDUs of 8191 bytes, no MPDU start spacing; for HE, the MAC
  and PHY capabilities that ESP-IDF v6.1 offers, with HE-MCS up to 9.
- **HE**: HE SU and ER SU, MCS 0 to 9, one stream at 20 MHz, BCC, with DCM at
  MCS 0 and 1, and any guard interval and HE-LTF. Every HE PPDU is an A-MPDU:
  a single MPDU goes as an S-MPDU, which asks for an Ack with a bit of the
  buffer's prefix, without which APs do not answer it; an A-MPDU holds what
  fits in the longest PPDU at its rate, with zero-length delimiters for the
  receiver's spacing at that rate. `set_he` writes the AID, the BSS Color
  (which the PPDUs carry, and which lets the receiver doze through other
  BSSs' PPDUs), the Default PE Duration, the packet extension and whether ER
  SU is answered, while the MAC is awake and again after a reset. HE PPDUs
  are received as they are, with their rate.
- **Sleeping** halts the MAC and turns off the PHY and the modem's Wi-Fi
  clocks, in the order of ESP-IDF's modem sleep. Waking turns them on in
  reverse, the PHY with the results kept in RAM, in under 0.4 ms. The channel
  stays tuned. The PHY does not track the temperature while asleep.
- **Received frames** carry the time their first bit came in, from the MAC's
  microsecond counter in the buffer's metadata, and their rate and whether
  they came in an A-MPDU, from its SIGNAL fields; each MPDU of an A-MPDU
  comes on its own.
- **Channels**: the MAC is halted while the PHY tunes, at 20 MHz or at the
  centre of 40 MHz; the secondary channel above takes primary channels 1 to
  9, below 5 to 13.
- **Errors**: on an error that the MAC reports, or after 3 tries in a row that
  time out, the MAC is reset and set up again on its channel with its filter,
  the PHY as it is. Frames received and not taken yet are lost.
- **Crypto**: WEP, TKIP, CCMP-128 and GCMP-128/256 in the hardware, with up
  to 4 group keys and 21 pairwise ones of `add_key`. A frame with the
  Protected bit to a peer with a pairwise key goes encrypted with it, the
  header and PN as the station wrote them; frames from a peer with a key come
  decrypted, their MIC checked and left out. Without any key, decryption is
  off, and protected frames come as they were sent. Keys are written while
  the MAC is awake, and again after a reset.

The PHY is libphy of ESP-IDF v6.1, Espressif's, in `phy_blob/` with the PHY
functions of the boot ROM that it calls, under the [Apache License 2.0](phy_blob/LICENSE).
Its code meant for RAM runs from the flash. An application that does not use the
Wi-Fi links none of it.

## Interrupts

The interrupt matrix routes every source that is enabled to CPU interrupt 1, or
to CPU interrupt 2 for those of priority 2. Their handler calls those of all
sources that are pending there. The CPU interrupts are set up with the boot ROM's
functions, as the interrupt controller's registers alone do not reach the core.

`Interrupt::new(source, core, handler, arg)` is unsafe: the handler must be safe
to call with `arg` until the `Interrupt` is dropped. `core` may only be `None`
or 0. It starts disabled, with priority 1. Those of priority 2 are handled first
when both are pending, and also while the flash is written, if their handlers
are in RAM. Interrupts do not interrupt each other. Handlers must not drop any.

The kernel takes `FromCpuIntr0` for switching threads, `SystimerTarget0` for its
alarm, and `AssistDebug` for stack overflows.

## Stack guards

Instead of making the first 32 bytes of a stack inaccessible, the Assist Debug
module interrupts when the stack pointer goes below them; its interrupt needs
the `RLS` bit as well as the `ENA` one, which alone only records. That also
finds frames that skip the guard. Traps switch to the stack for interrupts
before they save anything, so a thread's registers only go on its own stack
when it is switched away from. The arch checks that there is room for them
then. The arch turns the monitor off while it moves the stack pointer between
stacks, with `__devkit_stack_monitor_off` and `_on` of this crate.

## GPIO

```rust
let mut led = Output::new(15, true)?;
led.set(false).await?;
let mut button = Input::new(9, Pull::Up)?;
button.wait(Trigger::Falling).await?;
```

`Pin::new` claims a pin, fails with `InvalidArgument` if there is no such pin and
with `InUse` if something else has it. It connects the pin to the GPIO matrix,
with nothing driving it, also after it is dropped. `Output` drives a pin until it
is dropped. `Input` reads one, with a pull, and can wait for it. They implement
`OutputPin` and `SyncOutputPin`, through the set and clear registers, and
`InputPin` and `WaitPin`.

The first `Input` takes the interrupt of all pins, and keeps it for good. A wait
turns the pin's interrupt on, and the handler turns it off when it comes.

Peripherals use any pins through the GPIO matrix. GPIO12 and GPIO13 are the USB
Serial/JTAG controller's, which the runners need.

## I2C

```rust
let config = Config { sda: 22, scl: 23, pull_up: true, timeout: Duration::from_millis(20) };
let bus = SharedBus::new(I2c::new(&config)?);
let target = Device::new(bus, i2c::Config { address: Address::seven(0x38), frequency_hz: 400_000 });
target.write_read(&[0x02], &mut data).await?;
```

An `I2c` owns the controller, both pins and its interrupt, and fails with `InUse`
if something is taken. The pins are open-drain. It is an `i2c::Bus` as a
controller; there is no target mode.

- **Speeds** are up to 1 MHz, with ESP-IDF's timing. Frequencies that the
  registers cannot hold, and operations without bytes, fail with `Unsupported`.
  Addresses of 7 and 10 bits work.
- **`timeout`** is how long a transaction may take. Then it fails with
  `Timeout`, SCL is clocked 9 times for a target that holds SDA low, and the
  controller is reset. The controller also fails with `Timeout` by itself if
  SCL is held low for long.
- **Dropping** a transaction stops the controller.

How [`driver_espressif`](../../driver/ip/espressif/README.md#i2c) cuts a transaction into the
controller's commands is described there. Transfers to a target that answers
have been tested on the [ESP32-P4](../esp32p4/README.md#i2c), whose controller is
the same. Data that is not acknowledged has not been tested on either.

## UART

```rust
let config = Config { tx: 16, rx: 17, baud_rate: 115_200, loopback: false };
let uart = Uart::new(UartId::Uart0, &config)?;
let (mut tx, mut rx) = uart.buffered(&BufferConfig::default())?;
```

A `Uart` owns the peripheral and both pins, which can be any. It fails with
`InvalidArgument` if a pin does not exist or the baud rate cannot be made from
the crystal, and with `InUse` if something is taken. If the UART is already
clocked, as UART0 is by the boot ROM, it first waits until what is in its FIFO is
transmitted. `loopback` receives what is transmitted instead of the RX pin.

`UartId` transmits by polling without owning the UART, for consoles. There must
be a `Uart`, or `configure` has started it and its TX pin without owning them,
for the console of a bootloader. A `Uart` made later takes them over.
`is_enabled` tells whether it is on. Receiving needs `buffered`, whose halves are those of
[`driver_espressif`](../../driver/ip/espressif/README.md#uart), keeping the `Uart` and its
interrupt.

## USB Serial/JTAG

`usb_serial_jtag::PORT` transmits by polling, and `buffered(size)` with a buffer
that its interrupt empties. Both drop output while the host does not read, for
50 ms and then until it reads again, so that nothing waits for good without a
terminal. See [`driver_espressif`](../../driver/ip/espressif/README.md#usb-serialjtag).

## LEDC

```rust
let mut pwm = Pwm::new(&Config { pin: 0, frequency_hz: 5000, bits: 12 })?;
pwm.set_duty(pwm.max_duty() / 4).await?;
```

`ledc::Pwm` is a PWM of [the HAL](../../devkit/README.md#hal) on any pin, from the
first of the 6 channels of the LEDC that is free, clocked from the 40 MHz crystal.
Outputs of the same frequency and bits share one of the 4 timers. The output is
low until a duty is set, and again once it is dropped. See
[`driver_espressif`](../../driver/ip/espressif/README.md#ledc).

On the XIAO, duties of 0 to 4096 out of 4096 at 5 kHz and of 1 kHz with 10 bits
read back from the pads within 1 per mille of what was set.

## Registers

`regs` was generated from the register headers in
`components/soc/esp32c6/register/soc` of ESP-IDF v6.1, and `regs::interrupt`
from `interrupts.h`, taking only facts. `write`
starts from 0, not from the reset value. Registers whose name ends in `_sync`
take effect after an update of the peripheral's configuration.

## Flash

`init()` makes the flash the one the program boots from, a
[`SharedFlash`](../../devkit/README.md#hal) that can be mapped, for its partitions,
with [`soc_esp`](../esp/README.md#flash). It is read where it is mapped. With
`xip`, the partition that the program runs from cannot be written.

Erasing takes sectors of 4 KB, and writing pages of 256 bytes, with the boot
ROM's functions, after `init()` has told them the size of the flash. The first
time also clears the protection bits of the flash. One routine in RAM, in
assembly, turns the cache off, runs them, invalidates what was written and turns
the cache on again. Meanwhile, only interrupts of priority 2 whose handlers are
in RAM are handled, or none in debug builds. The others wait for one sector or
page at a time.

## Measurements

At 160 MHz, with release builds from flash with the kernel in RAM, and nightly
2026-11-26. They were taken with test applications that are not in this
repository.

| | |
|---|---|
| `Instant::now` | 0.8 µs |
| `thread::sleep` of 100 ms | 100.02 ms |
| 2,000 bytes through UART1 with `loopback`, by threads or futures | 174 ms at 115,200 baud, 20 ms at 1 Mbaud |
| 20 lines of 70 characters to the console | 1.1 ms over USB, 45 ms over UART0 at 115,200 baud (more than its buffer) |
| a failed I2C transaction to an address that nothing acknowledges | about 190 µs at 100 kHz, 50 µs at 1 MHz |
| erasing a sector of 4 KB of the flash, on a Seeed Studio XIAO ESP32C6 | 17 to 20 ms |
| writing 256 bytes to it | 0.88 ms, and 0.39 ms with `lrun` |
| interrupts of 1 ms at priority 2, while erasing for 76 ms | none lost |
| the same at priority 1 | 26 handled |
| [`devkit_nvs`](../../lib/nvs/README.md), 6 blocks of 4 KB, committing three keys of 4, 4 and 200 bytes each time | opening 5 ms, the first `get` of a block 0.9 ms, a commit 10.5 ms on average and 58 ms at most |
| the same, reset 20 times at random moments while committing | all commits whole |
