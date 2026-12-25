# Flashing and running on the RP2040, over SWD (OpenOCD) or USB (picotool).
import struct
from pathlib import Path

from devkit_cli.error import Error
from devkit_cli.openocd import OpenOcd
from devkit_cli.soc import load_file

host = load_file(Path(__file__).parents[1] / "rp2" / "host.py", "devkit_soc_rp2_host")

# The boot ROM loads the first 256 bytes of the flash here: boot2 and its CRC.
BOOT2_ADDRESS = 0x20041f00
BOOT2_SIZE = 256


def crc32(data):
    """The boot ROM's checksum of boot2: CRC-32/MPEG-2, unlike zlib's neither
    bit-reversed nor inverted."""
    crc = 0xffffffff
    for byte in data:
        crc ^= byte << 24
        for _ in range(8):
            crc = (crc << 1 ^ (0x04c11db7 if crc & 0x80000000 else 0)) & 0xffffffff
    return crc


class Rp2040(host.Rp2Soc):
    openocd = OpenOcd("openocd-raspberrypi", "interface/cmsis-dap.cfg", "target/rp2040.cfg", speed=5000)
    USB_ID = "2e8a:000a"
    UF2_FAMILY = 0xe48bff56
    CORE0 = "rp2040.core0"
    WATCHDOG = 0x40058000
    PSM_WDSEL = 0x40010008
    PSM_ALL_BUT_OSCILLATORS = 0x1fffc
    WAIT_LOOP_STACK = 0x20042000

    def bootloader_image(self, elf):
        boot2 = [s for s in elf.segments if s.address == BOOT2_ADDRESS]
        program = [s for s in elf.segments if s.address != BOOT2_ADDRESS]
        if len(boot2) != 1 or len(boot2[0].data) > BOOT2_SIZE - 4:
            raise Error("the bootloader has no boot2, or one that is too large")
        image = boot2[0].data.ljust(BOOT2_SIZE - 4, b"\0")
        image += struct.pack("<I", crc32(image))

        origin = self.resolved.bootloader_sram.origin
        for segment in program:
            image = image.ljust(BOOT2_SIZE + segment.address - origin, b"\0") + segment.data
        return image


SOC = Rp2040
