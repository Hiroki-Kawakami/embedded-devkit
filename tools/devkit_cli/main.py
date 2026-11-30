# embedded-devkit command line, also run as `cargo devkit`. See docs/cli.md.
import os
import subprocess
import sys
from pathlib import Path

from . import settings
from .error import Error
from .platform import Platform
from .project import Project
from .settings import Settings
from .soc import load as load_soc

USAGE = """\
usage: devkit [-C <dir>] <command> [args]

project (the nearest devkit.toml):
  targets                         list the targets
  switch  [target]                write .cargo/config.toml for the target, so
                                  plain cargo and rust-analyzer build it
  build   [target] [cargo args]   cargo build for the target, leaving the
                                  switched target as it is
  run     [target] [--runner R] [cargo args]
                                  cargo run: build, then start it with a runner
                                  of the soc (default: the target's `runner`)
  flash   [target] [--runner R] [cargo args]
                                  build, then write it to flash without
                                  starting it

cargo's runner:
  runner  [--flash] [--runner R] <target> <elf>
                                  what `run` and `flash` do with the ELF"""


def split_target(args):
    if args and not args[0].startswith("-"):
        return args[0], args[1:]
    return None, args


def take_runner(args):
    """Removes `--runner R`, unless it follows `--`."""
    end = args.index("--") if "--" in args else len(args)
    if "--runner" not in args[:end]:
        return None, args
    i = args.index("--runner")
    if i + 1 >= end:
        raise Error("--runner needs a name")
    return args[i + 1], args[:i] + args[i + 2:]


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
    s.generate()
    path = project.root / settings.CONFIG
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(s.config_toml())
    print(f"switched to {name} ({s.triple})")
    return 0


def cargo(project, command, name, cargo_args, runner_options=()):
    platform = Platform.from_env()
    name, target = project.target(name or settings.active(project))
    s = Settings(project, name, target, platform)
    settings.link_crates(project, platform)
    s.generate()
    env = {**os.environ, **s.env(*runner_options)}
    return subprocess.run(["cargo", command, *cargo_args], cwd=project.root, env=env).returncode


def execute(project, name, elf, runner, flash):
    name, target = project.target(name)
    s = Settings(project, name, target, Platform.from_env())
    s.generate()
    soc = load_soc(s)
    soc.execute("flasher" if flash else "runner", soc.runner_name(runner or target.runner), Path(elf).resolve())
    return 0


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
        return cargo(Project.find(dir), "build", name, cargo_args)
    if command in ("run", "flash"):
        runner, rest = take_runner(rest)
        name, cargo_args = split_target(rest)
        options = ["--flash"] if command == "flash" else []
        options += ["--runner", runner] if runner else []
        return cargo(Project.find(dir), "run", name, cargo_args, options)
    if command == "runner":
        flash = rest[:1] == ["--flash"]
        rest = rest[1:] if flash else rest
        runner, rest = take_runner(rest) if rest[:1] == ["--runner"] else (None, rest)
        if len(rest) < 2:
            raise Error("usage: devkit runner [--flash] [--runner R] <target> <elf>")
        return execute(Project.find(dir), rest[0], rest[1], runner, flash)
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
