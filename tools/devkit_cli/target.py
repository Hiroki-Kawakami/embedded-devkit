# The fields of a target that the CLI reads, from an evaluation, checked.
import re
from dataclasses import dataclass
from pathlib import Path

from . import partitions
from .error import Error, check_keys

FIELDS = {
    "board", "soc", "arch", "archs", "triple", "toolchain", "custom_target", "has", "runner",
    "memory", "boot_modes", "boot_mode", "bootloader", "partition_table", "partition_align", "partitions",
    "code_memory", "code", "max_cores", "cores", "main_stack_size", "interrupt_stack_size", "host",
}
REQUIRED = FIELDS - {"custom_target", "has", "runner", "bootloader", "partition_table", "partitions"}

NORMAL = "normal"
CODE_GROUP = re.compile(r"[a-z0-9]+(_[a-z0-9]+)*")
RESERVED_CODE_GROUPS = {"ram"}
CONSOLES = ["usb", "uart", "none", "socket"]
USB_ID = re.compile(r"[0-9a-f]{4}:[0-9a-f]{4}")


@dataclass(frozen=True)
class Memory:
    name: str
    origin: int
    length: int
    xip: bool = False

    @property
    def end(self):
        return self.origin + self.length


@dataclass(frozen=True)
class Debugger:
    interface: str
    # In kHz.
    speed: int
    # Of the one to use, if it is known.
    serial: str | None = None


@dataclass(frozen=True)
class Resolved:
    arch_name: str
    soc_name: str
    board_name: str
    triple: str
    toolchain: str
    custom_target: bool
    has: list
    runner: str | None
    memory: dict
    # Where the bootloader is stored, and what it uses while it runs. None if
    # there is no bootloader.
    bootloader_crate: str | None
    bootloader_flash: Memory | None
    bootloader_sram: Memory | None
    partition_table: Memory
    partitions: list
    # The partition of the application image.
    app_flash: Memory
    boot_mode: str
    boot_modes: list
    # The memories of the boot mode.
    code: Memory
    data: Memory
    max_cores: int
    cores: int
    main_stack_size: int
    interrupt_stack_size: int
    # The groups of code that are copied from flash to `ram_code`.
    ram_code: Memory
    ram_groups: list
    # The other places of `code_memory` that have groups: (name, memory,
    # groups).
    places: list
    # The settings of each crate.
    config: dict
    # Where the host finds the console, what the serial port of the board may
    # be, and what its debug port is connected to.
    console: str
    usb_ids: tuple
    debugger: Debugger | None


def integer(where, value, low, high=None):
    if type(value) is not int or value < low or (high is not None and value > high):
        expected = f"from {low} to {high}" if high is not None else f"of at least {low}"
        raise Error(f"{where} is `{value}`; expected an integer {expected}")
    return value


def resolve_code(table, allowed):
    """Where each group of code goes. Applications have their own groups, so
    there is no list to check against."""
    for name, place in table.items():
        if not CODE_GROUP.fullmatch(name):
            raise Error(f"code `{name}`: expected lowercase words and digits, with `_` in between")
        if name in RESERVED_CODE_GROUPS:
            raise Error(f"code `{name}`: the name is reserved")
        if place not in allowed:
            raise Error(f"code `{name}` is `{place}`; expected one of {', '.join(allowed)}")
    return table


def resolve_host(table):
    check_keys("host", table, {"console", "usb_id", "debugger"}, required={"console"})
    if table["console"] not in CONSOLES:
        raise Error(f"host.console is `{table['console']}`; expected one of {', '.join(CONSOLES)}")
    ids = table.get("usb_id", [])
    ids = ids if isinstance(ids, list) else [ids]
    for id in ids:
        if not isinstance(id, str) or not USB_ID.fullmatch(id):
            raise Error(f"host.usb_id is `{id}`; expected <vendor>:<product>, each of 4 lowercase hexadecimal digits")
    debugger = table.get("debugger")
    if debugger is not None:
        check_keys("host.debugger", debugger, {"interface", "speed"}, required={"interface", "speed"})
        if not isinstance(debugger["interface"], str):
            raise Error(f"host.debugger.interface is `{debugger['interface']}`; expected a string")
        debugger = Debugger(debugger["interface"], integer("host.debugger.speed", debugger["speed"], 1))
    return table["console"], tuple(ids), debugger


def section_group(name):
    """The name of a group in section names, as devkit_macros makes them."""
    return name.replace("_", "-")


