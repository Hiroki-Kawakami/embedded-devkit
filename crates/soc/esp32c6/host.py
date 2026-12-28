# Flashing and running on the ESP32-C6, over its USB Serial/JTAG (esptool).
from devkit_cli.host import espressif, flasher, resetter, runner
from devkit_cli.host.espressif import PORT_VARIABLE, write_release

CHIP = espressif.Chip("esp32c6", id=0x000d, revisions=range(0, 0x10000))


def bootloader_image(scope, builder, partition):
    return espressif.bootloader_image(CHIP, scope, builder, partition)


@runner("usb", default=True, selects_by="path")
def run_usb(build, port):
    return espressif.run(build, CHIP, port)


@flasher("usb", selects_by="path")
def flash_usb(build, port):
    espressif.flash(build, CHIP, port)


@resetter("usb", selects_by="path", tool="esptool")
def reset_usb(build, port):
    espressif.reset(CHIP, port)
