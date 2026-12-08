# soc-esp32p4-boot

The bootloader of the ESP32-P4, from `0x2000` of the flash, before the
[partition table](../../../../docs/partitions.md). The CLI builds it for each
target, in release mode and with `--locked`, and writes it with the application.
[Booting](../../../../docs/boot.md) describes the image it loads.

1. The boot ROM loads it into SRAM at `0x4ff00000`, from an image of the boot
   ROM's format that the CLI makes from its ELF file (see
   [the SoC](../README.md#boot)), and starts it.
2. It stops the watchdogs, makes the L2 cache 128 KB, runs the cores from the
   CPLL at 360 MHz, sets up the board's console, and the PSRAM if the board has
   it. If the application was loaded
   along with it, it starts that. Otherwise it maps the flash, finds the
   application's partition in the partition table, loads the application with
   [`devkit-boot`](../../../boot/README.md) and starts it, once what it copied is
   written back from the L1 data cache.

It uses `raw_entry!`, so it has neither the kernel nor a heap. It takes the first
64 KB of L2MEM, with its stack at the end, which the boot ROM does not use. An
application can use this memory once it runs.

If the application is not started, the bootloader logs the
[reason](../../../../docs/boot.md#application-image) to the console, and
`BOOT_ERROR` holds it.
