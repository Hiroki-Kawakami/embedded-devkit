# What runs on the host for a target: how to make the images of an application,
# and to flash and run it. The functions are in host.py in the directories of
# the crates of the SoC and of the boards. See docs/cli.md.
import importlib.util
import os
import shutil
from dataclasses import dataclass, replace
from pathlib import Path

from .. import monitor, openocd, partitions, usb
from ..error import Error
from ..image import Elf, app_image

FILE = "host.py"


@dataclass(frozen=True)
class Content:
    """Data to store at `offset` in the flash."""
    name: str
    offset: int
    data: bytes


@dataclass(frozen=True)
class Build:
    """An application that was built."""
    # The fields of the target, and the settings of each crate in `config`.
    resolved: object
    elf: Path
    # The ELF of the bootloader. None if there is none.
    bootloader: Path | None
    # Everything to store in the flash, and what of it the application reads:
    # the partition table and the images of data partitions.
    contents: tuple
    data: tuple
    # Of the images, made anew by each build.
    dir: Path
    # Of the target, kept.
    work: Path

    @property
    def boot_mode(self):
        return self.resolved.boot_mode

    def file(self, content):
        """The file that has `content`."""
        return self.dir / f"{content.name}.bin"


def runner(name, default=False, takes_args=False, selects_by=None):
    """Marks a function that starts a `Build` as `devkit run --runner <name>`.
    With `takes_args`, it gets what followed `--` as `args`, and in `scripted`
    whether a script follows. `selects_by` is what it needs to reach the board:
    "path", that of its serial port, as `port`, which nobody else has open
    meanwhile; "serial", its serial number, as `serial`, or None if it has none;
    or "debugger", the `Debugger` it is connected to, as `debugger`."""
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


def data_contents(resolved):
    flash = resolved.memory["flash"]
    return (
        Content("partitions", resolved.partition_table.origin - flash.origin, partitions.table(resolved.partitions)),
        *(Content(f"data/{p.name}", p.offset, partitions.image(p)) for p in resolved.partitions if p.image),
    )


def check_debugger(name, function, debugger):
    if debugger and function.selects_by != "debugger":
        raise Error(f"runner `{name}` uses no debugger")


def marked(module, kind):
    """The functions marked with `kind`, "runner" or "flasher"."""
    return [f for f in vars(module).values() if callable(f) and hasattr(f, kind)]


class Host:
    """The functions of the host.py files `modules`. Those of a later one take
    the place of others of the same name."""

    def __init__(self, modules):
        self.modules = modules
        self.runners = {f.runner: f for m in modules for f in marked(m, "runner")}
        self.flashers = {f.flasher: f for m in modules for f in marked(m, "flasher")}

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

    def connection(self, target, port):
        """To the program of `target`, on the board that `port` names, or the
        only one there is. Its `options` are None if that does not tell where
        the console is."""
        kind, usb_ids = target.resolved.console, target.resolved.usb_ids
        if kind == "socket":
            if port:
                raise Error("the simulator has no serial port")
            return monitor.Socket(monitor.socket_path(target.dir))
        variable = os.environ.get(self.find("PORT_VARIABLE") or "")
        name = variable if kind == "uart" else port or variable
        usb = monitor.port_options(name, usb_ids)
        return monitor.Board({"usb": usb, "uart": monitor.port_options(port)}.get(kind), usb, name)

    def console(self, target, port):
        """The `connection`, for what needs the console."""
        connection = self.connection(target, port)
        if connection.options is None:
            raise Error({
                "none": "the target has no console",
                "uart": "the console of the target is a UART; name the serial port that it is connected to with --port",
                "usb": "the target has no `host.usb_id` to find the serial port by; name it with --port",
            }[target.resolved.console])
        return connection

    def make_images(self, resolved, elf, build_bootloader, dir, work):
        """What `devkit build` leaves besides the application `elf`."""
        data = data_contents(resolved)
        build = Build(resolved, elf, None, data, data, dir, work)
        if make := self.find("make_images"):
            make(build)
        else:
            build = self.make_flash_images(build, build_bootloader())
        print(f"    images in {dir}", flush=True)
        return build

    def make_flash_images(self, build, bootloader):
        r = build.resolved
        image = self.find("bootloader_image")(r, Elf(bootloader))
        room = r.partition_table.origin - r.bootloader_flash.origin
        if len(image) > room:
            raise Error(f"the bootloader image is {len(image):#x} bytes; it has {room:#x}")
        flash = r.memory["flash"]
        build = replace(build, bootloader=bootloader, contents=(
            Content("bootloader", r.bootloader_flash.origin - flash.origin, image),
            Content("app", r.app_flash.origin - flash.origin, app_image(Elf(build.elf), r)),
            *build.data,
        ))
        # Without files of partitions that the target no longer has.
        if build.dir.exists():
            shutil.rmtree(build.dir)
        for content in build.contents:
            path = build.file(content)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.data)
        self.find("write_release")(build)
        return build

    def selection(self, function, build, connection, port, debugger):
        """The argument of `function` for the board. `debugger` is the serial
        number of the one to use, if it was given."""
        if function.selects_by == "path":
            return {"port": port}
        if function.selects_by == "serial":
            ids = [*build.resolved.usb_ids, *filter(None, [self.find("BOOT_ROM_USB_ID")])]
            return {"serial": usb.board(connection.name, ids)}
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
        check_debugger(name, function, debugger)
        connection.flash(lambda port: function(build, **self.selection(function, build, connection, port, debugger)),
                         function.selects_by == "path")

    def run(self, name, build, connection, debugger, args, script, plain):
        """Starts `build` with the runner `name`, and shows it or carries out
        `script`. Returns the status."""
        function = self.runners[name]
        if args and not function.takes_args:
            raise Error(f"runner `{name}` takes no arguments")
        check_debugger(name, function, debugger)
        options = {"args": args, "scripted": script is not None} if function.takes_args else {}

        def launch(port):
            return function(build, **self.selection(function, build, connection, port, debugger), **options)
        return connection.run(launch, function.selects_by == "path",
                              lambda options: monitor.command(options, build.elf, script, plain))


def load_file(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load(target):
    """The host code of the soc of `target`, and of the boards that have some,
    in the order of their layers."""
    soc = f"soc_{target.resolved.soc_name}"
    path = target.project.index.get(soc).dir / FILE
    if not path.is_file():
        raise Error(f"{soc} has no images or runners ({path} not found)")
    layers = target.evaluation.layers
    boards = sorted((name for name in layers if layers[name]["layer"] == "board"), key=lambda n: layers[n]["rank"])
    files = {name: target.project.index.get(name).dir / FILE for name in [soc, *boards]}
    return Host([load_file(path, f"devkit_host_{name}") for name, path in files.items() if path.is_file()])
