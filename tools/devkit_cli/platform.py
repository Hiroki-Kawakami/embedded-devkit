# The arch, soc and board layers under $DEVKIT_SRC/crates, each described by
# crates/<layer>/<name>/<layer>.toml.
import os
import re
import tomllib
from dataclasses import dataclass
from pathlib import Path

from . import partitions
from .error import Error, check_keys

KEYS = {
    "arch": ({"triple", "target-spec", "toolchain", "link-args"}, {"triple", "toolchain"}),
    "soc": ({"archs", "has", "host-tools", "memory", "boot-mode", "bootloader", "partition-align", "config",
             "code-memory", "code"},
            {"archs", "memory", "boot-mode", "bootloader", "partition-align", "config", "code-memory", "code"}),
    "board": ({"soc", "has", "memory", "boot-mode", "config", "code"}, {"soc"}),
}

NORMAL = "normal"
# As devkit-macros makes it from the argument of `code`. It is part of a
# pattern in the linker script.
CODE_GROUP = re.compile(r"[a-z0-9]+(-[a-z0-9]+)*")
RESERVED_CODE_GROUPS = {"ram"}


@dataclass(frozen=True)
class Memory:
    name: str
    origin: int
    length: int
    xip: bool = False

    @property
    def end(self):
        return self.origin + self.length


@dataclass
class Resolved:
    arch_name: str
    soc_name: str
    board_name: str
    arch: dict
    has: list
    memory: dict
    # Where the bootloader is stored, and what it uses while it runs.
    bootloader_flash: Memory
    bootloader_sram: Memory
    partition_table: Memory
    partitions: list
    # The partition of the application image.
    app_flash: Memory
    # The memories of the boot mode.
    code: Memory
    data: Memory
    config: dict
    # The items of config that are one of several values, which are cfgs.
    choices: list
    # The groups of code that are copied from flash to `ram_code`.
    ram_code: Memory
    ram_groups: list
    # The other places of `[code-memory]` that have groups: (name, memory,
    # groups).
    places: list


def merge(soc, board):
    """The tables of `soc`, with those of `board` added or overriding single keys."""
    merged = {name: dict(table) for name, table in soc.items()}
    for name, table in board.items():
        merged.setdefault(name, {}).update(table)
    return merged


def resolve_memory(tables):
    memory = {}
    for name, table in tables.items():
        check_keys(f"memory `{name}`", table, {"origin", "length", "xip"}, required={"origin", "length"})
        memory[name] = Memory(name, table["origin"], table["length"], table.get("xip", False))
    return memory


def resolve_config(soc, boot_modes, layers):
    """Values of the config items `soc`, from their defaults and then each
    (where, table) of `layers`."""
    values = {name: item["default"] for name, item in soc.items() if "default" in item}
    for where, table in layers:
        check_keys(f"{where} config", table, soc)
        values.update(table)

    for name, item in soc.items():
        where = f"config `{name}`"
        if name not in values:
            raise Error(f"config `{name}` is not set")
        value = values[name]
        if item.get("type") == "int":
            check_keys(where, item, {"type", "range", "default"}, required={"range"})
            low, high = item["range"]
            # bool is an int in Python.
            if type(value) is not int or not low <= value <= high:
                raise Error(f"config `{name}` is `{value}`; expected an integer from {low} to {high}")
            continue
        if name == "boot-mode":
            check_keys(where, item, {"default"})
            allowed = sorted(boot_modes)
        else:
            check_keys(where, item, {"values", "default"}, required={"values"})
            allowed = item["values"]
        # True and 1.0 are equal to 1 in Python.
        if not any(type(value) is type(a) and value == a for a in allowed):
            raise Error(f"config `{name}` is `{value}`; expected one of {', '.join(map(str, allowed))}")
    return values


def config_items(soc_name, soc, board_name, board):
    """The items of the soc's [config] and those the board's defines, which are
    its tables there, and the board's values, which are the rest."""
    items, values = dict(soc["config"]), {}
    for name, entry in board.get("config", {}).items():
        if not isinstance(entry, dict):
            values[name] = entry
        elif name in items:
            raise Error(f"board `{board_name}` config `{name}`: soc `{soc_name}` already has it")
        else:
            items[name] = entry
    return items, values


def resolve_code(layers, allowed):
    """Where each group of code goes, by the last of `layers` that has it, one
    of `allowed`. Applications have their own groups, so there is no list to
    check against."""
    places = {}
    for where, table in layers:
        for name, place in table.items():
            if not CODE_GROUP.fullmatch(name):
                raise Error(f"{where} code `{name}`: expected lowercase words and digits, with `-` in between")
            if name in RESERVED_CODE_GROUPS:
                raise Error(f"{where} code `{name}`: the name is reserved")
            if place not in allowed:
                raise Error(f"{where} code `{name}` is `{place}`; expected one of {', '.join(allowed)}")
        places.update(table)
    return places


