# Flashing and running on the RP2040, over SWD (OpenOCD) or USB (picotool).
import struct

from devkit_cli.error import Error
from devkit_cli.host import Image, flasher, resetter, rp2, runner
from devkit_cli.openocd import OpenOcd

BOOT_ROM_USB_ID = rp2.RP2040_BOOTSEL_USB_ID
UF2_FAMILY = 0xe48bff56
WATCHDOG = 0x40058000

CHIP = rp2.Chip(
    bootsel_usb_id=BOOT_ROM_USB_ID,
    openocd=OpenOcd("openocd-raspberrypi", "target/rp2040.cfg"),
    core0="rp2040.core0",
    watchdog=WATCHDOG,
    psm_wdsel=0x40010008,
    psm_all_but_oscillators=0x1fffc,
    wait_loop_stack=0x20042000,
    trigger_watchdog=rp2.trigger_at_once(WATCHDOG),
)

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


def bootloader_image(scope, builder, partition):
    elf = builder.program(partition["program"])
    return Image(make=lambda place: boot_rom_image(scope.target, elf.read()))


def boot_rom_image(resolved, elf):
    boot2 = [s for s in elf.segments if s.address == BOOT2_ADDRESS]
    program = [s for s in elf.segments if s.address != BOOT2_ADDRESS]
    if len(boot2) != 1 or len(boot2[0].data) > BOOT2_SIZE - 4:
        raise Error("the bootloader has no boot2, or one that is too large")
    image = boot2[0].data.ljust(BOOT2_SIZE - 4, b"\0")
    image += struct.pack("<I", crc32(image))

    origin = resolved.layout.ram["bootloader"].origin
    for segment in program:
        image = image.ljust(BOOT2_SIZE + segment.address - origin, b"\0") + segment.data
    return image


def write_release(build):
    rp2.write_release(build, UF2_FAMILY)


@runner("usb", default=True, selects_by="serial")
def run_usb(build, serial):
    return rp2.run_usb(build, CHIP, serial)


@flasher("usb", selects_by="serial")
def flash_usb(build, serial):
    rp2.flash_usb(build, CHIP, serial)


@runner("swd", selects_by="debugger")
def run_swd(build, debugger):
    return rp2.run_swd(build, CHIP, debugger)


@flasher("swd", selects_by="debugger")
def flash_swd(build, debugger):
    rp2.flash_swd(build, CHIP, debugger)


@resetter("swd", selects_by="debugger", tool="OpenOCD")
def reset_swd(build, debugger):
    rp2.reset_swd(CHIP, debugger)
