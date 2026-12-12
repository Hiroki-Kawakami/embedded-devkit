# driver_raspberrypi

Peripherals that Raspberry Pi designs and its SoCs share: their registers and how
to control them. The SoC's crate gives them addresses, clocks, pins and
interrupts, and owns them; see [the shared IPs](../../../../docs/architecture.md#shared-ips).

| | |
|---|---|
| `xosc` | the crystal oscillator |
| `pll` | a PLL, and the settings for a frequency, found at build time |
| `timer` | the 64-bit microsecond timer and its four alarms |
| `gpio` | the user GPIO bank: functions, pads, levels and interrupts of its pins |
| `fifo` | the FIFOs between the two cores |
| `AliasBits` | the aliases of the bus that set or clear bits of a register in one write |

## Layout

Each peripheral is a module with its registers in `regs.rs`, written by hand
from the SVD files of pico-sdk, and only those that the driver uses; the header
of the file names them. Nothing else here names a SoC. Where the registers of a
peripheral differ between SoCs, the SoC chooses its version with a setting,
which it fixes in its `devkit.ncl` ([configuration](../../../../docs/configuration.md)).
The setting `gpio` becomes the cfg `raspberrypi_gpio`, and `timer` becomes
`raspberrypi_timer`.

| setting | value | |
|---|---|---|
| `gpio` | `v1` | up to 30 pins, from `RP2040.svd` |
| `gpio` | `v2` | up to 48 pins, with SIO's registers for pins from 32 on, and pads that stay isolated until they are connected, from `RP2350.svd` |
| `timer` | `v1` | from `RP2040.svd` |
| `timer` | `v2` | with the interrupt registers 8 bytes later, from `RP2350.svd` |

`AliasBits` writes to the register's address plus `0x2000` to set bits, or plus
`0x3000` to clear them, and leaves the other bits alone. It is for registers on
the bus that has these aliases: not those of SIO, nor those of the cores.

## XOSC and PLL

`Xosc::start` starts the oscillator for a crystal of 1 to 15 MHz, and waits until
it is stable. `pll::Settings::new` finds, at build time in a `const`, the
dividers with the fastest VCO for a frequency from a reference of at least
5 MHz, with a reference divider of 1. `Pll::start` starts a PLL that the SoC has
just reset; `runs_with` and `output_hz` read what it runs at.

## Timer

`Timer::now` reads the raw registers, not the latched ones, which all cores
share. `set_alarm` arms alarm *n* for a time at most 2^31 µs away, as an alarm
only compares 32 bits, and returns `false` if the time may have passed before it
was armed: then it does not fire, and the SoC sets the interrupt pending itself.

## GPIO

`Gpio::new(Instance)` takes the addresses of the IO bank, its pads and SIO.
`connect` selects a function and turns the pad's input on; `disconnect` selects
none. Levels and output enables are SIO's, for pins connected to it.

Each pin has four interrupt bits for each core: level low, level high, falling
and rising edge. `listen` clears an edge that was latched and enables the bits
of an `Interrupt` for a core. `take_fired`, in the handler, turns off all bits
of the pins that fired, as a level would fire again right away, clears their
edges and reports each pin.

## FIFOs

`Fifo` is the calling core's view: words to the other core and from it. Writing
to a full FIFO or reading an empty one sets an error flag, which raises the
interrupt as words do until `clear_errors`.
