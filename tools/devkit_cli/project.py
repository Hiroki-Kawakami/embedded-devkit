# A project: the nearest devkit.toml and its targets.
import tomllib
from dataclasses import dataclass
from pathlib import Path

from .error import Error, check_keys

FILE = "devkit.toml"


@dataclass
class Target:
    board: str
    runner: str | None
    config: dict
    code: dict
    # The entries of devkit.toml, with paths of images from its directory;
    # None for the default.
    partitions: list | None


def partition_entries(where, root, entries):
    if entries is None:
        return None
    if not isinstance(entries, list) or not all(isinstance(e, dict) for e in entries):
        raise Error(f"{where}: `partitions` has to be an array of tables")
    return [{**e, "image": root / e["image"]} if "image" in e else e for e in entries]


class Project:
    def __init__(self, root, default, targets):
        self.root = root
        self.default = default
        self.targets = targets

    @staticmethod
    def find(dir):
        dir = Path(dir).resolve()
        root = next((d for d in [dir, *dir.parents] if (d / FILE).is_file()), None)
        if root is None:
            raise Error(f"no {FILE} at or above {dir}")
        path = root / FILE
        try:
            data = tomllib.loads(path.read_text())
        except tomllib.TOMLDecodeError as e:
            raise Error(f"{path}: {e}")
        check_keys(path, data, {"default", "partitions", "targets"})
        partitions = partition_entries(path, root, data.get("partitions"))
        targets = {}
        for name, t in data.get("targets", {}).items():
            where = f"{path}: target `{name}`"
            check_keys(where, t, {"board", "runner", "config", "code", "partitions"}, required={"board"})
            own = partition_entries(where, root, t.get("partitions"))
            targets[name] = Target(t["board"], t.get("runner"), t.get("config", {}), t.get("code", {}),
                                   partitions if own is None else own)
        default = data.get("default")
        if default is not None and default not in targets:
            raise Error(f"{path}: default target `{default}` is not defined")
        return Project(root, default, targets)

    def target(self, name=None):
        """`name`, else the default target, else the only one."""
        name = name or self.default
        if name is None:
            if len(self.targets) != 1:
                raise Error(f"{FILE} has several targets and no default; name one")
            name = next(iter(self.targets))
        if name not in self.targets:
            raise Error(f"no target `{name}` in {FILE}")
        return name, self.targets[name]
