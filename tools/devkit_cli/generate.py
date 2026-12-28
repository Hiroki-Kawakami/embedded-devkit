# What the CLI writes for a build: memory.x, code.x, places.x and copy.x, which
# the linker script of the arch includes, and the source of `devkit_config`.
import json
import re

from .error import Error
from .evaluate import ANY_CORE
from .partitions import custom_kinds
from .target import APP, PARTITION_TABLE, section_group

# What the kernel needs besides the interrupt stacks of the other cores, and
# some for the application.
MIN_HEAP = 0x1000

THREAD = """/// A setting of a thread.
#[derive(Clone, Copy, Debug)]
pub struct Thread {
    pub stack_size: usize,
    pub priority: u32,
    /// The only one to run on, or `None` for any.
    pub core: Option<u32>,
}
"""


def program_memory(resolved, program):
    """The memories for code, data and code in RAM that `program` is linked to,
    the sizes of its main stack, its interrupt stack and the smallest heap it can
    have, and its other places for code."""
    if ram := resolved.layout.ram.get(program.name):
        # It has no heap, and only one stack, which takes what is left.
        return ram, ram, ram, 0, 0, 0, ()
    code = resolved.stored[program.name] if resolved.code.xip else resolved.code
    interrupt_stack = program.interrupt_stack_size
    heap = MIN_HEAP + (resolved.cores - 1) * interrupt_stack
    return (code, resolved.data, resolved.ram_code, program.main_stack_size, interrupt_stack, heap,
            program.places)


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
    return "".join(f"*(.code.{section_group(group)}.*)\n" for group in groups)


def places_x(places):
    """An output section for each other place, copied from CODE like
    `.ram_code`."""
    lines = []
    for name, memory, groups in places:
        lines += [
            f".{name}_code : ALIGN(4)",
            "{",
            f"  __s{name}_code = .;",
            *(f"  *(.code.{section_group(group)}.*)" for group in groups),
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


def write_if_changed(path, text):
    """Leaves an unchanged file alone, so that what depends on it is not
    rebuilt."""
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.is_file() or path.read_text() != text:
        path.write_text(text)


def write_linker_files(dir, resolved, program):
    *memories, places = program_memory(resolved, program)
    write_if_changed(dir / "memory.x", memory_x(*memories, places, resolved.layout.flash[PARTITION_TABLE].origin))
    write_if_changed(dir / "code.x", code_x(program.ram_groups))
    write_if_changed(dir / "places.x", places_x(places))
    write_if_changed(dir / "copy.x", copy_x(places))


def constant(name, value):
    name = name.upper()
    if type(value) is bool:
        return f"pub const {name}: bool = {'true' if value else 'false'};"
    if type(value) is int:
        return f"pub const {name}: u32 = {value};"
    if type(value) is dict:
        core = "None" if value["core"] == ANY_CORE else f"Some({value['core']})"
        return (f"pub const {name}: crate::Thread = crate::Thread {{ stack_size: {value['stack_size']}, "
                f"priority: {value['priority']}, core: {core} }};")
    # A JSON string is a valid Rust string literal for these values.
    return f"pub const {name}: &str = {json.dumps(str(value))};"


def target_module(resolved, settings):
    def span(memory):
        return f"{memory.origin:#x}..{memory.end:#x}"

    def spans(xip):
        return ", ".join(span(m) for m in resolved.memory.values() if m.xip == xip)

    def places(kind, doc, table):
        return [
            f"        /// {doc}",
            f"        pub mod {kind} {{",
            "            use core::ops::Range;",
            "",
            *(f"            pub const {name.upper()}: Range<usize> = {span(m)};" for name, m in table.items()),
            "        }",
        ] if table else []

    app = resolved.programs[APP]
    lines = [
        f"    {constant('arch', resolved.arch_name)}",
        f"    {constant('soc', resolved.soc_name)}",
        f"    {constant('board', resolved.board_name)}",
        f"    {constant('boot_mode', resolved.boot_mode)}",
        f"    {constant('cores', resolved.cores)}",
        "    /// All of the flash, mapped.",
        f"    pub const FLASH: Range<usize> = {span(resolved.memory['flash'])};",
        "    /// The memories code executes from in place.",
        f"    pub const XIP: &[Range<usize>] = &[{spans(True)}];",
        "    /// The memories that can be loaded to.",
        f"    pub const RAM: &[Range<usize>] = &[{spans(False)}];",
        "",
        "    /// Each memory, by its name.",
        "    pub mod memory {",
        "        use core::ops::Range;",
        "",
        *(f"        pub const {region(m).upper()}: Range<usize> = {span(m)};" for m in resolved.memory.values()),
        "    }",
        "",
        "    pub mod programs {",
        "        pub mod app {",
        f"            {constant('main_stack_size', app.main_stack_size)}",
        f"            {constant('interrupt_stack_size', app.interrupt_stack_size)}",
        "        }",
        "    }",
        "",
        "    /// Of the programs besides the application, by their names.",
        "    pub mod layout {",
        *places("flash", "Where they and the partition table are stored.", resolved.layout.flash),
        *places("ram", "What they use while they run.", resolved.layout.ram),
        "    }",
    ]
    if kinds := custom_kinds(resolved.partitions):
        lines += [
            "",
            "    /// Of the types of partitions that host.py files define.",
            "    pub mod partition_kinds {",
            *(f"        pub const {type.upper()}: u8 = {kind:#x};" for type, kind in kinds.items()),
            "    }",
        ]
    names = {m.group(1).upper() for line in lines if (m := re.match(r"    pub (?:const|mod) (\w+)", line))}
    for key in settings:
        if key.upper() in names:
            raise Error(f"config `target.{key}` is also a value of the target in `devkit_config::target`")
    return [
        "pub mod target {",
        "    use core::ops::Range;",
        "",
        *lines,
        *(f"    {constant(k, v)}" for k, v in sorted(settings.items())),
        "}",
        "",
    ]


def check_cores(spaces, cores):
    """That the threads of the settings run on cores that the target has."""
    for space, values in spaces.items():
        for key, value in values.items():
            if type(value) is dict and value["core"] != ANY_CORE and value["core"] >= cores:
                raise Error(f"config `{space}.{key}.core` is `{value['core']}`; expected a core of the target, "
                            f'from 0 to {cores - 1}, or "{ANY_CORE}"')


def devkit_config(evaluation, crates, resolved):
    """The constants of the settings of `crates`, and of the target if there
    is one (`resolved`)."""
    spaces = {}
    for crate in crates:
        for space, options in evaluation.crates[crate]["options"].items():
            spaces.setdefault(space, {}).update({k: evaluation.config[space][k] for k in options})
    lines = ["#![no_std]", "", THREAD]
    if resolved is not None:
        check_cores(spaces, resolved.cores)
        lines += target_module(resolved, spaces.pop("target", {}))
    for space, values in sorted(spaces.items()):
        lines += [f"pub mod {space} {{", *(f"    {constant(k, v)}" for k, v in sorted(values.items())), "}", ""]
    return "\n".join(lines) + "\n"
