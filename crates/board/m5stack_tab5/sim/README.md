# board_m5stack_tab5_sim

An [M5Stack Tab5](../README.md) in the [simulator](../../../../docs/simulator.md): a
board of its own, which extends [`generic_sim`](../../generic_sim/README.md) with
what applications see of the Tab5.

| | |
|---|---|
| memory | 16 MB of flash and 32 MB of PSRAM; the SRAM is that of [`soc_sim`](../../../soc/sim/README.md) |
| display | [`driver_sim_display`](../../../driver/sim/display/README.md), 720x1280 at 294 ppi, on the body as that of the Tab5 |
| touch panel | [`driver_sim_touch`](../../../driver/sim/touch/README.md), with the coordinates of the display |
| IMU | [`driver_sim_imu`](../../../driver/sim/imu/README.md), for acceleration and angular rate as that of the Tab5 |

There is no network. `case.svg` is what the body looks like, for [the
cockpit](../../../../docs/cockpit.md#the-board-in-the-simulator).
