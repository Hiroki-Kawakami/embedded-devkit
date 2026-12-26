# The USB devices that are connected, as the system describes them.
import plistlib
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

from .error import Error


@dataclass(frozen=True)
class Device:
    # "<vendor>:<product>".
    id: str
    # Empty if it has none.
    serial: str
    # The product, and those of its interfaces that have a name.
    names: tuple
    # The paths of its serial ports.
    ports: tuple

    def __str__(self):
        number = f"serial number {self.serial}" if self.serial else "no serial number"
        return f"{self.names[0] if self.names else self.id} ({number})"


def from_ioreg(roots):
    """Of the registry entries below `roots`."""
    found = {}

    def visit(entry, device):
        # One that has just been connected has no ID yet.
        if entry.get("IOObjectClass") == "IOUSBHostDevice" and "idVendor" in entry and "idProduct" in entry:
            device = found.setdefault(entry["IORegistryEntryID"], {"names": [], "ports": []})
            device["id"] = f"{entry['idVendor']:04x}:{entry['idProduct']:04x}"
            device["serial"] = entry.get("USB Serial Number", "")
        if device is not None:
            for key, list in [("USB Product Name", "names"), ("USB Interface Name", "names"), ("kUSBString", "names"),
                              ("IOCalloutDevice", "ports")]:
                if entry.get(key) and entry[key] not in device[list]:
                    device[list].append(entry[key])
        for child in entry.get("IORegistryEntryChildren", []):
            visit(child, device)

    for root in roots:
        visit(root, None)
    return [Device(d["id"], d["serial"], tuple(d["names"]), tuple(d["ports"])) for d in found.values()]


def from_sysfs(root):
    """Of the directory `root`, /sys/bus/usb/devices."""
    def text(path):
        return path.read_text(errors="replace").strip() if path.is_file() else ""

    found = []
    for dir in sorted(p for p in root.iterdir() if (p / "idVendor").is_file()):
        interfaces = sorted(root.glob(f"{dir.name}:*"))
        names = [text(dir / "product"), *(text(i / "interface") for i in interfaces)]
        ports = [f"/dev/{tty.name}" for i in interfaces for tty in [*i.glob("tty/tty*"), *i.glob("ttyUSB*")]]
        found.append(Device(f"{text(dir / 'idVendor')}:{text(dir / 'idProduct')}", text(dir / "serial"),
                            tuple(n for n in names if n), tuple(ports)))
    return found


def devices():
    if sys.platform != "darwin":
        return from_sysfs(Path("/sys/bus/usb/devices"))
    output = subprocess.run(["ioreg", "-a", "-l", "-r", "-c", "IOUSBHostDevice"], capture_output=True).stdout
    return from_ioreg(plistlib.loads(output)) if output else []


def find(name, connected):
    """The one of `connected` that `name`, the path of a serial port or a serial
    number, stands for, or None."""
    return next((d for d in connected if name == d.serial or name in d.ports), None)


def check_only(found, what, option):
    if len(found) > 1:
        names = "".join(f"\n  {device}" for device in found)
        raise Error(f"there are several of {what}; choose one with {option}:{names}")


def choose(name, matches, what, option):
    """The device that `name`, the path of a serial port or a serial number,
    stands for, or without one, the only one that `matches`. None if no device
    has the serial number."""
    connected = devices()
    found = [d for d in connected if matches(d)]
    if not name:
        if not found:
            raise Error(f"there is no {what}")
        check_only(found, what, option)
        return found[0]
    named = find(name, connected)
    if named is None:
        if name.startswith("/"):
            raise Error(f"there is no serial port {name}")
        return None
    if named not in found:
        raise Error(f"{name} is not a {what}, but {named}; choose one with {option}")
    if not named.serial and len(found) > 1:
        raise Error(f"{name} has no serial number to tell it from the others by")
    return named


def board_with(ids):
    return f"board with the USB ID {' or '.join(ids)}"


def board(name, ids, option):
    """The serial number of the board that `name` stands for, or of the only one
    with one of the USB IDs `ids`. None if it has none."""
    device = choose(name, lambda d: d.id in ids, board_with(ids), option)
    # A tool may know a board by a number that it does not have over USB.
    return (device.serial or None) if device else name


def check_only_port(ids, option):
    """That not several boards with one of `ids` have a serial port."""
    check_only([d for d in devices() if d.id in ids and d.ports], board_with(ids), option)


def can_be_board(name, ids):
    """Whether `name` stands for a device with one of `ids`, or for one that is
    not connected now."""
    device = find(name, devices())
    return device is None or device.id in ids


def is_only_board(name, ids):
    """Whether the device of `name` is the only one with one of `ids`."""
    connected = devices()
    return [d for d in connected if d.id in ids] == [find(name, connected)]


def same(a, b):
    """Whether two names stand for the same port."""
    if a == b or a.startswith("/") and b.startswith("/"):
        return a == b
    connected = devices()
    device = find(a, connected)
    return device is not None and device == find(b, connected)
