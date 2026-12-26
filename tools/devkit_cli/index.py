# The crates that builds can use: each directory with a devkit.ncl under
# $DEVKIT_SRC/crates and where the project has its own, by the name in the file.
import json
import os
from dataclasses import dataclass
from pathlib import Path

from . import nickel
from .changes import Hashes, fingerprint
from .error import Error

FILE = "devkit.ncl"
# What a project that is no crate goes by. No crate can have the name.
PROJECT = "devkit.project"
# The directories of a project that have crates.
CRATE_DIRS = ("apps", "crates")


@dataclass(frozen=True)
class Crate:
    """What a devkit.ncl describes: a crate, or a project."""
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
    """What each file says about its crate, from `cache` (a JSON file) while the
    files and the library are as they were."""
    stamp = fingerprint(["describe"], [nickel.LIBRARY, *paths], [], Hashes())
    try:
        cached = json.loads(cache.read_text())
        if stamp is not None and cached.get("stamp") == stamp:
            return cached["files"]
    except (OSError, ValueError):
        pass
    body = "{\n" + "".join(
        f"  {nickel.literal(path)} = devkit.describe (import {nickel.literal(path)}),\n" for path in paths) + "}"
    files = nickel.export(nickel.entry(body), cache.with_suffix(".ncl"))
    cache.write_text(json.dumps({"stamp": stamp, "files": files}))
    return files


def is_project(described):
    return described["layer"] == "project" or described["layer"] == "app" and bool(described["targets"])


class Index:
    def __init__(self, crates):
        self.crates = crates

    @staticmethod
    def load(work, project=None, external=()):
        """The crates of $DEVKIT_SRC and, if given, of the project with the
        devkit.ncl `project`: its own, those in its `CRATE_DIRS`, and those in
        the directories `external`, which are relative to it. `work` is a
        directory for the CLI's own files."""
        paths = scan(devkit_src() / "crates")
        if project is not None:
            paths += [project, *(path for dir in CRATE_DIRS for path in scan(project.parent / dir))]
            for dir in external:
                found = scan(project.parent / dir)
                if not found:
                    raise Error(f"{project}: external_crates: there is no {FILE} in {dir}")
                paths += found
        # A directory may be in another one that is named.
        paths = list({path.resolve(): path for path in paths}.values())
        files = describe(paths, work / "index.json")
        crates = {}
        for path in paths:
            data = files[str(path)]
            if data["external_crates"] and not is_project(data):
                raise Error(f"{path}: `external_crates` has to be next to the `targets` of the project")
            if data["layer"] == "project" and path != project:
                # Another project, in a directory with crates.
                continue
            name = data["name"] or PROJECT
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
