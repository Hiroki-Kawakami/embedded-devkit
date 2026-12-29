# devkit_fs

Files by their paths, with an API like that of `std::fs`. File systems of any
kind are mounted at a path; those on the
[block devices](../../devkit/docs/device.md) of `devkit::device` come with the
crate: FAT12, FAT16, FAT32 and exFAT.

```rust
let slot = BlockDevice::find(|info| info.kind == Kind::SdCard).next().unwrap();
let mount = devkit_fs::mount("/sd", devkit_fs::block::open(slot.open()?)?)?;

for entry in devkit_fs::read_dir("/sd")? {
    let entry = entry?;
    devkit::info!("{} {}", entry.file_name(), entry.metadata().len());
}
let mut file = File::open("/sd/hello.txt")?;
let mut buffer = [0; 64];
let len = file.read(&mut buffer)?;

devkit_fs::create_dir_all("/sd/logs")?;
let mut log = OpenOptions::new().append(true).create(true).open("/sd/logs/today.txt")?;
log.write_all(b"started\n")?;
log.sync_all()?;

mount.unmount()?;
```

| module | |
|---|---|
| `file` | `File`: `read`, `write` and their variants, `seek`, `set_len`, `sync_all`, `metadata` |
| `options` | `OpenOptions` |
| `dir` | `read_dir`, `metadata` and what they return, `create_dir`, `create_dir_all`, `remove_file`, `remove_dir`, `rename` |
| `mount` | `mount`, `mounts` and `Mount` |
| `filesystem` | the traits of file systems: `FileSystem`, `FileNode`, `Directory` |
| `block` | `open`: the file system of a block device |

What waits has a version of the same name with `_async`, `ReadDir` has
`next_async`. Everything runs on the thread that calls, except for what is
[saved later](#when-changes-are-saved). A future may be dropped at any time: the
operation is then done, not done, or for a write done in part.

## Paths and mounts

Paths are absolute. `.` and `..` are resolved before the path is looked up, and
the mount with the longest path that it is below has it. The path of a mount
need not exist, and is not listed by `read_dir` of what is above it.

A file system is mounted until `Mount::unmount`; dropping the `Mount` changes
nothing, and `mounts` finds it again. Unmounting saves all changes and closes
the device, also if files are still open: their calls return `Removed` from then
on.

So do all calls once the medium is removed, also if it is put back, as it may
be another one or have changed. The mount stays. `BlockDevice::watch` tells
when to unmount it and to mount the new medium.

## Files that are open

A file that is open more than once is the same one: each `File` has a position
of its own, and sees at once what another wrote. `rename` moves files and
directories that are open. `remove_file`, `remove_dir` and a `rename` that would
replace something return `InUse` while that is open.

## When changes are saved

Large writes go to the medium at once. The rest stays in memory at first: what
is less than a page at the ends of a write, the length and the time of a file,
and the tables of the volume. It is saved

- by `File::sync_all`, which returns errors,
- by `Mount::unmount`, after which the medium can be removed,
- by a thread, a second after the first change. Errors are logged, and the next
  of the others tries again.

If the power goes or the medium is removed before that, the last changes are
lost. The order in which things are saved keeps the files that were not being
changed, and what a file had before it grew. `rename` over a file leaves either
the old one or the new one, so to replace a file safely, write another one, sync
it and rename it. Clusters may stay in use for nothing until the volume is
repaired, for which it is marked while it changes.

On exFAT, the first two directory entries of a file share a checksum, without
which the file is not found. New ones are put into one block, but those that
another system made may be in two: such a file is lost if the power goes between
them.

The setting `fs.thread` is the thread's
[stack, priority and core](../../../docs/configuration.md#threads), by default 4096
bytes and priority 5. The first change starts it, which fails with `NoMemory` if
it cannot.

## Large and small transfers

`read` and `write` take any slice. What a device cannot use by itself goes
through buffers of the file system. `read_io` and `write_io` take an `IoBuffer`,
from and to which whole blocks go straight: transfer much at once, from
multiples of the block size on.

Small transfers use what is in memory where possible, without waiting or
allocating.

## Block devices

`block::open` takes the `Session` of a device and finds the first volume of a
known format: all of the medium, or a partition of an MBR or a GPT. Logical
drives in extended partitions are not looked for. `Unformatted` is returned if
there is none. What it returns is any file system. `block::Volume::open` only takes
FAT and exFAT, and has a `format()`.

- Names are compared without regard to case. On FAT, a file is found by its
  short name, too. Bytes of short names that are not ASCII are U+FFFD, as their
  code page is not known.
- A name that differs from that of a file only in case is that file's, which
  `create` keeps, and `rename` can change.
- FAT stores local time, which is converted by `UtcOffset::local()`. exFAT
  stores the offset, too. While the time is not set, files get the start of 1980.
- Files and directories that are marked as read-only are not written, replaced
  or removed: `PermissionDenied`.
- Files of FAT are smaller than 4 GiB. The root directory of FAT12 and FAT16 has
  a fixed size, past which `StorageFull` is returned.
- exFAT volumes with two tables, which are for transactions, can only be read.
- A volume keeps up to four pages of 4 KiB for tables, directories and the ends
  of files.

## Other file systems

What implements `FileSystem` can be mounted. It is given paths relative to its
root and returns a `FileNode` for each file that is opened, which is told the
offset with each read and write. `try_read_at` and `try_write_at` are asked
first, and do what can be done without waiting. The methods that change
something return `Unsupported` unless they are implemented.

One that is for a block device is added with `block::add_format`, once at the start,
as a `MediaFormat`: it tells whether the medium is its own, and is asked before FAT
and exFAT. `block::open` then finds it, so applications mount it as any card.

## Tests

`devkit test devkit_fs` reads the images in `src/tests/images`, which
`tools/gen_images.py` makes with the file systems of macOS. The volumes that the
tests wrote are checked by `src/tests/check.rs`, and put into the folder in
`DEVKIT_FS_IMAGES` if that is set, for the `fsck` of another system.
