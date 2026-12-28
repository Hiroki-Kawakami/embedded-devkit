# Which devices to use for a target: those that the options name, or that
# `devkit use` keeps, by their paths, serial numbers or names.
import json
import os
import re
from dataclasses import dataclass
from pathlib import Path

from . import openocd, usb
from .error import Error

NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")


@dataclass(frozen=True)
class Devices:
    """The path of a port or a serial number for each use, or None to find it."""
    console: str | None = None
    flash: str | None = None
    debugger: str | None = None


def read(path):
    try:
        return json.loads(path.read_text())
    except FileNotFoundError:
        return {}
    except ValueError as e:
        raise Error(f"{path}: {e}")


def write(path, table):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(table, indent=2, sort_keys=True) + "\n")


def names_file():
    base = os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config"
    return Path(base) / "embedded-devkit" / "devices.json"


def used_file(project):
    return project.work / "devices.json"


def device_id(name, connected):
    """What to remember a connected device by: its serial number, or its path if
    that would not tell which it is."""
    device = usb.find(name, connected)
    if device is None or not (device.ports or openocd.is_debugger(device)):
        if name.startswith("/") and Path(name).exists():
            return name
        raise Error(f"{name} is not connected, or has neither a serial port nor a debugger")
    one_port = len(device.ports) < 2 or name not in device.ports
    if device.serial and one_port and sum(d.serial == device.serial for d in connected) == 1:
        return device.serial
    if not device.ports:
        raise Error(f"{device} has nothing to tell it from others by")
    return name if name in device.ports else device.ports[0]


def set_name(name, device):
    if not NAME.fullmatch(name):
        raise Error(f"`{name}` cannot be a name: use letters, digits, `.`, `_` and `-`")
    connected = usb.devices()
    if usb.find(name, connected):
        raise Error(f"`{name}` is the serial number of a device")
    names = read(names_file())
    names[name] = device_id(names.get(device, device), connected)
    write(names_file(), names)
    return names[name]


def remove_name(name):
    names = read(names_file())
    if name not in names:
        raise Error(f"no device has the name `{name}`")
    del names[name]
    write(names_file(), names)


def names_of(serial, path):
    """The names of the device with this serial number or path of a port."""
    return sorted(name for name, id in read(names_file()).items() if id in (serial, path) and id)


def table():
    """The lines that list the connected devices."""
    names = read(names_file())
    rows = []
    for device in usb.devices():
        if not (device.ports or openocd.is_debugger(device)):
            continue
        named = sorted(n for n, id in names.items() if id == device.serial or id in device.ports)
        rows.append((", ".join(device.ports), device.id, device.serial, ", ".join(named), *device.names[:1]))
    if not rows:
        return ["no devices are connected"]
    rows = [("PORT", "USB ID", "SERIAL NUMBER", "NAME", "PRODUCT"), *sorted(rows)]
    rows = [[cell or "-" for cell in (*row, "")[:5]] for row in rows]
    widths = [max(len(row[i]) for row in rows) for i in range(4)] + [0]
    return ["  ".join(cell.ljust(width) for cell, width in zip(row, widths)).rstrip() for row in rows]


def used(project, target):
    """What `target` keeps to: for each use, a name or an ID of a device."""
    return read(used_file(project)).get(target, {})


def use(project, target, wanted):
    """Makes `target` keep to the `wanted` devices, besides those for other
    uses, or to none if it is None."""
    all = read(used_file(project))
    if wanted is None:
        all.pop(target, None)
    else:
        names, connected = read(names_file()), usb.devices()
        for kind, device in wanted.items():
            kept = {"name": device} if device in names else {"id": device_id(device, connected)}
            all.setdefault(target, {})[kind] = kept
    write(used_file(project), all)


def shown(kept):
    return kept.get("name") or kept["id"]


def by_use(port, console_port, flash_port, debugger):
    """The devices that the options name, by their uses."""
    named = {"console": console_port or port, "flash": flash_port or port, "debugger": debugger}
    return {kind: device for kind, device in named.items() if device}


def select(named, variable, kept):
    """The devices of the options, `by_use`, else the one that an environment
    variable names, else those that the target keeps to."""
    names = read(names_file())

    def device(kind):
        name = named.get(kind) or (variable if kind != "debugger" else None)
        if name:
            return names.get(name, name)
        if kind not in kept:
            return None
        if "id" in kept[kind]:
            return kept[kind]["id"]
        name = kept[kind]["name"]
        if name not in names:
            raise Error(f"no device has the name `{name}`, which `devkit use` keeps for the target")
        return names[name]
    return Devices(device("console"), device("flash"), device("debugger"))
