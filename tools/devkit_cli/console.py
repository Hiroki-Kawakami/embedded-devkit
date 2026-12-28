# Connections to the console of a program: through the serial port of a board,
# which a process in the background has, or to the simulator. See docs/console.md.
import contextlib
import functools
import hashlib
import importlib.machinery
import importlib.util
import os
import socket
import subprocess
import time
from dataclasses import dataclass
from pathlib import Path

from . import devices, process, usb
from .error import Error

MODULE = "devkit_console"
CONNECT_SECONDS = 5
CONNECT_INTERVAL = 0.02
# How long a port is waited for that only comes with the program.
PORT_SECONDS = 10
FIND_INTERVAL = 0.2


@functools.cache
def module():
    """The extension module of tools/devkit_console. Only loaded by what uses the
    console, so that everything else works without it."""
    path = process.tool("devkit-console-python")
    loader = importlib.machinery.ExtensionFileLoader(MODULE, path)
    made = importlib.util.module_from_spec(importlib.util.spec_from_file_location(MODULE, path, loader=loader))
    loader.exec_module(made)
    return made


@contextlib.contextmanager
def errors():
    """Makes the errors of the module those of the CLI."""
    try:
        yield
    except Exception as e:
        # What fails before it is loaded is no error of it.
        if module.cache_info().currsize and isinstance(e, module().ConsoleError):
            raise Error(str(e))
        raise


@dataclass(frozen=True)
class Wanted:
    """The port that is named, by its path or the serial number of its device, or
    else the only one with one of the USB IDs `usb_ids`."""
    name: str | None = None
    usb_ids: tuple = ()


def wanted(name, usb_ids=()):
    """None if there is neither."""
    return Wanted(name) if name else Wanted(None, tuple(usb_ids)) if usb_ids else None


@dataclass(frozen=True)
class Port:
    path: str
    # Empty if it has none.
    usb_id: str = ""
    serial: str = ""
    # Of the process that shares it, if it is not connected now.
    socket: str | None = None

    def __str__(self):
        return f"{self.path} (serial number {self.serial})" if self.serial else self.path


def shared_ports():
    """Those that processes share, also if they are gone for a while."""
    said = subprocess.run([process.tool("devkit-console-serial"), "list"], capture_output=True, text=True)
    if said.returncode != 0:
        raise Error(said.stderr.strip())
    return [Port(path, usb_id, serial, socket)
            for socket, path, usb_id, serial in (line.split("\t") for line in said.stdout.splitlines())]


def choose(wanted):
    """The only port that is `wanted`, connected or shared, or None."""
    ports = [Port(path, device.id, device.serial) for device in usb.devices() for path in device.ports]
    for port in shared_ports():
        if not any(p.path == port.path or p.serial and p.serial == port.serial for p in ports):
            ports.append(port)
    if wanted.name:
        found = [port for port in ports if wanted.name in (port.path, port.serial)]
        if not found and wanted.name.startswith("/") and Path(wanted.name).exists():
            found = [Port(wanted.name)]
    else:
        found = [port for port in ports if port.usb_id in wanted.usb_ids]
    if len(found) > 1:
        names = "".join(f"\n  {port}" for port in found)
        raise Error(f"there are several serial ports; choose one with --port:{names}")
    return found[0] if found else None


def wait_for(wanted, seconds):
    """As `choose`, but waits for it. An error if it does not come."""
    end = time.monotonic() + seconds
    while (port := choose(wanted)) is None:
        if time.monotonic() >= end:
            raise Error(f"there is no serial port {wanted.name or 'of the board'}")
        time.sleep(FIND_INTERVAL)
    return port


def share(port, idle):
    """The socket of the process that shares the port, which this starts if there
    is none."""
    args = [process.tool("devkit-console-serial"), "serve", *(["--idle"] if idle else []), port.path]
    # In a group of its own, not to end with what the terminal ends.
    child = process.popen(args, cwd="/", stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          text=True, process_group=0)
    with child.stdout:
        said = child.stdout.readline().strip()
    state, _, socket = said.partition(" ")
    if state == "ready":
        return socket
    child.wait()
    if state == "busy":
        return socket
    raise Error(said or f"cannot share {port.path}")


def connect(port, idle=False):
    """A client of the process that shares the port. With `idle`, one that has to
    be started does not open it yet."""
    end = time.monotonic() + CONNECT_SECONDS
    path = port.socket or share(port, idle)
    while True:
        try:
            return module().Client(path)
        except module().ConsoleError:
            raise Error(f"{port.path}: other tools use it, which are of another version; close them first")
        except OSError:
            # It just ends, or does not listen yet.
            if time.monotonic() >= end:
                raise Error(f"{port.path}: the process that shares it does not answer")
        time.sleep(CONNECT_INTERVAL)
        path = share(port, idle)


@contextlib.contextmanager
def lent(wanted, shared):
    """Keeps the port free for another tool. The path of the port, or None if
    there is none. `shared` if the tool does not use the port itself."""
    port = choose(wanted)
    if port is None:
        yield None
        return
    with contextlib.closing(connect(port, idle=True)) as client:
        client.answer(client.lock_flash(close=not shared))
        # The end of the connection gives it back.
        yield port.path


def socket_dir():
    """Of the user's own, as those of the serial ports, since paths of sockets are
    limited in length."""
    base = os.environ.get("XDG_RUNTIME_DIR")
    dir = Path(base) / "devkit" if base else Path(f"/tmp/devkit-{os.getuid()}")
    dir.mkdir(mode=0o700, parents=True, exist_ok=True)
    found = dir.lstat()
    if found.st_uid != os.getuid() or found.st_mode & 0o077:
        raise Error(f"{dir} is not a directory that only the user can use")
    return dir


