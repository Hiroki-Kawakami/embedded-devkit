# driver_sim_touch

The touch panel of the [simulator](../../../../docs/simulator.md), as a
[touch device](../../../devkit/docs/device.md#surfaces) of up to 10 fingers.

```rust
Input::register(SimTouch::new(size, Some(mapping))?)?;
```

The board chooses the size, and so the coordinates that the
[commands](../../../../docs/simulator.md#commands) take. There is one such
panel, so a second `new` is `InUse`.

`src/protocol.rs` has the registers, which the simulator shares. Samples wait in
the device until they are read, and interrupt while there are any.
