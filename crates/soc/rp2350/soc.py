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
# An executable for the Secure state of the Arm cores of the RP2350, or for its
# RISC-V cores.
IMAGE_DEF = {"armv8m": 0x10210142, "rv32imac": 0x11010142}
VECTOR_TABLE = 0x00000203
ENTRY_POINT = 0x00000344
LOAD_MAP = 0x06
LAST_ITEM = 0xff
PAYLOAD_OFFSET = 0x100

# Which cores the next reset starts, Arm or RISC-V, for each.
OTP_ARCHSEL = 0x40120158
ARCHSEL = {"armv8m": 0b00, "rv32imac": 0b11}
CORE0 = {"armv8m": "rp2350.cm0", "rv32imac": "rp2350.rv0"}
UF2_FAMILY = {"armv8m": 0xe48bff59, "rv32imac": 0xe48bff5a}
# `j .`
RISCV_WAIT_LOOP_CODE = 0x0000006f
# Where the core that runs before the reset waits for it, apart from the wait
# loop that the reset starts, for each kind of cores.
PARKED_ARM = host.WAIT_LOOP + 8
PARKED_RISCV = host.WAIT_LOOP + 12

TICKS_WATCHDOG_CTRL = 0x40108030
TICKS_WATCHDOG_CYCLES = 0x40108034
WATCHDOG_LOAD = 0x04
# Also clears the bits that pause it while a core is halted.
WATCHDOG_CTRL_ENABLE = 0x40000000
# In cycles of clk_ref: a few milliseconds.
WATCHDOG_DELAY = 0x10000


def words(*values):
    return struct.pack(f"<{len(values)}I", *values)


class Rp2350(host.Rp2Soc):
    # Both kinds of cores, as the chip runs either.
    openocd = OpenOcd("openocd-raspberrypi", "interface/cmsis-dap.cfg", "target/rp2350.cfg", speed=5000,
                      variables={"USE_CORE": "{cm0 cm1 rv0 rv1}"})
    USB_ID = "2e8a:0009"
    WATCHDOG = 0x400d8000
    PSM_WDSEL = 0x40018008
    PSM_ALL_BUT_OSCILLATORS = 0x01fffff3
    WAIT_LOOP_STACK = 0x20082000

    @property
    def arch(self):
        return self.resolved.arch_name

    @property
    def CORE0(self):
        return CORE0[self.arch]

    @property
    def UF2_FAMILY(self):
        return UF2_FAMILY[self.arch]

    def select_core0(self):
        # Through the hart, a write that resets the chip leaves the debug
        # module busy for good.
        arm, riscv = CORE0["armv8m"], CORE0["rv32imac"]
        return [f"if {{[target_present {arm}]}} {{targets {arm}}} "
                f"else {{targets {riscv}; {riscv} riscv set_mem_access sysbus}}"]

    def trigger_watchdog(self):
        # A write that the reset interrupts leaves the access port of the
        # Cortex-M33s waiting for good once the Hazard3s run, so the write
        # finishes before the reset. OpenOCD writes back the registers it used
        # on a halted Hazard3 when it resumes it, which after the reset would
        # be into the new program, so it resumes the core in a loop first.
        return [
            f"mwh {PARKED_ARM:#x} {host.WAIT_LOOP_CODE:#x}",
            f"mww {PARKED_RISCV:#x} {RISCV_WAIT_LOOP_CODE:#x}",
            f'if {{[[target current] cget -type] eq "riscv"}} {{reg pc {PARKED_RISCV:#x}}} '
            f"else {{reg pc {PARKED_ARM:#x}}}",
            "resume",
            f"mww {TICKS_WATCHDOG_CYCLES:#x} 1",
            f"mww {TICKS_WATCHDOG_CTRL:#x} 1",
            f"mww {self.WATCHDOG + WATCHDOG_LOAD:#x} {WATCHDOG_DELAY:#x}",
            f"mww {self.WATCHDOG:#x} {WATCHDOG_CTRL_ENABLE:#x}",
        ]

    def after_reset(self):
        # The flash driver follows the cores that become available only while
        # OpenOCD polls, which it does not during the reset.
        other = next(core for arch, core in CORE0.items() if arch != self.arch)
        return [f"rp2xxx _switch_target {other} {self.CORE0}"]

    def before_reset(self):
        return [f"mww {OTP_ARCHSEL:#x} {ARCHSEL[self.arch]:#x}"]

    def wait_loop(self):
        if self.arch == "rv32imac":
            return f"mww {host.WAIT_LOOP:#x} {RISCV_WAIT_LOOP_CODE:#x}", host.WAIT_LOOP
        return super().wait_loop()

    def bootloader_image(self, elf):
        origin = self.resolved.bootloader_sram.origin
        payload = b""
        for segment in elf.segments:
            payload = payload.ljust(segment.address - origin, b"\0") + segment.data
        payload = payload.ljust(-(-len(payload) // 4) * 4, b"\0")

        if self.arch == "rv32imac":
            start = words(ENTRY_POINT, elf.entry, elf.symbol("_stack_start"))
        else:
            start = words(VECTOR_TABLE, elf.symbol("__vector_table"))
        head = words(BLOCK_START, IMAGE_DEF[self.arch]) + start
        # One entry, whose storage address is relative to the item.
        load_map = words(LOAD_MAP | 4 << 8 | 1 << 24, PAYLOAD_OFFSET - len(head), origin, len(payload))
        items = (len(head) + len(load_map)) // 4 - 1
        # The link to the next block is 0: it is the only one.
        block = head + load_map + words(LAST_ITEM | items << 8, 0, BLOCK_END)
        return block.ljust(PAYLOAD_OFFSET, b"\0") + payload


SOC = Rp2350
