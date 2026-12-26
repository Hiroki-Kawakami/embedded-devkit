# Partitions

The flash holds the bootloader, a table of partitions and the partitions. One of
them is the application's, the others are data, such as storage, keys and values
of [`devkit_nvs`](../crates/nvs/README.md) or [resources](resources.md).

```
start of the flash   the bootloader          layout.flash.bootloader of the SoC
                     the partition table     4 KB at layout.flash.partition_table of the SoC
                     the partitions          in the order of the target's partitions
end
```

The partitions come after all that is in [`layout.flash`](configuration.md#layout),
which has the table and all programs but the application. A SoC without a
bootloader only has the table before them.

The table in the flash is what counts: the bootloader finds the application
there, and applications their partitions.

## In `devkit.ncl`

`partitions` is a [field of the target](configuration.md#the-target), which the
app usually sets:

```nickel
fun devkit => devkit.app {
  name = "storage",
  partitions = [
    { name = "kvs", type = "data", size = 0x6000 },
    { name = "nvs", type = "nvs", size = 0x6000 },
    { name = "app", type = "app", size = 0x100000 },
    { name = "files", type = "data", image = "files.bin" },
  ],
  targets = {
    pico = { board = "raspberrypi_pico" },
    small = { board = "raspberrypi_pico", partitions = devkit.replace [{ name = "app", type = "app" }] },
  },
}
```

As with all lists, a target's partitions follow those of the app, unless they
are `devkit.replace`d. Without any, there is only `app`, of type `app`, in all
of the flash after the bootloader.

| key | |
|---|---|
| `name` | 1 to 16 bytes, unique (required) |
| `type` | `app`, `data`, `nvs` for data in the format of `devkit_nvs`, or `resources` for the [resources](resources.md#in-a-partition) of the crates, which are in the application without it (required) |
| `offset` | from the start of the flash; by default right after the one before |
| `size` | only the last one may leave it out, to take the rest of the flash |
| `image` | for data and nvs partitions: a file to write there, from the directory of the `devkit.ncl` that sets it, or from that of the project with `$project/` at the start: `"$project/images/data.bin"` |

There is exactly one `app`, and at most one `resources`. Partitions are in the
order of their offsets, and `partition_align` of the SoC aligns them by their
type, `nvs` and `resources` as `data`. The offsets that are left out are rounded
up to it. Sizes are multiples of the alignment of `data`, which is what the flash
erases at once.

## Writing them

`devkit flash`, and `devkit run` when it writes the flash, write the bootloader,
the table, the application and the images of the other partitions. With
`lrun`, `devkit run` writes only the table and the images, then loads the
application into SRAM. What partitions without an `image` hold is neither
written nor erased.

## In code

```rust
use devkit::partition::{Kind, Partition};

let kvs = Partition::find("kvs").unwrap();
let (offset, size) = (kvs.offset(), kvs.size());
for p in Partition::all() { /* p.name(), p.kind() */ }

kvs.erase(0, kvs.erase_size()).await?;
kvs.write(10, b"value").await?;
let mut buf = [0; 5];
kvs.read(10, &mut buf).await?;
let data = kvs.map(0, 64)?;
```

`Partition::all()` reads the table when it is first called and keeps a copy on
the heap. A damaged table is logged and gives no partitions. On the host there
are none. `offset()` is from the start of the flash, whose address is
`devkit_config::target::FLASH`.

`read`, `write`, `erase` and `map` take offsets in the partition, and fail with
`InvalidArgument` beyond it. They are those of the flash the SoC boots from, a
[`SharedFlash`](../crates/devkit/README.md#hal), so writing only clears bits,
erasing takes whole sectors of `erase_size()`, and what is mapped is not written
or erased. Code running from the flash keeps its partition from being written,
with `InUse`; with `lrun`, it can be written.

## The table

`devkit::partition` reads it, and `tools/devkit_cli/partitions.py` makes it.
All numbers are little-endian:

| offset | |
|---|---|
| 0 | the magic, `DKPT` |
| 4 | how many partitions there are, up to 127 |
| 8 | reserved, 0 |
| 12 | the CRC-32 of zlib, of the bytes before it and of the entries |
| 16 | the entries, 32 bytes each |

| offset in an entry | |
|---|---|
| 0 | the name in UTF-8, padded with zeros to 16 bytes |
| 16 | the offset from the start of the flash |
| 20 | the size |
| 24 | the type: 0 for `app`, 1 for `data`, 2 for `nvs`, 3 for `resources` |
| 25 | reserved, 0 |
