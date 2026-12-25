# Flashing and running on Espressif SoCs, over their USB Serial/JTAG with
# esptool.
import hashlib
import struct
from dataclasses import dataclass

from .. import process
from ..error import Error
from ..image import Elf

USB_ID = "303a:1001"
PORT_VARIABLE = "ESPTOOL_PORT"

FLASH_MODE_DIO = 2
FLASH_FREQ_40M = 0
FLASH_SIZES = {0x100000: 0, 0x200000: 1, 0x400000: 2, 0x800000: 3, 0x1000000: 4}
ESPRESSIF_VID = 0x303a
# What the boot ROM loads at most.
MAX_SEGMENTS = 16

# esptool's reset into the boot ROM through the USB Serial/JTAG, then DTR and
# RTS both set. After load-ram, esptool closes the port without resetting, and
# closing it with them clear resets the chip, losing what was loaded.
KEEP_RUNNING_CONFIG = """[esptool]
custom_reset_sequence = R0|D0|W0.1|D1|R0|W0.1|R1|D0|R1|W0.1|D0|R0|D1|R1
"""


@dataclass(frozen=True)
class Chip:
    # esptool's name of it.
    name: str
    # In the image.
    id: int
    # Those that the image runs on (major * 100 + minor).
    revisions: range


def image(chip, resolved, segments, entry):
    """The image format of the boot ROM, of `segments`, which all have to be in
    RAM."""
    flash_size = resolved.memory["flash"].length
    if flash_size not in FLASH_SIZES:
        raise Error(f"flash of {flash_size:#x} bytes is not supported")
    if len(segments) > MAX_SEGMENTS:
        raise Error(f"the image has {len(segments)} segments; the boot ROM loads {MAX_SEGMENTS}")
    header = struct.pack("<BBBBI", 0xe9, len(segments), FLASH_MODE_DIO,
                         FLASH_SIZES[flash_size] << 4 | FLASH_FREQ_40M, entry)
    # WP pin unused, pin drive strengths, chip, revisions, hash appended.
    header += struct.pack("<B3sHBHH4sB", 0xee, bytes(3), chip.id, 0, chip.revisions.start, chip.revisions.stop - 1,
                          bytes(4), 1)
    made, checksum = bytearray(header), 0xef
    for segment in sorted(segments, key=lambda s: s.address):
        data = segment.data.ljust((len(segment.data) + 3) & ~3, b"\0")
        made += struct.pack("<II", segment.address, len(data)) + data
        for byte in data:
            checksum ^= byte
    made += bytes(15 - len(made) % 16) + bytes([checksum])
    return bytes(made) + hashlib.sha256(made).digest()


def bootloader_image(chip, resolved, elf):
    return image(chip, resolved, elf.segments, elf.entry)


def write_release(build):
    """`flash.bin`, to write at 0. What is between the contents is erased."""
    flash = bytearray(b"\xff" * max(c.offset + len(c.data) for c in build.contents))
    for content in build.contents:
        flash[content.offset:content.offset + len(content.data)] = content.data
    (build.dir / "flash.bin").write_bytes(flash)


def esptool(chip, port, *args, env=None):
    port = ["--port", port] if port else ["--port-filter", f"vid={ESPRESSIF_VID:#x}"]
    process.run([process.tool("esptool"), "--chip", chip.name, *port, *args], env=env)


def write_flash(build, chip, port, contents, *options):
    args = []
    for content in contents:
        args += [f"{content.offset:#x}", str(build.file(content))]
    esptool(chip, port, *options, "write-flash", "--flash-mode", "keep", "--flash-freq", "keep", "--flash-size", "keep",
            *args)


def flash(build, chip, port):
    write_flash(build, chip, port, build.contents, "--after", "no-reset")


def run(build, chip, port):
    if build.boot_mode != "lrun":
        write_flash(build, chip, port, build.contents)
        return
    app = Elf(build.elf)
    write_flash(build, chip, port, build.data, "--after", "no-reset")
    bootloader = Elf(build.bootloader)
    segments = bootloader.with_word("PRELOADED_ENTRY", app.entry) + app.segments
    path = build.dir / "ram.bin"
    path.write_bytes(image(chip, build.resolved, segments, bootloader.entry))
    config = build.dir / "esptool.cfg"
    config.write_text(KEEP_RUNNING_CONFIG)
    esptool(chip, port, "--no-stub", "load-ram", str(path), env={"ESPTOOL_CFGFILE": str(config)})
