# Calls devkit-monitor, which has the port of the board or the socket of the
# simulator. See docs/console.md.
import contextlib
import hashlib
import os
import subprocess
from pathlib import Path

from . import process, usb
from .error import Error


def popen(args, **options):
    try:
        return subprocess.Popen([str(a) for a in args], **options)
    except FileNotFoundError:
        raise Error(f"{args[0]} is not in this devShell")


def wait(child):
    """The status of `child`, which a Ctrl-C also ends."""
    while True:
        try:
            status = child.wait()
            return status if status >= 0 else 128 - status
        except KeyboardInterrupt:
            pass


def tool():
    return process.tool("devkit-monitor")


def socket_path(target_dir):
    """Of the simulator of a target. In a directory of the user's own as those of
    devkit-monitor, as paths of sockets are limited in length."""
    base = os.environ.get("XDG_RUNTIME_DIR")
    dir = Path(base) / "devkit" if base else Path(f"/tmp/devkit-{os.getuid()}")
    dir.mkdir(mode=0o700, parents=True, exist_ok=True)
    found = dir.lstat()
    if found.st_uid != os.getuid() or found.st_mode & 0o077:
        raise Error(f"{dir} is not a directory that only the user can use")
    name = hashlib.sha256(str(Path(target_dir).resolve()).encode()).hexdigest()[:16]
    return dir / f"sim-{name}.sock"


class Lent:
    """The port of the board, kept free for another tool within `with`. `port`
    is its path, or None if there is none."""

    def __init__(self, connection, shared):
        """`shared` if the tool does not use the port itself."""
        args = [tool(), "lend", *connection, *(["--shared"] if shared else [])]
        self.child = popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        said = self.child.stdout.readline().split(maxsplit=1)
        if not said:
            self.child.wait()
            raise Error("cannot use the port of the board")
        self.port = said[1].strip() if said[0] == "ready" else None

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.child.stdin.close()
        self.child.wait()


def command(connection, elf, script=None, plain=False):
    """The command line of what shows the program, or carries out `script`."""
    what = ["script", str(Path(script).resolve())] if script else ["monitor"]
    return [tool(), *what, *connection, "--elf", elf, *(["--plain"] if plain else [])]


def start(args):
    """Starts `args`, and returns once it is connected."""
    read, write = os.pipe()
    child = popen([*args, "--ready-fd", write], pass_fds=[write])
    os.close(write)
    with os.fdopen(read) as ready:
        ready.read()
    return child


def execute(args):
    """Runs `args`, and returns its status."""
    return wait(popen(args))


def port_options(name, usb_ids=()):
    """devkit-monitor's options for the port that is named, by its path or the
    serial number of its device, or else the only one with one of `usb_ids`.
    None if there is neither."""
    if name:
        return ["--port", name]
    return ["--usb", ",".join(usb_ids)] if usb_ids else None


class Board:
    """The connection to a board. `options` are devkit-monitor's for the port of
    its console. None if it is not known, or there is none. `flash_device` is
    what to write through, by its path or serial number, or None to find one
    with one of `usb_ids`, and `flash_option` what the user chooses it with."""

    def __init__(self, options, flash_device, usb_ids, flash_option):
        self.options = options
        self.flash_device = flash_device
        self.usb_ids = usb_ids
        self.flash_option = flash_option

    def same_port(self, flash):
        """Whether the options `flash` are for the port of the console too."""
        if self.options == flash:
            return True
        named = [value for kind, value in (self.options, flash) if kind == "--port"]
        return usb.same(*named) if len(named) == 2 else usb.is_only_board(named[0], self.usb_ids)

    @contextlib.contextmanager
    def lent(self, uses_port):
        """The path of the port for a tool that uses it, or None."""
        flash = port_options(self.flash_device, self.usb_ids)
        if uses_port and flash is None:
            raise Error("the target has no `host.usb_id` to find the serial port by; name it with "
                        f"{self.flash_option}")
        if uses_port and not self.flash_device:
            usb.check_only_port(self.usb_ids, self.flash_option)
        with contextlib.ExitStack() as stack:
            if self.options and not (uses_port and self.same_port(flash)):
                stack.enter_context(Lent(self.options, shared=True))
            port = None
            if uses_port:
                port = stack.enter_context(Lent(flash, shared=False)).port
                if port is None:
                    raise Error(f"there is no serial port {self.flash_device or 'of the board'}")
            yield port

    def flash(self, write, uses_port):
        """Calls `write` with the port."""
        with self.lent(uses_port) as port:
            write(port)

    def run(self, launch, uses_port, show):
        """Calls `launch` with the port, and starts `show`, a command of
        devkit-monitor, in time for all that the application sends. Returns the
        status. Without a console, only calls `launch`."""
        with self.lent(uses_port) as port:
            launch(port)
            if not self.options:
                return 0
            shown = start([*show(self.options), "--wait"])
        return wait(shown)


class Socket:
    """To the program in the simulator, which shares it itself."""

    def __init__(self, path):
        self.options = ["--socket", path]

    def run(self, launch, uses_port, show):
        """Calls `launch`, which returns the process of the simulator, and runs
        `show`, which starts the program once it is connected."""
        simulator = launch(None)
        try:
            return execute([*show(self.options), "--start"])
        finally:
            wait(simulator)
