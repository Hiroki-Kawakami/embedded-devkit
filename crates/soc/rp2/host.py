# Flashing and running on Raspberry Pi's SoCs, over SWD (OpenOCD) or USB
# (picotool): the base of their soc.py.
import struct

from devkit_cli import process
from devkit_cli.error import Error
from devkit_cli.image import Elf
from devkit_cli.soc import Soc, flasher, runner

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


class Rp2Soc(Soc):
    """Subclasses set `openocd`, the `UF2_FAMILY` of the target, `CORE0`,
    OpenOCD's name of core 0 for it, the addresses of `WATCHDOG` and of
    `PSM_WDSEL`, the bits of the latter that reset all but the oscillators,
    `PSM_ALL_BUT_OSCILLATORS`, and the top of the stack of the wait loop,
    `WAIT_LOOP_STACK`. They make the image of the bootloader."""

    def write_release(self, dir):
        """`flash.uf2`, to copy to the drive of a board in BOOTSEL mode."""
        (dir / "flash.uf2").write_bytes(uf2(self.contents, self.resolved.memory["flash"].origin, self.UF2_FAMILY))

    def select_core0(self):
        """OpenOCD commands that make core 0 the current target, as the chip
        runs it now."""
        return []

    def before_reset(self):
        """OpenOCD commands that make the next reset start the cores the
        target is for."""
        return []

    def wait_loop(self):
        """The OpenOCD command that writes a loop to `WAIT_LOOP`, and the
        address to start it at."""
        return f"mwh {WAIT_LOOP:#x} {WAIT_LOOP_CODE:#x}", WAIT_LOOP | 1

    def after_reset(self):
        """OpenOCD commands that make it use the cores that the reset started."""
        return []

    def trigger_watchdog(self):
        """OpenOCD commands that make the watchdog reset the chip."""
        return [
            # The reset interrupts this write, so it fails even when it works.
            "echo {Resetting the chip; a failed memory write is expected}",
            f"catch {{mww {self.WATCHDOG:#x} {WATCHDOG_CTRL_TRIGGER:#x}}}",
        ]

    def run_openocd(self, *commands):
        self.openocd.run(*self.select_core0(), *commands)

    def watchdog_reset(self, *scratch):
        """OpenOCD commands that reset the whole chip from a halted state, with
        `scratch` in the watchdog's scratch registers from 4 on. OpenOCD's
        `reset` leaves the clocks and peripherals as the last program set
        them."""
        return [
            *(f"mww {self.WATCHDOG + WATCHDOG_SCRATCH4 + 4 * i:#x} {value:#x}" for i, value in enumerate(scratch)),
            *self.before_reset(),
            f"mww {self.PSM_WDSEL:#x} {self.PSM_ALL_BUT_OSCILLATORS:#x}",
            "poll off",
            *self.trigger_watchdog(),
            "sleep 100",
            "poll on",
            f"targets {self.CORE0}",
            # The first examines cores that have become available.
            "poll",
            f"{self.CORE0} arp_poll",
            *self.after_reset(),
            f'if {{[{self.CORE0} curstate] ne "running"}} {{error "the chip did not reset"}}',
        ]

    def reset_to_wait_loop(self):
        """OpenOCD commands that reset the whole chip and halt it before
        anything in flash runs. A vector catch would not do: the reset clears
        it."""
        write, entry = self.wait_loop()
        return [
            write,
            *self.watchdog_reset(WATCHDOG_BOOT_MAGIC, entry ^ (-WATCHDOG_BOOT_MAGIC & 0xffffffff),
                                 self.WAIT_LOOP_STACK, entry),
            "halt",
            f'if {{[dict get [get_reg pc] pc] != {WAIT_LOOP:#x}}} {{error "the chip did not stop in the wait loop"}}',
        ]

    def swd_write(self, contents):
        """OpenOCD commands that write `contents`, with the chip halted.
        OpenOCD erases whole blocks, so this first reads back what else is in
        those that `contents` cover only partly."""
        blocks = {}
        for content in contents:
            end = content.offset + len(content.data)
            for block in range(content.offset // ERASE_BLOCK, -(-end // ERASE_BLOCK)):
                start = block * ERASE_BLOCK
                data, covered = blocks.setdefault(block, (bytearray(b"\xff" * ERASE_BLOCK), bytearray(ERASE_BLOCK)))
                lo, hi = max(content.offset, start), min(end, start + ERASE_BLOCK)
                data[lo - start:hi - start] = content.data[lo - content.offset:hi - content.offset]
                covered[lo - start:hi - start] = b"\1" * (hi - lo)

        dir = self.image_dir / "swd"
        dir.mkdir(parents=True, exist_ok=True)
        partial = sorted(block for block, (_, covered) in blocks.items() if 0 in covered)
        if partial:
            self.run_openocd("reset halt", *(f"flash read_bank 0 {{{dir / f'read-{b}.bin'}}} "
                                             f"{b * ERASE_BLOCK:#x} {ERASE_BLOCK:#x}" for b in partial))
            for block in partial:
                old = (dir / f"read-{block}.bin").read_bytes()
                data, covered = blocks[block]
                for i, written in enumerate(covered):
                    if not written:
                        data[i] = old[i]

        origin = self.resolved.memory["flash"].origin
        commands = []
        for block, (data, _) in sorted(blocks.items()):
            path = dir / f"block-{block}.bin"
            path.write_bytes(data)
            address = origin + block * ERASE_BLOCK
            commands += [f"flash erase_address {address:#x} {ERASE_BLOCK:#x}",
                         f"flash write_image {{{path}}} {address:#x} bin",
                         f"verify_image {{{path}}} {address:#x} bin"]
        return commands

    @flasher("swd", uses_port=False)
    def flash_swd(self, elf):
        self.run_openocd("reset halt", *self.swd_write(self.contents))

    @runner("swd", uses_port=False)
    def run_swd(self, elf):
        if self.boot_mode == "lrun":
            app = Elf(elf)
            write = self.swd_write(self.data_contents())
            bootloader = Elf(self.bootloader)
            dir = self.image_dir / "swd"
            loads = []
            for i, segment in enumerate(bootloader.with_word("PRELOADED_ENTRY", app.entry)):
                path = dir / f"bootloader-{i}.bin"
                path.write_bytes(segment.data)
                loads.append(f"load_image {{{path}}} {segment.address:#x} bin")
            # Reset needs only the PC. Bit 0 of the entry is the Thumb bit. Not
            # `resume` with the address: it starts all cores of an SMP group
            # there, also core 1, which waits in the boot ROM.
            self.run_openocd("reset halt", *self.reset_to_wait_loop(), *write, *loads,
                             f"load_image {{{elf}}}", f"reg pc {bootloader.entry & ~1:#x}", "resume")
        else:
            self.run_openocd("reset halt", *self.swd_write(self.contents), *self.watchdog_reset(0))

    @flasher("usb")
    def flash_usb(self, elf):
        origin = self.resolved.memory["flash"].origin
        for i, content in enumerate(self.contents):
            address = origin + content.offset
            # The first load reboots a program with the reset interface into
            # BOOTSEL mode, where the device then stays.
            force = ["-F"] if i == 0 else []
            try:
                process.run([process.tool("picotool"), "load", "-u", "-v", self.file(content), "-t", "bin",
                             "-o", f"{address:#x}", *force])
            except Error as e:
                raise Error(f"{e}; the board has to run a program with the reset interface, such as the USB "
                            "console, or be in BOOTSEL mode: hold its BOOTSEL button while connecting it to USB")

    @runner("usb", default=True)
    def run_usb(self, elf):
        self.flash_usb(elf)
        process.run([process.tool("picotool"), "reboot"])
