# soc_esp

What Espressif's SoCs share beyond their peripherals: calls to the boot ROM, the
boot flash, the bootloader and the runners. The crates of each SoC, such as
[`soc_esp32c6`](../esp32c6/README.md), use it with the addresses of their boot
ROM. Their peripherals are in
[`driver_espressif`](../../driver/ip/espressif/README.md); see
[the shared IPs](../../../docs/architecture.md#shared-ips).

| | |
|---|---|
| `rom` | `rom!`, which defines functions that call the boot ROM's at given addresses |
| `flash` | the boot flash, read where the SoC maps it, and erased and written with the boot ROM's functions |
| `boot` | [the bootloader](boot/README.md) |
| `host.py` | the base of the `soc.py` of these SoCs: their image format and runners |

## Flash

The SoC maps all of the flash, each byte at its own offset, and gives
`flash::init` where, the memories that run code from it, and the addresses of
the boot ROM's functions. `init` tells the boot ROM the flash's size, as its
functions reject offsets beyond the size they were told, and makes the flash the
boot flash. If the program runs from it, the partition it runs from is kept
from being written.

Reading copies from the mapping. Erasing a sector and programming call the boot
ROM's functions, from assembly in RAM, inside `platform::without_flash` and with
the caches that read the flash suspended; the first one also clears the flash's protection.
Afterwards the range is invalidated in the caches. Data to program must be in
RAM and aligned to 4 bytes.

## Images

`devkit build` also makes `flash.bin`, which holds everything
[to store in the flash](../../../docs/cli.md#images) and is written at offset 0:

```sh
esptool write-flash 0 flash.bin
```

It is for a chip's first installation. What is between the parts is `0xff`, so
writing it also erases partitions that are there and have no image, such as an
`nvs` partition. To keep them, write the parts one by one, as `devkit flash`
does.

## Runners

`host.py` is the base class of the `soc.py` of these SoCs, which set the name of
the chip for esptool, its ID in the image, and the revisions the image runs on.
It makes the image of the boot ROM's format from the segments of an ELF file,
writes the flash with esptool, and runs programs:

- with `xip`, it writes the flash and resets the chip;
- with `lrun`, it writes the partition table and the images of data partitions,
  then has the boot ROM's download mode load the bootloader and the application
  into RAM, as one image whose entry point is the bootloader's, with the
  application's in `PRELOADED_ENTRY` ([booting](../../../docs/boot.md#boot-modes)).
  A SoC can reject segments that the boot ROM cannot load there.

The bootloader is this crate's for all of them.
