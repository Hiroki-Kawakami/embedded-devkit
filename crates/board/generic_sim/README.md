# board_generic_sim

The virtual SoC of the [simulator](../../../docs/simulator.md),
[`soc_sim`](../../soc/sim/README.md), with 4 MB of flash, a USB port and nothing
else. Boards that run in the simulator [extend](../../../docs/configuration.md) it and
use its crate.

| | |
|---|---|
| `init_early` | for `entry!`, before the SoC: logs to the console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device, and registers the USB port |

[The console](../../../docs/console.md) goes to the simulator, which prints it or
shares it with others.

[The USB port](../../../docs/simulator.md#usb) is that of
[`driver_sim_usb`](../../driver/sim/usb/README.md), with the IDs 0x1209 and 0x0001,
which [pid.codes](https://pid.codes/1209/0001/) has for tests. Boards that extend this
one choose what it can do:

| setting | default | |
|---|---|---|
| `board.usb_speed` | `high` | the fastest speed, `full` or `high` |
| `board.usb_detects_attach` | `true` | whether it tells that a host is attached or gone |
