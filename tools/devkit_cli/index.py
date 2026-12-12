# The crates that builds can use: each directory with a devkit.ncl under
# $DEVKIT_SRC/crates, and the project's own, by the name in the file.
import hashlib
import json
import os
from dataclasses import dataclass
from pathlib import Path

from . import nickel
from .error import Error

FILE = "devkit.ncl"


@dataclass(frozen=True)
class Crate:
    name: str
    dir: Path
    layer: str
    targets: list
    default_target: str | None
    test_targets: list

    @property
    def file(self):
        return self.dir / FILE


def devkit_src():
    src = os.environ.get("DEVKIT_SRC")
    if not src:
        raise Error("DEVKIT_SRC is not set; run inside the devShell")
    return Path(src)


def scan(root):
    """The devkit.ncl files under `root`, leaving out build directories."""
    found = []
    for dir, subdirs, files in os.walk(root):
        subdirs[:] = sorted(d for d in subdirs if d != "target" and not d.startswith("."))
        if FILE in files:
            found.append(Path(dir) / FILE)
    return found


def describe(paths, cache):
    """The name, layer and targets of each file, from `cache` (a JSON file)
    while the files and the library are as they were."""
    stamp = hashlib.sha256()
    for path in [nickel.LIBRARY, *paths]:
        st = path.stat()
        stamp.update(f"{path}\0{st.st_mtime_ns}\0{st.st_size}\n".encode())
    stamp = stamp.hexdigest()
    try:
        cached = json.loads(cache.read_text())
        if cached.get("stamp") == stamp:
            return cached["files"]
    except (OSError, ValueError):
        pass
    body = "{\n" + "".join(
        f"  {nickel.literal(path)} = devkit.describe (import {nickel.literal(path)}),\n" for path in paths) + "}"
    files = nickel.export(nickel.entry(body), cache.with_suffix(".ncl"))
    cache.write_text(json.dumps({"stamp": stamp, "files": files}))
    return files


class Index:
    def __init__(self, crates):
        self.crates = crates

    @staticmethod
    def load(work, extra=()):
        """The crates of $DEVKIT_SRC and the devkit.ncl files `extra`. `work` is
        a directory for the CLI's own files."""
        paths = scan(devkit_src() / "crates") + [Path(p) for p in extra]
        files = describe(paths, work / "index.json")
        crates = {}
        for path in paths:
            data = files[str(path)]
            name = data["name"]
            if name in crates:
                raise Error(f"two crates are named `{name}`: {crates[name].file} and {path}")
            crates[name] = Crate(name, path.parent, data["layer"], data["targets"], data["default_target"],
                                 data["test_targets"])
        return Index(crates)

    def get(self, name, needed_by=None):
        if name not in self.crates:
            by = f" (a dependency of `{needed_by}`)" if needed_by else ""
            raise Error(f"no crate `{name}`{by}")
        return self.crates[name]
