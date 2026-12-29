# Partitions

The flash holds the bootloader, a table of partitions and the partitions. They
have [programs](configuration.md#programs), such as the application, or data, such
as storage, keys and values of [`devkit_nvs`](../crates/lib/nvs/README.md) or
[resources](resources.md).

```
start of the flash   the bootloader          layout.flash.bootloader of the SoC
                     the partition table     4 KB at layout.flash.partition_table of the SoC
                     the partitions          in the order of the target's partitions
end
```

The partitions come after all that is in [`layout.flash`](configuration.md#layout),
which has the table and the programs that are in no partition. A SoC without a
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
| `type` | what it holds: one of those below, or [one of the project's own](#types-of-your-own) (required) |
| `offset` | from the start of the flash; by default right after the one before |
| `size` | only the last one may leave it out, to take the rest of the flash |
| anything else | a parameter of the type |

| type | parameters | |
|---|---|---|
| `app` | `program`: which of the target's, by default `app` | a program that the bootloader can start, as an [application image](boot.md#application-image) |
| `data` | `image`: a file to write there (optional) | data of any format |
| `nvs` | as of `data` | data in the format of `devkit_nvs` |
| `resources` | | the [resources](resources.md#in-a-partition) of the crates, which are in the programs without it; at most one |

An `image` is found from the directory of the `devkit.ncl` that sets the
partition, or from that of the project with `$project/` at the start:
`"$project/images/data.bin"`.

Partitions are in the order of their offsets, which `partition_align` aligns by
the type, and in `"*"` for all types that it does not have:

```nickel
partition_align = { app = 0x10000, "*" = 0x1000 },
```

Offsets that are left out are rounded up to that. The SoC sets it, and others can
add types. Sizes and the alignments of types are multiples of `"*"`, which is what
the flash erases at once.

## Several programs

Each program of a target is stored once, in a partition or in `layout.flash`, and
there can be several partitions of type `app`:

```nickel
programs.factory = { crate = "product_factory" },
partitions = [
  { name = "app", type = "app", size = 0x100000 },
  { name = "factory", type = "app", program = "factory", size = 0x80000 },
],
```

The bootloader starts the first of them in the table. `devkit run` and
`devkit monitor` expect that one, and decode its logs.

## Types of your own

`<type>_image` in a [`host.py`](cli.md#adding-images-and-runners), such as one in
the directory of the project, defines a type:

```nickel
{ name = "radio", type = "radio", program = "radio", version = 3, size = 0x20000 },
```

```python
from devkit_cli.host import Image

def radio_image(scope, builder, partition):
    elf = builder.program(partition["program"])

    def make(place):
        return bytes([partition["version"]]) + b"".join(s.data for s in elf.read().segments)
    return Image(kind=0x80, make=make)
```

`partition` is the entry of `devkit.ncl` as it is, and the function decides what
its parameters mean, which it needs, and whether others are an error:
`check_params` of `devkit_cli.partitions` makes them one. The functions are called
before anything is built, for the programs of `layout.flash` and then for the
partitions in their order. They tell the `builder` what to build:

| | |
|---|---|
| `builder.program(name, offset=0)` | the program is stored here, and what of it runs in place is linked to `offset` in the partition and after. In `make`, `read()` of what it returns is the `image.Elf` |
| `builder.resources()` | the [resources](resources.md) of the crates are made for a partition instead of being in the programs. Returns a `make` whose data they are |

Each program and the resources can be in one place only. The function returns an
`Image`:

| field of `Image` | |
|---|---|
| `kind` | the number of the type in [the table](#the-table), 0x80 to 0xff, of which no other type is |
| `make` | returns the data, once everything is built, from `place`, the address and size of the partition as a `Memory`. Without it, or if it returns `None`, the partition is left alone |

`scope.path(partition["file"])` is the path that a parameter means, by the rules
for `image`. `scope.target` has the fields of the target, and `config`, the
settings of each crate.

## Writing them

`devkit flash`, and `devkit run` when it starts the application from the flash,
write the bootloader, the table and all partitions that have something to write.
If the [boot mode](boot.md#boot-modes) has the runner load programs into RAM,
`devkit run` writes all but those. What partitions without anything to write
hold is neither written nor erased.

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

The kind of a type of the project's own is `Kind::Custom`, with its number, which
is a constant of the name of the type:

```rust
use devkit_config::target::partition_kinds::RADIO;

let radio = Partition::all().iter().find(|p| p.kind() == Kind::Custom(RADIO));
```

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
| 24 | the type: 0 for `app`, 1 for `data`, 2 for `nvs`, 3 for `resources`, 0x80 and more for those of projects |
| 25 | reserved, 0 |
