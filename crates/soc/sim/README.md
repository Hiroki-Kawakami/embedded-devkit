# soc_sim

The virtual SoC of the [simulator](../../../docs/simulator.md): one or two RISC-V
cores with a PLIC and an ACLINT, and devices that only exist there.

| | |
|---|---|
| `blitter` | transforms, blends and fills pictures, for [`media_engine`](../../lib/media_engine/README.md) |
| `console` | the console of the simulator, as a driver of serial devices |
| `flash` | the boot flash |
| `interrupt` | interrupts of devices, through the PLIC |
| `system` | ending the simulator, and starting the program again |
| `protocol` | the addresses and registers of the devices, which the simulator shares |

## Settings

It has the archs `rv32imafc`, the default, and `rv32imac`.

| setting | values | default | |
|---|---|---|---|
| `soc.psram_size` | bytes, in pages of 4 KB | 0 | PSRAM, which the heap has as `EXTERNAL`; 0 for none |
| `soc.psram_address` | | fixed | where it is |

Boards and applications change its memories like those of other SoCs, and the
simulator has the memories that the target has: `memory.sram.length`,
`memory.flash.length`. The SRAM has 640 KB by default.

## Memory map

| address | |
|---|---|
| `0x02000000` | ACLINT |
| `0x0c000000` | PLIC |
| `0x10000000` | devices, 4 KB each |
| `0x40000000` | flash |
| `0x80000000` | SRAM |
| `0x90000000` | PSRAM |

The flash starts with the partition table, as there is no bootloader. It can be
read while it is written, so interrupts are never held.

## Cores

Core 1 waits until core 0 writes an address for it to start at. Each core switches
threads in its software interrupt, by which the other core also interrupts it. A
flag tells whether that was the case. The alarm of a core is its timer.

The guard of a stack is an entry of the PMP. Only locked entries apply to machine
mode, and the rule locking bypass lets them change nonetheless.

## Blitter

`blitter::submit` queues an operation, which the host carries out on a thread of
its own, one after the other. It reads `Argb8888`, `Rgb888`, `Bgr888`, `Rgb565`
and `A8`, and writes all of them but `A8`. Scales are in sixteenths, and scaled
pixels are interpolated between the four around them. What of a picture is not in
memory fails as `Error::Bus`.

## Runner

`simulator`, the only one, starts the simulator and passes on its
[options](../../../docs/simulator.md#options). `devkit run --headless` ends with the
exit status of the program.