class Platform:
    def __init__(self, src):
        self.src = Path(src)

    @staticmethod
    def from_env():
        src = os.environ.get("DEVKIT_SRC")
        if not src:
            raise Error("DEVKIT_SRC is not set; run inside the devShell")
        return Platform(src)

    def crates(self):
        return self.src / "crates"

    def load(self, layer, name):
        path = self.crates() / layer / name / f"{layer}.toml"
        if not path.is_file():
            raise Error(f"unknown {layer} `{name}` ({path} not found)")
        try:
            data = tomllib.loads(path.read_text())
        except tomllib.TOMLDecodeError as e:
            raise Error(f"{path}: {e}")
        allowed, required = KEYS[layer]
        check_keys(path, data, allowed, required)
        return data

    def names(self, layer):
        return sorted(d.name for d in (self.crates() / layer).iterdir() if (d / f"{layer}.toml").is_file())

    def resolve(self, target):
        board_name = target.board
        board = self.load("board", board_name)
        soc_name = board["soc"]
        soc = self.load("soc", soc_name)
        if len(soc["archs"]) != 1:
            raise Error(f"soc `{soc_name}` has several archs; choosing one is not supported yet")
        arch_name = soc["archs"][0]
        has = sorted(set(soc.get("has", [])) | set(board.get("has", [])))

        memory = resolve_memory(merge(soc["memory"], board.get("memory", {})))
        boot_modes = merge(soc["boot-mode"], board.get("boot-mode", {}))
        items, board_values = config_items(soc_name, soc, board_name, board)
        config = resolve_config(items, boot_modes, [
            (f"board `{board_name}`", board_values),
            ("target", target.config),
        ])

        def find(where, name):
            if name not in memory:
                raise Error(f"{where}: no memory `{name}`")
            return memory[name]

        check_keys("bootloader", soc["bootloader"], {"flash", "sram", "partition-table"},
                   required={"flash", "sram", "partition-table"})
        bootloader = {}
        for name in ("flash", "sram"):
            table = soc["bootloader"][name]
            check_keys(f"bootloader `{name}`", table, {"memory", "offset", "length"}, required={"offset", "length"})
            whole = find("bootloader", table.get("memory", name))
            if table["offset"] + table["length"] > whole.length:
                raise Error(f"bootloader `{name}` does not fit in memory `{whole.name}`")
            bootloader[name] = Memory(whole.name, whole.origin + table["offset"], table["length"], whole.xip)
        if bootloader["flash"].name != "flash":
            raise Error("bootloader `flash` has to be in memory `flash`")
        flash = memory["flash"]
        partition_table = Memory("flash", flash.origin + soc["bootloader"]["partition-table"], partitions.TABLE_SIZE,
                                 flash.xip)
        if not (bootloader["flash"].origin <= partition_table.origin
                and partition_table.end <= bootloader["flash"].end):
            raise Error("bootloader `partition-table` is not within bootloader `flash`")

        align = soc["partition-align"]
        check_keys("partition-align", align, set(partitions.KINDS), required=set(partitions.KINDS))
        parts = partitions.resolve(target.partitions, bootloader["flash"].end - flash.origin, flash.length, align)
        app = next(p for p in parts if p.kind == "app")
        app_flash = Memory("flash", flash.origin + app.offset, app.size, flash.xip)

        mode = boot_modes[config["boot-mode"]]
        where = f"boot-mode `{config['boot-mode']}`"
        check_keys(where, mode, {"code", "data"}, required={"code", "data"})
        code, data = find(where, mode["code"]), find(where, mode["data"])
        if code.xip and code.name != app_flash.name:
            raise Error(f"{where}: the application is stored in `{app_flash.name}`, not `{code.name}`")
        if data.xip:
            raise Error(f"{where}: memory `{data.name}` is not writable")

        code_memory = soc["code-memory"]
        check_keys("code-memory", code_memory, set(code_memory), required={"ram"})
        memories = {}
        for place, name in code_memory.items():
            if place == NORMAL:
                raise Error(f"code-memory `{place}`: the name is reserved")
            memories[place] = find("code-memory", name)
            if memories[place].xip:
                raise Error(f"code-memory: memory `{name}` is not writable")
        places = resolve_code([
            (f"soc `{soc_name}`", soc["code"]),
            (f"board `{board_name}`", board.get("code", {})),
            ("target", target.code),
        ], [NORMAL, *code_memory])
        # Otherwise, all code is in RAM anyway.
        ram_groups = ["ram", *sorted(n for n, place in places.items() if place == "ram")] if code.xip else []
        other_places = []
        for place in code_memory:
            groups = sorted(n for n, p in places.items() if p == place)
            if place != "ram" and groups:
                other_places.append((place, memories[place], groups))

        choices = [name for name, item in items.items() if item.get("type") != "int"]
        return Resolved(arch_name, soc_name, board_name, self.load("arch", arch_name), has, memory,
                        bootloader["flash"], bootloader["sram"], partition_table, parts, app_flash, code, data,
                        config, choices,
                        memories["ram"], ram_groups, other_places)

    def check_cfgs(self):
        """`--check-cfg` values covering every arch, soc and board, so code for
        other targets does not warn."""
        cfgs = {layer: set(self.names(layer)) for layer in ("arch", "soc", "board")}
        for layer in ("soc", "board"):
            for name in cfgs[layer]:
                data = self.load(layer, name)
                cfgs.setdefault("has", set()).update(data.get("has", []))
                cfgs.setdefault("boot-mode", set()).update(data.get("boot-mode", {}))
                for item, table in data.get("config", {}).items():
                    if isinstance(table, dict):
                        cfgs.setdefault(item, set()).update(map(str, table.get("values", [])))

        def quoted(values):
            return ", ".join(f'"{v}"' for v in sorted(values))

        return [f"cfg({cfg_name(name)}, values({quoted(values)}))" for name, values in cfgs.items() if values]


def cfg_name(name):
    return "devkit_" + name.replace("-", "_")
