# devkit_nvs

Keys and values in a [partition](../../../docs/partitions.md) of the flash, kept
until they are changed, as settings are. Changes are committed all at once.
Erasing is spread over the whole partition. The format is its own, not that of
ESP-IDF's NVS: [format](docs/format.md).

```rust
use devkit_nvs::{Key, Nvs};

const BRIGHTNESS: Key<u8> = Key::new("brightness");

let nvs = Nvs::open("nvs").await?;
let settings = nvs.namespace("settings")?;
let brightness = settings.get(BRIGHTNESS).await?.unwrap_or(80);
settings.set(BRIGHTNESS, &60);
settings.commit().await?;
```

[`examples/nvs`](../../../examples/nvs/src/main.rs) counts how often a board started.

## Partitions

`Nvs::open(name)` opens a partition of the flash the program boots from. Its
[type](../../../docs/partitions.md#in-devkitncl) is `nvs`, by which drivers that
keep data of their own find it.
Opening it again, also from another thread, returns the same one. One that is
entirely erased is formatted, with blocks of the flash's erase size. One that
holds something else fails with `Unformatted`, and `Nvs::format(name,
block_size)` erases it; larger blocks allow larger values. `Nvs::open_in` takes
any `SharedFlash` and range instead.

A partition needs three blocks, and six or more leave room for splitting and
wear leveling: 24 KB with blocks of 4 KB.

## Namespaces and changes

`namespace(name)` writes nothing. A namespace is stored with its first commit.

Each `Namespace` keeps its own changes: `set` and `remove` change what its `get`
returns, and `commit` stores all of them at once, or nothing if it fails or power
is lost. Other handles see the changes once they are committed. Values that are
already stored are not written again, so committing whenever a change is done is
cheap. On failure, the changes are kept, and `revert` drops them.

| type | stored as |
|---|---|
| `u8` to `u64`, `i8` to `i64` | the integer |
| `bool` | `u8`, 0 or 1 |
| `String` | UTF-8 |
| `Vec<u8>` | bytes |
| own types | one of these, through `Value` |

A type of the application implements `Value` with `to_raw` and `from_raw`, which
returns `None` for raw values it does not accept. `get` fails with
`TypeMismatch` for a value of another type, or one that `from_raw` rejects.

Names of namespaces and keys are 1 to 32 bytes; `Key::new` in a `const` fails the
build otherwise. There are up to 255 namespaces. A value has to fit in a block
with its key: up to about 4 KB with blocks of 4 KB.

## Costs

Opening reads the header of each block and the directory, and keeps the
directory in RAM. Finding a key reads one block of records. All of this is
async. Writing and erasing the flash stop the system for a page or a sector at a
time, as the README of each SoC describes.

The README of each SoC has the times it takes. With `block_on`, opening, `get`
and `commit` take 2 to 2.5 KB of stack in release builds. Debug builds take
seven to eight times as much: up to 18 KB for a commit with a compaction, more
than the default stacks. Use a release build, or a larger
`programs.app.main_stack_size` or thread.

`devkit test devkit_nvs` runs the unit tests on the host, among them power cuts at every
write and erase.
