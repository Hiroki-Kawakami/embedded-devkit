# Loads an ELF into the target's RAM over the debug probe and starts it.
import struct
import subprocess
from pathlib import Path

from .error import Error, check_keys


def entry(elf):
    header = Path(elf).read_bytes()[:0x1c]
    if len(header) < 0x1c or header[:4] != b"\x7fELF" or header[4] != 1 or header[5] != 1:
        raise Error(f"{elf}: not a 32-bit little-endian ELF")
    return struct.unpack_from("<I", header, 0x18)[0]


def openocd(config, elf):
    check_keys("soc openocd", config, {"interface", "target", "adapter-khz"}, required={"interface", "target"})
    commands = []
    if "adapter-khz" in config:
        commands.append(f"adapter speed {config['adapter-khz']}")
    commands += [
        "init",
        "reset halt",
        f"load_image {{{Path(elf).resolve()}}}",
        # Reset sets SP and VTOR itself; only the PC is needed. Bit 0 is the Thumb bit.
        f"resume {entry(elf) & ~1:#x}",
        "shutdown",
    ]
    args = ["openocd", "-f", config["interface"], "-f", config["target"]]
    for command in commands:
        args += ["-c", command]
    try:
        return subprocess.run(args).returncode
    except FileNotFoundError:
        raise Error("openocd is not in this devShell")


def load(resolved, elf):
    if "openocd" in resolved.soc:
        return openocd(resolved.soc["openocd"], elf)
    raise Error(f"soc `{resolved.soc_name}` has no way to load an image")
