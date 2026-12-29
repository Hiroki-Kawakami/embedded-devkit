# ELF files, what a host.py says about the images that it makes, and the image
# that devkit_boot loads: a header (the `Header` of crates/lib/boot), then the
# segments of the ELF.
import struct
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from .error import Error

HEADER_SIZE = 256
MAGIC = b"DKIM"
MAX_SEGMENTS = 20
PT_LOAD = 1
SHT_SYMTAB = 2


@dataclass(frozen=True)
class Segment:
    address: int
    data: bytes

    @property
    def end(self):
        return self.address + len(self.data)


class Elf:
    """`segments` are the parts of the file to load, at their physical
    addresses; .bss is not among them."""

    def __init__(self, path):
        data = Path(path).read_bytes()
        if len(data) < 52 or data[:4] != b"\x7fELF" or data[4] != 1 or data[5] != 1:
            raise Error(f"{path}: not a 32-bit little-endian ELF")
        self.path = path
        self.data = data
        self.entry, phoff, self.shoff = struct.unpack_from("<III", data, 0x18)
        phentsize, phnum = struct.unpack_from("<HH", data, 0x2a)
        self.segments = []
        # Where each loaded part is in the program, as (virtual address,
        # segment, offset in it).
        self.loaded = []
        for i in range(phnum):
            kind, offset, vaddr, paddr, filesz = struct.unpack_from("<IIIII", data, phoff + i * phentsize)
            if kind == PT_LOAD and filesz:
                segment = Segment(paddr, data[offset:offset + filesz])
                self.segments.append(segment)
                self.loaded.append((vaddr, segment))
        self.segments.sort(key=lambda s: s.address)

    def symbol(self, name):
        """The address of the symbol `name`."""
        data = self.data
        shentsize, shnum = struct.unpack_from("<HH", data, 0x2e)
        for i in range(shnum):
            _, kind, _, _, offset, size, link, _, _, entsize = struct.unpack_from("<IIIIIIIIII", data, self.shoff + i * shentsize)
            if kind != SHT_SYMTAB:
                continue
            strings = struct.unpack_from("<IIIIII", data, self.shoff + link * shentsize)[4]
            for entry in range(offset, offset + size, entsize):
                name_offset, value = struct.unpack_from("<II", data, entry)
                end = data.index(b"\0", strings + name_offset)
                if data[strings + name_offset:end].decode() == name:
                    return value
        raise Error(f"{self.path}: no symbol `{name}`")

    def with_word(self, name, value):
        """The segments, with `value` as the initial value of the 32-bit
        variable `name`."""
        address = self.symbol(name)
        segments = []
        for segment in self.segments:
            vaddr = next(v for v, s in self.loaded if s is segment)
            if vaddr <= address and address + 4 <= vaddr + len(segment.data):
                at = address - vaddr
                segment = Segment(segment.address, segment.data[:at] + struct.pack("<I", value) + segment.data[at + 4:])
            segments.append(segment)
        if segments == self.segments:
            raise Error(f"{self.path}: `{name}` has no initial value in the file")
        return segments


@dataclass(frozen=True)
class Image:
    """What a `<type>_image` of a host.py returns, before anything is built."""
    # In the partition table. None for what is in layout.flash.
    kind: int | None = None
    # Returns the data once everything is built, from its place as a `Memory`.
    # Without it, or if it returns None, the partition is left alone.
    make: Callable | None = None


def boot_image(elf, flash, resolved):
    """The image of the application `elf`, to store at `flash`."""
    bootloader = resolved.layout.ram["bootloader"]
    if len(elf.segments) > MAX_SEGMENTS:
        raise Error(f"the application has {len(elf.segments)} segments; the image holds {MAX_SEGMENTS}")

    image, table = bytearray(HEADER_SIZE), []

    def place(segment, offset):
        if len(image) < offset:
            image.extend(bytes(offset - len(image)))
        image[offset:offset + len(segment.data)] = segment.data
        table.append((segment.address, offset, len(segment.data)))

    in_place, copied = [], []
    for segment in elf.segments:
        memory = next((m for m in resolved.memory.values()
                       if m.origin <= segment.address and segment.end <= m.end), None)
        where = f"segment {segment.address:#x}..{segment.end:#x}"
        if memory is None:
            raise Error(f"{where} is in no memory")
        if memory.xip:
            if segment.address < flash.origin + HEADER_SIZE or segment.end > flash.end:
                raise Error(f"{where} is outside the application's part of `{flash.name}`")
            in_place.append(segment)
        else:
            if segment.address < bootloader.end and bootloader.origin < segment.end:
                raise Error(f"{where} overlaps the bootloader ({bootloader.origin:#x}..{bootloader.end:#x}), "
                            "which is running while it loads the application")
            copied.append(segment)

    for segment in in_place:
        place(segment, segment.address - flash.origin)
    for segment in copied:
        place(segment, (len(image) + 3) & ~3)
    if len(image) > flash.length:
        raise Error(f"the image is {len(image):#x} bytes; `{flash.name}` has {flash.length:#x} for it")

    header = struct.pack("<4sIII", MAGIC, elf.entry, len(table), 0)
    header += b"".join(struct.pack("<III", *entry) for entry in table)
    image[:len(header)] = header
    return bytes(image)
