# Flashing and running on the ESP32-C6, over its USB Serial/JTAG (esptool).
from pathlib import Path

from devkit_cli.soc import load_file

host = load_file(Path(__file__).parents[2] / "driver" / "esp" / "host.py", "devkit_driver_esp_host")


class Esp32c6(host.EspSoc):
    CHIP = "esp32c6"
    CHIP_ID = 0x000d
    REVISIONS = range(0, 0x10000)


SOC = Esp32c6
