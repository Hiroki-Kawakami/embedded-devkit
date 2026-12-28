# embedded-devkit command line. See docs/cli.md.
import os
import signal
import sys
import time
from pathlib import Path

from . import cockpit, console, devices, monitor, rustproject, summary, terminal, test
from .args import arg, command, overview, parse
from .context import Target
from .error import Error
from .host import Build, check_options
from .index import Index
from .project import NoProject, Project
from .terminal import out, say, style

PROJECT = "project (the nearest devkit.ncl that has targets)"
PROGRAM = "the program that runs on the board or in the simulator"
CRATES = "crates"
DEVICES = "devices, each by the path of its serial port, its serial number or its name"

TARGET = arg("target", nargs="?", help="default: the switched target, or that of devkit.ncl")
DEBUG = arg("--debug", action="store_true", help="the debug build")
VERBOSE = arg("-v", "--verbose", action="store_true", help="show each crate, and all that the tools say")
RUNNER = arg("--runner", metavar="R", help="default: that of the target, or of its soc")
PORT = arg("--port", metavar="D", help="the device for the console and to write to flash through")
CONSOLE_PORT = arg("--console-port", metavar="D", help="that for the console only")
FLASH_PORT = arg("--flash-port", metavar="D", help="that to write to flash through only")
DEBUGGER = arg("--debugger", metavar="D", help="the debugger, for a runner that goes through one")
INSTANCE = arg("--instance", metavar="ID", type=int, help="the simulator, if several run")
SHOWN = [arg("--level", metavar="LEVEL", choices=monitor.LEVELS,
             help=f"show only logs that are at least as severe: {', '.join(monitor.LEVELS)}"),
         arg("--module", metavar="TEXT", default="", help="show only logs of modules that have this in their name"),
         arg("--logs", action="store_true", help="show the logs, but not the standard output"),
         arg("--stdout", action="store_true", help="show the standard output, but not the logs")]


def profile(args):
    return "debug" if args.debug else "release"


def shown(args):
    """What the options of `SHOWN` say, for a `Viewer`."""
    both = args.logs == args.stdout
    return {"level": args.level, "module": args.module, "logs": both or args.logs, "output": both or args.stdout}


@command(PROJECT, "targets")
def targets(args):
    """list the targets"""
    project = Project.find(args.dir)
    switched = project.switched()
    default = project.definition.default_target
    for name in project.definition.targets:
        marks = [m for m, on in [("default", name == default), ("switched", name == switched)] if on]
        shown = style(name, "bold", "green") if name == (switched or default) else name
        out.write(shown + (style(f" ({', '.join(marks)})", "dim") if marks else ""))
    return 0


@command(PROJECT, "switch", arg("target", nargs="?", help="default: that of devkit.ncl"))
def switch(args):
    """make the target the one to use, and write rust-project.json for it"""
    project = Project.find(args.dir)
    name = project.target(args.target or project.definition.default_target)
    target = Target(project, name)
    project.switch(name)
    with target.lock():
        path = rustproject.write(target, "release")
    print(f"switched to {name}; wrote {path}")
    return 0


def named_target(args):
    project = Project.find(args.dir)
    target = Target(project, project.target(args.target))
    return target, target.host


def choose_runner(args, target, host, functions):
    name = host.runner_name(args.runner or target.resolved.runner)
    if name in functions:
        check_options(name, functions[name], args.flash_port, args.debugger)
    return name


def make_cockpit(args, target, runner, build, connection, selected, talk):
    """The window for `build` on the board that the `connection` is to, or in the
    simulator that `runner` starts."""
    host, debugger, simulated = target.host, selected.debugger, target.resolved.console == "socket"
    args.target = target.name

    def run(phase):
        phase("building")
        # The devkit.ncl files may have changed.
        fresh, fresh_host = named_target(args)
        made = build_target(args, fresh, fresh_host)
        # The simulator loads it for the window.
        if not simulated:
            phase("writing")
            fresh_host.start(runner, made, connection, debugger)

    def download():
        host.start(runner, host.last_build(target.resolved, build.dir, build.work), connection, debugger)

    if simulated:
        return cockpit.Cockpit(build.elf, target, profile(args), cockpit.Actions(run), talk,
                               facts=[("Process", os.getpid())], view=console.view_path(target.dir), case=target.case(),
                               **shown(args))
    actions = cockpit.Actions(run, host.reset(runner, build, connection, debugger), download)
    device, facts = connection.describe()
    resetter = host.resetters.get(runner)
    facts.append(("Resets by", resetter.tool if resetter else "the command `reset`"))
    if debugger and host.runners[runner].selects_by == "debugger":
        facts.append(("Debugger", debugger))
    return cockpit.Cockpit(build.elf, target, profile(args), actions, talk, device, facts, **shown(args))


