# soc-rp2350-boot

The bootloader of the RP2350, in the first 12 KB of the flash, before the
[partition table](../../../../docs/partitions.md). The CLI builds it
for each target, in release mode and with `--locked`, and writes it with the
application. [Booting](../../../../docs/boot.md) describes the image it loads.

1. The boot ROM finds a block at the start of the flash that describes the
   bootloader, and sets up the reads of the flash.
2. It copies the bootloader to SRAM, as the block says, and starts it with its
   vector table.
3. The bootloader sets up the clocks with their defaults and the board's
   console. It starts the application if the runner loaded it along with the
   bootloader. Otherwise, it finds the application's partition in the partition
   table, loads the application with [`devkit-boot`](../../../boot/README.md) and
   starts it.

## The block

The CLI puts it before the bootloader (RP2350 datasheet, chapter 5): an
`IMAGE_DEF` for an executable for the Arm cores in the Secure state, the address
of the vector table, and a `LOAD_MAP` with one entry, from 256 bytes into the
flash to the bootloader's place in SRAM. It is the only block, and has no hash or
signature, which chips without secure boot do not need.

The bootloader itself is in Rust. It uses `raw_entry!`, so it has neither the
kernel nor a heap. It uses 24 KB at `0x2007c000`, and code and initialized data
of an application must not be loaded there. An application can use this memory
once it runs.

## Errors

If the application cannot be started, the bootloader logs the error to the
console, writes its number ([errors](../../../../docs/boot.md)) to `BOOT_ERROR`
for a debugger, and loops.
