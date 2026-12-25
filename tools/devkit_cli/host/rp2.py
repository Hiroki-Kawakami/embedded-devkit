# Flashing and running on Raspberry Pi's SoCs, over SWD (OpenOCD) or USB
# (picotool).
import struct
from dataclasses import dataclass

from .. import process
from ..error import Error
from ..image import Elf
from ..openocd import OpenOcd

UF2_MAGIC = 0x0a324655, 0x9e5d5157
UF2_MAGIC_END = 0x0ab16f30
UF2_FAMILY_ID_PRESENT = 0x2000
UF2_PAYLOAD = 256
SECTOR = 0x1000

# What OpenOCD's driver erases at once.
ERASE_BLOCK = 0x10000

WATCHDOG_CTRL_TRIGGER = 0x80000000
WATCHDOG_SCRATCH4 = 0x1c
# In scratch 4, makes the boot ROM start the program that scratch 5 to 7 name
# instead of the flash.
WATCHDOG_BOOT_MAGIC = 0xb007c0d3

WAIT_LOOP = 0x20000000
# `b .`, in Thumb.
WAIT_LOOP_CODE = 0xe7fe


def uf2(contents, origin, family):
    """A UF2 file that writes `contents` to the flash at `origin`, and leaves
    the sectors that have none of them alone."""
    # Whole sectors, as the RP2040's boot ROM may leave others wrong (erratum
    # RP2040-E14).
    sectors = {}
    for content in contents:
        at, end = content.offset, content.offset + len(content.data)
        while at < end:
            sector, start = divmod(at, SECTOR)
            part = content.data[at - content.offset:][:SECTOR - start]
            sectors.setdefault(sector, bytearray(b"\xff" * SECTOR))[start:start + len(part)] = part
            at += len(part)
    pages = [(origin + sector * SECTOR + at, data[at:at + UF2_PAYLOAD])
             for sector, data in sorted(sectors.items()) for at in range(0, SECTOR, UF2_PAYLOAD)]
    return b"".join(struct.pack("<8I476sI", *UF2_MAGIC, UF2_FAMILY_ID_PRESENT, address, UF2_PAYLOAD, i, len(pages),
                                family, bytes(page), UF2_MAGIC_END) for i, (address, page) in enumerate(pages))


@dataclass(frozen=True)
class Chip:
    """The commands are OpenOCD's."""
    openocd: OpenOcd
    # OpenOCD's name of core 0.
    core0: str
    watchdog: int
    # The register that selects what the watchdog resets, and its bits for all
    # but the oscillators.
    psm_wdsel: int
    psm_all_but_oscillators: int
    # The top of the stack of the wait loop.
    wait_loop_stack: int
    # Makes the watchdog reset the chip.
    trigger_watchdog: tuple
    # Makes core 0 the current target, as the chip runs it now.
    select_core0: tuple = ()
    # Makes the next reset start the cores the target is for.
    before_reset: tuple = ()
    # Makes OpenOCD use the cores that the reset started.
    after_reset: tuple = ()
    # Writes a loop to `WAIT_LOOP`, and the address to start it at.
    wait_loop: str = f"mwh {WAIT_LOOP:#x} {WAIT_LOOP_CODE:#x}"
    wait_loop_entry: int = WAIT_LOOP | 1


def write_release(build, family):
    """`flash.uf2`, to copy to the drive of a board in BOOTSEL mode."""
    (build.dir / "flash.uf2").write_bytes(uf2(build.contents, build.resolved.memory["flash"].origin, family))


def trigger_at_once(watchdog):
    """For `trigger_watchdog`."""
    return (
        # The reset interrupts this write, so it fails even when it works.
        "echo {Resetting the chip; a failed memory write is expected}",
        f"catch {{mww {watchdog:#x} {WATCHDOG_CTRL_TRIGGER:#x}}}",
    )


def openocd(build, chip, *commands):
    chip.openocd.run(build.resolved.debugger, *chip.select_core0, *commands)


def watchdog_reset(chip, *scratch):
    """OpenOCD commands that reset the whole chip from a halted state, with
    `scratch` in the watchdog's scratch registers from 4 on. OpenOCD's `reset`
    leaves the clocks and peripherals as the last program set them."""
    return [
        *(f"mww {chip.watchdog + WATCHDOG_SCRATCH4 + 4 * i:#x} {value:#x}" for i, value in enumerate(scratch)),
        *chip.before_reset,
        f"mww {chip.psm_wdsel:#x} {chip.psm_all_but_oscillators:#x}",
        "poll off",
        *chip.trigger_watchdog,
        "sleep 100",
        "poll on",
        f"targets {chip.core0}",
        # The first examines cores that have become available.
        "poll",
        f"{chip.core0} arp_poll",
        *chip.after_reset,
        f'if {{[{chip.core0} curstate] ne "running"}} {{error "the chip did not reset"}}',
    ]


