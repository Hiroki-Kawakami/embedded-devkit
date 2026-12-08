# The files $DEVKIT_GENERATED holds for the build scripts: memory.x, code.x,
# places.x and copy.x, for the linker script of the arch, and config.rs, the
# constants of the soc crate.
from dataclasses import replace

from .image import HEADER_SIZE


# What the kernel needs besides the interrupt stacks of the other cores, and
# some for the application.
MIN_HEAP = 0x1000


def app_memory(resolved):
    """The memories for code, data and code in RAM that the application is
    linked to, the sizes of its main stack, its interrupt stack and the smallest
    heap it can have, and its other places for code."""
    code, config = resolved.code, resolved.config
    if code.xip:
        flash = resolved.app_flash
        code = replace(flash, origin=flash.origin + HEADER_SIZE, length=flash.length - HEADER_SIZE)
    interrupt_stack = config["interrupt-stack-size"]
    heap = MIN_HEAP + (config["cores"] - 1) * interrupt_stack
    return (code, resolved.data, resolved.ram_code, config["main-stack-size"], interrupt_stack, heap,
            resolved.places)


def bootloader_memory(resolved):
    """The same for the bootloader, which runs from RAM. It has no heap, and
    only one stack, which takes what is left."""
    sram = resolved.bootloader_sram
    return sram, sram, sram, 0, 0, 0, []


def region(memory):
    """The name of a memory in linker scripts, which take no `-`."""
    return memory.name.replace("-", "_")


def memory_x(code, data, ram_code, main_stack, interrupt_stack, heap, places, partition_table):
    lines = ["MEMORY", "{"]
    for memory in dict.fromkeys((code, data, ram_code, *(m for _, m, _ in places))):
        lines.append(f"  {region(memory)} : ORIGIN = {memory.origin:#x}, LENGTH = {memory.length:#x}")
    lines += [
        "}",
        "",
        f'REGION_ALIAS("CODE", {region(code)});',
        f'REGION_ALIAS("RAM", {region(data)});',
        f'REGION_ALIAS("RAM_CODE", {region(ram_code)});',
        "",
        f"_main_stack_size = {main_stack:#x};",
        f"_interrupt_stack_size = {interrupt_stack:#x};",
        f"_min_heap_size = {heap:#x};",
        "",
        f"__devkit_partition_table = {partition_table:#x};",
        "",
    ]
    return "\n".join(lines)


def code_x(groups):
    """The input sections of `groups`, which the linker script puts into RAM."""
    return "".join(f"*(.code.{group}.*)\n" for group in groups)


def places_x(places):
    """An output section for each other place, copied from CODE like
    `.ram_code`."""
    lines = []
    for name, memory, groups in places:
        lines += [
            f".{name}_code : ALIGN(4)",
            "{",
            f"  __s{name}_code = .;",
            *(f"  *(.code.{group}.*)" for group in groups),
            "  . = ALIGN(4);",
            f"  __e{name}_code = .;",
            f"}} > {region(memory)} AT > CODE",
            f"__si{name}_code = LOADADDR(.{name}_code);",
            "",
        ]
    return "\n".join(lines)


def copy_x(places):
    """The entries of the other places in the copy table."""
    return "".join(f"LONG(__s{name}_code) LONG(__e{name}_code) LONG(__si{name}_code)\n" for name, _, _ in places)


def config_rs(resolved):
    def span(memory):
        return f"{memory.origin:#x}..{memory.end:#x}"

    def spans(xip):
        return ", ".join(span(m) for m in resolved.memory.values() if m.xip == xip)

    return "\n".join([
        "use core::ops::Range;",
        "",
        "/// All of the flash, mapped.",
        f"pub const FLASH: Range<usize> = {span(resolved.memory['flash'])};",
        "/// Where the partition table is stored.",
        f"pub const PARTITION_TABLE: Range<usize> = {span(resolved.partition_table)};",
        "/// Where the bootloader is stored.",
        f"pub const BOOTLOADER_FLASH: Range<usize> = {span(resolved.bootloader_flash)};",
        "/// What the bootloader uses while it runs.",
        f"pub const BOOTLOADER_SRAM: Range<usize> = {span(resolved.bootloader_sram)};",
        "/// The memories code executes from in place.",
        f"pub const XIP: &[Range<usize>] = &[{spans(True)}];",
        "/// The memories that can be loaded to.",
        f"pub const RAM: &[Range<usize>] = &[{spans(False)}];",
        *(f"pub const {name.upper().replace('-', '_')}: u32 = {value};"
          for name, value in resolved.config.items() if isinstance(value, int)),
        "",
        "/// Each memory, by its name in the settings.",
        "pub mod memory {",
        "    use core::ops::Range;",
        "",
        *(f"    pub const {region(m).upper()}: Range<usize> = {span(m)};" for m in resolved.memory.values()),
        "}",
        "",
    ])


def write(dir, resolved, memory, ram_groups):
    """Leaves unchanged files alone, so that cargo does not rebuild for them."""
    dir.mkdir(parents=True, exist_ok=True)
    *memories, places = memory
    files = [
        ("memory.x", memory_x(*memories, places, resolved.partition_table.origin)),
        ("code.x", code_x(ram_groups)),
        ("places.x", places_x(places)),
        ("copy.x", copy_x(places)),
        ("config.rs", config_rs(resolved)),
    ]
    for name, text in files:
        path = dir / name
        if not path.is_file() or path.read_text() != text:
            path.write_text(text)
