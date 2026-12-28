# devkit_fs

Files by their paths, with an API like that of `std::fs`. File systems of any
kind are mounted at a path; those on the
[block devices](../devkit/docs/device.md) of `devkit::device` come with the
crate: FAT12, FAT16, FAT32 and exFAT, to read.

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

mount.unmount()?;
```

| module | |
|---|---|
| `file` | `File`: `read`, `read_exact`, `read_at`, `read_io`, `seek`, `metadata` |
| `dir` | `read_dir`, `metadata` and what they return |
| `mount` | `mount`, `mounts` and `Mount` |
| `filesystem` | the traits of file systems: `FileSystem`, `FileNode`, `Directory` |
| `block` | `open`: the file system of a block device |

What waits has a version of the same name with `_async`, `ReadDir` has
`next_async`. Everything runs on the thread that calls.

## Paths and mounts

Paths are absolute. `.` and `..` are resolved before the path is looked up, and
the mount with the longest path that it is below has it. The path of a mount
need not exist, and is not listed by `read_dir` of what is above it.

A file system is mounted until `Mount::unmount`; dropping the `Mount` changes
nothing, and `mounts` finds it again. Unmounting closes the device, also if
files are still open: their calls return `Removed` from then on.

So do all calls once the medium is removed, also if it is put back, as it may
be another one or have changed. The mount stays. `BlockDevice::watch` tells
when to unmount it and to mount the new medium.

## Reading fast

`read` takes any slice. What a device cannot write there by itself goes through
buffers of the file system. `read_io` takes an `IoBuffer`, into which whole
blocks go straight from the device: read much at once, from multiples of the
block size on.

Small reads are served from memory where possible, without waiting or
allocating.

## Block devices

`block::open` takes the `Session` of a device and finds the first volume of a
known format: all of the medium, or a partition of an MBR or a GPT. Logical
drives in extended partitions are not looked for. `Unformatted` is returned if
there is none.

- Names are compared without regard to case. On FAT, a file is found by its
  short name, too. Bytes of short names that are not ASCII are U+FFFD, as their
  code page is not known.
- FAT stores local time, which is converted by `UtcOffset::local()`. exFAT
  stores the offset, too.
- A volume keeps up to four pages of 4 KiB for tables, directories and the ends
  of files.

## Other file systems

What implements `FileSystem` can be mounted. It is given paths relative to its
root and returns a `FileNode` for each file that is opened, which is told the
offset with each read. `FileNode::try_read_at` is asked first, and returns what
can be had without waiting.

## Tests

`devkit test devkit_fs` reads the images in `src/tests/images`, which
`tools/gen_images.py` makes with the file systems of macOS.
