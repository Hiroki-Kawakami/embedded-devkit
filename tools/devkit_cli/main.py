# embedded-devkit command line. See docs/cli.md.
import sys
from pathlib import Path

from . import monitor, rustproject, test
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
  build   [target] [--debug]       build the application of the target, its
                                   bootloader and the images for the flash
  run     [target] [--runner R] [--port P] [--script FILE] [--plain] [--debug]
          [-- args]                build, then start it with a runner of the
                                   soc (default: the target's `runner`), which
                                   may take arguments, and show it as `monitor`
                                   does, or carry out a script and end
  flash   [target] [--runner R] [--port P] [--debug]
                                   build, then write it to flash without
                                   starting it

the program that runs on the board or in the simulator:
  monitor [target] [--port P] [--plain] [--debug]
                                   show its logs and output, and send it
                                   commands and input
  script  [target] FILE [--port P] [--debug]
                                   carry out the commands in a file
  cmd     [target] LINE... [--port P]
                                   carry out commands, each of them quoted

  clippy  [target] [crate...] [--debug] [-- args]
                                   check the application, or the crates of the
                                   target that are named, with clippy

crates:
  test    [crate...] [--target T] [-- args]
                                   build and run the tests of the crates (all
                                   that have test_targets) for each of their
                                   test targets, or for T
  clippy  --tests [crate...] [-- args]
                                   check the crates with their tests, for the
                                   test targets without a board"""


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
    soc = load_soc(target, profile)
    soc.build(elf)
    print(f"    finished {elf}", flush=True)
    return soc, elf


def split_args(rest):
    """What comes before `--`, and what after."""
    if "--" not in rest:
        return rest, []
    i = rest.index("--")
    return rest[:i], rest[i + 1:]


def crates_of(dir):
    """The crates and the work directory, of the project if there is one."""
    try:
        project = Project.find(dir)
        return project.index, project.work
    except Error:
        work = Path(dir).resolve() / "target" / "devkit"
        return Index.load(work), work


def clippy(dir, rest):
    rest, args = split_args(rest)
    tests, rest = take(rest, "--tests")
    debug, rest = take(rest, "--debug")
    if any(a.startswith("-") for a in rest):
        raise Error("usage: devkit clippy [target] [crate...] [--debug] [-- args], "
                    "or devkit clippy --tests [crate...] [-- args]")
    if tests:
        test.run(*crates_of(dir), rest, None, args, lint=True)
        return 0
    project = Project.find(dir)
    name, crates = (rest[0], rest[1:]) if rest and rest[0] in project.app.targets else (None, rest)
    target = Target(project, project.target(name))
    target.lint("debug" if debug else "release", crates or [project.app.name], args)
    return 0


def flash(dir, rest):
    debug, rest = take(rest, "--debug")
    runner, rest = take(rest, "--runner", value=True)
    port, rest = take(rest, "--port", value=True)
    name = one_target(rest, "flash [target] [--runner R] [--port P] [--debug]")
    soc, elf = build_target(Project.find(dir), name, debug)
    soc.flash(soc.runner_name(runner or soc.resolved.runner), elf, port)
    return 0


def run_target(dir, rest):
    rest, args = split_args(rest)
    debug, rest = take(rest, "--debug")
    plain, rest = take(rest, "--plain")
    runner, rest = take(rest, "--runner", value=True)
    port, rest = take(rest, "--port", value=True)
    script, rest = take(rest, "--script", value=True)
    name = one_target(rest, "run [target] [--runner R] [--port P] [--script FILE] [--plain] [--debug] [-- args]")
    if script and not Path(script).is_file():
        raise Error(f"there is no script {script}")
    soc, elf = build_target(Project.find(dir), name, debug)
    return soc.run(soc.runner_name(runner or soc.resolved.runner), elf, args, port, script, plain)


def running(project, name, debug, port):
    """The options of devkit-monitor for the program that runs, and its ELF."""
    target = Target(project, project.target(name))
    profile = "debug" if debug else "release"
    return load_soc(target, profile).connection(port), target.elf(profile)


def show(dir, rest):
    debug, rest = take(rest, "--debug")
    plain, rest = take(rest, "--plain")
    port, rest = take(rest, "--port", value=True)
    name = one_target(rest, "monitor [target] [--port P] [--plain] [--debug]")
    return monitor.execute(monitor.command(*running(Project.find(dir), name, debug, port), plain=plain))


def script(dir, rest):
    debug, rest = take(rest, "--debug")
    port, rest = take(rest, "--port", value=True)
    if not 1 <= len(rest) <= 2 or any(a.startswith("-") for a in rest):
        raise Error("usage: devkit script [target] FILE [--port P] [--debug]")
    name = rest[0] if len(rest) == 2 else None
    return monitor.execute(monitor.command(*running(Project.find(dir), name, debug, port), script=rest[-1]))


def cmd(dir, rest):
    port, rest = take(rest, "--port", value=True)
    project = Project.find(dir)
    name, lines = (rest[0], rest[1:]) if rest and rest[0] in project.app.targets else (None, rest)
    if not lines:
        raise Error("usage: devkit cmd [target] LINE... [--port P]")
    connection, _ = running(project, name, False, port)
    return monitor.execute([monitor.tool(), "cmd", *connection, "--", *lines])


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
    for_program = {"run": run_target, "flash": flash, "monitor": show, "script": script, "cmd": cmd}
    if command in for_program:
        return for_program[command](dir, rest)
    if command == "test":
        rest, test_args = split_args(rest)
        only, rest = take(rest, "--target", value=True)
        if any(a.startswith("-") for a in rest):
            raise Error("usage: devkit test [crate...] [--target T] [-- args]")
        test.run(*crates_of(dir), rest, only, test_args)
        return 0
    if command == "clippy":
        return clippy(dir, rest)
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
