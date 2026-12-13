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
| `pio` | PIO: programs assembled at build time, state machines that run them, and an SPI bus with a single data line on them |
| `usb` | the USB controller as a full-speed device |
| `AliasBits` | the aliases of the bus that set or clear bits of a register in one write |

## Layout

Each peripheral is a module with its registers in `regs.rs`, written by hand
from the SVD files of pico-sdk or the datasheets, and only those that the
driver uses; the header of the file names them. Nothing else here names a SoC.
Where the registers of a peripheral differ between SoCs, the SoC chooses its
version with a setting, which it fixes in its `devkit.ncl`
([configuration](../../../../docs/configuration.md)). The setting
`raspberrypi.gpio` becomes the cfg `raspberrypi_gpio`, `raspberrypi.pio`
becomes `raspberrypi_pio`, and `raspberrypi.timer` becomes `raspberrypi_timer`.

| setting | value | |
|---|---|---|
| `raspberrypi.gpio` | `v0` | up to 30 pins, from `RP2040.svd` |
| `raspberrypi.gpio` | `v1` | up to 48 pins, with SIO's registers for pins from 32 on, and pads that stay isolated until they are connected, from `RP2350.svd` |
| `raspberrypi.pio` | `v0` | PIO version 0, from the RP2040 datasheet |
| `raspberrypi.pio` | `v1` | PIO version 1, with its instructions, the RX FIFOs' registers, all flags as interrupts and `GPIOBASE`, from the RP2350 datasheet |
| `raspberrypi.timer` | `v0` | from `RP2040.svd` |
| `raspberrypi.timer` | `v1` | with the interrupt registers 8 bytes later, from `RP2350.svd` |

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

All peripherals see the level of every pin whose input is on, whatever it is
connected to. `enable_input` turns it on for readers that do not own the pin.
`Shares` keeps, for the SoC, who uses a pin besides its owner: any number of
readers, and the pull that they and the owner share. A reader that wants
another pull than the others, or a pin whose owner turned its input off for
analog use, is `InUse`.

## FIFOs

`Fifo` is the calling core's view: words to the other core and from it. Writing
to a full FIFO or reading an empty one sets an error flag, which raises the
interrupt as words do until `clear_errors`.

## PIO

`pio!` assembles a program at build time into a `Program`, or a `Program<V1>`
if it uses what PIO version 1 added. A `Builder` gives the first GPIO of each
group of pins that the program uses, and `claim` finds a state machine, room in
the instruction memory and the IRQ flags in one of the PIOs. The SoC's crate
gives its PIOs, pins and interrupts as a `pio::Chip`, and exports these types
for it, so applications use them as `soc::pio`.

```rust
use soc::pio::{self, Builder, Program, pio};

const fn spi<const CPHA: bool>() -> Program {
    pio! {
        .side_set: low;
        .out: low;
        .in;
        .osr left auto 8;
        .isr left auto 8;
        .wrap_target;
        if CPHA {
            out x, 1            side 0;
            mov pins, x         side 1 [1];
            in pins, 1          side 0;
        } else {
            out pins, 1         side 0 [1];
            in pins, 1          side 1;
        }
        .wrap;
    }
}

const SPI: Program = spi::<false>();

let mut sm = Builder::new(&SPI).side_set_pin(2).out_pin(3).in_pin(4).frequency_hz(2_000_000).claim()?;
sm.start();
sm.put(0xa5 << 24).await;
let byte = sm.get().await;
```

### Syntax

Statements end with `;`, and comments are those of Rust. Instructions are those
of pioasm, `nop` included, with `side v` and `[delay]` after them, in either
order. A value is a literal, a name, or `{ expression }`: a Rust expression of
constants, such as the parameters of a `const fn`, which the build evaluates. A
value out of range, or anything else that the hardware cannot do, is a build
error that names the statement and its line.

- **Labels** are `name:`. A jump to something that is not a label is to an
  offset in the program. `public name:` can be found with `PROGRAM.label("name")`,
  for `Builder::start` and `StateMachine::jump`; a misspelled name in a `const`
  is a build error.
- **`if` and `for`** are Rust's, and the build unrolls them: `if c { } else { }`
  keeps one branch, and `for i in a..b { }`, or `a..=b`, repeats its body. A
  label in a loop is that of its own iteration, and the code around it does not
  see it. `name[i]:` is a label with an index, which can be jumped to from
  anywhere as `jmp name[{i + 1}]`. Loops cannot have `public` labels or `.irq`.

