# soc_rp2_boot

The bootloader of Raspberry Pi's SoCs, in the first 12 KB of the flash, before
the [partition table](../../../../docs/partitions.md). The SoCs name it in their
`bootloader.crate`, and the CLI builds it for each target, in release mode, and
writes it with the application. [Booting](../../../../docs/boot.md) describes the image it loads.

1. The boot ROM starts it in SRAM, as the SoC's section below tells.
2. The bootloader sets up the clocks with their defaults and the board's
   console. It starts the application if the runner loaded it along with the
   bootloader. Otherwise, it sets up faster reads on the RP2040, finds the
   application's partition in the partition table, loads the application with
   [`devkit_boot`](../../../boot/README.md) and starts it.

The bootloader itself is in Rust. It runs from SRAM, as the flash cannot be read
while its interface is set up. It uses `raw_entry!`, so it has neither the kernel
nor a heap. It uses the 24 KB of SRAM below the stacks of the cores, at
`0x2003c000` on the RP2040 and `0x2007c000` on the RP2350, and code and
initialized data of an application must not be loaded there. An application can
use this memory once it runs.

## RP2040: boot2

1. The boot ROM copies the first 256 bytes of the flash to SRAM and checks their
   checksum. These are boot2.
2. boot2 enables reading the flash, copies the rest of the bootloader to SRAM and
   starts it.

`boot2.rs` is assembly of at most 252 bytes, and linked to `0x20041f00`, where the
boot ROM copies it. The CLI adds the checksum, a CRC-32/MPEG-2. It only uses the
boot ROM's own function to enable 03h reads, which every flash chip supports.
Only the RP2040's bootloader has it.

## RP2040: flash

| `soc_rp2040.flash_type` | |
|---|---|
| `generic` | keeps the slow 03h reads, for any chip |
| `w25q` | quad reads with continuous read mode (EBh), at half of clk_sys |

For `w25q`, the quad enable bit (QE) of the flash has to be set. It is
non-volatile, and the bootloader only writes it if it is not set yet. Both are
done by `soc::flash::init_fast_reads`, whose routine for the fast reads
applications run again after writing the flash.

## RP2350: the block

1. The boot ROM finds a block at the start of the flash that describes the
   bootloader, and sets up the reads of the flash.
2. It copies the bootloader to SRAM, as the block says, and starts it with its
   vector table on the Arm cores, or at its entry point on the RISC-V cores.

The CLI puts the block before the bootloader (RP2350 datasheet, chapter 5): an
`IMAGE_DEF` for an executable for the Arm cores in the Secure state, with the
address of the vector table, or for the RISC-V cores, with an `ENTRY_POINT` of
the entry and the top of the stack, then a `LOAD_MAP` with one entry, from 256
bytes into the flash to the bootloader's place in SRAM. It is the only block, and has no hash or
signature, which chips without secure boot do not need.

## Errors

If the application cannot be started, the bootloader logs the error to the
console, writes its number ([errors](../../../../docs/boot.md)) to `BOOT_ERROR`
for a debugger, and loops.
