# Flashing and running on the ESP32-P4, over its USB Serial/JTAG (esptool).
from pathlib import Path

from devkit_cli.error import Error
from devkit_cli.soc import load_file

host = load_file(Path(__file__).parents[1] / "esp" / "host.py", "devkit_soc_esp_host")

# Revisions before 3 differ, and need images of their own.
REVISIONS = {"v1": range(0, 200)}
# Until the bootloader makes the L2 cache smaller, it is the SRAM from here.
L2_CACHE_AFTER_RESET = 0x4ff80000


class Esp32p4(host.EspSoc):
    CHIP = "esp32p4"
    CHIP_ID = 18

    @property
    def REVISIONS(self):
        return REVISIONS[self.resolved.config["soc_esp32p4"]["revision"]]

    def check_loaded(self, app):
        sram = self.resolved.memory["sram"]
        for segment in app.segments:
            if sram.origin <= segment.address < sram.end and segment.end > L2_CACHE_AFTER_RESET:
                raise Error(f"segment {segment.address:#x}..{segment.end:#x} ends beyond {L2_CACHE_AFTER_RESET:#x}, "
                            "where the boot ROM cannot load it: the L2 cache is there until the bootloader runs")


SOC = Esp32p4
