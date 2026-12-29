# devkit_boot

Loads the [application image](../../../docs/boot.md), for the bootloaders of all
SoCs. It depends on no other crate, and does not allocate.

A bootloader implements `Soc` and calls `load`, which returns the entry point:

| `Soc` | |
|---|---|
| `read` | copies a part of the image to memory |
| `map` | makes a segment that executes in place readable at its address |

`Layout` tells it which memories code can execute in place from, which are RAM,
and what the running bootloader occupies, including its stack. The generated
[`devkit_config`](../../../docs/configuration.md) has all of these.

`load` first checks every segment and maps those that execute in place. Only then
does it copy the others, so nothing is written for an image that cannot be
loaded. It does not check the contents with a checksum.

`preloaded` returns the entry point of an application that a runner loaded into
RAM along with the bootloader, from `PRELOADED_ENTRY`, which the CLI writes into
the bootloader's image (see [booting](../../../docs/boot.md#boot-modes)). The
bootloader then starts it instead of calling `load`.

`devkit test devkit_boot` runs the unit tests on the host.
