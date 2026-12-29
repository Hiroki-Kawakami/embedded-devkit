# Console

The console is how the host and the program on a board, or in the
[simulator](simulator.md), talk to each other: logs, the standard input and
output, and commands. All of it goes over one serial port, that of the
[board](architecture.md)'s console.

```rust
devkit::info!("count {count}");
devkit::println!("Type a line:");
let line = devkit::console::read_line().await;
devkit::console::register(devkit::console::commands![count]);
```

```sh
devkit run          # builds, starts and shows the program, in a window if there is one
devkit monitor      # shows the one that runs
devkit cmd "count 5"
devkit script steps.txt
```

[`examples/console`](../examples/console/src/main.rs) has all of these.

## Format

| `console.format` | |
|---|---|
| `packet` | the default: [packets](#packets), which `devkit monitor` reads |
| `text` | logs and the standard output as text, for any terminal; commands, `console::read` and `read_line` are not there |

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

Every program has `help [NAME]`, which tells what the commands take, do and answer,
or only the one that is named. Crates have these, and a program can
[add its own](#adding-commands):

| command | |
|---|---|
| `tap X Y [ID]`, `down X Y [ID]`, `move X Y [ID]`, `up [ID]` | with [`devkit_harness`](../crates/lib/harness/README.md): a finger on the first touch panel, as [in the simulator](simulator.md#commands) |
| `capture` | with `devkit_harness`: answers what the display shows as a JPEG file, for [`capture > screen.jpg`](#files) |
| `reset` | with `devkit_harness`: starts the program again |
| `settle [MS]` | with [`devkit_ui`](../crates/lib/ui/README.md#testing): waits until nothing moves on the screen, for up to 5 seconds or `MS` |

`wait MS` waits on the host, and `quit` ends a script.

The host sends one command at a time and waits for the answer, until nothing of it
has come for 30 seconds. In the simulator, the
[simulator's own](simulator.md#commands) come first, and those that it does not
know go to the program.

Arguments are separated by spaces. One that has spaces itself, or a `>`, is put in
`"`, where `\"` and `\\` are a `"` and a `\`.

The host reads the arguments, and sends values. If one is wrong or missing, or
there are too many, that is an error, and nothing is sent. What a command of the
program takes is in the ELF file, so it has to be that of the program that runs:
that of the last build, or with `--debug`, of the last debug build. Otherwise only
`help` works, and has only the names.

A script is a file with a command in each line. Empty lines and those that start
with `#` do nothing. It waits until the program takes commands, and ends at the
first error.

### Files

Some commands answer with data besides text. A `>` writes it to a file as it is, and
all that is after the `>` is the path:

```sh
devkit cmd "capture > my screen.jpg"
```

The quotes are for the shell, which would take the `>` for itself. The host writes
the file, over one that is there. A relative path is from where `devkit cmd` or
`devkit script` was started. A `>` after a command that answers no data is an error,
and the command is not sent. If the data is missing in the answer, that is an error,
too, and no file is written.

`help` tells which type of data a command answers. Without a `>`, what is shown
after the text depends on it:

| | |
|---|---|
| `text/*` | the data |
| others, such as `image/*` | how large it is, and that it is for a file |

### Adding commands

```rust
/// Sets the count, or tells it.
#[console::command]
async fn count(#[range(0..=1000)] n: Option<u32>) -> Result<String, String> {
    ...
}

console::register(console::commands![count, sensor::calibrate]);
```

The name of the function is that of the command. `register` keeps the slice, and
can be called again for others. A command takes the place of one that was
registered before with the same name, but not of `help`.

| argument | |
|---|---|
| `u8` to `u64`, `i8` to `i64`, `usize`, `isize`, `f32`, `f64` | `#[range(0..=9)]` limits it |
| `bool` | `true` or `false` |
| `String` | text |
| `String`, `&'static str` with `#[choices("a", "b")]` | one of these words |
| `Option` of one of these | may be left out, if all after it may, too |

A command runs as a future on the thread of the
[drivers](../crates/devkit/docs/device.md), so it may wait, but must not block. It
is dropped if the host gives another one before it returns. It returns a text, or
with `data`, an `Answer`, which also has [data](#files) of this
[media type](https://www.iana.org/assignments/media-types/media-types.xhtml):

```rust
/// Answers a picture of what the display shows, with its size.
#[console::command(data = "image/jpeg")]
async fn capture() -> Result<Answer, String> {
    ...
}

pub struct Answer {
    pub text: String,
    pub data: Vec<u8, Caps>,
}
```

The data can be in any memory, and is sent once all of it is there. Text and data
together have at most 16 MB.

## Monitor

`devkit monitor` and `devkit run --headless` print logs and output line by line,
until Ctrl-C or the end of the program. Without `--headless`, `devkit run` opens the
[cockpit](cockpit.md), where there is one. In a terminal, each line that is typed goes to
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
| `devkit flash`, the writing of `devkit run`, and a [reset](cockpit.md#reset) of the board | wait for the program, and get an error if they send something |

While a tool writes to the flash or resets the board, the process closes the port if the tool uses it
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
| 7 | command | the number of the request, what the packet is, and [the rest](#requests-and-answers) |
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

### Requests and answers

| | | the rest |
|---|---|---|
| 0, 1 | a request: a part, and the last one | bytes |
| 2 | a part of the text of an answer | text |
| 5 | a part of its data | bytes |
| 3, 4 | the end of an answer, or of an error | how many bytes of text and data came before, in 4 bytes, and the last part of the text |

If the number of bytes is not that of what came, a part was lost, and the host
makes the answer an error.

The parts of a request together are the length of the name of the command in a byte,
the name, and the arguments, in at most 1024 bytes. The arguments are as those of a
log: a byte for what follows, and the value.

| | |
|---|---|
| 1 | text, up to a byte of ff |
| 2, 3 | `false`, `true` |
| 5 | an integer, as a varint |
| 9 | one that is negative, as a varint in zigzag |
| 11 | a number, as an `f64` in little-endian |

Those that are left out are not there. The program checks that the values are what
the function takes, but not `#[range]`, and answers an error if not.

The answer is an error if there is no such command. In the first 5 seconds after the
start, the program waits for one that is not registered yet.

### Schemas

What a command takes and answers is in the ELF's `.devkit_command`, and not in the
program: a length of 2 bytes, and text.

```
count
src/main.rs:29
?n integer 0 1000

Sets the count, or tells it.
```

After the name and the place of the function, there is a line for each argument, one
with `->` and the type of the data, as in `-> image/jpeg`, if it answers any, and
after an empty line, the documentation. A `?` is for an argument that may be left out.
The types are `integer LEAST GREATEST`, `number` and `number LEAST GREATEST`,
`bool`, `choice WORD..` and `text`.

The text that `help` answers is the names. Its data, of the type
`application/vnd.devkit.commands`, has for each command the length
of its name in a byte, the name, and a 0 with the address of the schema in 4 bytes,
or a 1 with a schema as it is in the ELF file. The latter is for the commands of the
host and the simulator, which they add to those of the program. The place in such a
schema is empty.

Before the host sends a command, it looks for its schema by the name: first among the
commands of the host and the simulator, then in the ELF file. The program is only
asked for `help` if that does not tell: for an error if there is none, or if there are
several of the name that take or answer something else, of which it has registered one.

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
