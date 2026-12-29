# driver_sim_sd_card

The slot for SD cards of the [simulator](../../../../docs/simulator.md#sd-cards), as a
[block device](../../../devkit/docs/device.md#block-devices) of 512 bytes a block.

```rust
BlockDevice::register(SimSdCard::new()?);
```

The user inserts and ejects cards. There is one such slot, so a second `new` is
`InUse`. A card that is a directory of the host has no file system that
`devkit_fs` knows by itself: the board also adds
[`driver_sim_directory_fs`](../directory_fs/README.md).

`src/protocol.rs` has the registers, which the simulator shares.