def reset_to_wait_loop(chip):
    """OpenOCD commands that reset the whole chip and halt it before anything in
    flash runs. A vector catch would not do: the reset clears it."""
    return [
        chip.wait_loop,
        *watchdog_reset(chip, WATCHDOG_BOOT_MAGIC, chip.wait_loop_entry ^ (-WATCHDOG_BOOT_MAGIC & 0xffffffff),
                        chip.wait_loop_stack, chip.wait_loop_entry),
        "halt",
        f'if {{[dict get [get_reg pc] pc] != {WAIT_LOOP:#x}}} {{error "the chip did not stop in the wait loop"}}',
    ]


def swd_write(build, chip, contents):
    """OpenOCD commands that write `contents`, with the chip halted. OpenOCD
    erases whole blocks, so this first reads back what else is in those that
    `contents` cover only partly."""
    blocks = {}
    for content in contents:
        end = content.offset + len(content.data)
        for block in range(content.offset // ERASE_BLOCK, -(-end // ERASE_BLOCK)):
            start = block * ERASE_BLOCK
            data, covered = blocks.setdefault(block, (bytearray(b"\xff" * ERASE_BLOCK), bytearray(ERASE_BLOCK)))
            lo, hi = max(content.offset, start), min(end, start + ERASE_BLOCK)
            data[lo - start:hi - start] = content.data[lo - content.offset:hi - content.offset]
            covered[lo - start:hi - start] = b"\1" * (hi - lo)

    dir = build.dir / "swd"
    dir.mkdir(parents=True, exist_ok=True)
    partial = sorted(block for block, (_, covered) in blocks.items() if 0 in covered)
    if partial:
        openocd(build, chip, "reset halt", *(f"flash read_bank 0 {{{dir / f'read-{b}.bin'}}} "
                                             f"{b * ERASE_BLOCK:#x} {ERASE_BLOCK:#x}" for b in partial))
        for block in partial:
            old = (dir / f"read-{block}.bin").read_bytes()
            data, covered = blocks[block]
            for i, written in enumerate(covered):
                if not written:
                    data[i] = old[i]

    origin = build.resolved.memory["flash"].origin
    commands = []
    for block, (data, _) in sorted(blocks.items()):
        path = dir / f"block-{block}.bin"
        path.write_bytes(data)
        address = origin + block * ERASE_BLOCK
        commands += [f"flash erase_address {address:#x} {ERASE_BLOCK:#x}",
                     f"flash write_image {{{path}}} {address:#x} bin",
                     f"verify_image {{{path}}} {address:#x} bin"]
    return commands


def flash_swd(build, chip):
    openocd(build, chip, "reset halt", *swd_write(build, chip, build.contents))


def run_swd(build, chip):
    if build.boot_mode == "lrun":
        app = Elf(build.elf)
        write = swd_write(build, chip, build.data)
        bootloader = Elf(build.bootloader)
        dir = build.dir / "swd"
        loads = []
        for i, segment in enumerate(bootloader.with_word("PRELOADED_ENTRY", app.entry)):
            path = dir / f"bootloader-{i}.bin"
            path.write_bytes(segment.data)
            loads.append(f"load_image {{{path}}} {segment.address:#x} bin")
        # Reset needs only the PC. Bit 0 of the entry is the Thumb bit. Not
        # `resume` with the address: it starts all cores of an SMP group there,
        # also core 1, which waits in the boot ROM.
        openocd(build, chip, "reset halt", *reset_to_wait_loop(chip), *write, *loads,
                f"load_image {{{build.elf}}}", f"reg pc {bootloader.entry & ~1:#x}", "resume")
    else:
        openocd(build, chip, "reset halt", *swd_write(build, chip, build.contents), *watchdog_reset(chip, 0))


def flash_usb(build):
    origin = build.resolved.memory["flash"].origin
    for i, content in enumerate(build.contents):
        address = origin + content.offset
        # The first load reboots a program with the reset interface into
        # BOOTSEL mode, where the device then stays.
        force = ["-F"] if i == 0 else []
        try:
            process.run([process.tool("picotool"), "load", "-u", "-v", build.file(content), "-t", "bin",
                         "-o", f"{address:#x}", *force])
        except Error as e:
            raise Error(f"{e}; the board has to run a program with the reset interface, such as the USB "
                        "console, or be in BOOTSEL mode: hold its BOOTSEL button while connecting it to USB")


def run_usb(build):
    flash_usb(build)
    process.run([process.tool("picotool"), "reboot"])
