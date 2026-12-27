# Flashing and running on Espressif SoCs, over their USB Serial/JTAG with
# esptool.
import hashlib
import struct
from dataclasses import dataclass

from .. import process
from ..error import Error
from ..image import Elf, Image
from ..terminal import task
from .loading import BOOTLOADER, loaded, not_loaded

PORT_VARIABLE = "ESPTOOL_PORT"

FLASH_MODE_DIO = 2
FLASH_FREQ_40M = 0
FLASH_SIZES = {0x100000: 0, 0x200000: 1, 0x400000: 2, 0x800000: 3, 0x1000000: 4}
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


def boot_rom_image(chip, resolved, segments, entry):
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


def bootloader_image(chip, scope, builder, partition):
    program = builder.program(partition["program"])

    def make(place):
        elf = program.read()
        return boot_rom_image(chip, scope.target, elf.segments, elf.entry)
    return Image(make=make)


def write_release(build):
    """`flash.bin`, to write at 0. What is between the contents is erased."""
    flash = bytearray(b"\xff" * max(c.offset + len(c.data) for c in build.contents))
    for content in build.contents:
        flash[content.offset:content.offset + len(content.data)] = content.data
    (build.dir / "flash.bin").write_bytes(flash)


def esptool(chip, port, *args, env=None, shows_progress=True):
    process.run([process.tool("esptool"), "--chip", chip.name, "--port", port, *args], env=env,
                shows_progress=shows_progress)


def write_flash(build, chip, port, contents, *options):
    args = []
    for content in contents:
        args += [f"{content.offset:#x}", str(build.file(content))]
    with task("Writing", "Wrote", "the flash over USB", shows_progress=True):
        esptool(chip, port, *options, "write-flash", "--flash-mode", "keep", "--flash-freq", "keep", "--flash-size",
                "keep", *args)


def flash(build, chip, port):
    write_flash(build, chip, port, build.contents, "--after", "no-reset")


def reset(chip, port):
    # Any command of esptool resets the chip at its end.
    esptool(chip, port, "chip-id", shows_progress=False)


def run(build, chip, port):
    programs = loaded(build)
    if not programs:
        flash(build, chip, port)
        yield
        with task("Starting", "Started", "the program"):
            reset(chip, port)
        return
    write_flash(build, chip, port, not_loaded(build, programs), "--after", "no-reset")
    bootloader = Elf(build.programs[BOOTLOADER])
    segments = bootloader.with_word("PRELOADED_ENTRY", Elf(build.elf).entry)
    for program in programs:
        if program != BOOTLOADER:
            segments += Elf(build.programs[program]).segments
    path = build.dir / "ram.bin"
    path.write_bytes(boot_rom_image(chip, build.resolved, segments, bootloader.entry))
    config = build.dir / "esptool.cfg"
    config.write_text(KEEP_RUNNING_CONFIG)
    yield
    with task("Loading", "Loaded", "the program into RAM", shows_progress=True):
        esptool(chip, port, "--no-stub", "load-ram", str(path), env={"ESPTOOL_CFGFILE": str(config)})
