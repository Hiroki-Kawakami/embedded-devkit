# driver_sim_display

The display of the [simulator](../../../../docs/simulator.md), as a
[display](../../../devkit/docs/device.md#display) of one layer that covers the
screen, in RGB565 or BGR888, at 60 frames a second.

```rust
Display::register(SimDisplay::new(size, ppi)?.with_mount(mount));
```

The board chooses the size. There is one such display, so a second `new` is
`InUse`. The brightness is only reported by the simulator, and does not change
the pixels.

`src/protocol.rs` has the registers, which the simulator shares. A buffer has to
be in memory as a whole, or writing its address is an exception. Buffers of
another format or pitch are shown from the next frame on, like any other.
