# The fields of a target that the CLI reads, from an evaluation, checked.
import re
from dataclasses import dataclass

from . import partitions
from .error import Error, check_keys
from .plan import PROFILES

FIELDS = {
    "board", "soc", "arch", "archs", "triple", "toolchain", "custom_target", "has", "runner",
    "memory", "boot_modes", "boot_mode", "programs", "layout", "partition_align", "partitions",
    "code_memory", "max_cores", "cores", "host",
}
REQUIRED = FIELDS - {"custom_target", "has", "runner", "partitions"}

# The program that starts as the boot mode says, from the partition of the same
# type.
APP = "app"
PARTITION_TABLE = "partition_table"
PROGRAM_NAME = re.compile(r"[a-z][a-z0-9]*(_[a-z0-9]+)*")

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
class Program:
    """One of the programs that a target consists of."""
    name: str
    crate: str
    # None for that of the command.
    profile: str | None = None
    # Whether it has an arch or settings of its own.
    apart: bool = False
    # Of the application only.
    main_stack_size: int | None = None
    interrupt_stack_size: int | None = None


@dataclass(frozen=True)
class Layout:
    # Where each program and the partition table are stored.
    flash: dict
    # What each program uses while it runs, but for the application, whose boot
    # mode says it.
    ram: dict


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
    # Each `Program`, by its name.
    programs: dict
    layout: Layout
    partitions: list
    boot_mode: str
    boot_modes: list
    # The memories of the boot mode.
    code: Memory
    data: Memory
    max_cores: int
    cores: int
    # The groups of the application's code that are copied from flash to
    # `ram_code`.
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


def resolve_programs(table, own):
    """The programs, the application last. It is the crate `own` of the project,
    which may be None, unless it names another."""
    programs = {}
    for name, entry in table.items():
        where = f"program `{name}`"
        if name == APP:
            continue
        if not PROGRAM_NAME.fullmatch(name):
            raise Error(f"{where}: expected lowercase words and digits, with `_` in between")
        if name == PARTITION_TABLE:
            raise Error(f"{where}: the name is reserved")
        check_keys(where, entry, {"crate", "profile", "arch", "config"}, required={"crate"})
        profile = entry.get("profile")
        if profile not in (None, *PROFILES):
            raise Error(f"{where}: profile `{profile}`; expected one of {', '.join(PROFILES)}")
        programs[name] = Program(name, entry["crate"], profile, "arch" in entry or "config" in entry)
    if APP not in table:
        raise Error(f"there is no program `{APP}`")
    where, app = f"program `{APP}`", table[APP]
    for key in ("arch", "config"):
        if key in app:
            raise Error(f"{where}: `{key}` is that of the target")
    check_keys(where, app, {"crate", "main_stack_size", "interrupt_stack_size", "code"},
               required={"main_stack_size", "interrupt_stack_size", "code"})
    crate = app.get("crate", own)
    if crate is None:
        raise Error(f"{where}: `crate` is not set, and the project is no crate itself")
    programs[APP] = Program(
        APP, crate,
        main_stack_size=integer("main_stack_size", app["main_stack_size"], 1024, 131072),
        interrupt_stack_size=integer("interrupt_stack_size", app["interrupt_stack_size"], 512, 65536))
    return programs


def resolve_layout(table, programs, find):
    """The `Layout` but for where the application is stored. `find` returns the
    memory of a name."""
    check_keys("layout", table, {"flash", "ram"}, required={"flash"})
    others = [name for name in programs if name != APP]
    layout = Layout({}, {})
    for kind, places, names in (("flash", layout.flash, [PARTITION_TABLE, *others]), ("ram", layout.ram, others)):
        entries = table.get(kind, {})
        if APP in entries:
            raise Error(f"layout.{kind}: `partitions` and `boot_mode` say where the application goes")
        for name in entries:
            if name not in names:
                raise Error(f"layout.{kind}: there is no program `{name}`")
        for name in names:
            where = f"layout.{kind}.{name}"
            if name not in entries:
                raise Error(f"{where} is not set")
            place = entries[name]
            keys = {"offset"} if name == PARTITION_TABLE else {"offset", "length"}
            if kind == "ram":
                keys.add("memory")
            check_keys(where, place, keys, required=keys)
            whole = find(where, place.get("memory", "flash"))
            length = partitions.TABLE_SIZE if name == PARTITION_TABLE else place["length"]
            if place["offset"] + length > whole.length:
                raise Error(f"{where} does not fit in memory `{whole.name}`")
            if kind == "ram" and whole.xip:
                raise Error(f"{where}: memory `{whole.name}` is not writable")
            places[name] = Memory(whole.name, whole.origin + place["offset"], length, whole.xip)
    stored = sorted(layout.flash.items(), key=lambda item: item[1].origin)
    for (before, a), (after, b) in zip(stored, stored[1:]):
        if b.origin < a.end:
            raise Error(f"layout.flash: `{before}` and `{after}` overlap")
    return layout


def section_group(name):
    """The name of a group in section names, as devkit_macros makes them."""
    return name.replace("_", "-")


def resolve(evaluation):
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

    # A program may be for a core that applications do not run on.
    if evaluation.program is None and t["arch"] not in t["archs"]:
        raise Error(f"arch `{t['arch']}`: soc `{t['soc']}` has {', '.join(t['archs'])}")
    if "flash" not in memory:
        raise Error("there is no memory `flash`")

    flash = memory["flash"]
    root = evaluation.root
    programs = resolve_programs(t["programs"], None if evaluation.layers[root]["layer"] == "project" else root)
    layout = resolve_layout(t["layout"], programs, find)

    align = t["partition_align"]
    kinds = set(partitions.ALIGNED_AS.values())
    check_keys("partition_align", align, kinds, required=kinds)
    start = max(place.end for place in layout.flash.values()) - flash.origin
    parts = partitions.resolve(t.get("partitions"), start, flash.length, align)
    app = next(p for p in parts if p.kind == "app")
    layout.flash[APP] = Memory("flash", flash.origin + app.offset, app.size, flash.xip)

    boot_modes = t["boot_modes"]
    if t["boot_mode"] not in boot_modes:
        raise Error(f"boot_mode `{t['boot_mode']}`; expected one of {', '.join(sorted(boot_modes))}")
    mode = boot_modes[t["boot_mode"]]
    where = f"boot mode `{t['boot_mode']}`"
    check_keys(where, mode, {"code", "data"}, required={"code", "data"})
    code, data = find(where, mode["code"]), find(where, mode["data"])
    if code.xip and code.name != flash.name:
        raise Error(f"{where}: the application is stored in `{flash.name}`, not `{code.name}`")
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
    places = resolve_code(t["programs"][APP]["code"], [NORMAL, *code_memory])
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
        list(t.get("has", [])), t.get("runner"), memory, programs, layout, parts, t["boot_mode"],
        sorted(boot_modes), code, data, max_cores, cores, memories["ram"], ram_groups, other_places,
        evaluation.config, *resolve_host(t["host"]))
