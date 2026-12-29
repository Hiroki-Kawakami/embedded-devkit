# driver_sim_directory_fs

The file system of the cards of the [simulator](../../../../docs/simulator.md#sd-cards)
that are directories of the host, for [`devkit_fs`](../../../lib/fs/README.md).

```rust
devkit_fs::block::add_format(&HostDirectory);
```

A board of the simulator adds it once, and applications then mount such a card with
`devkit_fs::block::open` as any other. Files are read and written in the directory
itself. Nothing of it is kept in memory, so what the host changes is seen at once.

## Requests

The simulator has the files, and carries out what is asked for through the blocks
of the card: a request is written to certain blocks, and its response read from
others. So the card is as removable as one that is an image, and its `Session` is
all that this crate needs. The blocks are no disk to anything else.

`src/protocol.rs` has the requests, which the simulator shares. They read and write
up to 32 KiB at a time.
