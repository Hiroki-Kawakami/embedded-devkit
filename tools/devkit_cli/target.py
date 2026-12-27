# The fields of a target that the CLI reads, from an evaluation, checked.
import re
from dataclasses import dataclass, field

from . import partitions
from .error import Error, check_keys
from .plan import PROFILES

FIELDS = {
    "board", "soc", "arch", "archs", "triple", "toolchain", "custom_target", "unwind_tables", "has",
    "runner", "memory", "boot_modes", "boot_mode", "programs", "layout", "partition_align", "partitions",
    "code_memory", "max_cores", "cores", "host",
}
REQUIRED = FIELDS - {"custom_target", "unwind_tables", "has", "runner", "partitions"}

# The program that every target has, and that starts unless a partition of the
# same type has another.
APP = "app"
# What is only for programs that use the memories of the boot mode.
OF_BOOT_MODE = {"main_stack_size", "interrupt_stack_size", "code"}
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
    # None for those with a place in `Layout.ram`, as the next.
    main_stack_size: int | None = None
    interrupt_stack_size: int | None = None
    # The groups of its code that are copied from flash to `ram_code`.
    ram_groups: tuple = ()
    # The other places of `code_memory` that have groups: (name, memory,
    # groups).
    places: tuple = ()


@dataclass(frozen=True)
class Layout:
    # Where the partition table is stored, and the programs that are in no
    # partition.
    flash: dict
    # What each program uses while it runs, but for those that use the memories
    # of the boot mode.
    ram: dict
    # By which `<type>_image` each program of `flash` is made.
    types: dict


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
    unwind_tables: bool
    has: list
    runner: str | None
    memory: dict
    # Each `Program`, by its name.
    programs: dict
    layout: Layout
    # The alignments of partitions, by type.
    partition_align: dict
    boot_mode: str
    boot_modes: list
    # The memories of the boot mode, and what else it has, for runners.
    code: Memory
    data: Memory
    boot: dict
    max_cores: int
    cores: int
    ram_code: Memory
    # The settings of each crate.
    config: dict
    # Where the host finds the console, what the serial port of the board may
    # be, and what its debug port is connected to.
    console: str
    usb_ids: tuple
    debugger: Debugger | None
    # As `partitions.place` completes it: the partitions, the `Image` and the
    # programs for each program of `layout.flash`, where what of each program runs
    # in place is stored, and the program that starts.
    partitions: list = field(default_factory=list)
    images: dict = field(default_factory=dict)
    stored: dict = field(default_factory=dict)
    app: str = APP


def integer(where, value, low, high=None):
    if type(value) is not int or value < low or (high is not None and value > high):
        expected = f"from {low} to {high}" if high is not None else f"of at least {low}"
        raise Error(f"{where} is `{value}`; expected an integer {expected}")
    return value


def resolve_code(program, table, memories, xip):
    """The `ram_groups` and `places` of `program`, whose `code` is `table`.
    `memories` are those of `code_memory`, and with `xip` the other code runs in
    place. Applications have their own groups, so there is no list to check
    against."""
    for name, place in table.items():
        if not CODE_GROUP.fullmatch(name):
            raise Error(f"{program}: code `{name}`: expected lowercase words and digits, with `_` in between")
        if name in RESERVED_CODE_GROUPS:
            raise Error(f"{program}: code `{name}`: the name is reserved")
        if place not in (NORMAL, *memories):
            raise Error(f"{program}: code `{name}` is `{place}`; expected one of {', '.join([NORMAL, *memories])}")

    def groups(place):
        return sorted(n for n, p in table.items() if p == place)

    # Without `xip`, all code is in RAM anyway.
    ram_groups = ("ram", *groups("ram")) if xip else ()
    return ram_groups, tuple((place, memory, groups(place)) for place, memory in memories.items()
                             if place != "ram" and groups(place))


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


