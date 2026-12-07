# Format

How `devkit-nvs` stores keys and values in a partition of a NOR flash, which
can clear bits but only set them by erasing whole sectors. It is not the format
of ESP-IDF's NVS.

## Blocks

The partition is divided into blocks of the same size: the flash's erase size,
or a multiple of it chosen when the partition is formatted. There are at least
three. Six or more leave room for splitting and wear leveling.

| block | |
|---|---|
| directory | which block holds which keys, and the names of namespaces |
| data | the records of the keys whose hashes are in a range |
| free | erased, ready to be taken |

Keys are found through the directory, which is small enough to be kept in RAM.
Opening a partition reads only the headers of all blocks and the directory, not
the records of data blocks.

### Header

Each block starts with a header of 32 bytes, written in two parts, each with its
own CRC. All numbers are little-endian.

| offset | | |
|---|---|---|
| 0 | `DKNV` | part A, written right after the block is erased |
| 4 | version, 1 | |
| 5 | log2 of the block size | |
| 6 | reserved, 0xffff | |
| 8 | how many times the block was erased | |
| 12 | CRC of bytes 0 to 11 | |
| 16 | kind: 1 directory, 2 data | part B, written when the block is taken |
| 17 | depth of the range, for data blocks | |
| 18 | reserved, 0xffff | |
| 20 | sequence number | |
| 24 | prefix of the range, for data blocks | |
| 28 | CRC of bytes 16 to 27 | |

Records start after it. A block without a valid part A
was being erased when power was lost, and is erased again. One with part A only
is free. The sequence number counts up over all blocks taken, so the newest
directory has the largest.

## Records

Directory and data blocks are logs of records, appended one after another, each
aligned to 4 bytes. Erased space follows the last one.

| offset | |
|---|---|
| 0 | state |
| 1 | type |
| 2 | namespace, for data records; 0xff otherwise |
| 3 | length of the key, for data records; 0 otherwise |
| 4 | length of the value or contents |
| 6 | low 16 bits of the key's hash, for data records; 0xffff otherwise |
| 8 | CRC of bytes 1 to 7, the key and the value |
| 12 | the key, then the value or contents |

A record is written whole, with its state at `written`. Its state then only
loses bits:

| state | |
|---|---|
| 0xff | erased: no record here, nor after |
| 0xfe | written, not yet in effect |
| 0xfc | in effect |
| 0xf8 | replaced or removed |

A record whose CRC is wrong was being written when power was lost. Nothing after
it in the block is read, and the block is compacted before it is written to
again.

The CRC is that of zlib.

### Data records

| type | value |
|---|---|
| 0x01 to 0x08 | `u8`, `i8`, `u16`, `i16`, `u32`, `i32`, `u64`, `i64` |
| 0x10 | a string, in UTF-8 |
| 0x20 | bytes |

Keys are 1 to 32 bytes of UTF-8. A value is at most what fits in an empty block
with its record. A `u8` under a key of 10 bytes takes 24 bytes.

### Directory records

| type | contents |
|---|---|
| 0x80 ranges | entries of 8 bytes: depth, reserved 0xff, block (2 bytes), prefix (4 bytes) |
| 0x81 namespace | its number, 1 to 255, then its name of 1 to 32 bytes |
| 0x82 commit | the number of records that take effect and of those replaced (2 bytes each), then where each is: block and offset (2 bytes each) |
| 0x83 end | nothing; ends the copy of the state at the start of a directory block |

A ranges record replaces every range that overlaps one of its entries, so a
split, which replaces one range by two, is one record.

## Hashes and ranges

A key's hash is the 32-bit FNV-1a of its namespace's number followed by the key.
A data block holds the keys whose hashes start with the `depth` bits of
`prefix`. The ranges of all data blocks cover all hashes without overlapping. At
first there is one data block, of depth 0.

To find a key, the directory gives the block, and its records are read from the
start. The last record in effect with the same hash, namespace and key is the
value. Records with another low half of the hash are skipped without comparing
keys.

## Committing

Changes are kept in RAM until they are committed. A commit takes effect
completely or not at all:

1. Each new value is appended to the data block of its key, as `written`. Blocks
   that would not have room for all of them are compacted or split before any is
   written, as compaction drops what is `written`.
2. A commit record lists them and the records they replace or remove. It is
   written in effect: the commit takes effect once it is written whole, which
   its CRC tells.
3. The new records are set in effect, and the old ones replaced. States in the
   same page are set with one write.
4. The commit record is set replaced, after all of them.

Opening a partition completes a commit record that is still in effect. Records
left `written` are dropped by the next compaction of their block.

A new namespace is a namespace record of the same commit, which comes before the
commit record.

## Compaction and splits

When a data block has no room for a record, the records in effect are copied to
a free block, a ranges record moves the range there, and the old block is erased
and becomes free. If the copy would fill more than three quarters of the new
block, the range is split in two by the next bit of the hash instead, into two
free blocks. Ranges are not merged again.

A directory block that is full is replaced the same way: the current ranges and
namespaces are written to a free block and ended with an end record. Only then is
the old one erased. A directory without an end record is not used.

There is always a free block for replacing the directory. A compaction makes
room in the directory before it takes free blocks, then frees the old block, so
it needs one free block, and a split two. A commit that would need more fails
with `NoSpace`, and changes nothing.

Within a data block, only the last record written can be torn, so finding a key
reads the records up to where the intact ones end, which is found once, without
checking the CRC of each; that of the record found is checked.

### Wear leveling

The free block taken is the one erased least often, and among those the next
after the last one taken. Blocks whose contents do not change are not erased by
this. So after each compaction, split or replaced directory, if the block erased
most often, free or not, has 64 erases more than the block in use erased least
often, that one is moved to the free block erased most often, as a compaction
does. One block is moved at most each time, so that a commit does not take
much longer; the rest waits for the next compaction.

## Opening

1. Read the headers of all blocks. Those without part A, or with a part B that is
   neither valid nor erased, were cut short, and are erased again.
2. Take the directory block with the largest sequence number and an end record,
   and apply its records in order. Complete its last commit if it is in effect,
   as above.
3. Give a part B to a block that a range refers to without one, which formatting
   left when power was lost.
4. Erase the data blocks that no range refers to, and the other directory blocks:
   what a compaction, a split or a replaced directory left when power was lost.

Where each data block's records end is found the first time it is read or
written, and kept in RAM.

A partition that is entirely erased is formatted when it is opened: part A in
every block, the records of a directory with one range, then part B of the
directory, then that of one data block. One with part A in some blocks but
part B in none was cut short while formatting, and is formatted again. One that
has other contents, or no directory, or blocks of another version or block size,
is not opened, unless it is formatted explicitly, which erases it.
