# Flashing and running on the ESP32-C6, over its USB Serial/JTAG (esptool).
import hashlib
import struct

from devkit_cli import process
from devkit_cli.error import Error
from devkit_cli.image import Elf, app_image
from devkit_cli.soc import Soc, flasher, runner

CHIP_ID = 0x000d
FLASH_MODE_DIO = 2
FLASH_FREQ_40M = 0
FLASH_SIZES = {0x100000: 0, 0x200000: 1, 0x400000: 2, 0x800000: 3, 0x1000000: 4}
ESPRESSIF_VID = 0x303a


def esp_image(elf, flash_size):
    """The image format of the boot ROM, of the segments of `elf`, which all
    have to be in RAM."""
    segments = elf.segments
    header = struct.pack("<BBBBI", 0xe9, len(segments), FLASH_MODE_DIO,
                         FLASH_SIZES[flash_size] << 4 | FLASH_FREQ_40M, elf.entry)
    # WP pin unused, pin drive strengths, chip, revisions from 0.0 on, hash appended.
    header += struct.pack("<B3sHBHH4sB", 0xee, bytes(3), CHIP_ID, 0, 0, 0xffff, bytes(4), 1)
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


def esptool(*args, env=None):
    process.run(["esptool", "--chip", "esp32c6", "--port-filter", f"vid={ESPRESSIF_VID:#x}", *args], env=env)


class Esp32c6(Soc):
    @property
    def flash_size(self):
        size = self.resolved.memory["flash"].length
        if size not in FLASH_SIZES:
            raise Error(f"flash of {size:#x} bytes is not supported")
        return size

    def bootloader_image(self, elf):
        return esp_image(elf, self.flash_size)

    def flash_args(self, elf):
        """`write-flash` arguments for what has to be in flash, as offsets in it."""
        origin = self.resolved.memory["flash"].origin
        args = []
        for address, path in self.write_files(elf):
            args += [f"{address - origin:#x}", str(path)]
        return args

    @flasher("usb")
    def flash_usb(self, elf):
        esptool("--after", "no-reset", "write-flash", "--flash-mode", "keep", "--flash-freq", "keep",
                "--flash-size", "keep", *self.flash_args(elf))

    @runner("usb", default=True)
    def run_usb(self, elf):
        if self.boot_mode == "lrun":
            # Checked as an image for the bootloader, which has the same limits.
            app_image(Elf(elf), self.resolved)
            dir = self.settings.image_dir
            dir.mkdir(parents=True, exist_ok=True)
            path = dir / "app-ram.bin"
            path.write_bytes(esp_image(Elf(elf), self.flash_size))
            config = dir / "esptool.cfg"
            config.write_text(KEEP_RUNNING_CONFIG)
            esptool("--no-stub", "load-ram", str(path), env={"ESPTOOL_CFGFILE": str(config)})
        else:
            esptool("write-flash", "--flash-mode", "keep", "--flash-freq", "keep", "--flash-size", "keep",
                    *self.flash_args(elf))


SOC = Esp32c6
