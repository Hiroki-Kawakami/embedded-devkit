# embedded-devkit command line. See docs/cli.md.
import sys
from pathlib import Path

from . import rustproject, test
from .context import Target
from .error import Error
from .index import Index
from .project import Project
from .soc import load as load_soc

USAGE = """\
usage: devkit [-C <dir>] <command> [args]

project (the nearest devkit.ncl of an app):
  targets                          list the targets
  switch  [target]                 make the target the one to use, and write
                                   rust-project.json for it
  build   [target] [--debug]       build the application of the target
  run     [target] [--runner R] [--debug]
                                   build, then start it with a runner of the
                                   soc (default: the target's `runner`)
  flash   [target] [--runner R] [--debug]
                                   build, then write it to flash without
                                   starting it

crates:
  test    [crate...] [--target T] [-- args]
                                   build and run the tests of the crates (all
                                   that have test_targets) for each of their
                                   test targets, or for T"""


def take(args, flag, value=False):
    """Removes `flag` (with its value if `value`) from `args`, and returns what
    it had (True/False for one without a value) and the rest."""
    if flag not in args:
        return (None if value else False), args
    i = args.index(flag)
    if not value:
        return True, args[:i] + args[i + 1:]
    if i + 1 >= len(args):
        raise Error(f"{flag} needs a value")
    return args[i + 1], args[:i] + args[i + 2:]


def one_target(args, usage):
    if len(args) > 1 or any(a.startswith("-") for a in args):
        raise Error(f"usage: devkit {usage}")
    return args[0] if args else None


def targets(project):
    switched = project.switched()
    for name in project.app.targets:
        marks = [m for m, on in [("default", name == project.app.default_target), ("switched", name == switched)]
                 if on]
        print(name + (f" ({', '.join(marks)})" if marks else ""))
    return 0


def switch(project, name):
    name = project.target(name) if name else project.target(project.app.default_target)
    target = Target(project, name)
    project.switch(name)
    path = rustproject.write(target, "release")
    print(f"switched to {name}; wrote {path}")
    return 0


def build_target(project, name, debug):
    name = project.target(name)
    target = Target(project, name)
    profile = "debug" if debug else "release"
    elf = target.build_app(profile)
    if project.switched() is None and not (project.root / "rust-project.json").exists():
        rustproject.write(target, profile)
    print(f"    finished {elf}", flush=True)
    return target, elf


def execute(project, name, runner, debug, flash):
    target, elf = build_target(project, name, debug)
    soc = load_soc(target)
    soc.execute("flasher" if flash else "runner", soc.runner_name(runner or target.resolved.runner), elf)
    return 0


def run(args):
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
        return switch(Project.find(dir), one_target(rest, "switch [target]"))
    if command == "build":
        debug, rest = take(rest, "--debug")
        build_target(Project.find(dir), one_target(rest, "build [target] [--debug]"), debug)
        return 0
    if command in ("run", "flash"):
        debug, rest = take(rest, "--debug")
        runner, rest = take(rest, "--runner", value=True)
        name = one_target(rest, f"{command} [target] [--runner R] [--debug]")
        return execute(Project.find(dir), name, runner, debug, command == "flash")
    if command == "test":
        test_args = []
        if "--" in rest:
            i = rest.index("--")
            rest, test_args = rest[:i], rest[i + 1:]
        only, rest = take(rest, "--target", value=True)
        if any(a.startswith("-") for a in rest):
            raise Error("usage: devkit test [crate...] [--target T] [-- args]")
        try:
            project = Project.find(dir)
            work, index = project.work, project.index
        except Error:
            work = Path(dir).resolve() / "target" / "devkit"
            index = Index.load(work)
        test.run(index, work, rest, only, test_args)
        return 0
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
