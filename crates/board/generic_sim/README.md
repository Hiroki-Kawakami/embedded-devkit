# board_generic_sim

The virtual SoC of the [simulator](../../../docs/simulator.md),
[`soc_sim`](../../soc/sim/README.md), with 4 MB of flash and nothing else. Boards
that run in the simulator [extend](../../../docs/configuration.md) it and use its
crate.

| | |
|---|---|
| `init_early` | for `entry!`, before the SoC: logs to the console |
| `init` | for `entry!`, once the [device](../../devkit/docs/device.md) thread runs: moves the console to a serial device |

[The console](../../../docs/console.md) goes to the simulator, which prints it or
shares it with others.
