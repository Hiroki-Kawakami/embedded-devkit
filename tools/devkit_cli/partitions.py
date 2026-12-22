# The partitions of the flash, from devkit.toml, and their table as
# devkit_core::partition reads it. See docs/partitions.md.
import struct
import zlib
from dataclasses import dataclass
from pathlib import Path

from .error import Error, check_keys

TABLE_SIZE = 0x1000
NAME_SIZE = 16
MAGIC = b"DKPT"
MAX_ENTRIES = (TABLE_SIZE - 16) // 32
KINDS = {"app": 0, "data": 1, "nvs": 2, "resources": 3}
# The kinds that `partition_align` has, by which each kind is aligned.
ALIGNED_AS = {"app": "app", "data": "data", "nvs": "data", "resources": "data"}
DEFAULT = [{"name": "app", "type": "app"}]


@dataclass(frozen=True)
class Partition:
    name: str
    kind: str
    # From the start of the flash.
    offset: int
    size: int
    image: Path | None = None

    @property
    def end(self):
        return self.offset + self.size


def resolve(entries, start, flash_size, align):
    """Places `entries` of devkit.toml from `start` on, in their order. `align`
    has the alignment of each kind; sizes are multiples of that of data, which
    the flash erases."""
    entries = DEFAULT if entries is None else entries
    if not entries:
        raise Error("partitions: there are none")
    if len(entries) > MAX_ENTRIES:
        raise Error(f"partitions: {len(entries)} of them; the table holds {MAX_ENTRIES}")
    partitions, at = [], start
    for i, entry in enumerate(entries):
        where = f"partition `{entry.get('name', i)}`"
        check_keys(where, entry, {"name", "type", "offset", "size", "image"}, required={"name", "type"})
        name, kind = entry["name"], entry["type"]
        if not isinstance(name, str) or not 0 < len(name.encode()) <= NAME_SIZE:
            raise Error(f"{where}: the name has to be 1 to {NAME_SIZE} bytes")
        if any(p.name == name for p in partitions):
            raise Error(f"{where}: there are two of that name")
        if kind not in KINDS:
            raise Error(f"{where}: type `{kind}`; expected one of {', '.join(KINDS)}")
        if "image" in entry and kind not in ("data", "nvs"):
            raise Error(f"{where}: only data and nvs partitions have an `image`")

        alignment = align[ALIGNED_AS[kind]]
        offset = entry.get("offset", -(-at // alignment) * alignment)
        if offset % alignment:
            raise Error(f"{where}: offset {offset:#x} is not a multiple of {alignment:#x}")
        if offset < at:
            raise Error(f"{where}: offset {offset:#x} overlaps what is before it, up to {at:#x}")
        if "size" in entry:
            size = entry["size"]
        elif i == len(entries) - 1:
            size = (flash_size - offset) // align["data"] * align["data"]
        else:
            raise Error(f"{where}: only the last partition can leave out its size")
        if size <= 0 or size % align["data"]:
            raise Error(f"{where}: size {size:#x} is not a positive multiple of {align['data']:#x}")
        if offset + size > flash_size:
            raise Error(f"{where}: {offset:#x}..{offset + size:#x} is beyond the flash of {flash_size:#x} bytes")
        image = Path(entry["image"]) if "image" in entry else None
        partitions.append(Partition(name, kind, offset, size, image))
        at = offset + size

    apps = [p for p in partitions if p.kind == "app"]
    if len(apps) != 1:
        raise Error(f"partitions: {len(apps)} of type `app`; there has to be one")
    if len(for_resources(partitions)) > 1:
        raise Error("partitions: there can be only one of type `resources`")
    return partitions


def for_resources(partitions):
    """The one of type `resources`, or none."""
    return [p for p in partitions if p.kind == "resources"]


def table(partitions):
    """The table, as it is stored."""
    entries = b"".join(
        p.name.encode().ljust(NAME_SIZE, b"\0") + struct.pack("<IIB7x", p.offset, p.size, KINDS[p.kind])
        for p in partitions)
    header = MAGIC + struct.pack("<II", len(partitions), 0)
    return header + struct.pack("<I", zlib.crc32(header + entries)) + entries


def image(partition):
    """The contents of a partition's `image`."""
    try:
        data = partition.image.read_bytes()
    except OSError as e:
        raise Error(f"partition `{partition.name}`: {e}")
    if len(data) > partition.size:
        raise Error(f"partition `{partition.name}`: the image is {len(data):#x} bytes; "
                    f"the partition has {partition.size:#x}")
    return data