def resolve_programs(table, own, in_ram, find_code):
    """The programs, `APP` last. It is the crate `own` of the project, which may
    be None, unless it names another. Those of `in_ram` have a place in
    `Layout.ram`. `find_code` returns `ram_groups` and `places` for `code`."""
    if APP not in table:
        raise Error(f"there is no program `{APP}`")
    app = table[APP]
    for key in ("arch", "config"):
        if key in app:
            raise Error(f"program `{APP}`: `{key}` is that of the target")
    check_keys(f"program `{APP}`", app, {"crate"} | OF_BOOT_MODE, required=OF_BOOT_MODE)

    def of_boot_mode(where, entry):
        """What `entry` leaves out is as `APP` has it."""
        ram_groups, places = find_code(where, {**app["code"], **entry.get("code", {})})
        sizes = {**app, **entry}
        return {"main_stack_size": integer(f"{where}: main_stack_size", sizes["main_stack_size"], 1024, 131072),
                "interrupt_stack_size": integer(f"{where}: interrupt_stack_size", sizes["interrupt_stack_size"],
                                                512, 65536),
                "ram_groups": ram_groups, "places": places}

    programs = {}
    for name, entry in table.items():
        where = f"program `{name}`"
        if name == APP:
            continue
        if not PROGRAM_NAME.fullmatch(name):
            raise Error(f"{where}: expected lowercase words and digits, with `_` in between")
        if name == PARTITION_TABLE:
            raise Error(f"{where}: the name is reserved")
        keys = {"crate", "profile", "arch", "config"}
        check_keys(where, entry, keys if name in in_ram else keys | OF_BOOT_MODE, required={"crate"})
        profile = entry.get("profile")
        if profile not in (None, *PROFILES):
            raise Error(f"{where}: profile `{profile}`; expected one of {', '.join(PROFILES)}")
        programs[name] = Program(name, entry["crate"], profile, "arch" in entry or "config" in entry,
                                 **({} if name in in_ram else of_boot_mode(where, entry)))
    crate = app.get("crate", own)
    if crate is None:
        raise Error(f"program `{APP}`: `crate` is not set, and the project is no crate itself")
    programs[APP] = Program(APP, crate, **of_boot_mode(f"program `{APP}`", app))
    return programs


def resolve_layout(table, programs, find):
    """The `Layout` for `programs`. `find` returns the memory of a name."""
    check_keys("layout", table, {"flash", "ram"}, required={"flash"})
    flash, ram = table["flash"], table.get("ram", {})
    others = [name for name in programs if name != APP]
    if PARTITION_TABLE not in flash:
        raise Error(f"layout.flash.{PARTITION_TABLE} is not set")
    for name in others:
        if name in flash and name not in ram:
            raise Error(f"layout.ram.{name} is not set")
    layout = Layout({}, {}, {name: flash[name].get("type", name) for name in others if name in flash})
    for kind, entries, places, names in (
            ("flash", flash, layout.flash, [PARTITION_TABLE, *others]), ("ram", ram, layout.ram, others)):
        if APP in entries:
            raise Error(f"layout.{kind}: `partitions` and `boot_mode` say where the application goes")
        for name in entries:
            if name not in names:
                raise Error(f"layout.{kind}: there is no program `{name}`")
        for name in names:
            if name not in entries:
                continue
            where, place = f"layout.{kind}.{name}", entries[name]
            keys = {"offset"} if name == PARTITION_TABLE else {"offset", "length"}
            if kind == "ram":
                keys.add("memory")
            check_keys(where, place, {*keys, "type"} if kind == "flash" and name in others else keys, required=keys)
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

    align = t["partition_align"]
    check_keys("partition_align", align, set(align), required={partitions.ANY_TYPE})
    unit = integer(f'partition_align."{partitions.ANY_TYPE}"', align[partitions.ANY_TYPE], 1)
    for name, value in align.items():
        if integer(f"partition_align.{name}", value, 1) % unit:
            raise Error(f"partition_align.{name} is {value:#x}; expected a multiple of {unit:#x}, that of "
                        f"`{partitions.ANY_TYPE}`")

    boot_modes = t["boot_modes"]
    if t["boot_mode"] not in boot_modes:
        raise Error(f"boot_mode `{t['boot_mode']}`; expected one of {', '.join(sorted(boot_modes))}")
    mode = boot_modes[t["boot_mode"]]
    where = f"boot mode `{t['boot_mode']}`"
    check_keys(where, mode, set(mode), required={"code", "data"})
    code, data = find(where, mode["code"]), find(where, mode["data"])
    if code.xip and code.name != "flash":
        raise Error(f"{where}: the application is stored in `flash`, not `{code.name}`")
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

    root = evaluation.root
    programs = resolve_programs(t["programs"], None if evaluation.layers[root]["layer"] == "project" else root,
                                t["layout"].get("ram", {}), lambda p, table: resolve_code(p, table, memories, code.xip))
    layout = resolve_layout(t["layout"], programs, find)

    max_cores = integer("max_cores", t["max_cores"], 1)
    cores = integer("cores", t["cores"], 1)
    if cores > max_cores:
        raise Error(f"cores is {cores}; soc `{t['soc']}` has {max_cores}")
    return Resolved(
        t["arch"], t["soc"], t["board"], t["triple"], t["toolchain"], t.get("custom_target", False),
        t.get("unwind_tables", False), list(t.get("has", [])), t.get("runner"), memory, programs, layout, align,
        t["boot_mode"], sorted(boot_modes), code, data, {k: v for k, v in mode.items() if k not in ("code", "data")},
        max_cores, cores, memories["ram"], evaluation.config, *resolve_host(t["host"]))
