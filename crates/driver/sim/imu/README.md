# driver_sim_imu

The accelerometer and gyroscope of the [simulator](../../../../docs/simulator.md),
as a [sensor device](../../../devkit/docs/device.md#sensors).

```rust
Sensor::register(SimImu::new()?)?;
```

It measures how the user holds the board in [the
cockpit](../../../../docs/cockpit.md#the-board-in-the-simulator), and lies still and upright
without one. X, Y and Z point to the right, up and to the front of the board, up to
16 g and 2000 degrees per second. There is one such sensor, so a second `new` is
`InUse`.

`src/protocol.rs` has the registers, which the simulator shares.