def build_target(args, target, host):
    with target.lock():
        began, images = time.monotonic(), target.image_dir / profile(args)
        programs, changed = target.build(profile(args))
        if target.project.switched() is None and not (target.project.root / "rust-project.json").exists():
            rustproject.write(target, profile(args))
        before = summary.contents(images)
        made = host.make_images(target.resolved, programs, images, target.dir)
        # What runners made there is gone.
        changed = changed or not summary.contents(images).items() <= before.items()
    summary.show(target.title(profile(args)), made, began, changed)
    return made


@command(PROJECT, "build", TARGET, DEBUG, VERBOSE)
def build(args):
    """build the application of the target, its other programs and the images
    for the flash"""
    build_target(args, *named_target(args))
    return 0


@command(PROJECT, "run", TARGET, RUNNER, PORT, CONSOLE_PORT, FLASH_PORT, DEBUGGER,
         arg("--headless", action="store_true", help="show it in the terminal, as `monitor` does"),
         arg("--script", metavar="FILE", help="carry out the commands in the file, and end"), *SHOWN,
         DEBUG, VERBOSE, rest="args")
def run(args):
    """build, then start it with a runner of the soc, which may take arguments,
    and show it in a window, or carry out a script and end"""
    if args.script and not Path(args.script).is_file():
        raise Error(f"there is no script {args.script}")
    target, host = named_target(args)
    needs_console = args.script or target.resolved.console != "none"
    selected = host.select(target, args.port, args.console_port, args.flash_port, args.debugger)
    runner = choose_runner(args, target, host, host.runners)
    connection = (host.console if needs_console else host.connection)(target, selected)
    talk = None
    if not (args.script or args.headless) and needs_console and cockpit.is_there():
        talk = cockpit.Talk()
        terminal.listen(talk)
        talk.phase("building")
    made = build_target(args, target, host)
    if talk:
        talk.phase("writing")
        viewer = make_cockpit(args, target, runner, made, connection, selected, talk)
    elif args.script:
        viewer = monitor.Script(made.elf, args.script, **shown(args))
    else:
        viewer = monitor.Monitor(made.elf, **shown(args))
    return host.run(runner, made, connection, selected.debugger, args.rest, viewer)


@command(PROJECT, "flash", TARGET, RUNNER, PORT, FLASH_PORT, DEBUGGER, DEBUG, VERBOSE)
def flash(args):
    """build, then write it to flash without starting it"""
    target, host = named_target(args)
    selected = host.select(target, args.port, None, args.flash_port, args.debugger)
    runner = choose_runner(args, target, host, host.flashers)
    connection = host.connection(target, selected)
    host.flash(runner, build_target(args, target, host), connection, selected.debugger)
    return 0


def running(project, name, profile, args):
    """The connection to the program that runs, and its ELF."""
    target = Target(project, project.target(name))
    host = target.host
    selected = host.select(target, args.port, args.console_port)
    return host.console(target, selected, args.instance), target.elf(profile)


@command(PROGRAM, "cockpit", TARGET, RUNNER, PORT, CONSOLE_PORT, FLASH_PORT, DEBUGGER, *SHOWN, DEBUG, rest="args")
def open_cockpit(args):
    """show it in a window: the one that runs on the board, or the last build in
    a simulator that this starts, which gets the args. The runner, the debugger
    and the port to write through are for resets"""
    target, host = named_target(args)
    selected = host.select(target, args.port, args.console_port, args.flash_port, args.debugger)
    runner = choose_runner(args, target, host, host.resetters)
    if runner not in host.resetters and (args.flash_port or args.debugger):
        raise Error(f"runner `{runner}` cannot reset the board")
    connection = host.console(target, selected)
    elf = target.elf(profile(args))
    build = Build(target.resolved, {target.resolved.app: elf}, (), target.image_dir / profile(args), target.dir)
    talk = cockpit.Talk()
    terminal.listen(talk)
    viewer = make_cockpit(args, target, runner, build, connection, selected, talk)
    if target.resolved.console != "socket":
        if args.rest:
            raise Error("only a simulator takes arguments")
        return monitor.show(connection, viewer)
    return host.run(runner, build, connection, None, args.rest, viewer)


@command(PROGRAM, "monitor", TARGET, PORT, CONSOLE_PORT, INSTANCE, *SHOWN, DEBUG)
def show(args):
    """show its logs and output, and send it the lines that are typed"""
    connection, elf = running(Project.find(args.dir), args.target, profile(args), args)
    return monitor.show(connection, monitor.Monitor(elf, **shown(args)))


@command(PROGRAM, "script", TARGET, arg("file", metavar="FILE"), PORT, CONSOLE_PORT, INSTANCE,
         DEBUG)
def script(args):
    """carry out the commands in a file"""
    connection, elf = running(Project.find(args.dir), args.target, profile(args), args)
    return monitor.show(connection, monitor.Script(elf, args.file))