| directive | |
|---|---|
| `.out`, `.set`, `.side_set`, `.in`, `.jmp` | pins; see below |
| `.side_set opt pindirs;` | side-set that instructions may leave out, and that drives directions; either word alone |
| `.gpio[n]: pull up;` | the pull of GPIO `n`, which `wait gpio` waits for, or `pull down` |
| `.osr` and `.isr`, `[left\|right] [auto] [threshold]` | the shift: right, without autopull or autopush, and 32 if left out |
| `.fifo txrx\|tx\|rx\|txput\|txget\|putget` | how the FIFOs are joined; the last three are of version 1 |
| `.mov_status txfifo < n;`, `rxfifo < n;` or `irq [prev\|next] set f;` | what `mov x, status` reads; flags are of version 1 |
| `.origin n;` | where it has to be loaded, for programs that jump to computed addresses |
| `.wrap_target;`, `.wrap;` | the loop without a jump: from after the instruction before `.wrap` to the one after `.wrap_target`; the whole program by default |
| `.irq name;`, `.irq public name;` | a name of an IRQ flag; see below |
| `.word value;` | an instruction as it is, which is not relocated |

Version 1 is needed by `mov rxfifo[..]`, `mov pindirs`, `wait jmppin`, `prev`
and `next`, `.fifo` with put or get, and `.mov_status irq`, even in branches that
are left out. A `Program<V1>` cannot be given to a `Builder` of a SoC of version
0: that is a build error.

### Pins

`.out[range]: state [pull up|down];` declares pins of a group, by their position
in it, which `[i]`, `[a..b]`, `[..b]`, `[a..=b]` or `[..=b]` give as Rust ranges
do. Without `[...]`, the group has that one pin. The number of pins of a group is
the end of its ranges. A program that writes OUT or SET pins, reads IN pins or
has side-set has to declare them; positions beyond what a group has are build
errors.

| state | |
|---|---|
| `low`, `high` | an output from the start, of that level |
| `float` | an input from the start, whose level is 0: for pins that the program drives by direction, such as open drain |
| `extern` | only counted: the program leaves the pin to Rust |

The output groups, `.out`, `.set` and `.side_set`, need a state. The claim takes
their pins but those that are `extern`, sets their states, and connects them to
the PIO. `.in` and `.jmp` have no state: their pins are only read, so the claim
keeps their input on without connecting them, and any number of state machines,
of any PIO, may read a pin that another drives. So are the GPIOs of `wait gpio`,
which is the GPIO's number. A pull is shared by those that ask for the same
one. `jmp pin` and `wait jmppin + n` without `.jmp` use the pins, which are not
taken. Pins left to Rust are connected to `sm.function()` with the SoC's GPIO
API.

### IRQ flags

A flag is a number, `irq 3`, which is used as it is, or a name of `.irq`, which
gets a free flag when the program is loaded. A name used with `rel` gets the
first of four flags. Names are the program's own, but programs claimed together
by `claim_group` share those of the same name. Numbers are not taken, as
programs may share them on purpose, but names do not get them. Flags of other
PIOs, `prev` and `next`, are numbers. `public` names get flags that can
interrupt the system, which `PROGRAM.irq("name")` finds for the `StateMachine`.

### Claims

`Builder::new(&PROGRAM)` takes the first GPIO of each group, `.out_pin`,
`.set_pin`, `.side_set_pin`, `.in_pin` and `.jmp_pin`, as numbers of the SoC,
and optionally `.pio(id)`, `.frequency_hz(hz)` or `.divider(int, frac)` (the
later wins, 1 by default), `.start(label)`, and `.core(..)` and `.priority(..)`
of the interrupt of its FIFOs and flags. `claim` returns a stopped
`StateMachine`, whose initial states are set; `start` runs it.

- A program that is loaded in the PIO already is shared. Others go into the
  smallest gap that fits them, at its end, or at their `.origin`. Programs are
  not moved to make room.
- A PIO sees 32 GPIOs from its window, which the SoC may let move; all pins of a
  claim have to be in one window. Groups wrap around within it.
- The interrupts of a PIO are two lines; state machines of the same core and
  priority share one.
