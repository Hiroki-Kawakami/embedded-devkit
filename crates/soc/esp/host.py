# Flashing and running on Espressif SoCs, over their USB Serial/JTAG with
# esptool: the base of their soc.py.
import hashlib
import os
import struct

from devkit_cli import process
from devkit_cli.error import Error
from devkit_cli.image import Elf
from devkit_cli.soc import Soc, flasher, runner

FLASH_MODE_DIO = 2
FLASH_FREQ_40M = 0
FLASH_SIZES = {0x100000: 0, 0x200000: 1, 0x400000: 2, 0x800000: 3, 0x1000000: 4}
ESPRESSIF_VID = 0x303a
# What the boot ROM loads at most.
MAX_SEGMENTS = 16


def esp_image(segments, entry, flash_size, chip_id, revisions):
    """The image format of the boot ROM, of `segments`, which all have to be in
    RAM, for chips of `revisions` (major * 100 + minor)."""
    if len(segments) > MAX_SEGMENTS:
        raise Error(f"the image has {len(segments)} segments; the boot ROM loads {MAX_SEGMENTS}")
    header = struct.pack("<BBBBI", 0xe9, len(segments), FLASH_MODE_DIO,
                         FLASH_SIZES[flash_size] << 4 | FLASH_FREQ_40M, entry)
    # WP pin unused, pin drive strengths, chip, revisions, hash appended.
    header += struct.pack("<B3sHBHH4sB", 0xee, bytes(3), chip_id, 0, revisions.start, revisions.stop - 1,
                          bytes(4), 1)
    image, checksum = bytearray(header), 0xef
    for segment in segments:
        data = segment.data.ljust((len(segment.data) + 3) & ~3, b"\0")
        image += struct.pack("<II", segment.address, len(data)) + data
        for byte in data:
            checksum ^= byte
    image += bytes(15 - len(image) % 16) + bytes([checksum])
    return bytes(image) + hashlib.sha256(image).digest()


# esptool's reset into the boot ROM through the USB Serial/JTAG, then DTR and
# RTS both set. After load-ram, esptool closes the port without resetting, and
# closing it with them clear resets the chip, losing what was loaded.
KEEP_RUNNING_CONFIG = """[esptool]
custom_reset_sequence = R0|D0|W0.1|D1|R0|W0.1|R1|D0|R1|W0.1|D0|R0|D1|R1
"""


class EspSoc(Soc):
    """Subclasses set `CHIP`, esptool's name of it, `CHIP_ID` of the image and
    the `REVISIONS` it runs on."""

    USB_ID = "303a:1001"

    def connection(self, port):
        return super().connection(port or os.environ.get("ESPTOOL_PORT"))

    def esptool(self, *args, env=None):
        port = ["--port", self.port] if self.port else ["--port-filter", f"vid={ESPRESSIF_VID:#x}"]
        process.run([process.tool("esptool"), "--chip", self.CHIP, *port, *args], env=env)

    @property
    def flash_size(self):
        size = self.resolved.memory["flash"].length
        if size not in FLASH_SIZES:
            raise Error(f"flash of {size:#x} bytes is not supported")
        return size

    def image(self, segments, entry):
        return esp_image(sorted(segments, key=lambda s: s.address), entry, self.flash_size, self.CHIP_ID,
                         self.REVISIONS)

    def bootloader_image(self, elf):
        return self.image(elf.segments, elf.entry)

    def check_loaded(self, app):
        """Fails if the boot ROM cannot load the segments of `app` itself."""

    def write_release(self, dir):
        """`flash.bin`, to write at 0. What is between the contents is erased."""
        image = bytearray(b"\xff" * max(c.offset + len(c.data) for c in self.contents))
        for content in self.contents:
            image[content.offset:content.offset + len(content.data)] = content.data
        (dir / "flash.bin").write_bytes(image)

    def write_flash(self, contents, *options):
        args = []
        for content in contents:
            args += [f"{content.offset:#x}", str(self.file(content))]
        self.esptool(*options, "write-flash", "--flash-mode", "keep", "--flash-freq", "keep", "--flash-size", "keep",
                     *args)

    @flasher("usb")
    def flash_usb(self, elf):
        self.write_flash(self.contents, "--after", "no-reset")

    @runner("usb", default=True)
    def run_usb(self, elf):
        if self.boot_mode != "lrun":
            self.write_flash(self.contents)
            return
        app = Elf(elf)
        self.check_loaded(app)
        self.write_flash(self.data_contents(), "--after", "no-reset")
        bootloader = Elf(self.bootloader)
        segments = bootloader.with_word("PRELOADED_ENTRY", app.entry) + app.segments
        path = self.image_dir / "ram.bin"
        path.write_bytes(self.image(segments, bootloader.entry))
        config = self.image_dir / "esptool.cfg"
        config.write_text(KEEP_RUNNING_CONFIG)
        self.esptool("--no-stub", "load-ram", str(path), env={"ESPTOOL_CFGFILE": str(config)})