def resolve(evaluation, project_root):
    t = evaluation.target
    check_keys("target", t, FIELDS, REQUIRED)

    memory = {}
    for name, table in t["memory"].items():
        check_keys(f"memory `{name}`", table, {"origin", "length", "xip"}, required={"origin", "length"})
        memory[name] = Memory(name, table["origin"], table["length"], table.get("xip", False))

    def find(where, name):
        if name not in memory:
            raise Error(f"{where}: no memory `{name}`")
        return memory[name]

    if t["arch"] not in t["archs"]:
        raise Error(f"arch `{t['arch']}`: soc `{t['soc']}` has {', '.join(t['archs'])}")
    if "flash" not in memory:
        raise Error("there is no memory `flash`")

    flash = memory["flash"]
    loader = t.get("bootloader")
    if (loader is None) == ("partition_table" not in t):
        raise Error("expected one of `bootloader` and, for a soc without one, `partition_table`")
    bootloader = {"flash": None, "sram": None}
    if loader is not None:
        check_keys("bootloader", loader, {"crate", "flash", "sram", "partition_table"},
                   required={"crate", "flash", "sram", "partition_table"})
        for name in bootloader:
            table = loader[name]
            check_keys(f"bootloader `{name}`", table, {"memory", "offset", "length"}, required={"offset", "length"})
            whole = find("bootloader", table.get("memory", name))
            if table["offset"] + table["length"] > whole.length:
                raise Error(f"bootloader `{name}` does not fit in memory `{whole.name}`")
            bootloader[name] = Memory(whole.name, whole.origin + table["offset"], table["length"], whole.xip)
        if bootloader["flash"].name != "flash":
            raise Error("bootloader `flash` has to be in memory `flash`")
    offset = t["partition_table"] if loader is None else loader["partition_table"]
    partition_table = Memory("flash", flash.origin + offset, partitions.TABLE_SIZE, flash.xip)
    # What the partitions come after.
    reserved = bootloader["flash"] or partition_table
    if not (reserved.origin <= partition_table.origin and partition_table.end <= reserved.end):
        raise Error("bootloader `partition_table` is not within bootloader `flash`")

    align = t["partition_align"]
    kinds = set(partitions.ALIGNED_AS.values())
    check_keys("partition_align", align, kinds, required=kinds)
    entries = t.get("partitions")
    if entries is not None:
        entries = [{**e, "image": project_root / e["image"]} if "image" in e else e for e in entries]
    parts = partitions.resolve(entries, reserved.end - flash.origin, flash.length, align)
    app = next(p for p in parts if p.kind == "app")
    app_flash = Memory("flash", flash.origin + app.offset, app.size, flash.xip)

    boot_modes = t["boot_modes"]
    if t["boot_mode"] not in boot_modes:
        raise Error(f"boot_mode `{t['boot_mode']}`; expected one of {', '.join(sorted(boot_modes))}")
    mode = boot_modes[t["boot_mode"]]
    where = f"boot mode `{t['boot_mode']}`"
    check_keys(where, mode, {"code", "data"}, required={"code", "data"})
    code, data = find(where, mode["code"]), find(where, mode["data"])
    if code.xip and code.name != app_flash.name:
        raise Error(f"{where}: the application is stored in `{app_flash.name}`, not `{code.name}`")
    if data.xip:
        raise Error(f"{where}: memory `{data.name}` is not writable")

    code_memory = t["code_memory"]
    check_keys("code_memory", code_memory, set(code_memory), required={"ram"})
    memories = {}
    for place, name in code_memory.items():
        if place == NORMAL:
            raise Error(f"code_memory `{place}`: the name is reserved")
        memories[place] = find("code_memory", name)
        if memories[place].xip:
            raise Error(f"code_memory: memory `{name}` is not writable")
    places = resolve_code(t["code"], [NORMAL, *code_memory])
    # Otherwise, all code is in RAM anyway.
    ram_groups = ["ram", *sorted(n for n, p in places.items() if p == "ram")] if code.xip else []
    other_places = []
    for place in code_memory:
        groups = sorted(n for n, p in places.items() if p == place)
        if place != "ram" and groups:
            other_places.append((place, memories[place], groups))

    max_cores = integer("max_cores", t["max_cores"], 1)
    cores = integer("cores", t["cores"], 1)
    if cores > max_cores:
        raise Error(f"cores is {cores}; soc `{t['soc']}` has {max_cores}")
    return Resolved(
        t["arch"], t["soc"], t["board"], t["triple"], t["toolchain"], t.get("custom_target", False),
        list(t.get("has", [])), t.get("runner"), memory, loader and loader["crate"], bootloader["flash"],
        bootloader["sram"], partition_table, parts, app_flash, t["boot_mode"], sorted(boot_modes), code, data,
        max_cores, cores,
        integer("main_stack_size", t["main_stack_size"], 1024, 131072),
        integer("interrupt_stack_size", t["interrupt_stack_size"], 512, 65536),
        memories["ram"], ram_groups, other_places, evaluation.config, *resolve_host(t["host"]))
