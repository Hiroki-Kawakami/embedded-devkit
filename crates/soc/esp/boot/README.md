# soc_esp_boot

The bootloader of Espressif's SoCs, in the flash before the
[partition table](../../../../docs/partitions.md). The SoCs name it in their
`programs.bootloader`, and the CLI builds it for each target, in release mode, and
writes it with the application.
[Booting](../../../../docs/boot.md) describes the image it loads.

1. The boot ROM loads it into SRAM, from an image of the boot ROM's format that
   the CLI makes from its ELF file (see [`soc_esp`](../README.md#runners)), and
   starts it.
2. It stops the watchdogs, sets up the clocks with `soc::init_bootloader`, sets
   up the board's console, and then the memories that need it with
   `soc::init_bootloader_memories`. If the application was loaded along with it,
   it starts that. Otherwise it maps the flash, finds the application's
   partition in the partition table, loads the application with
   [`devkit_boot`](../../../lib/boot/README.md) and starts it, once
   `flash::sync_code` has made what it copied visible to the cores.

It uses `raw_entry!`, so it has neither the kernel nor a heap.

| SoC | in the flash | in SRAM | what the SoC does besides |
|---|---|---|---|
| ESP32-C6 | from `0x0` | 16 KB at `0x40866d08`, just below the boot ROM's | |
| ESP32-P4 | from `0x2000` | the first 64 KB of L2MEM, which the boot ROM does not use | makes the L2 cache 128 KB, runs the cores from the CPLL at 360 MHz, sets up the PSRAM if the board has it, and writes back what was copied from the L1 data cache |

Its stack is at the end of its SRAM. An application can use this memory once it
runs; on the ESP32-C6, its code and initialized data must not be loaded there.

If the application is not started, the bootloader logs the
[reason](../../../../docs/boot.md#application-image) to the console, and
`BOOT_ERROR` holds it.
