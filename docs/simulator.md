# Simulator

`devkit-simulator`, in `tools/devkit_simulator`, runs applications on the host. It
executes RISC-V instructions, on a virtual SoC with devices of its own. It does
not imitate a real SoC, and does not run the binaries for one.

To the crates and the CLI, the virtual SoC is a SoC like any other:
[`soc_sim`](../crates/soc/sim/README.md), with
[boards](../crates/board/generic_sim/README.md) and a `host.py`, whose runner starts
the simulator rather than a tool that writes to a chip. An application runs in it
once it has a target with such a board:

```nickel
targets = {
  pico = { board = "raspberrypi_pico" },
  sim = { board = "generic_sim" },
},
```

```sh
devkit run sim
devkit run sim --headless -- --timeout 10
```

The kernel, the interrupts and the drivers above the devices run as they do on a
chip, so what they do there is what is tested. Timing is not: instructions take
the time that the host needs for them.

## The machine

| | |
|---|---|
| harts | RV32I with the extensions of the target's arch out of M, A, F and C, Zicsr and Zifencei, in machine mode only |
| interrupts | the ACLINT for timers and software interrupts, and the PLIC for devices |
| memory protection | 16 entries of the PMP, with the rule locking bypass of Smepmp, by which `soc_sim` guards stacks |
| time | `mtime` counts microseconds of real time, and of what is [skipped](#skipping-idle-time) |

Each hart runs on a thread of the host, so harts run at the same time and in no
fixed order. Accesses to memory are as weakly ordered as those of the host.

These are exceptions rather than supported, so that programs do not come to rely
on them:

- misaligned accesses;
- accesses to addresses without memory or a register, and to registers other than
  as whole words;
- atomic instructions on registers;
- instructions of extensions that the target does not have.

Instructions are decoded once and kept, so that code that was written has no
effect before `fence.i`. The PMP's permission to execute is only checked as
instructions are decoded. `mcycle` counts the nanoseconds of `mtime`, and there is no
`minstret`.

An exception without a handler ends the program with an error.

## The file

`devkit build` writes `target/image/<target>/<profile>/app.sim`, which has all
that the simulator needs: the harts and memories of the target, the partition
table, the images of partitions and the ELF of the application that starts. There
is nothing of others of type `app`. It runs elsewhere, too:

```sh
devkit-simulator app.sim
```

It is a text of lines up to an empty one, then the data that the lines tell the
sizes of, in their order:

```
devkit-simulator 1
isa rv32imafc
cores 2
ram 0x80000000 0xa0000
flash 0x40000000 0x1000000
table 0x0 0x1000 48
data 0x200000 0x10000 5120
elf 1843200
```

`ram` and `flash` have an address and a size, and there can be several `ram`.
`table`, the partition table, and `data` have an offset in the flash, the size of
what they replace there, and that of their data. The file is replaced at once,
and only if it changes.

## Start

There is no bootloader. The simulator copies the segments of the ELF to where
they are loaded, also to the flash, and starts hart 0 at the entry point. A reset
does all of this again.

As a file is loaded, its partition table and images are written to the flash. The
rest stays as the program left it, such as an `nvs` partition, unless the table
or the size of the flash changes, which erases all of it. A reset leaves the flash
as it is.

`devkit run` keeps the contents in `target/devkit/<target>/flash.bin`. Deleting the
file erases the flash. A simulator reads the file once, as it starts, and goes on
with its own contents from then on. It replaces the file as a whole at each reset
and end of the program, if they have changed. All simulators of a target use the
same file without knowing of each other, so what the last one saved is what stays.
`-- --flash other.bin` gives one a file of its own. A simulator that is killed
saves nothing.

## SD cards

A board with a slot for SD cards, such as that of the
[M5Stack Tab5](../crates/board/m5stack_tab5/sim/README.md), takes files and
directories of the host as cards. [Commands](#commands) and the
[window](cockpit.md#the-board-in-the-simulator) insert and eject them while the
program runs:

```sh
devkit cmd "sd_insert card.img"
devkit cmd "sd_insert photos read-only"
devkit cmd sd_eject
```

| | a file | a directory |
|---|---|---|
| is | the blocks of the card, one after another, as a disk image without a header | what is on the card, whatever file system the host has |
| `write` | what the program writes goes to the file at once | it goes to the directory at once |
| `read-only` | the card is write-protected | everything that would change it is `ReadOnly` |
| `discard` | the program can write, and what it wrote is gone once the card is ejected | an error |
| other processes | can only share it to read | can use it at the same time |

A file is locked while it is a card: `write` needs it for itself, and the other two
let others read it. If another simulator, or another program that locks its files,
does not leave that, the command fails, and the slot is empty. macOS locks an image
while it is mounted. Programs that do not lock their files are not noticed. What was
written is safe from the end of the simulator, but not from a loss of power of the
host.

The card and what `discard` keeps stay across a reset. `devkit run` keeps in
`target/devkit/<target>/state` which card was inserted or ejected last, and in
which of the ways, for the next start. If the card cannot be inserted then, the
simulator tells why and starts with an empty slot, and still keeps it for later.

### Directories

Such a card has [a file system of its own](../crates/driver/sim/directory_fs/README.md),
and to the program behaves as one with FAT or exFAT:

- Names are the same in upper and lower case, and cannot have the characters that
  those file systems do not allow. Names of the host that have them can be used.
- A file that is open is `InUse` to be removed or replaced. This only counts what
  the program has open.
- What a symbolic link leads to is there if it is in the directory, too. Nothing
  outside of it can be reached.

The card is never full before the disk of the host is, and has no limit of 4 GB for
a file. `BlockDevice::media` tells a size that means nothing, and that the card is
not read-only, even if the directory is.

## Audio

What a program plays on a board with an audio output, such as that of the
[M5Stack Tab5](../crates/board/m5stack_tab5/sim/README.md), is heard with the
[window](cockpit.md#the-board-in-the-simulator). Without one, it is played all the
same, in the same time, but not heard.

Headphones are put in the jack and taken out by the window or by
[commands](#commands), and stay there across a reset. As on a board, the program
finds out, and they are only heard while they are in the jack.

`record_start` and `record_stop` make a WAV file of what is heard, with the gain and
the mute of the device, as the program plays it:

```
record_start
tap 360 400
wait 3000
record_stop > click.wav
```

The file has the rate, the bits and the channels of what the program plays, and
nothing of the time in which the device is closed. It is the same with
[`--skip-idle`](#skipping-idle-time). It is an error if the format changes meanwhile,
if nothing was played, or if there is more than fits in an answer of 16 MB, which are
87 seconds of 48 kHz in stereo with 16 bits.

## USB

The cables of a board's [USB ports](../crates/devkit/docs/device.md#usb-ports) are
connections of [USB/IP](https://docs.kernel.org/usb/usbip_protocol.html): a port that
is a device is a server, and one that is a host is a client. A program in one
simulator can so be plugged into that in another:

```sh
(cd examples/usb && devkit run sim -- --usb-listen 127.0.0.1:3240)
(cd examples/usb_host && devkit run sim -- --usb-attach 127.0.0.1)
```

### As a device

Nothing listens for a host without `--usb-listen`:

```sh
devkit run sim -- --usb-listen 127.0.0.1:3240
```

On Linux, `usbip` attaches it, and the drivers of the kernel use it from then on:

```sh
sudo modprobe vhci-hcd
sudo usbip attach -r 127.0.0.1 -b 1-1
```

macOS has no client. There is no authentication, so whoever reaches the address
can use the device.

The device is there while the program is connected to the bus, and has one client at
a time. The cable is in while a client has it. A server of USB/IP tells what the
device is before the client gets it, so the simulator resets the bus, gives the
device its address and reads its descriptors when a client asks for the list or for
the device. All else comes from the client. For the list alone, the program sees the
cable go in and out.

A reset of the program, or another program, takes the device from the client, which
has to attach it again. No time is [skipped](#skipping-idle-time) while a client has
the device. Isochronous transfers fail.

### As a host

`--usb-attach` plugs a device of a server in at the start, and
[commands](#commands) do while the program runs:

```sh
devkit cmd "usb_attach 127.0.0.1"
devkit cmd usb_detach
```

The server is another simulator with `--usb-listen`, or `usbipd` on Linux with a
device that `usbip bind` gave it, whose bus id follows the address. The port of the
address is 3240 if left out, and the bus id is `1-1`, that of a simulator's device.

There is room for one device. It stays plugged in until `usb_detach`: after a reset
of the program, or once the server has it again, it comes back. `usb_attach` fails if
the server does not give the device, while `--usb-attach` waits for it. No time is
[skipped](#skipping-idle-time) from when the program looks for devices, as long as
one is to be there.

USB/IP has no bus resets and no addresses. The device sees one reset, by its server,
as it is plugged in; those by the program only end its transfers, and the address that
the program gives stays in the simulator.

## Options

The runner passes on what follows `--`, and sets `--flash`, `--state`,
`--socket` and `--attached`, `--view` for a window, and `--skip-idle` for a script.

| option | |
|---|---|
| `--flash PATH` | has the contents of the flash [from this file](#start), and saves them there; without it, the flash is erased at first |
| `--state PATH` | keeps in this file what was chosen for the devices, a line for each, and starts with it: which [SD card](#sd-cards) there is; without it, the slot is empty at first |
| `--script PATH` | carries out the [commands](#commands) in this file, and stops; implies `--skip-idle` |
| `--socket PATH` | makes a Unix socket there, over which it [shares the program](#sharing-the-program) |
| `--attached` | starts the program once a client of the socket asks for it, prints nothing, and stops once the last client is gone |
| `--view PATH` | makes a Unix socket there for a [window](cockpit.md#the-board-in-the-simulator), and loads the file again whenever it is another one; only with `--attached` and on macOS |
| `--timeout SECONDS` | stops after this time, with exit status 124 |
| `--skip-idle` | skips the time in which [nothing happens](#skipping-idle-time) |
| `--gdb PORT` | halts at the first instruction, and waits for [GDB](#gdb) at this TCP port |
| `--usb-listen ADDRESS:PORT` | lets USB/IP clients at this TCP address use the [USB device](#as-a-device) of the program |
| `--usb-attach ADDRESS[:PORT][/BUSID]` | plugs a device of the USB/IP server at this address into the [USB host](#as-a-host) of the program, once there is one |

A program goes on until it calls `soc_sim::system::exit`, whose argument is the exit
status, also after a panic.

### Skipping idle time

With `--skip-idle`, a program that sleeps for a minute is done at once. When all
harts wait in `wfi` and no device works on anything, time goes on to the next
timer, or to the next frame while the display is on. The program sees every timer
and frame in the same order as without, and its clocks show the time that it
waited for. While anything runs, time passes as it does for the host.

`--timeout` is in real time, and so is the time between commands that come over
[the socket](#sharing-the-program): more of the program's time passes in it, by as much as the
program is idle. A program that never ends keeps the host busy.

## Commands

There is no window. Commands use the display and the touch panel instead, from
a [script](#scripts) or [another process](#sharing-the-program). They are written
as [those of a program](console.md#commands), and what is not among these goes to
the program, which may have its own.

| command | |
|---|---|
| `tap X Y [ID]` | `down`, and `up` after 80 ms |
| `wait MS` | waits for this many milliseconds |
| `down X Y [ID]` | a finger touches the panel here, in its coordinates; `ID` tells it from others, and is 0 if left out |
| `move X Y [ID]` | the finger is here now; the same as `down` |
| `up [ID]` | it does not touch any more |
| `capture` | answers what the display shows as a JPEG file, for [`capture > screen.jpg`](console.md#files), with its size and brightness, which the picture leaves out |
| `sd_insert [PATH] [ACCESS]` | puts in an [SD card](#sd-cards), in place of the one that is there: a file or a directory, as `write`, which it is if left out, `read-only` or `discard`; without `PATH`, the last one again |
| `sd_eject` | takes the SD card out |
| `headphone_insert`, `headphone_remove` | puts headphones in the jack, or takes them out |
| `record_start` | records [what is heard](#audio) from now on |
| `record_stop` | answers that as a WAV file, for `record_stop > sound.wav`, with how long it is and its format |
| `usb_attach ADDRESS [BUSID]` | plugs a device of the USB/IP server at this address into the [USB host](#as-a-host), in place of the one that is there |
| `usb_detach` | takes it out |
| `reset` | starts the program again, and answers once it has started |
| `quit` | ends the simulator, with exit status 0 |
| `help [NAME]` | tells what the commands do, with those of the program that are none of these, or the one that is named |

Times are those of the program, which go on faster while it is
[idle](#skipping-idle-time) and stay the same for it. A command for a device that
the program has not set up yet, such as after a reset, waits for that for up to
5 seconds. It does not wait for what the program does then, such as an animation.

A drag is several `move` with some time in between. The program gets each of them,
also if it is late. A reset lifts all fingers.

A picture is the same as [on a board](../crates/lib/harness/README.md). Programs that
draw in the buffer that is shown may be half done in it, as they are on a display. A
relative path after a `>` is from where the command is given: where `devkit cmd` or
`devkit script` was started, or the simulator for a `--script` of its own. That of
an SD card is always from where the simulator was started.

### Scripts

```
# Opens the list.
tap 360 400
wait 500
capture > list.jpg
```

```sh
devkit run sim --script list.txt
```

The simulator stops after the last line or `quit`, with exit status 0, or at the
first error, which it prints with the number of the line. It is an error, too, if
the program ends before the script. No time is skipped between two lines, or before
the first one.

A script starts with a program that has just started, but with the flash as the
last one left it. `devkit-simulator --script list.txt app.sim` starts with an erased
one.

### Sharing the program

`devkit run sim` shares the simulator with other processes, over a socket that
stays across resets, as the port of a board [is](console.md#sharing-the-port):

```sh
devkit cmd sim "tap 360 400" "capture > list.jpg"
devkit script sim list.txt
devkit monitor sim
```

Several simulators of a target can run at once. These commands then need
`--instance` with the id of one, which its window has in its title, and which an
error about several of them lists.

A `reset` does not wait for the command of another process, which fails if the
program has not answered it yet.

Nothing is reset: a script goes on from where the program is, unless its first
line is `reset`. `devkit-simulator --socket PATH app.sim` prints what the program
sends, shares it at `PATH`, and goes on without clients.

## GDB

With `--gdb`, the program halts at its first instruction until a GDB that knows
`riscv:rv32` connects. Only programs on the same computer can.

```sh
devkit run sim -- --gdb 3333
nix-shell -p gdb --run "gdb -ex 'target remote :3333' target/devkit/sim/release/hello"
```

| | |
|---|---|
| harts | threads, from 1 on, once they are started; they halt together, and `set scheduler-locking on` lets only one go on |
| breakpoints | any number, also in the flash; `break` and `hbreak` are the same |
| watchpoints | any number, for writes, reads or both; only for accesses by harts, not by devices |
| registers | those of the hart, of the FPU if the target has F, and the CSRs for traps |
| memory | without regard to the PMP; registers of devices as whole words, which may have effects |

While all harts are halted, the program's time stands still, also for devices. A
single step takes no interrupt, and goes past `wfi` without waiting.

`detach`, and a GDB that is gone, let the program go on without breakpoints. GDB
can connect again, which halts the program. `kill` ends the simulator.
`--timeout` goes on while the program is halted.

A reset keeps the breakpoints. If the program is halted, it halts at its first
instruction again, and GDB finds out as it next asks. The thread that it has
selected may be gone then: `thread 1` selects one that is there.

GDB steps through the program to watch an expression with registers or local
variables, which is slow. `watch -l` watches the address instead.

## As a library

`devkit_simulator::session::Session` is what lasts: it runs machine after
machine, across resets and other files, on a thread of its own.

| | |
|---|---|
| `load(file)` | ends the program and starts that of the file; if the file cannot be read, the program goes on |
| `reset()` | starts the program again as it was loaded, also one that is over |
| `turn_off()`, `turn_on()` | ends the program as if the power was gone, and starts it again; commands fail in between |
| `quit()` | ends the session |
| `state()`, `wait(timeout)` | whether the program runs, or how it ended |
| `execute(line)` | carries out a [command](#commands), and writes the file after a `>` |
| `devices()` | the devices that have more than commands, such as `display.screen()` and `touch.down(..)` |
| `debugger()` | halts and steps harts, and reads and writes their registers and memory |

`operator::Operator` carries out several commands or a script. One that is made
before `load` keeps time from being skipped before its first command.

## Devices

A device has a window of registers in the address space, and may have an interrupt
line. It takes large data by its address in memory. In the simulator, each is a
file in `src/devices/`, of two sides:

| | lasts | |
|---|---|---|
| `Device` | until a reset | the registers; raises and lowers its `Line` without knowing what that leads to, and may `run` on a thread of its own, where it waits with a `Waiter`, by which the clock knows that it is idle |
| `Part` | as long as the session | makes the `Device` for each start; has the state that a reset leaves as it is, what the device uses of the host, and commands |

What a `Part` is to have again at the next start of the simulator goes to `Saved`,
as a line under its name.

`Devices::new` lists them, with their addresses and interrupts. Nothing else has
to change for a new one.

The registers of a device are defined once, as constants in a `protocol.rs` that
depends on nothing: that of the [SoC](../crates/soc/sim/src/protocol.rs), or of
the device's driver. The simulator compiles the same file. It has the address and
the interrupt, too, which no other device may have.

The simulator always has all devices, and no settings for them: what differs
between boards, such as the size of the screen, a driver writes to the device's
registers. A board has those that it registers drivers for:

| | driver |
|---|---|
| a display of one layer, in RGB565 or BGR888, at 60 frames a second | [`driver_sim_display`](../crates/driver/sim/display/README.md) |
| a touch panel of up to 10 fingers | [`driver_sim_touch`](../crates/driver/sim/touch/README.md) |
| an IMU, for acceleration and angular rate | [`driver_sim_imu`](../crates/driver/sim/imu/README.md) |
| a slot for [SD cards](#sd-cards) | [`driver_sim_sd_card`](../crates/driver/sim/sd_card/README.md) |
| an [audio output](#audio) with a speaker and a headphone jack | [`driver_sim_audio`](../crates/driver/sim/audio/README.md) |
| a [USB](#usb) device controller, at full or high speed, and a host controller | [`driver_sim_usb`](../crates/driver/sim/usb/README.md) |

### The screen in a window

The socket of `--view` is for one [window](cockpit.md) of the same version. Over it
go touches, the power, how the board is turned, and what there is to know of the
devices, in lines of text, which `src/view/protocol.rs` has. The pictures and the
sound go through [Lorius](https://github.com/Hiroki-Kawakami/Lorius)'s
`lorius-media-interposer`, each as a flow, whose name is in one of the lines. While a
script runs, touches are errors.

The flow of the sound has the format that the program plays, and there is another one
for each other format. The window converts it for the host and keeps up with the
speed of the simulator.

## Tests

```sh
cd tools/devkit_simulator
cargo test --release
```

With the `app.sim` of [`examples/usb`](../examples/usb/src/main.rs) as
`DEVKIT_USB_ECHO`, they enumerate it over USB/IP, too, and have its serial port echo.
With that of [`examples/usb_host`](../examples/usb_host/src/main.rs) as
`DEVKIT_USB_HOST`, they also plug the one into the other, and those of
[`examples/usb_hid`](../examples/usb_hid/src/main.rs) with `DEVKIT_USB_HID` and
[`examples/usb_msc`](../examples/usb_msc/src/main.rs) with `DEVKIT_USB_MSC`:

```sh
(cd ../../examples/usb && devkit build sim)
(cd ../../examples/usb_hid && devkit build sim)
(cd ../../examples/usb_msc && devkit build sim)
(cd ../../examples/usb_host && devkit build sim)
DEVKIT_USB_ECHO=../../examples/usb/target/image/sim/release/app.sim \
DEVKIT_USB_HID=../../examples/usb_hid/target/image/sim/release/app.sim \
DEVKIT_USB_MSC=../../examples/usb_msc/target/image/sim/release/app.sim \
DEVKIT_USB_HOST=../../examples/usb_host/target/image/sim/release/app.sim \
  cargo test --release --test usb --test usb_host
```

This does not include [riscv-tests](https://github.com/riscv-software-src/riscv-tests),
which Nix builds. On `aarch64-darwin`:

```sh
nix build .#checks.aarch64-darwin.simulator
```
