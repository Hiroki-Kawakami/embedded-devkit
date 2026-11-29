# ELF files, and the application image the bootloader starts: a header (the
# `Header` of crates/boot), then the segments of the ELF.
import struct
from dataclasses import dataclass
from pathlib import Path

from .error import Error

HEADER_SIZE = 256
MAGIC = b"DKIM"
MAX_SEGMENTS = 20
PT_LOAD = 1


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
        self.entry, phoff = struct.unpack_from("<II", data, 0x18)
        phentsize, phnum = struct.unpack_from("<HH", data, 0x2a)
        self.segments = []
        for i in range(phnum):
            kind, offset, _, paddr, filesz = struct.unpack_from("<IIIII", data, phoff + i * phentsize)
            if kind == PT_LOAD and filesz:
                self.segments.append(Segment(paddr, data[offset:offset + filesz]))
        self.segments.sort(key=lambda s: s.address)


def app_image(elf, resolved):
    """The image of the application `elf`, to store at `resolved.app_flash`."""
    flash, bootloader = resolved.app_flash, resolved.bootloader_sram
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
