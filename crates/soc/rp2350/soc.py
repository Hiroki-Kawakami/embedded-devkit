# Flashing and running on the RP2350, over SWD (OpenOCD) or USB (picotool).
import struct

from devkit_cli import process
from devkit_cli.error import Error
from devkit_cli.image import Elf, app_image
from devkit_cli.openocd import OpenOcd
from devkit_cli.soc import Soc, flasher, runner

# What OpenOCD's driver erases at once.
ERASE_BLOCK = 0x10000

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

PSM_WDSEL = 0x40018008
PSM_ALL_BUT_OSCILLATORS = 0x01fffff3
WATCHDOG_CTRL = 0x400d8000
WATCHDOG_CTRL_TRIGGER = 0x80000000
WATCHDOG_SCRATCH4 = 0x400d801c
# In scratch 4, makes the boot ROM start the program that scratch 5 to 7 name
# instead of the flash.
WATCHDOG_BOOT_MAGIC = 0xb007c0d3

WAIT_LOOP = 0x20000000
WAIT_LOOP_CODE = 0xe7fe
WAIT_LOOP_STACK = 0x20082000


def watchdog_reset(*scratch):
    """OpenOCD commands that reset the whole chip from a halted state, with
    `scratch` in the watchdog's scratch registers from 4 on. OpenOCD's `reset`
    leaves the clocks and peripherals as the last program set them."""
    return [
        *(f"mww {WATCHDOG_SCRATCH4 + 4 * i:#x} {value:#x}" for i, value in enumerate(scratch)),
        f"mww {PSM_WDSEL:#x} {PSM_ALL_BUT_OSCILLATORS:#x}",
        # The reset interrupts this write, so it fails even when it works.
        "echo {Resetting the chip; a failed memory write is expected}",
        f"catch {{mww {WATCHDOG_CTRL:#x} {WATCHDOG_CTRL_TRIGGER:#x}}}",
        "sleep 100",
        'if {[rp2350.cm0 curstate] ne "running"} {error "the chip did not reset"}',
    ]


def reset_to_wait_loop():
    """OpenOCD commands that reset the whole chip and halt it before anything in
    flash runs. A vector catch would not do: the reset clears it."""
    entry = WAIT_LOOP | 1
    return [
        f"mwh {WAIT_LOOP:#x} {WAIT_LOOP_CODE:#x}",
        *watchdog_reset(WATCHDOG_BOOT_MAGIC, entry ^ (-WATCHDOG_BOOT_MAGIC & 0xffffffff), WAIT_LOOP_STACK, entry),
        "halt",
        f'if {{[dict get [get_reg pc] pc] != {WAIT_LOOP:#x}}} {{error "the chip did not stop in the wait loop"}}',
    ]


def words(*values):
    return struct.pack(f"<{len(values)}I", *values)


class Rp2350(Soc):
    openocd = OpenOcd("openocd-raspberrypi", "interface/cmsis-dap.cfg", "target/rp2350.cfg", speed=5000)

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

    def swd_write(self, contents):
        """OpenOCD commands that write `contents`, with the chip halted.
        OpenOCD erases whole blocks, so this first reads back what else is in
        those that `contents` cover only partly."""
        self.write_files(contents)
        blocks = {}
        for content in contents:
            end = content.offset + len(content.data)
            for block in range(content.offset // ERASE_BLOCK, -(-end // ERASE_BLOCK)):
                start = block * ERASE_BLOCK
                data, covered = blocks.setdefault(block, (bytearray(b"\xff" * ERASE_BLOCK), bytearray(ERASE_BLOCK)))
                lo, hi = max(content.offset, start), min(end, start + ERASE_BLOCK)
                data[lo - start:hi - start] = content.data[lo - content.offset:hi - content.offset]
                covered[lo - start:hi - start] = b"\1" * (hi - lo)

        dir = self.settings.image_dir / "swd"
        dir.mkdir(parents=True, exist_ok=True)
        partial = sorted(block for block, (_, covered) in blocks.items() if 0 in covered)
        if partial:
            self.openocd.run("reset halt", *(f"flash read_bank 0 {{{dir / f'read-{b}.bin'}}} "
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

    @flasher("swd")
    def flash_swd(self, elf):
        self.openocd.run("reset halt", *self.swd_write(self.contents(elf)))

    @runner("swd")
    def run_swd(self, elf):
        if self.boot_mode == "lrun":
            app = Elf(elf)
            # Checked as an image for the bootloader, which has the same limits.
            app_image(app, self.resolved)
            write = self.swd_write(self.data_contents())
            bootloader = Elf(self.build_bootloader())
            dir = self.settings.image_dir / "swd"
            loads = []
            for i, segment in enumerate(bootloader.with_word("PRELOADED_ENTRY", app.entry)):
                path = dir / f"bootloader-{i}.bin"
                path.write_bytes(segment.data)
                loads.append(f"load_image {{{path}}} {segment.address:#x} bin")
            # Reset needs only the PC. Bit 0 of the entry is the Thumb bit.
            self.openocd.run("reset halt", *reset_to_wait_loop(), *write, *loads,
                             f"load_image {{{elf}}}", f"resume {bootloader.entry & ~1:#x}")
        else:
            self.openocd.run("reset halt", *self.swd_write(self.contents(elf)), *watchdog_reset(0))

    @flasher("usb")
    def flash_usb(self, elf):
        origin = self.resolved.memory["flash"].origin
        for offset, path in self.write_files(self.contents(elf)):
            address = origin + offset
            try:
                process.run([process.tool("picotool"), "load", "-u", "-v", path, "-t", "bin", "-o", f"{address:#x}"])
            except Error as e:
                raise Error(f"{e}; the board has to be in BOOTSEL mode: "
                            "hold its BOOTSEL button while connecting it to USB")

    @runner("usb", default=True)
    def run_usb(self, elf):
        self.flash_usb(elf)
        process.run([process.tool("picotool"), "reboot"])


SOC = Rp2350
