# embedded-devkit command line, also run as `cargo devkit`. See README.md.
import os
import subprocess
import sys

from . import settings
from .error import Error
from .platform import Platform
from .project import Project
from .settings import Settings

USAGE = """\
usage: devkit [-C <dir>] <command> [args]

project (the nearest devkit.toml):
  targets                         list the targets
  switch  [target]                write .cargo/config.toml for the target, so
                                  plain cargo and rust-analyzer build it
  build   [target] [cargo args]   cargo build for the target, leaving the
                                  switched target as it is"""


def split_target(args):
    if args and not args[0].startswith("-"):
        return args[0], args[1:]
    return None, args


def targets(project):
    active = settings.active(project)
    for name, target in project.targets.items():
        marks = [m for m, on in [("default", name == project.default), ("switched", name == active)] if on]
        print(f"{name}: board {target.board}" + (f" ({', '.join(marks)})" if marks else ""))
    return 0


def switch(project, name):
    platform = Platform.from_env()
    name, target = project.target(name)
    s = Settings(project, name, target, platform)
    settings.link_crates(project, platform)
    path = project.root / settings.CONFIG
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(s.config_toml())
    print(f"switched to {name} ({s.triple})")
    return 0


def build(project, name, cargo_args):
    platform = Platform.from_env()
    name, target = project.target(name or settings.active(project))
    s = Settings(project, name, target, platform)
    settings.link_crates(project, platform)
    return subprocess.run(["cargo", "build", *cargo_args], cwd=project.root, env={**os.environ, **s.env()}).returncode


def run(args):
    if args[:1] == ["devkit"]:
        args = args[1:]
    dir = "."
    if args[:1] == ["-C"]:
        if len(args) < 2:
            raise Error("-C needs a directory")
        dir, args = args[1], args[2:]
    if not args:
        print(USAGE)
        return 1
    command, rest = args[0], args[1:]

    if command == "targets":
        return targets(Project.find(dir))
    if command == "switch":
        if len(rest) > 1:
            raise Error("usage: devkit switch [target]")
        return switch(Project.find(dir), rest[0] if rest else None)
    if command == "build":
        name, cargo_args = split_target(rest)
        return build(Project.find(dir), name, cargo_args)
    if command in ("help", "-h", "--help"):
        print(USAGE)
        return 0
    raise Error(f"unknown command `{command}`\n{USAGE}")


def main():
    try:
        sys.exit(run(sys.argv[1:]))
    except Error as e:
        print(f"devkit: {e}", file=sys.stderr)
        sys.exit(1)
