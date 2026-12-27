# Console

The console is how the host and the program on a board, or in the
[simulator](simulator.md), talk to each other: logs, the standard input and
output, and commands. All of it goes over one serial port, that of the
[board](architecture.md)'s console.

```rust
devkit::info!("count {count}");
devkit::println!("Type a line:");
let line = devkit::console::read_line().await;
devkit::console::command("count", "[N]", count);
```

```sh
devkit run          # builds, starts and shows the program
devkit monitor      # shows the one that runs
devkit cmd "count 5"
devkit script steps.txt
```

[`examples/console`](../examples/console/src/main.rs) has all of these.

## Format

| `console.format` | |
|---|---|
| `packet` | the default: [packets](#packets), which `devkit monitor` reads |
| `text` | logs and the standard output as text, for any terminal; `console::command`, `read` and `read_line` are not there |

With packets, a log is sent as a number and its arguments. The format, the
module, the level and the line are only in the ELF file, so the host needs that
of the same build. The program tells its build ID as it starts and when it is
asked. The host reads the ELF file again if it does not match, and says so if it
still does not.

Integers, `bool`, `char`, floats and strings are formatted by the host, others by
the program. The format of a log has to be a literal.

The bootloader, and the reports of a panic or a fault, send text in either
format, which any terminal shows. The host shows what is in no packet as text,
also the output of a boot ROM.

## Commands

A program has these, and those that it adds with `console::command`:

| command | |
|---|---|
| `tap X Y [ID]`, `down X Y [ID]`, `move X Y [ID]`, `up [ID]` | a finger on the first touch panel, as [in the simulator](simulator.md#commands) |
| `settle [MS]` | with [`devkit_ui`](../crates/ui/README.md#testing): waits until nothing moves on the screen, for up to 5 seconds or `MS` |
| `reset` | starts the program again |
| `help` | lists the commands |

`wait MS` waits on the host, and `quit` ends a script.

A command gets its whole line and answers a text or an error. It runs as a
future on the thread of the [drivers](../crates/devkit/docs/device.md), so it
may wait, but must not block. The host sends one command at a time and waits for
the answer, for up to 30 seconds. In the simulator, the
[simulator's own](simulator.md#commands) come first, and those that it does not
know go to the program.

A script is a file with a command in each line. Empty lines and those that start
with `#` do nothing. It waits until the program takes commands, and ends at the
first error.

## Monitor

`devkit monitor` and `devkit run` print logs and output line by line, until
Ctrl-C or the end of the program. In a terminal, each line that is typed goes to
the standard input of the program. Commands are sent with `devkit cmd`, from
another terminal.

| option | |
|---|---|
| `--level LEVEL` | only logs that are at least as severe: `error`, `warn`, `info`, `debug` or `trace` |
| `--module TEXT` | only logs of modules that have this in their name |
| `--logs`, `--stdout` | only the logs, or only the standard output |

Text in no packet, such as the report of a panic or a fault, is always shown, and
so are the lines of the host, which start with `---`.

With the report of a panic or a fault, the host shows the calls that led to it,
from the innermost on: where the program was, and where each function returns to.
A function comes after those that are inlined there.

```
fault in thread `main`
exception 4: PC 4000562e RA 4000529a SP 80005b30 MTVAL f0000001
--- 4000562e core::ptr::read_volatile::<u32> at core/src/ptr/mod.rs:2168
---   inlined in app::read_sensor at src/main.rs:12
--- 4000529a app::sample at src/main.rs:22
--- 40005310 app::main at src/main.rs:30
```

It needs the ELF file of the program that runs, and packets, which tell whether it
is that. Otherwise the [stack](#reports) is shown as it comes.

The port is that of the [device](cli.md#devices) that is named or kept to, or the
only one with the USB IDs of the board. A UART behind an adapter always has to be
named.

## Sharing the port

Several of these can run at once. The first starts a process in the background
that has the port, and shares it over a Unix socket in `$XDG_RUNTIME_DIR/devkit`
or `/tmp/devkit-<uid>`, which only the user can open. The process ends once
nobody uses it any more. It passes on packets as they are, and keeps none: each
of its clients reads the ELF file for itself, and shows what comes after it was
opened. After an update of the tools, a process of another version may still have
the port: it ends once those that use it are closed.

| | others meanwhile |
|---|---|
| showing the program, one command | everything |
| a script, or several commands with one `devkit cmd` | see everything, but get an error if they send something |
| `devkit flash`, and the writing of `devkit run` | wait for the program, and get an error if they send something |

While a tool writes to the flash, the process closes the port if the tool uses it
or if it is the USB of the chip itself, and otherwise leaves it open. It opens it
again after that, or if the tool is killed, but only if somebody shows the program
or sends it something, and an open monitor goes on with the new program and its
ELF file. A port that is gone, as USB is during a reset, is waited for.

`devkit run` writes the flash with the chip stopped, connects to the console, and
starts the program after that. It ends without starting it if the port of the
console does not open. One that is not there yet is waited for after the start,
for up to 10 seconds.

`devkit run sim` shares the simulator in the same way.

## Packets

```
00 | code, kind, content, checksum | 00
```

What is between the zeros is encoded with
[COBS](https://en.wikipedia.org/wiki/Consistent_Overhead_Byte_Stuffing), so it has
no zeros. The checksum is the CRC-16/IBM-3740 of the kind and the content, in
little-endian. The content has at most 251 bytes. Numbers are varints: 7 bits a
byte, from the lowest on, with the top bit set if more follow.

| kind | | content |
|---|---|---|
| 1 | log | the record's address in the ELF's `.devkit_log`, the time in microseconds, the arguments |
| 2, 3, 4 | a log that is longer: its first, middle and last packets | 2 ends with the number of the line; 3 and 4 start with it and that of the part |
| 5 | dropped | how many logs were lost before this |
| 6 | standard input or output | bytes |
| 7 | command | the number of the request; request, answer or error, and whether more follows; text |
| 8 | status | from the program: whether it starts, is ready or was asked, the time and its build ID; from the host: asks for it |

[`protocol.rs`](../crates/devkit/src/console/protocol.rs) defines all of it. The
tools compile the same file. Kinds that a side does not know are ignored, so that
others can be added.

Text in no packet starts with a zero if the console has packets, so that one that
was cut off before it does not take it along.

A packet goes into the buffer of the console as a whole or not at all. A thread
waits for room in it. What cannot wait, such as an interrupt handler, drops the
packet if there is none, and so does everything while the host does not read. The
next log that has room tells how many were lost.

## Reports

The report of a panic or a fault ends with registers, as names and values, and
what the stack has from the stack pointer on, up to 4 KB:

```
PC 4000676e SP 800059d0
S0 40015bd0 S1 80005abb S2 800059dc S3 00000009 S4 800063fc S5 80004e18
S6 00000003 S7 800061a8 S8 8000619c S9 000f4240 S10 40015514 S11 00000018
stack 800059d0 to 80005e00 of 80005e00
800059d0: 00000000 80005a1c 40006e1a 00000000 80005a20 4000676e 00000000 00000000
```

The first line of the stack has where it starts, where what is sent ends, and
where the stack itself ends. At 115200 baud, 4 KB take about a second.

The host finds the calls with the call frame information of DWARF, which is in the
ELF file but not in the flash. If the PC could not be saved, as after an overflow of
the stack on Arm, it starts at the frame pointer, and the innermost one or two calls
are missing. The calls end at an interrupt handler: what it interrupted is not
shown. Before the application starts, in the bootloader, a panic only has its
message, and so has one of a program with `raw_entry!`.

## Tools

`tools/devkit_console` is a cargo workspace:

| | |
|---|---|
| `protocol` | a library: reads ELF files and packets, makes them text, and shares a program over a socket. The [simulator](simulator.md) uses it too |
| `serial` | `devkit-console-serial`, the process that has a port and shares it |
| `python` | `devkit_console`, a Python module that has the client and the text of `protocol` |

`console.py` and `monitor.py` of the CLI choose the port, connect and show the
program. They load the module only when they need the console, from the path in
`DEVKIT_HOST_TOOLS`; everything else in the CLI needs only Python.

```sh
cd tools/devkit_console
nix-shell -p cargo rustc python3 --run "cargo test --workspace"
```
