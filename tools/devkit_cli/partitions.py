# What is stored in the flash: where the partitions and programs of a target go,
# and the table of the partitions as devkit::partition reads it. See
# docs/partitions.md.
import struct
import zlib
from dataclasses import dataclass, replace

from .error import Error, check_keys
from .image import Image

TABLE_SIZE = 0x1000
NAME_SIZE = 16
MAGIC = b"DKPT"
MAX_ENTRIES = (TABLE_SIZE - 16) // 32
# The kind of what the bootloader starts.
APP_KIND = 0
# From which kind on they are free for the types of projects.
FIRST_CUSTOM_KIND = 0x80
DEFAULT = [{"name": "app", "type": "app"}]
PLACE = {"name", "type", "offset", "size"}
# In `partition_align`, the types that it does not have.
ANY_TYPE = "*"
# In an entry, the crate whose devkit.ncl has it.
SET_BY = "devkit:set_by"


@dataclass(frozen=True)
class Partition:
    name: str
    type: str
    # From the start of the flash.
    offset: int
    size: int
    image: Image
    # The offset in it of each program that it has.
    programs: dict

    @property
    def end(self):
        return self.offset + self.size


def resolve(entries, start, flash_size, align, describe):
    """Places `entries` of devkit.ncl from `start` on, in their order. `align`
    has the alignment of types, and in `ANY_TYPE` that of the others, of which
    sizes are multiples, too. `describe` returns the `Image` of an entry and its
    programs."""
    entries = DEFAULT if entries is None else entries
    if not entries:
        raise Error("partitions: there are none")
    if len(entries) > MAX_ENTRIES:
        raise Error(f"partitions: {len(entries)} of them; the table holds {MAX_ENTRIES}")
    partitions, at, unit = [], start, align[ANY_TYPE]
    for i, entry in enumerate(entries):
        where = f"partition `{entry.get('name', i)}`"
        for key in ("name", "type"):
            if key not in entry:
                raise Error(f"{where}: missing key `{key}`")
        name, type = entry["name"], entry["type"]
        if not isinstance(name, str) or not 0 < len(name.encode()) <= NAME_SIZE:
            raise Error(f"{where}: the name has to be 1 to {NAME_SIZE} bytes")
        if any(p.name == name for p in partitions):
            raise Error(f"{where}: there are two of that name")
        image, programs = describe(entry)
        same = next((p for p in partitions if p.image.kind == image.kind and p.type != type), None)
        if same:
            raise Error(f"{where}: type `{type}` has the kind {image.kind:#x} of type `{same.type}`")

        alignment = align.get(type, unit)
        offset = entry.get("offset", -(-at // alignment) * alignment)
        if offset % alignment:
            raise Error(f"{where}: offset {offset:#x} is not a multiple of {alignment:#x}")
        if offset < at:
            raise Error(f"{where}: offset {offset:#x} overlaps what is before it, up to {at:#x}")
        if "size" in entry:
            size = entry["size"]
        elif i == len(entries) - 1:
            size = (flash_size - offset) // unit * unit
        else:
            raise Error(f"{where}: only the last partition can leave out its size")
        if size <= 0 or size % unit:
            raise Error(f"{where}: size {size:#x} is not a positive multiple of {unit:#x}")
        if offset + size > flash_size:
            raise Error(f"{where}: {offset:#x}..{offset + size:#x} is beyond the flash of {flash_size:#x} bytes")
        partitions.append(Partition(name, type, offset, size, image, programs))
        at = offset + size
    return partitions


def place(resolved, entries, describe_program, describe):
    """`resolved`, a target, with its partitions, which `entries` of devkit.ncl
    define, and what depends on them. `describe_program` returns the `Image` and
    the programs for a program of layout.flash, by its name and type, and
    `describe` those of an entry."""
    flash, layout = resolved.memory["flash"], resolved.layout
    described = {name: describe_program(name, type) for name, type in layout.types.items()}
    start = max(place.end for place in layout.flash.values()) - flash.origin
    partitions = resolve(entries, start, flash.length, resolved.partition_align, describe)

    stored = {}
    for place, programs in [
        *((layout.flash[name], programs) for name, (_, programs) in described.items()),
        *((replace(flash, origin=flash.origin + p.offset, length=p.size), p.programs) for p in partitions),
    ]:
        for program, offset in programs.items():
            stored[program] = replace(place, origin=place.origin + offset, length=place.length - offset)
    for program in resolved.programs:
        if program not in stored:
            raise Error(f"program `{program}` is stored nowhere: it is in no partition and not in layout.flash")

    started = next((next(iter(p.programs)) for p in partitions if p.image.kind == APP_KIND and p.programs), None)
    return replace(resolved, partitions=partitions, images=described, stored=stored, app=started or resolved.app)


def custom_kinds(partitions):
    """The kinds of the types that are not the CLI's, by the type."""
    return {p.type: p.image.kind for p in partitions if p.image.kind >= FIRST_CUSTOM_KIND}


def table(partitions):
    """The table, as it is stored."""
    entries = b"".join(
        p.name.encode().ljust(NAME_SIZE, b"\0") + struct.pack("<IIB7x", p.offset, p.size, p.image.kind)
        for p in partitions)
    header = MAGIC + struct.pack("<II", len(partitions), 0)
    return header + struct.pack("<I", zlib.crc32(header + entries)) + entries


def check_params(partition, allowed=(), required=()):
    """That `partition`, an entry of devkit.ncl, has only `allowed` and
    `required` besides its place, and all that is `required`."""
    check_keys(f"partition `{partition['name']}`", partition, {*PLACE, *allowed, *required}, required)
