# driver_sim_usb

The USB ports of the [simulator](../../../../docs/simulator.md#usb), as
[ports](../../../devkit/docs/device.md#usb-ports): one that is a device, and one that
is a host.

```rust
let role = DeviceRole { speed: Speed::High, detects_attach: true };
UsbPort::register(SimUsb::new(role, info));
UsbPort::register(SimUsbHost::new());
```

Each has a controller of its own, whose registers `src/device/protocol.rs` and
`src/host/protocol.rs` have, which the simulator shares. They move whole transfers
between memory and the other side. Isochronous endpoints are `Unsupported`.

## The device

The board chooses the speed, the `DeviceInfo`, and whether the port tells that a
host is attached or gone. If not, a host that is gone suspends the device, as on
a board that cannot tell. There is one controller, so ports beyond the first are
`InUse` while that is taken.

Bulk and interrupt endpoints are there, up to 15 in each direction.

## The host

It takes devices of any speed, and has up to 32 pipes and as many transfers at a
time; more of them wait. The other side keeps the data toggles and the address of
the device, so `clear` does nothing.
