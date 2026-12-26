# Flashing and running on the ESP32-P4, over its USB Serial/JTAG (esptool).
from devkit_cli.error import Error
from devkit_cli.host import espressif, flasher, runner
from devkit_cli.host.espressif import PORT_VARIABLE, write_release
from devkit_cli.image import Elf

# Revisions before 3 differ, and need images of their own.
REVISIONS = {"v1": range(0, 200)}
# Until the bootloader makes the L2 cache smaller, it is the SRAM from here.
L2_CACHE_AFTER_RESET = 0x4ff80000


def chip(resolved):
    return espressif.Chip("esp32p4", id=18, revisions=REVISIONS[resolved.config["soc"]["revision"]])


def bootloader_image(resolved, elf):
    return espressif.bootloader_image(chip(resolved), resolved, elf)


def check_loaded(build):
    """Fails if the boot ROM cannot load the application itself."""
    sram = build.resolved.memory["sram"]
    for segment in Elf(build.elf).segments:
        if sram.origin <= segment.address < sram.end and segment.end > L2_CACHE_AFTER_RESET:
            raise Error(f"segment {segment.address:#x}..{segment.end:#x} ends beyond {L2_CACHE_AFTER_RESET:#x}, "
                        "where the boot ROM cannot load it: the L2 cache is there until the bootloader runs")


@runner("usb", default=True, selects_by="path")
def run_usb(build, port):
    if build.boot_mode == "lrun":
        check_loaded(build)
    return espressif.run(build, chip(build.resolved), port)


@flasher("usb", selects_by="path")
def flash_usb(build, port):
    espressif.flash(build, chip(build.resolved), port)