- `claim_group([...])` puts all of its builders in one PIO, or fails for all.
  `start_in_sync([&mut a, &mut b])` starts machines of one PIO at once, with
  their clock dividers in step.
- It fails with `InvalidArgument` if a builder does not give the first pin of
  exactly the groups that the program has, if the pins fit no window, or for a
  divider out of range, and with `InUse` if no PIO has room, or a pin or a pull
  is taken.

### State machines

| | |
|---|---|
| `start`, `stop`, `restart` | `restart` clears the shift counts, the ISR, delays and waits |
| `try_put`, `put`, `write` | to the TX FIFO; `put` and `write` wait for room |
| `try_get`, `get`, `read` | from the RX FIFO; `get` and `read` wait for words |
| `fifos()` | `Tx` and `Rx`, to use both at once, as in `join!` |
| `wait_irq`, `take_irq` | wait for a `public` flag; `take_irq` clears it then |
| `clear_irq`, `force_irq` | a machine that waits after `irq wait` goes on when the flag is cleared |
| `exec(pio_instr!(...))` | runs an instruction, whose side-set and delay are encoded for this program; a jump is to an address |
| `address(label)`, `jump(label)` | `address` is for jumps that the program takes from data |
| `set_pins`, `set_pindirs` | levels or directions of any GPIOs of the window, as bit masks of GPIO numbers |
| `set_divider`, `set_frequency_hz` | as those of the `Builder` |
| `rx_register`, `set_rx_register` | the RX FIFO's entries, with `.fifo txput` or `txget`; version 1 |
| `pio()`, `function()` | the PIO it is in, and what its pins are connected to |

Waits turn on the interrupt of their source, which the handler turns off again
before it wakes them; the copying is done by the future. `jump`, `set_pins` and
`set_pindirs` change the pin mapping of the machine while they run: use them
while it is stopped. Dropping a `StateMachine` stops it, turns its output pins
to inputs and lets them go, and frees what it took; it must be done in a
thread. A machine should not `wait 1 irq` for a flag that the system waits for
too, as the datasheets warn.

### SPI with a single data line

`HalfDuplexSpi::new(clock, data)` claims a state machine for an SPI bus whose
data line goes both ways, and implements the HAL's `spi::Bus`; the SoC exports
it for its PIOs. It drives both pins low until the first transaction. The
writes of a transaction go out, then its reads come in, on the same pin; a
write after a read starts the next segment, under the same chip select.
Transfers are `Unsupported`, and so are modes other than mode 0 and
frequencies above a sixth of the system clock.

A bit is two PIO cycles with the clock low and one high. The data pin is
sampled as the clock rises, without the input synchronizer of the PIO, so that
it is not two cycles early. The CPU moves the words: while it falls behind, the
machine waits with the clock low, which a device that changes data on the
rising edge does not notice either.

## USB

`usb::Controller` has the registers, the DPSRAM and what the interrupt wakes,
whose handler is `usb::handler` with a pointer to it. Its methods are those of
the HAL's `usb::DeviceController`, which the SoC implements with them. `init`
sets up a controller that the SoC has just reset, with clk_usb at 48 MHz, as a
device: VBUS detection is forced on, as boards do not connect VBUS to the
controller, and it stays off the bus until `connect` turns on the pull-up.

Every endpoint is single-buffered, with an interrupt per buffer. EP0 has the
buffer at 0x100 for both directions; `open` gives the others buffers of their
max packet size, rounded up to 64 bytes, from 0x180, which they keep until the
next reset. Bulk and interrupt endpoints take up to 64 bytes, isochronous ones
up to 1023. The handler only records what happened and wakes the futures, which
copy packets to and from the DPSRAM and arm the next buffer. The other bits of
a buffer's control are written at least one clk_usb before AVAILABLE, as the
datasheet asks, by spinning for as many cycles of clk_sys as `new` is told.

A SETUP clears the buffers of EP0, which also ends a stall, and ends a control
transfer in progress. The address of a SET_ADDRESS is set once the status stage
has gone. A write or a read on an endpoint that is still armed from one that
was dropped waits for it to finish. A stall from the host keeps a transfer
waiting; clearing it re-arms the buffer with DATA0. EP_ABORT is not used: on
RP2040B0 and B1, it makes the controller NAK for good (RP2040-E2).
