# soc-esp32c6-boot

The bootloader of the ESP32-C6, in the first 60 KB of the flash, before the
[partition table](../../../../docs/partitions.md). The CLI builds it
for each target, in release mode and with `--locked`, and writes it with the
application. [Booting](../../../../docs/boot.md) describes the image it loads.

1. The boot ROM loads it into SRAM at `0x40866d08`, from an image of the boot
   ROM's format that the CLI makes from its ELF file (see
   [the SoC](../README.md#boot)), and starts it.
2. It stops the watchdogs, sets the clocks to their defaults and sets up the
   board's console. If the application was loaded along with it, it starts
   that. Otherwise it maps the flash, finds the application's partition in the
   partition table, loads the application with
   [`devkit-boot`](../../../boot/README.md) and starts it.

It uses `raw_entry!`, so it has neither the kernel nor a heap. It takes 16 KB of
SRAM just below the boot ROM's, with its stack at the end. An application can use
this memory once it runs, but its code and initialized data must not be loaded
there.

If the application is not started, the bootloader logs the
[reason](../../../../docs/boot.md#application-image) to the console, and
`BOOT_ERROR` holds it.
