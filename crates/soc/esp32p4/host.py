# Flashing and running on the ESP32-P4, over its USB Serial/JTAG (esptool).
from devkit_cli.error import Error
from devkit_cli.host import espressif, flasher, resetter, runner
from devkit_cli.host.espressif import PORT_VARIABLE, write_release
from devkit_cli.host.loading import loaded
from devkit_cli.image import Elf

# Revisions before 3 differ, and need images of their own.
REVISIONS = {"v1": range(0, 200)}
# Until the bootloader makes the L2 cache smaller, it is the SRAM from here.
L2_CACHE_AFTER_RESET = 0x4ff80000


def chip(resolved):
    return espressif.Chip("esp32p4", id=18, revisions=REVISIONS[resolved.config["soc"]["revision"]])


def bootloader_image(scope, builder, partition):
    return espressif.bootloader_image(chip(scope.target), scope, builder, partition)


def check_loaded(build):
    """Fails if the boot ROM cannot load what it has to."""
    sram = build.resolved.memory["sram"]
    for segment in [s for program in loaded(build) for s in Elf(build.programs[program]).segments]:
        if sram.origin <= segment.address < sram.end and segment.end > L2_CACHE_AFTER_RESET:
            raise Error(f"segment {segment.address:#x}..{segment.end:#x} ends beyond {L2_CACHE_AFTER_RESET:#x}, "
                        "where the boot ROM cannot load it: the L2 cache is there until the bootloader runs")


@runner("usb", default=True, selects_by="path")
def run_usb(build, port):
    check_loaded(build)
    return espressif.run(build, chip(build.resolved), port)


@flasher("usb", selects_by="path")
def flash_usb(build, port):
    espressif.flash(build, chip(build.resolved), port)


@resetter("usb", selects_by="path", tool="esptool")
def reset_usb(build, port):
    espressif.reset(chip(build.resolved), port)
