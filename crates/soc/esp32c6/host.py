# Flashing and running on the ESP32-C6, over its USB Serial/JTAG (esptool).
from devkit_cli.host import espressif, flasher, runner
from devkit_cli.host.espressif import PORT_VARIABLE, USB_ID, write_release

CHIP = espressif.Chip("esp32c6", id=0x000d, revisions=range(0, 0x10000))


def bootloader_image(resolved, elf):
    return espressif.bootloader_image(CHIP, resolved, elf)


@runner("usb", default=True)
def run_usb(build, port):
    espressif.run(build, CHIP, port)


@flasher("usb")
def flash_usb(build, port):
    espressif.flash(build, CHIP, port)
