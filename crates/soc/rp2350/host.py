# Flashing and running on the RP2350, over SWD (OpenOCD) or USB (picotool).
import struct

from devkit_cli.host import Image, flasher, resetter, rp2, runner
from devkit_cli.openocd import OpenOcd

BOOT_ROM_USB_ID = rp2.RP2350_BOOTSEL_USB_ID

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
PARKED_ARM = rp2.WAIT_LOOP + 8
PARKED_RISCV = rp2.WAIT_LOOP + 12

WATCHDOG = 0x400d8000
TICKS_WATCHDOG_CTRL = 0x40108030
TICKS_WATCHDOG_CYCLES = 0x40108034
WATCHDOG_LOAD = 0x04
# Also clears the bits that pause it while a core is halted.
WATCHDOG_CTRL_ENABLE = 0x40000000
# In cycles of clk_ref: a few milliseconds.
WATCHDOG_DELAY = 0x10000

# Both kinds of cores, as the chip runs either.
OPENOCD = OpenOcd("openocd-raspberrypi", "target/rp2350.cfg", variables={"USE_CORE": "{cm0 cm1 rv0 rv1}"})
# Through the hart, a write that resets the chip leaves the debug module busy
# for good.
SELECT_CORE0 = (f"if {{[target_present {CORE0['armv8m']}]}} {{targets {CORE0['armv8m']}}} "
                f"else {{targets {CORE0['rv32imac']}; {CORE0['rv32imac']} riscv set_mem_access sysbus}}",)
# A write that the reset interrupts leaves the access port of the Cortex-M33s
# waiting for good once the Hazard3s run, so the write finishes before the
# reset. OpenOCD writes back the registers it used on a halted Hazard3 when it
# resumes it, which after the reset would be into the new program, so it resumes
# the core in a loop first.
TRIGGER_WATCHDOG = (
    f"mwh {PARKED_ARM:#x} {rp2.WAIT_LOOP_CODE:#x}",
    f"mww {PARKED_RISCV:#x} {RISCV_WAIT_LOOP_CODE:#x}",
    f'if {{[[target current] cget -type] eq "riscv"}} {{reg pc {PARKED_RISCV:#x}}} '
    f"else {{reg pc {PARKED_ARM:#x}}}",
    "resume",
    f"mww {TICKS_WATCHDOG_CYCLES:#x} 1",
    f"mww {TICKS_WATCHDOG_CTRL:#x} 1",
    f"mww {WATCHDOG + WATCHDOG_LOAD:#x} {WATCHDOG_DELAY:#x}",
    f"mww {WATCHDOG:#x} {WATCHDOG_CTRL_ENABLE:#x}",
)
# The reset stops the access ports of the Cortex-M33s from incrementing the
# address. OpenOCD relies on it, and reads and writes one address over and over,
# until it examines the cores again.
EXAMINE_AGAIN = {"armv8m": ("rp2350.cm0 arp_examine", "rp2350.cm1 arp_examine"), "rv32imac": ()}


def chip(build):
    arch = build.resolved.arch_name
    other = next(core for a, core in CORE0.items() if a != arch)
    riscv = {
        "wait_loop": f"mww {rp2.WAIT_LOOP:#x} {RISCV_WAIT_LOOP_CODE:#x}",
        "wait_loop_entry": rp2.WAIT_LOOP,
    }
    return rp2.Chip(
        bootsel_usb_id=BOOT_ROM_USB_ID,
        openocd=OPENOCD,
        core0=CORE0[arch],
        watchdog=WATCHDOG,
        psm_wdsel=0x40018008,
        psm_all_but_oscillators=0x01fffff3,
        wait_loop_stack=0x20082000,
        select_core0=SELECT_CORE0,
        before_reset=(f"mww {OTP_ARCHSEL:#x} {ARCHSEL[arch]:#x}",),
        trigger_watchdog=TRIGGER_WATCHDOG,
        # The flash driver follows the cores that become available only while
        # OpenOCD polls, which it does not during the reset.
        after_reset=(f"rp2xxx _switch_target {other} {CORE0[arch]}", *EXAMINE_AGAIN[arch]),
        **(riscv if arch == "rv32imac" else {}),
    )


def words(*values):
    return struct.pack(f"<{len(values)}I", *values)


def bootloader_image(scope, builder, partition):
    elf = builder.program(partition["program"])
    return Image(make=lambda place: boot_rom_image(scope.target, elf.read()))


def boot_rom_image(resolved, elf):
    arch, origin = resolved.arch_name, resolved.layout.ram["bootloader"].origin
    payload = b""
    for segment in elf.segments:
        payload = payload.ljust(segment.address - origin, b"\0") + segment.data
    payload = payload.ljust(-(-len(payload) // 4) * 4, b"\0")

    if arch == "rv32imac":
        start = words(ENTRY_POINT, elf.entry, elf.symbol("_stack_start"))
    else:
        start = words(VECTOR_TABLE, elf.symbol("__vector_table"))
    head = words(BLOCK_START, IMAGE_DEF[arch]) + start
    # One entry, whose storage address is relative to the item.
    load_map = words(LOAD_MAP | 4 << 8 | 1 << 24, PAYLOAD_OFFSET - len(head), origin, len(payload))
    items = (len(head) + len(load_map)) // 4 - 1
    # The link to the next block is 0: it is the only one.
    block = head + load_map + words(LAST_ITEM | items << 8, 0, BLOCK_END)
    return block.ljust(PAYLOAD_OFFSET, b"\0") + payload


def write_release(build):
    rp2.write_release(build, UF2_FAMILY[build.resolved.arch_name])


@runner("usb", default=True, selects_by="serial")
def run_usb(build, serial):
    return rp2.run_usb(build, chip(build), serial)


@flasher("usb", selects_by="serial")
def flash_usb(build, serial):
    rp2.flash_usb(build, chip(build), serial)


@runner("swd", selects_by="debugger")
def run_swd(build, debugger):
    return rp2.run_swd(build, chip(build), debugger)


@flasher("swd", selects_by="debugger")
def flash_swd(build, debugger):
    rp2.flash_swd(build, chip(build), debugger)


@resetter("swd", selects_by="debugger", tool="OpenOCD")
def reset_swd(build, debugger):
    rp2.reset_swd(chip(build), debugger)