def target_first(project, names):
    """The target, if `names` start with one, and the others."""
    return (names[0], names[1:]) if names and names[0] in project.definition.targets else (None, names)


@command(PROGRAM, "cmd", arg("lines", nargs="+", metavar=("[target] LINE", "LINE"),
                        help="what to carry out, after the target if it is not the default"), PORT, CONSOLE_PORT,
         INSTANCE, DEBUG)
def cmd(args):
    """carry out commands, each of them quoted"""
    project = Project.find(args.dir)
    name, lines = target_first(project, args.lines)
    if not lines:
        raise Error("there is no command")
    connection, elf = running(project, name, profile(args), args)
    monitor.command(connection, lines, elf)
    return 0


@command(DEVICES, "devices",
         arg("action", nargs="?", metavar="name|unname", help="give a device a name, for all projects, or remove it"),
         arg("names", nargs="*", metavar=("NAME", "DEVICE")))
def list_devices(args):
    """list those that are connected, or give one a name"""
    match args.action, args.names:
        case None, []:
            heading, *rows = devices.table()
            out.write("\n".join([style(heading, "bold") if rows else heading, *rows]))
        case "name", [name, device]:
            print(f"{name} is {devices.set_name(name, device)}")
        case "unname", [name]:
            devices.remove_name(name)
        case _:
            raise Error("expected `devices`, `devices name NAME DEVICE` or `devices unname NAME`")
    return 0


@command(DEVICES, "use", arg("names", nargs="*", metavar=("[target]", "device"), help="the same as --port"),
         PORT, CONSOLE_PORT, FLASH_PORT, DEBUGGER,
         arg("--clear", action="store_true", help="find the devices again"))
def use(args):
    """make the target keep to devices where the options of a command name none,
    or show those that it keeps to"""
    project = Project.find(args.dir)
    name, others = target_first(project, args.names)
    if len(others) > 1 or others and args.port:
        raise Error("expected a target and one device")
    target = Target(project, project.target(name))
    wanted = devices.by_use(args.port or next(iter(others), None), args.console_port, args.flash_port, args.debugger)
    if args.clear and wanted:
        raise Error("name devices or --clear, not both")
    if target.resolved.console == "socket":
        raise Error("the simulator has no serial port or debugger")
    if wanted or args.clear:
        devices.use(project, target.name, wanted or None)
    for kind, kept in devices.used(project, target.name).items():
        print(f"{target.name}: {kind} {devices.shown(kept)}")
    return 0


def crates_of(dir):
    """The crates and the work directory, of the project if there is one."""
    try:
        project = Project.find(dir)
        return project.index, project.work
    except NoProject:
        work = Path(dir).resolve() / "target" / "devkit"
        return Index.load(work), work


@command(CRATES, "clippy", arg("names", nargs="*", metavar=("[target]", "crate"), help="default: the application"),
         arg("--tests", action="store_true",
             help="check the crates with their tests, for the test targets without a board; takes no target"),
         DEBUG, VERBOSE, rest="args")
def clippy(args):
    """check the application of the target, or the crates of it that are named,
    with clippy, which gets the args"""
    if args.tests:
        test.run(*crates_of(args.dir), args.names, None, args.rest, lint=True)
        return 0
    project = Project.find(args.dir)
    name, crates = target_first(project, args.names)
    target = Target(project, project.target(name))
    with target.lock():
        target.lint(profile(args), crates or [target.app_crate], args.rest)
    say("Checked", target.title(profile(args)), "green")
    return 0


@command(CRATES, "test", arg("crates", nargs="*", metavar="crate", help="default: all that have test_targets"),
         arg("--target", metavar="T", help="only this test target"), VERBOSE, rest="args")
def run_tests(args):
    """build and run the tests of the crates for each of their test targets;
    the programs get the args"""
    test.run(*crates_of(args.dir), args.crates, args.target, args.rest)
    return 0


def execute(args):
    dir = "."
    if args[:1] == ["-C"]:
        if len(args) < 2:
            raise Error("-C needs a directory")
        dir, args = args[1], args[2:]
    if not args or args[0] in ("help", "-h", "--help"):
        out.write(overview())
        return 0 if args else 1
    parsed = parse(args[0], args[1:])
    parsed.dir = dir
    terminal.verbose = getattr(parsed, "verbose", False)
    return parsed.function(parsed)


def main():
    try:
        sys.exit(execute(sys.argv[1:]))
    except Error as e:
        message = str(e).removesuffix(e.failed)
        terminal.err.write(f"{style('error:', 'bold', 'red')} {message}{style(e.failed, 'bold', 'red')}")
        sys.exit(1)
    except KeyboardInterrupt:
        sys.exit(128 + signal.SIGINT)
    except BrokenPipeError:
        # Python writes what is left once more as it exits.
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
        sys.exit(1)
