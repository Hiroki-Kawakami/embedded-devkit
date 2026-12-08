# soc-rp2040-boot

The bootloader of the RP2040, in the first 12 KB of the flash, before the
[partition table](../../../../docs/partitions.md). The CLI builds it
for each target, in release mode and with `--locked`, and writes it with the
application. [Booting](../../../../docs/boot.md) describes the image it loads.

1. The boot ROM copies the first 256 bytes of the flash to SRAM and checks their
   checksum. These are boot2.
2. boot2 enables reading the flash, copies the rest of the bootloader to SRAM and
   starts it.
3. The bootloader sets up the clocks with their defaults and the board's
   console. It starts the application if the runner loaded it along with the
   bootloader. Otherwise, it sets up faster reads, finds the application's
   partition in the partition table, loads the application with
   [`devkit-boot`](../../../boot/README.md) and starts it.

## boot2

`boot2.rs` is assembly of at most 252 bytes, and linked to `0x20041f00`, where the
boot ROM copies it. The CLI adds the checksum, a CRC-32/MPEG-2. It only uses the
boot ROM's own function to enable 03h reads, which every flash chip supports.

The bootloader itself is in Rust. It runs from SRAM, as the flash cannot be read
while its interface is set up. It uses `raw_entry!`, so it has neither the kernel
nor a heap. It uses 24 KB at `0x2003c000`, and code and initialized data of an
application must not be loaded there. An application can use this memory once it
runs.

## Flash

| `flash-type` | |
|---|---|
| `generic` | keeps the slow 03h reads, for any chip |
| `w25q` | quad reads with continuous read mode (EBh), at half of clk_sys |

For `w25q`, the quad enable bit (QE) of the flash has to be set. It is
non-volatile, and the bootloader only writes it if it is not set yet. Both are
done by `soc::flash::init_fast_reads`, whose routine for the fast reads
applications run again after writing the flash.

## Errors

If the application cannot be started, the bootloader logs the error to the
console, writes its number ([errors](../../../../docs/boot.md)) to `BOOT_ERROR`
for a debugger, and loops.
