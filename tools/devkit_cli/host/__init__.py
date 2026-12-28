# What runs on the host for a target: how to make the images of its programs and
# partitions, and to flash and run them. The functions are in images.py, and in
# host.py in the directories of the crates of the SoC and of the boards, and of
# the project. See docs/cli.md.
import importlib.util
import json
import os
import shutil
from dataclasses import dataclass, replace
from pathlib import Path

from .. import console as consoles
from .. import devices, monitor, openocd, partitions, usb
from ..error import Error
from ..image import Image
from ..target import PARTITION_TABLE, PROGRAM_NAME
from . import images

FILE = "host.py"
IN_PROJECT = "$project/"


@dataclass(frozen=True)
class Scope:
    """What a `<type>_image` can use besides its partition."""
    # What it is for, in errors.
    where: str
    # The fields of the target, and the settings of each crate in `config`.
    target: object
    # Of the devkit.ncl that has the partition, and of the project.
    dir: Path
    project: Path

    def path(self, path):
        """The path that `path` of the partition means: from the directory of its
        devkit.ncl, or from that of the project after `$project/`."""
        if not isinstance(path, str):
            raise Error(f"{self.where}: `{path}` is not a path")
        if path.startswith(IN_PROJECT):
            return self.project / path.removeprefix(IN_PROJECT)
        if path.startswith("$"):
            raise Error(f"{self.where}: path `{path}`: only `{IN_PROJECT}` can be at its start")
        return self.dir / path


@dataclass(frozen=True)
class Content:
    """Data to store at `offset` in the flash, where it has `room` bytes."""
    name: str
    offset: int
    data: bytes
    room: int
    # The names of those that it is made of.
    programs: tuple = ()


@dataclass(frozen=True)
class Build:
    """An application that was built."""
    # The fields of the target, and the settings of each crate in `config`.
    resolved: object
    # The ELF of each program, by its name.
    programs: dict
    # Everything to store in the flash.
    contents: tuple
    # Of the images, made anew by each build.
    dir: Path
    # Of the target, kept.
    work: Path

    @property
    def elf(self):
        """That of the application that starts."""
        return self.programs[self.resolved.app]

    @property
    def boot_mode(self):
        return self.resolved.boot_mode

    @property
    def boot(self):
        """What the boot mode has besides `code` and `data`."""
        return self.resolved.boot

    def file(self, content):
        """The file that has `content`."""
        return self.dir / f"{content.name}.bin"


def runner(name, default=False, takes_args=False, selects_by=None):
    """Marks a function that starts a `Build` as `devkit run --runner <name>`. It
    is a generator that writes what has to be written, yields once while the
    program does not run, so that the console is connected, and starts it. With
    `takes_args`, it gets what followed `--` as `args`, in `scripted` whether a
    script follows, and as `view` the socket that it makes for the screen, or
    None. `selects_by` is what it needs to reach the board: "path",
    that of its serial port, as `port`, which nobody else has open meanwhile;
    "serial", its serial number, as `serial`, or None if it has none; or
    "debugger", the `Debugger` it is connected to, as `debugger`."""
    def mark(function):
        function.runner = name
        function.default = default
        function.takes_args = takes_args
        function.selects_by = selects_by
        return function
    return mark


def flasher(name, selects_by=None):
    """Marks a function that writes a `Build` to flash, without starting it, as
    `devkit flash --runner <name>`. For `selects_by`, see `runner`."""
    def mark(function):
        function.flasher = name
        function.selects_by = selects_by
        return function
    return mark


def resetter(name, selects_by=None, tool=None):
    """Marks a function that resets the board of a `Build` that the runner `name`
    started, whatever its program does. Without one, only the program can do it.
    `tool` is what the user is told does it. For `selects_by`, see `runner`."""
    def mark(function):
        function.resetter = name
        function.tool = tool or name
        function.selects_by = selects_by
        return function
    return mark


def check_options(name, function, flash_port, debugger):
    """That the runner `name` uses what the options name. What the target keeps
    to may be for its other runners."""
    if debugger and function.selects_by != "debugger":
        raise Error(f"runner `{name}` uses no debugger")
    if flash_port and function.selects_by == "debugger":
        raise Error(f"runner `{name}` writes through a debugger; choose it with --debugger")
    if flash_port and function.selects_by is None:
        raise Error(f"runner `{name}` uses no port to write through")


def marked(module, kind):
    """The functions marked with `kind`, "runner", "flasher" or "resetter"."""
    return [f for f in vars(module).values() if callable(f) and hasattr(f, kind)]


def made_file(dir, work):
    """Where to keep what the images in `dir` are, for `last_build`."""
    return work / dir.name / "images.json"