def socket_prefix(target_dir):
    return f"sim-{hashlib.sha256(str(Path(target_dir).resolve()).encode()).hexdigest()[:16]}-"


def socket_path(target_dir):
    """Of the simulator of a target that this process starts, whose instance is
    the id of this process."""
    return socket_dir() / f"{socket_prefix(target_dir)}{os.getpid()}.sock"


def view_path(target_dir):
    """The socket for the screen of that simulator."""
    path = socket_path(target_dir).with_suffix(".view")
    # One that had the id before may have been killed.
    path.unlink(missing_ok=True)
    return path


def is_alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        pass
    return True


def listens(path):
    with socket.socket(socket.AF_UNIX) as probe:
        try:
            probe.connect(str(path))
        except OSError:
            return False
    return True


def instances(target_dir):
    """The sockets of the simulators of a target that run, by their instances.
    Removes those that killed ones left."""
    found = {}
    for path in socket_dir().glob(f"{socket_prefix(target_dir)}*.sock"):
        id = int(path.stem.rpartition("-")[2])
        # Only tried without its process, as a simulator that just started ends
        # after a client that leaves.
        if is_alive(id) or listens(path):
            found[id] = path
        else:
            path.unlink(missing_ok=True)
            path.with_suffix(".view").unlink(missing_ok=True)
    return dict(sorted(found.items()))


class Board:
    """The connection to a board. `wanted` is the port of its console. None if it
    is not known, or there is none. `flash_device` is what to write through, by
    its path or serial number, or None to find one with one of `usb_ids`, and
    `flash_option` what the user chooses it with. With `is_own`, the port of the
    console is that of the chip itself, which goes while the flash is written."""

    def __init__(self, wanted, flash_device, usb_ids, flash_option, is_own):
        self.wanted = wanted
        self.is_own = is_own
        self.flash_device = flash_device
        self.usb_ids = usb_ids
        self.flash_option = flash_option

    def connect(self):
        return connect(wait_for(self.wanted, 0))

    def describe(self):
        """What to call the board of the console, and what tells it from others,
        (name, value)."""
        port = choose(self.wanted) or Port(self.wanted.name or "")
        names = devices.names_of(port.serial, port.path)
        facts = [("Name", ", ".join(names)), ("Port", port.path), ("Serial number", port.serial)]
        short = Path(port.path).name.removeprefix("cu.") or None
        return names[0] if names else short, [fact for fact in facts if fact[1]]

    def same_port(self, flash):
        """Whether `flash` is the port of the console too."""
        if self.wanted == flash:
            return True
        named = [port.name for port in (self.wanted, flash) if port.name]
        return usb.same(*named) if len(named) == 2 else usb.is_only_board(named[0], self.usb_ids)

    @contextlib.contextmanager
    def lent(self, uses_port):
        """The path of the port for a tool that uses it, or None."""
        flash = wanted(self.flash_device, self.usb_ids)
        if uses_port and flash is None:
            raise Error("the target has no `host.usb_id` to find the serial port by; name it with "
                        f"{self.flash_option}")
        if uses_port and not self.flash_device:
            usb.check_only_port(self.usb_ids, self.flash_option)
        with contextlib.ExitStack() as stack:
            if self.wanted and not (uses_port and self.same_port(flash)):
                stack.enter_context(lent(self.wanted, shared=not self.is_own))
            port = None
            if uses_port:
                port = stack.enter_context(lent(flash, shared=False))
                if port is None:
                    raise Error(f"there is no serial port {self.flash_device or 'of the board'}")
            yield port

    @errors()
    def lend(self, tool, uses_port):
        """Calls `tool` with the port."""
        with self.lent(uses_port) as port:
            tool(port)

    @errors()
    def run(self, launch, uses_port, viewer):
        """Takes the two steps of `launch` with the port, and between them has
        the `viewer` listen, so that it gets all that the application sends.
        Returns the status."""
        with contextlib.ExitStack() as stack:
            client = None

            def listen(port):
                connected = stack.enter_context(contextlib.closing(connect(port)))
                viewer.listen(connected, waits=True)
                return connected

            with self.lent(uses_port) as port, contextlib.closing(launch(port)) as steps:
                next(steps)
                if self.wanted and (found := choose(self.wanted)):
                    client = listen(found)
                next(steps, None)
            if not self.wanted:
                return 0
            # The port may only come with the program.
            client = client or listen(wait_for(self.wanted, PORT_SECONDS))
            return viewer.show(client)


class Socket:
    """To the program in a simulator of the target in `dir`, which shares it
    itself: the one that `run` starts, or else `instance`, or the only one."""

    def __init__(self, dir, instance=None):
        self.dir = dir
        self.instance = instance

    def path(self):
        found = instances(self.dir)
        if self.instance is not None:
            if self.instance not in found:
                raise Error(f"there is no instance {self.instance} of the simulator")
            return found[self.instance]
        if len(found) > 1:
            names = "".join(f"\n  {id}" for id in found)
            raise Error(f"several simulators run; choose one with --instance:{names}")
        if not found:
            raise Error("the simulator does not run")
        return next(iter(found.values()))

    def connect(self, path=None):
        try:
            return module().Client(path or self.path())
        except OSError:
            raise Error("the simulator does not run")

    @errors()
    def run(self, launch, uses_port, viewer):
        """Between the two steps of `launch`, has the `viewer` listen, and starts
        the program after that."""
        with contextlib.closing(launch(None)) as steps:
            next(steps)
            # Closed before the steps, which end after the last client.
            with contextlib.closing(self.connect(socket_path(self.dir))) as client:
                viewer.listen(client, waits=True)
                client.start()
                return viewer.show(client)
