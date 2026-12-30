# driver_sim_usb

The USB port of the [simulator](../../../../docs/simulator.md#usb), as a
[port](../../../devkit/docs/device.md#usb-ports) that is a device.

```rust
let role = DeviceRole { speed: Speed::High, detects_attach: true };
UsbPort::register(SimUsb::new(role, info));
```

The board chooses the speed, the `DeviceInfo`, and whether the port tells that a
host is attached or gone. If not, a host that is gone suspends the device, as on
a board that cannot tell. There is one controller, so ports beyond the first are
`InUse` while that is taken.

`src/protocol.rs` has the registers, which the simulator shares. The controller
moves whole transfers between memory and the host. Bulk and interrupt endpoints
are there, up to 15 in each direction; isochronous ones are `Unsupported`.
