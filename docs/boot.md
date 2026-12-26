# Boot

```
boot ROM -> first stage (if the SoC needs one) -> bootloader -> application
```

The bootloader is a [program](configuration.md#programs) of its own, one for each
SoC or family of SoCs: the crate that the SoC's `programs.bootloader` names, which
the CLI builds for the target with the same settings as the application.
`devkit_boot` has the common part: loading the application image. What the boot
ROM needs before it, and how the bootloader gets into RAM, is up to the SoC, as on
[Raspberry Pi's SoCs](../crates/soc/rp2/boot/README.md) and
[Espressif's SoCs](../crates/soc/esp/boot/README.md). The
[simulator](simulator.md#start) loads the application itself, without one.

Every start goes through the bootloader. Before it loads the application, it
sets up what a chip needs to run as usual, the same whatever the application's
settings, so that an application can be updated without it:

- **Clocks** with the SoC's defaults. The application changes those that its
  settings want otherwise, and keeps the rest.
- **Memories** that need it, such as PSRAM, at their default clocks, before it
  loads anything. The application changes their clocks in the same way.
- **The console** of the board, which sends by polling. The bootloader logs to
  it, and the application goes on with it from its first line until the board
  moves it to a [serial device](../crates/devkit/docs/device.md#serial).

The bootloader only depends on what is the board's, such as its crystal and its
flash, and never on the settings of an application.

## Boot modes

| mode | |
|---|---|
| `xip` | code runs in place from flash, and data is in SRAM |
| `lrun` | the bootloader loads code and data into SRAM and runs them there |

These are the modes of the SoCs so far. SoCs, boards and projects define their own
by naming the [memories](configuration.md#the-target) for code and data, so
that another mode could load into external RAM.

The mode only decides where programs are linked to, but for those with a place in
[`layout.ram`](configuration.md#layout), and how runners start the application.
The bootloader does not know about it: it runs in place what is in memory for
that, and copies the rest to where it belongs.

A mode with `load` has the runner load programs into RAM itself:

```nickel
lrun = { code = "sram", data = "sram", load = ["bootloader", "app"] },
```

`load` names these programs, the bootloader and the application that starts among
them. All others are written to the flash. The bootloader then sets up the chip as
for a start from flash, and starts the application without reading the flash. The
CLI writes the application's entry point into the initial value of
`PRELOADED_ENTRY` in the bootloader's image that it loads; the one stored in the
flash has 0, so a later reset starts from the flash again. Without `load`, such a
mode starts from the flash as `xip` does.

## Application image

`tools/devkit_cli/image.py` makes the image from the segments of the ELF, and
`devkit_boot` reads it. It is stored at the start of a
[partition](partitions.md) of type `app`, of which the bootloader takes the first
in the partition table.
It starts with a header of 256 bytes. All numbers are 32-bit and little-endian:

| offset | |
|---|---|
| 0 | the magic, `DKIM` |
| 4 | the entry point |
| 8 | how many segments there are, up to 20 |
| 12 | reserved, 0 |
| 16 | the segments, 12 bytes each: address, offset in the image, size |

Segments that run in place are stored at their address, so the application is
linked to its partition after the header. The others follow them, aligned to 4
bytes. `.bss` has no contents and is not in the image.

With `xip`, the initial values of `.data` and the code for RAM are stored in the
flash and are part of the segments that stay there. `Reset` copies them, not the
bootloader.

The bootloader checks the header and all segments before it copies any:

- Each has to be entirely within one memory.
- Those that are copied must not overlap what the bootloader uses, including its
  stack.
- The SoC has to be able to map each that runs in place.

It then copies them and jumps to the entry point. There is no checksum or
signature.

| error | |
|---|---|
| 1 | the partition table is damaged, or has no application |
| 2 | there is no image |
| 3 | the header is damaged, or a segment is in no memory |
| 4 | a segment would overwrite the bootloader |
| 5 | the flash, or a segment, cannot be mapped |

`image.py` makes the same checks for memories and the overlap, so a program that
cannot be loaded is already an error when its image is made. `.bss`, the heap and
the stacks may overlap the bootloader, which no longer runs by the time they are
used.

## Memory layout

The bootloader does not divide the RAM: the application can use all of it. This
is how the arch's `link.x` uses the memory for data, from its start:

```
low     the program: vector table, .text, .rodata     lrun only
        .ram_code                                     xip only
        .data, .bss
        heap
        stack of main                                 main_stack_size
        stack for interrupts of the first core        interrupt_stack_size
high
```

The stacks for interrupts of other cores, and those of all other threads, come
from the heap. Linking fails if the heap would be smaller than 4096 bytes and
the stacks for interrupts of the other cores.

In `lrun`, what is loaded must end before the RAM of the bootloader starts, even
if the whole program would fit into the RAM.

## `Reset`

The boot ROM or bootloader starts the application at the arch's `Reset`, which is
in assembly, as Rust code may already use memory that is not initialized. It

1. sets the stack pointer, and what the arch needs for interrupts, as a debugger
   or bootloader may have left something else,
2. clears `.bss`, and copies `.data`, `.ram_code` and the code of other
   [places](code-placement.md),
3. calls `__devkit_start`, where
   [the application starts](architecture.md#start-of-an-application).

It can therefore be started without the bootloader, as debuggers do, if the
memories it uses are initialized.
