# The arch, soc and board layers under $DEVKIT_SRC/crates, each described by
# crates/<layer>/<name>/<layer>.toml.
import os
import tomllib
from dataclasses import dataclass
from pathlib import Path

from .error import Error, check_keys

KEYS = {
    "arch": ({"triple", "toolchain", "link-args"}, {"triple", "toolchain"}),
    "soc": ({"archs", "has", "host-tools", "openocd"}, {"archs"}),
    "board": ({"soc", "has"}, {"soc"}),
}


@dataclass
class Resolved:
    arch_name: str
    soc_name: str
    board_name: str
    arch: dict
    soc: dict
    has: list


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

    def resolve(self, board_name):
        board = self.load("board", board_name)
        soc = self.load("soc", board["soc"])
        if len(soc["archs"]) != 1:
            raise Error(f"soc `{board['soc']}` has several archs; choosing one is not supported yet")
        arch_name = soc["archs"][0]
        has = sorted(set(soc.get("has", [])) | set(board.get("has", [])))
        return Resolved(arch_name, board["soc"], board_name, self.load("arch", arch_name), soc, has)

    def check_cfgs(self):
        """`--check-cfg` values covering every arch, soc and board, so code for
        other targets does not warn."""
        has = set()
        for layer in ("soc", "board"):
            for name in self.names(layer):
                has.update(self.load(layer, name).get("has", []))

        def values(names):
            return ", ".join(f'"{n}"' for n in sorted(names))

        cfgs = [f"cfg(devkit_{layer}, values({values(self.names(layer))}))" for layer in ("arch", "soc", "board")]
        if has:
            cfgs.append(f"cfg(devkit_has, values({values(has)}))")
        return cfgs
