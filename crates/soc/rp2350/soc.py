# Flashing and running on the RP2350, over SWD (OpenOCD) or USB (picotool).
import struct
from pathlib import Path

from devkit_cli.openocd import OpenOcd
from devkit_cli.soc import load_file

host = load_file(Path(__file__).parents[1] / "rp2" / "host.py", "devkit_soc_rp2_host")

# The block that makes the boot ROM copy the bootloader to SRAM and start it
# (RP2350 datasheet, chapter 5).
BLOCK_START = 0xffffded3
BLOCK_END = 0xab123579
# An executable for the Secure state of the Arm cores of the RP2350.
IMAGE_DEF = 0x10210142
VECTOR_TABLE = 0x00000203
LOAD_MAP = 0x06
LAST_ITEM = 0xff
PAYLOAD_OFFSET = 0x100


def words(*values):
    return struct.pack(f"<{len(values)}I", *values)


class Rp2350(host.Rp2Soc):
    openocd = OpenOcd("openocd-raspberrypi", "interface/cmsis-dap.cfg", "target/rp2350.cfg", speed=5000)
    CORE0 = "rp2350.cm0"
    WATCHDOG = 0x400d8000
    PSM_WDSEL = 0x40018008
    PSM_ALL_BUT_OSCILLATORS = 0x01fffff3
    WAIT_LOOP_STACK = 0x20082000

    def bootloader_image(self, elf):
        origin = self.resolved.bootloader_sram.origin
        payload = b""
        for segment in elf.segments:
            payload = payload.ljust(segment.address - origin, b"\0") + segment.data
        payload = payload.ljust(-(-len(payload) // 4) * 4, b"\0")

        head = words(BLOCK_START, IMAGE_DEF, VECTOR_TABLE, elf.symbol("__vector_table"))
        # One entry, whose storage address is relative to the item.
        load_map = words(LOAD_MAP | 4 << 8 | 1 << 24, PAYLOAD_OFFSET - len(head), origin, len(payload))
        items = (len(head) + len(load_map)) // 4 - 1
        # The link to the next block is 0: it is the only one.
        block = head + load_map + words(LAST_ITEM | items << 8, 0, BLOCK_END)
        return block.ljust(PAYLOAD_OFFSET, b"\0") + payload


SOC = Rp2350
