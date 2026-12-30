# board_generic_sim

The virtual SoC of the [simulator](../../../docs/simulator.md),
[`soc_sim`](../../soc/sim/README.md), with 4 MB of flash, USB ports and nothing
else. Boards that run in the simulator [extend](../../../docs/configuration.md) it and
use its crate.

| | |
|---|---|
| `init_early` | for `entry!`, before the SoC: logs to the console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device, and registers the USB ports |

[The console](../../../docs/console.md) goes to the simulator, which prints it or
shares it with others.

[The USB ports](../../../docs/simulator.md#usb) are those of
[`driver_sim_usb`](../../driver/sim/usb/README.md). The first one is a device, with the
IDs 0x1209 and 0x0001, which [pid.codes](https://pid.codes/1209/0001/) has for tests,
and the second one a host, at up to high speed. Boards that extend this one choose what
there is:

| setting | default | |
|---|---|---|
| `board.usb_speed` | `high` | the fastest speed of the device, `full` or `high` |
| `board.usb_detects_attach` | `true` | whether its port tells that a host is attached or gone |
| `board.usb_host` | `true` | whether there is the port that is a host |
