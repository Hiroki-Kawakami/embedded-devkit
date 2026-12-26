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

In a terminal, `devkit monitor` and `devkit run` show logs and output on the
whole screen, with a line for input:

| key | |
|---|---|
| Tab | the line is a command, or a line of the standard input |
| Enter, ↑, ↓ | send it; the ones before |
| Ctrl-T | logs, the standard output, or both |
| Ctrl-L | the least severe level that is shown |
| Ctrl-O, Ctrl-F | show only logs of modules, or lines, that have this text |
| Ctrl-S, Page Up, Page Down | stop and go on; look at what came before |
| Ctrl-C | quit |

With `--plain`, or if the output is not a terminal, it prints lines instead.

The port is that of the [device](cli.md#devices) that is named or kept to, or the
only one with the USB IDs of the board. A UART behind an adapter always has to be
named.

## Sharing the port

Several of these can run at once. The first starts a process in the background
that has the port, and shares it over a Unix socket in `$XDG_RUNTIME_DIR/devkit`
or `/tmp/devkit-<uid>`, which only the user can open. The process ends once
nobody uses it any more. It passes on packets as they are, and keeps none: each
of its clients reads the ELF file for itself, and shows what comes after it was
opened.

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

`devkit run` writes the flash with the chip stopped, connects the monitor, and
starts the program after that. It ends without starting it if the port of the
monitor does not open.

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

## Tools

| | |
|---|---|
| `tools/devkit_console` | a library: reads ELF files and packets, and shares a program over a socket |
| `tools/devkit_monitor` | `devkit-monitor`, which the CLI calls with the port and the ELF file |

```sh
cd tools/devkit_monitor
cargo test --release
```
