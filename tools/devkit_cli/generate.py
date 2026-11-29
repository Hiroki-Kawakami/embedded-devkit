# The files $DEVKIT_GENERATED holds for the build scripts: memory.x, for the
# linker script of the arch, and config.rs, the constants of the soc crate.
from dataclasses import replace

from .image import HEADER_SIZE


def app_memory(resolved):
    """The code and data memories the application is linked to."""
    code = resolved.code
    if code.xip:
        flash = resolved.app_flash
        code = replace(flash, origin=flash.origin + HEADER_SIZE, length=flash.length - HEADER_SIZE)
    return code, resolved.data


def bootloader_memory(resolved):
    """The same for the bootloader, which runs from RAM."""
    return resolved.bootloader_sram, resolved.bootloader_sram


def memory_x(code, data):
    lines = ["MEMORY", "{"]
    for memory in dict.fromkeys((code, data)):
        lines.append(f"  {memory.name} : ORIGIN = {memory.origin:#x}, LENGTH = {memory.length:#x}")
    lines += [
        "}",
        "",
        f'REGION_ALIAS("CODE", {code.name});',
        f'REGION_ALIAS("RAM", {data.name});',
        "",
        f"_stack_start = ORIGIN({data.name}) + LENGTH({data.name});",
        "",
    ]
    return "\n".join(lines)


def config_rs(resolved):
    def span(memory):
        return f"{memory.origin:#x}..{memory.end:#x}"

    def spans(xip):
        return ", ".join(span(m) for m in resolved.memory.values() if m.xip == xip)

    return "\n".join([
        "use core::ops::Range;",
        "",
        "/// Where the application image is stored.",
        f"pub const APP_FLASH: Range<usize> = {span(resolved.app_flash)};",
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
    ])


def write(dir, resolved, memory):
    """Leaves unchanged files alone, so that cargo does not rebuild for them."""
    dir.mkdir(parents=True, exist_ok=True)
    for name, text in [("memory.x", memory_x(*memory)), ("config.rs", config_rs(resolved))]:
        path = dir / name
        if not path.is_file() or path.read_text() != text:
            path.write_text(text)