class Host:
    """The functions of images.py and of the host.py files `modules`. Those of a
    later one take the place of others of the same name."""

    def __init__(self, modules):
        self.modules = [images, *modules]
        self.runners = {f.runner: f for m in modules for f in marked(m, "runner")}
        self.flashers = {f.flasher: f for m in modules for f in marked(m, "flasher")}
        self.resetters = {f.resetter: f for m in modules for f in marked(m, "resetter")}

    def find(self, name):
        return next((getattr(m, name) for m in reversed(self.modules) if hasattr(m, name)), None)

    def runner_name(self, name):
        """`name`, checked, or the default runner."""
        if name is None:
            defaults = [f.runner for m in self.modules for f in marked(m, "runner") if f.default]
            name = defaults[-1] if defaults else None
        if name not in self.runners:
            raise Error(f"no runner `{name}`; expected one of {', '.join(sorted(self.runners))}")
        return name

    def board_ids(self, resolved):
        """The USB IDs of the board, also while its boot ROM waits."""
        return [*resolved.usb_ids, *filter(None, [self.find("BOOT_ROM_USB_ID")])]

    def select(self, target, port=None, console_port=None, flash_port=None, debugger=None):
        """The `Devices` to use for `target`, with these options."""
        named = devices.by_use(port, console_port, flash_port, debugger)
        if target.resolved.console == "socket":
            if named:
                raise Error("the simulator has no serial port or debugger")
            return devices.Devices()
        if console_port and target.resolved.console == "none":
            raise Error("the target has no console")
        variable = os.environ.get(self.find("PORT_VARIABLE") or "")
        return devices.select(named, variable, devices.used(target.project, target.name))

    def connection(self, target, selected, instance=None):
        """To the program of `target`, on the `selected` devices, or the only
        board there is, or in the `instance` of the simulator. A `Board` has None as `wanted` if that does not tell
        where the console is."""
        resolved = target.resolved
        if resolved.console == "socket":
            return consoles.Socket(target.dir, instance)
        if instance is not None:
            raise Error("only a simulator has instances")
        console, flash = selected.console, selected.flash
        option = "--flash-port" if console or resolved.console == "uart" else "--port"
        if resolved.console == "usb":
            # The console and what is written to are the same board, unless one
            # of them goes through something else.
            ids = self.board_ids(resolved)
            if console and not flash and usb.can_be_board(console, ids):
                flash = console
            elif flash and not console and usb.can_be_board(flash, ids):
                console = flash
        wanted = {
            "usb": consoles.wanted(console, resolved.usb_ids),
            "uart": consoles.wanted(console),
        }.get(resolved.console)
        return consoles.Board(wanted, flash, resolved.usb_ids, option, resolved.console == "usb")

    def console(self, target, selected, instance=None):
        """The `connection`, for what needs the console."""
        connection = self.connection(target, selected, instance)
        if isinstance(connection, consoles.Board) and connection.wanted is None:
            raise Error({
                "none": "the target has no console",
                "uart": "the console of the target is a UART; name the serial port that it is connected to with "
                        "--port or --console-port",
                "usb": "the target has no `host.usb_id` to find the serial port by; name it with --port",
            }[target.resolved.console])
        return connection

    def describe(self, scope, builder, partition):
        """The `Image` of `partition`, an entry of devkit.ncl, or of a program of
        layout.flash, which has a type as well."""
        where, kind = f"{scope.where}: type `{partition['type']}`", partition["type"]
        if not isinstance(kind, str) or not PROGRAM_NAME.fullmatch(kind):
            raise Error(f"{where}; expected lowercase words and digits, with `_` in between")
        function = self.find(f"{kind}_image")
        if function is None:
            raise Error(f"{where}: no {FILE} of the target or the project has `{kind}_image`")
        image = function(scope, builder, partition)
        if not isinstance(image, Image):
            raise Error(f"{where}: `{kind}_image` did not return an Image")
        return image

    def describe_partition(self, scope, builder, partition):
        """The same for `partition`, whose kind is checked."""
        image = self.describe(scope, builder, partition)
        first = 0 if hasattr(images, f"{partition['type']}_image") else partitions.FIRST_CUSTOM_KIND
        if type(image.kind) is not int or not first <= image.kind <= 0xff:
            raise Error(f"{scope.where}: type `{partition['type']}` has the kind `{image.kind}`; "
                        f"expected one from {first:#x} to 0xff")
        return image

    def make_images(self, resolved, programs, dir, work):
        """What `devkit build` leaves besides `programs`, the ELF of each."""
        build = Build(resolved, programs, tuple(self.contents(resolved)), dir, work)
        names = [content.name for content in build.contents]
        for name in names:
            if names.count(name) > 1:
                raise Error(f"partition `{name}`: the image of something else has the name")
        if make := self.find("make_images"):
            make(build)
        else:
            self.write_images(build)
        return build

    def contents(self, resolved):
        """Each `Content` of the flash: the programs outside of partitions, the
        partition table and the partitions."""
        flash = resolved.memory["flash"]

        def made(what, name, place, image, programs):
            if image.make is None:
                return
            try:
                data = image.make(place)
            except OSError as e:
                raise Error(f"{what}: {e}")
            if data is None:
                return
            if len(data) > place.length:
                raise Error(f"{what}: the image is {len(data):#x} bytes; it has {place.length:#x}")
            yield Content(name, place.origin - flash.origin, data, place.length, tuple(programs))

        for name, (image, programs) in resolved.images.items():
            yield from made(f"program `{name}`", name, resolved.layout.flash[name], image, programs)
        table = resolved.layout.flash[PARTITION_TABLE]
        yield Content("partitions", table.origin - flash.origin, partitions.table(resolved.partitions), table.length)
        for p in resolved.partitions:
            place = replace(flash, origin=flash.origin + p.offset, length=p.size)
            name = p.name if p.programs else f"data/{p.name}"
            yield from made(f"partition `{p.name}`", name, place, p.image, p.programs)

    def write_images(self, build):
        # Without files of partitions that the target no longer has.
        if build.dir.exists():
            shutil.rmtree(build.dir)
        for content in build.contents:
            path = build.file(content)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.data)
        self.find("write_release")(build)
        made = {"programs": {name: str(path) for name, path in build.programs.items()},
                "contents": [[c.name, c.offset, c.room, c.programs] for c in build.contents]}
        made_file(build.dir, build.work).write_text(json.dumps(made))

    def last_build(self, resolved, dir, work):
        """What `make_images` made last there."""
        try:
            made = json.loads(made_file(dir, work).read_text())
            contents = tuple(Content(name, offset, (dir / f"{name}.bin").read_bytes(), room, tuple(programs))
                             for name, offset, room, programs in made["contents"])
        except FileNotFoundError:
            raise Error("there is no build of the target; make one with `devkit build`")
        return Build(resolved, {name: Path(path) for name, path in made["programs"].items()}, contents, dir, work)

    def selection(self, function, build, connection, port, debugger):
        """The argument of `function` for the board. `debugger` is the one to
        use, or None to find it."""
        if function.selects_by == "path":
            return {"port": port}
        if function.selects_by == "serial":
            ids = self.board_ids(build.resolved)
            return {"serial": usb.board(connection.flash_device, ids, connection.flash_option)}
        if function.selects_by == "debugger":
            wanted = build.resolved.debugger
            if wanted is None:
                raise Error("the target has no `host.debugger`")
            return {"debugger": replace(wanted, serial=openocd.find_debugger(wanted.interface, debugger))}
        return {}

    def flash(self, name, build, connection, debugger):
        """Writes `build` to flash with the flasher `name`."""
        if name not in self.flashers:
            raise Error(f"runner `{name}` cannot write to flash")
        function = self.flashers[name]
        self.lend(function, build, connection, debugger)

    def start(self, name, build, connection, debugger):
        """Starts `build` with the runner `name`, for viewers that are connected
        already."""
        def launch(build, **selection):
            for _ in self.runners[name](build, **selection):
                pass
        launch.selects_by = self.runners[name].selects_by
        self.lend(launch, build, connection, debugger)

    def lend(self, function, build, connection, debugger):
        connection.lend(lambda port: function(build, **self.selection(function, build, connection, port, debugger)),
                        function.selects_by == "path")

    def reset(self, name, build, connection, debugger):
        """What resets the board that the runner `name` started `build` on, or
        None."""
        function = self.resetters.get(name)
        return function and (lambda: self.lend(function, build, connection, debugger))

    def run(self, name, build, connection, debugger, args, viewer):
        """Starts `build` with the runner `name`, and has the `viewer` show it.
        Returns the status."""
        function = self.runners[name]
        if args and not function.takes_args:
            raise Error(f"runner `{name}` takes no arguments")
        options = {}
        if function.takes_args:
            options = {"args": args, "scripted": isinstance(viewer, monitor.Script), "view": viewer.view}

        def launch(port):
            return function(build, **self.selection(function, build, connection, port, debugger), **options)
        return connection.run(launch, function.selects_by == "path", viewer)


def load_file(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load(project, evaluation):
    """The host code of the soc of a target of `project`, of its boards and of
    the project, of those that have some, in the order of their layers."""
    soc = f"soc_{evaluation.target['soc']}"
    path = project.index.get(soc).dir / FILE
    if not path.is_file():
        raise Error(f"{soc} has no images or runners ({path} not found)")
    layers = evaluation.layers
    boards = sorted((name for name in layers if layers[name]["layer"] == "board"), key=lambda n: layers[n]["rank"])
    dirs = {**{name: project.index.get(name).dir for name in [soc, *boards]}, "project": project.root}
    return Host([load_file(dir / FILE, f"devkit_host_{name}") for name, dir in dirs.items() if (dir / FILE).is_file()])
