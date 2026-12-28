# How the host.py files of a target take each other's place, and what `host` of
# its devkit.ncl files does.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_host.py`.
import contextlib
import os
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from devkit_cli import console, devices, usb
from devkit_cli.console import Wanted
from devkit_cli.error import Error
from devkit_cli.host import Host, check_options, flasher, resetter, runner
from devkit_cli.target import Debugger, resolve_host


def module(*functions, **others):
    return SimpleNamespace(**{f.__name__: f for f in functions}, **others)


@runner("usb", default=True, selects_by="path")
def run_usb(build, port):
    return ["soc", build, port]


@runner("swd")
def run_swd(build):
    return ["soc swd"]


@flasher("usb", selects_by="path")
def flash_usb(build, port):
    return ["soc flash"]


SOC = module(run_usb, run_swd, flash_usb, write_release="soc", bootloader_image="soc")


class Layers(unittest.TestCase):
    def test_a_later_file_replaces_and_adds(self):
        @runner("swd")
        def run_swd(build):
            return ["board"]

        @runner("jtag")
        def run_jtag(build):
            pass

        host = Host([SOC, module(run_swd, run_jtag, write_release="board")])
        self.assertEqual(sorted(host.runners), ["jtag", "swd", "usb"])
        self.assertEqual(host.runners["swd"]("b"), ["board"])
        self.assertEqual(host.runners["usb"]("b", "p"), ["soc", "b", "p"])
        self.assertEqual((host.find("write_release"), host.find("bootloader_image")), ("board", "soc"))
        self.assertIsNone(host.find("make_images"))

    def test_resets_are_those_of_the_runner(self):
        @resetter("usb", selects_by="path")
        def reset_usb(build, port):
            done.append((build, port))

        done = []
        host = Host([module(reset_usb)])
        connection = SimpleNamespace(lend=lambda tool, uses_port: tool("p" if uses_port else None))
        host.reset("usb", "b", connection, None)()
        self.assertEqual(done, [("b", "p")])
        self.assertIsNone(host.reset("swd", "b", connection, None))

    def test_the_last_default_counts(self):
        @runner("usb")
        def run_usb(build):
            pass

        @runner("jtag", default=True)
        def run_jtag(build):
            pass

        self.assertEqual(Host([SOC, module(run_usb)]).runner_name(None), "usb")
        host = Host([SOC, module(run_jtag)])
        self.assertEqual((host.runner_name(None), host.runner_name("usb")), ("jtag", "usb"))
        with self.assertRaisesRegex(Error, "no runner `x`; expected one of jtag, swd, usb"):
            host.runner_name("x")


class Connections(unittest.TestCase):
    """What is lent to a tool, for each place of the console."""

    def setUp(self):
        self.lent = []
        self.found = "/dev/found"

        @contextlib.contextmanager
        def lent(wanted, shared):
            self.lent.append((wanted, "shared" if shared else "closed"))
            yield self.found

        self.devices = []
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.object(console, "lent", lent))
        self.enterContext(mock.patch.object(usb, "devices", lambda: self.devices))
        self.enterContext(mock.patch.dict(os.environ, {"XDG_CONFIG_HOME": str(self.dir / "config")}))
        os.environ.pop("TOOL_PORT", None)

    def connect(self, kind, port=None, usb_ids=("1:2", "3:4"), needed=False, **options):
        target = SimpleNamespace(resolved=SimpleNamespace(console=kind, usb_ids=usb_ids), dir=self.dir, name="t",
                                 project=SimpleNamespace(work=self.dir))
        host = Host([module(PORT_VARIABLE="TOOL_PORT")])
        return (host.console if needed else host.connection)(target, host.select(target, port, **options))

    def ports(self, connection, uses_port):
        """What is lent, and the port that the tool gets."""
        self.lent.clear()
        got = []
        connection.lend(got.append, uses_port)
        return self.lent, got[0]

    def run_steps(self, connection, ports=("p",), connects=True, fails=False):
        """The status of `run`, and what happened in which order. `ports` are
        what is found for the console, one after another."""
        notes, ports = [], iter(ports)
        client = SimpleNamespace(close=lambda: notes.append("close"))

        def launch(port):
            notes.append("write")
            yield
            if fails:
                raise Error("it does not start")
            notes.append("start")

        def connect(port):
            if not connects:
                raise Error("it does not open")
            return client

        class Viewer:
            def listen(self, client, waits):
                notes.append("listen")

            def show(self, client):
                notes.append("show")
                return 7

        with mock.patch.object(console, "choose", lambda wanted: next(ports)), \
                mock.patch.object(console, "connect", connect), mock.patch.object(console, "FIND_INTERVAL", 0):
            try:
                status = connection.run(launch, False, Viewer())
            except Error as e:
                status = str(e)
        return status, notes

    def test_the_monitor_is_there_before_the_program(self):
        connection = self.connect("uart", "p")
        self.assertEqual(self.run_steps(connection), (7, ["write", "listen", "start", "show", "close"]))
        self.assertEqual(self.run_steps(connection, fails=True), ("it does not start", ["write", "listen", "close"]))
        # It is not started for nobody.
        self.assertEqual(self.run_steps(connection, connects=False), ("it does not open", ["write"]))

    def test_a_port_may_come_with_the_program(self):
        status, notes = self.run_steps(self.connect("usb"), ports=[None, None, None, "p"])
        self.assertEqual((status, notes), (7, ["write", "start", "listen", "show", "close"]))

    def test_usb(self):
        ids = Wanted(None, ("1:2", "3:4"))
        self.assertEqual(self.connect("usb").wanted, ids)
        self.assertEqual(self.ports(self.connect("usb"), True), ([(ids, "closed")], "/dev/found"))
        self.assertEqual(self.ports(self.connect("usb"), False), ([(ids, "closed")], None))
        os.environ["TOOL_PORT"] = "variable"
        self.assertEqual(self.connect("usb").wanted, Wanted("variable"))
        self.assertEqual(self.connect("usb", "p").wanted, Wanted("p"))

    def test_uart(self):
        uart, usb = Wanted("p"), Wanted(None, ("1:2", "3:4"))
        self.assertEqual(self.ports(self.connect("uart", "p"), True), ([(uart, "closed")], "/dev/found"))
        self.assertEqual(self.ports(self.connect("uart", "p"), False), ([(uart, "shared")], None))
        self.assertEqual(self.ports(self.connect("uart", console_port="p"), True)[0],
                         [(uart, "shared"), (usb, "closed")])
        self.assertEqual(self.ports(self.connect("uart", console_port="p", flash_port="q"), True)[0],
                         [(uart, "shared"), (Wanted("q"), "closed")])
        self.assertEqual(self.ports(self.connect("uart"), True), ([(usb, "closed")], "/dev/found"))
        for flash_port in [None, "q"]:
            with self.assertRaisesRegex(Error, "is a UART; name the serial port"):
                self.connect("uart", flash_port=flash_port, needed=True)
        os.environ["TOOL_PORT"] = "variable"
        connection = self.connect("uart", needed=True)
        self.assertEqual(self.ports(connection, True)[0], [(Wanted("variable"), "closed")])
        self.assertEqual(self.connect("uart", console_port="p").flash_device, "variable")

    def test_usb_with_one_port_named(self):
        self.devices = [usb.Device("1:2", "A", (), ("/dev/a",)), usb.Device("7:8", "U", (), ("/dev/u",))]
        ids = Wanted(None, ("1:2", "3:4"))
        for option in ["console_port", "flash_port"]:
            # The board, also if it is not connected now.
            for name in ["/dev/a", "A", "B"]:
                connection = self.connect("usb", **{option: name})
                self.assertEqual((connection.wanted, connection.flash_device), (Wanted(name), name))
        connection = self.connect("usb", flash_port="U")
        self.assertEqual(self.ports(connection, True)[0], [(ids, "closed"), (Wanted("U"), "closed")])
        connection = self.connect("usb", console_port="U")
        self.assertEqual(self.ports(connection, True)[0], [(Wanted("U"), "closed"), (ids, "closed")])

    def test_the_same_port_by_other_names(self):
        self.devices = [usb.Device("1:2", "A", (), ("/dev/a",))]
        connection = self.connect("uart", console_port="/dev/a", flash_port="A")
        self.assertEqual(self.ports(connection, True)[0], [(Wanted("A"), "closed")])
        connection = self.connect("uart", console_port="/dev/a")
        self.assertEqual(self.ports(connection, True)[0], [(Wanted(None, ("1:2", "3:4")), "closed")])

    def test_several_boards(self):
        self.devices = [usb.Device("1:2", serial, (), (f"/dev/{serial}",)) for serial in "AB"]
        for kind, option in [("usb", "--port"), ("none", "--port"), ("uart", "--flash-port")]:
            with self.assertRaisesRegex(Error, f"(?s)choose one with {option}:.*number A.*number B"):
                self.ports(self.connect(kind), True)

    def test_none(self):
        with self.assertRaisesRegex(Error, "has no console"):
            self.connect("none", console_port="p")
        self.assertEqual(self.ports(self.connect("none", "p"), True), ([(Wanted("p"), "closed")], "/dev/found"))
        self.assertEqual(self.ports(self.connect("none"), False), ([], None))
        self.assertEqual(self.run_steps(self.connect("none")), (0, ["write", "start"]))
        with self.assertRaisesRegex(Error, "has no console"):
            self.connect("none", needed=True)

    def test_ports_that_are_missing(self):
        self.found = None
        for port, message in [(None, "no serial port of the board"), ("p", "no serial port p")]:
            with self.assertRaisesRegex(Error, message):
                self.ports(self.connect("usb", port), True)
        self.assertEqual(self.ports(self.connect("usb", usb_ids=()), False), ([], None))
        with self.assertRaisesRegex(Error, "no `host.usb_id`"):
            self.ports(self.connect("usb", usb_ids=()), True)
        with self.assertRaisesRegex(Error, "no `host.usb_id`"):
            self.connect("usb", usb_ids=(), needed=True)

    def test_simulator(self):
        self.assertIsInstance(self.connect("socket", needed=True), console.Socket)
        for option in ["port", "console_port", "flash_port", "debugger"]:
            with self.assertRaisesRegex(Error, "no serial port or debugger"):
                self.connect("socket", **{option: "p"})

    def test_only_simulators_have_instances(self):
        target = SimpleNamespace(resolved=SimpleNamespace(console="socket", usb_ids=()), dir=self.dir)
        self.assertEqual(Host([]).connection(target, devices.Devices(), 5).instance, 5)
        target.resolved.console = "usb"
        with self.assertRaisesRegex(Error, "only a simulator has instances"):
            Host([]).connection(target, devices.Devices(), 5)


class Kept(unittest.TestCase):
    """The names of devices, and those that a target keeps to."""

    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.project = SimpleNamespace(work=self.dir / "work")
        self.board = usb.Device("1:2", "A", ("Board",), ("/dev/a",))
        self.probe = usb.Device("5:6", "P", ("Some CMSIS-DAP",), ("/dev/p",))
        self.devices = [self.board, self.probe]
        self.enterContext(mock.patch.object(usb, "devices", lambda: self.devices))
        self.enterContext(mock.patch.dict(os.environ, {"XDG_CONFIG_HOME": str(self.dir / "config")}))

    def select(self, variable=None, **options):
        options = {"port": None, "console_port": None, "flash_port": None, "debugger": None, **options}
        return devices.select(devices.by_use(**options), variable, devices.used(self.project, "t"))

    def use(self, **options):
        options = {"port": None, "console_port": None, "flash_port": None, "debugger": None, **options}
        devices.use(self.project, "t", devices.by_use(**options))

    def test_names(self):
        self.assertEqual(devices.set_name("board1", "/dev/a"), "A")
        self.assertEqual(devices.set_name("same", "board1"), "A")
        self.assertEqual(self.select(port="board1"), devices.Devices("A", "A"))
        self.assertEqual(self.select(debugger="board1", port="/dev/x"), devices.Devices("/dev/x", "/dev/x", "A"))
        self.assertRegex(devices.table()[1], r"^/dev/a +1:2 +A +board1, same +Board$")
        devices.remove_name("board1")
        with self.assertRaisesRegex(Error, "no device has the name `board1`"):
            devices.remove_name("board1")

    def test_names_that_are_not_possible(self):
        for name, device, message in [("a/b", "A", "cannot be a name"), ("P", "A", "is the serial number of a device"),
                                      ("b", "B", "B is not connected")]:
            with self.assertRaisesRegex(Error, message):
                devices.set_name(name, device)
        self.devices = [usb.Device("1:9", "A", ("Boot ROM",), ())]
        with self.assertRaisesRegex(Error, "has neither a serial port nor a debugger"):
            devices.set_name("b", "A")

    def test_devices_without_a_number_of_their_own(self):
        self.devices = [usb.Device("1:2", "", (), ("/dev/a",)), usb.Device("1:2", "0", (), ("/dev/b",)),
                        usb.Device("1:2", "0", (), ("/dev/c",)), usb.Device("1:2", "D", (), ("/dev/d0", "/dev/d1"))]
        for path in ["/dev/a", "/dev/b", "/dev/d1"]:
            self.assertEqual(devices.set_name("n", path), path)

    def test_a_console_tells_its_board(self):
        def describe(port):
            connection = SimpleNamespace(wanted=Wanted(None))
            with mock.patch.object(console, "choose", lambda wanted: port):
                return console.Board.describe(connection)

        port = console.Port("/dev/cu.a", serial="A")
        self.assertEqual(describe(port), ("a", [("Port", "/dev/cu.a"), ("Serial number", "A")]))
        devices.set_name("desk", "A")
        self.assertEqual(describe(port), ("desk", [("Name", "desk"), ("Port", "/dev/cu.a"), ("Serial number", "A")]))
        self.assertEqual(describe(None), (None, []))

    def test_use(self):
        self.use(port="/dev/a", debugger="P")
        self.assertEqual(self.select(), devices.Devices("A", "A", "P"))
        self.use(console_port="P")
        self.assertEqual(self.select(), devices.Devices("P", "A", "P"))
        self.assertEqual(self.select("v"), devices.Devices("v", "v", "P"))
        self.assertEqual(self.select("v", flash_port="f"), devices.Devices("v", "f", "P"))
        self.assertEqual(self.select(port="p", console_port="c"), devices.Devices("c", "p", "P"))
        self.assertEqual(devices.used(self.project, "other"), {})
        devices.use(self.project, "t", None)
        self.assertEqual(self.select(), devices.Devices())

    def test_use_by_name(self):
        devices.set_name("n", "A")
        self.devices = [self.probe]
        self.use(port="n")
        self.assertEqual(self.select().flash, "A")
        devices.set_name("n", "P")
        self.assertEqual(self.select().flash, "P")
        devices.remove_name("n")
        with self.assertRaisesRegex(Error, "no device has the name `n`, which `devkit use` keeps"):
            self.select()
        self.assertEqual(self.select(port="x").flash, "x")


class Selection(unittest.TestCase):
    """Which board or debugger a runner gets, of the USB devices."""

    def setUp(self):
        self.devices = []
        self.enterContext(mock.patch.object(usb, "devices", lambda: self.devices))

    def flash(self, selects_by, name=None, debugger=None, interface="cmsis-dap"):
        got = {}

        @flasher("f", selects_by=selects_by)
        def flash(build, **selection):
            got.update(selection)

        resolved = SimpleNamespace(usb_ids=("1:2",), debugger=interface and Debugger(interface, 1000))
        connection = SimpleNamespace(flash_device=name, flash_option="--flash-port",
                                     lend=lambda tool, uses_port: tool("port" if uses_port else None))
        Host([module(flash, BOOT_ROM_USB_ID="1:9")]).flash("f", SimpleNamespace(resolved=resolved), connection, debugger)
        return got

    def board(self, serial, port=None, id="1:2"):
        self.devices.append(usb.Device(id, serial, ("Board",), (port,) if port else ()))

    def probe(self, serial):
        self.devices.append(usb.Device("5:6", serial, ("Probe", "Some CMSIS-DAP Interface"), ("/dev/probe",)))

    def test_by_path(self):
        self.assertEqual(self.flash("path"), {"port": "port"})
        self.assertEqual(self.flash(None), {})

    def test_the_only_board(self):
        with self.assertRaisesRegex(Error, "there is no board with the USB ID 1:2 or 1:9"):
            self.flash("serial")
        self.probe("P")
        self.board("A", "/dev/a")
        self.assertEqual(self.flash("serial"), {"serial": "A"})
        self.board("B", id="1:9")
        with self.assertRaisesRegex(Error, "(?s)choose one with --flash-port:.*number A.*number B"):
            self.flash("serial")

    def test_a_board_by_name(self):
        self.board("A", "/dev/a")
        self.board("B", "/dev/b")
        self.probe("P")
        for name, serial in [("/dev/b", "B"), ("A", "A"), ("known to the tool", "known to the tool")]:
            self.assertEqual(self.flash("serial", name), {"serial": serial})
        for name, message in [("/dev/c", "no serial port /dev/c"), ("/dev/probe", "is not a board .* but Probe")]:
            with self.assertRaisesRegex(Error, message):
                self.flash("serial", name)

    def test_boards_without_a_number(self):
        self.board("", "/dev/a")
        self.assertEqual(self.flash("serial"), {"serial": None})
        self.assertEqual(self.flash("serial", "/dev/a"), {"serial": None})
        self.board("B")
        with self.assertRaisesRegex(Error, "/dev/a has no serial number"):
            self.flash("serial", "/dev/a")

    def test_debuggers(self):
        self.board("A")
        with self.assertRaisesRegex(Error, "there is no cmsis-dap debugger"):
            self.flash("debugger")
        self.probe("P")
        self.assertEqual(self.flash("debugger"), {"debugger": Debugger("cmsis-dap", 1000, "P")})
        self.probe("Q")
        with self.assertRaisesRegex(Error, "(?s)choose one with --debugger:.*number P.*number Q"):
            self.flash("debugger")
        self.assertEqual(self.flash("debugger", debugger="Q")["debugger"].serial, "Q")
        for wrong, message in [("R", "no debugger with the serial number R"), ("A", "A is not a cmsis-dap debugger")]:
            with self.assertRaisesRegex(Error, message):
                self.flash("debugger", debugger=wrong)

    def test_debuggers_that_cannot_be_listed(self):
        self.assertIsNone(self.flash("debugger", interface="other")["debugger"].serial)
        self.assertEqual(self.flash("debugger", debugger="R", interface="other")["debugger"].serial, "R")

    def test_debugger_errors(self):
        with self.assertRaisesRegex(Error, "no `host.debugger`"):
            self.flash("debugger", interface=None)

    def test_options_that_a_runner_does_not_use(self):
        for selects_by, flash_port, debugger, message in [
                ("path", None, "P", "`f` uses no debugger"), ("debugger", "p", None, "choose it with --debugger"),
                (None, "p", None, "uses no port")]:
            with self.assertRaisesRegex(Error, message):
                check_options("f", SimpleNamespace(selects_by=selects_by), flash_port, debugger)
        check_options("f", SimpleNamespace(selects_by="debugger"), None, "P")
        check_options("f", SimpleNamespace(selects_by="serial"), "p", None)


class Devices(unittest.TestCase):
    def test_ioreg(self):
        entry = {
            "IOObjectClass": "IOUSBHostDevice", "IORegistryEntryID": 1, "idVendor": 0x2e8a, "idProduct": 0xa,
            "USB Serial Number": "A", "USB Product Name": "Probe", "IORegistryEntryChildren": [
                {"IOObjectClass": "IOUSBHostInterface", "kUSBString": "CMSIS-DAP v2"},
                {"IOObjectClass": "x", "IORegistryEntryChildren": [{"IOObjectClass": "y", "IOCalloutDevice": "/dev/cu.1"}]},
            ]}
        hub = {"IOObjectClass": "IOUSBHostDevice", "IORegistryEntryID": 2, "idVendor": 1, "idProduct": 2,
               "IORegistryEntryChildren": [entry]}
        new = {"IOObjectClass": "IOUSBHostDevice", "IORegistryEntryID": 3}
        # ioreg lists a device also by itself.
        self.assertEqual(usb.from_ioreg([hub, entry, new]), [
            usb.Device("0001:0002", "", (), ()),
            usb.Device("2e8a:000a", "A", ("Probe", "CMSIS-DAP v2"), ("/dev/cu.1",)),
        ])

    def test_sysfs(self):
        with tempfile.TemporaryDirectory() as dir:
            root = Path(dir)
            for path, text in [("1-4/idVendor", "2e8a\n"), ("1-4/idProduct", "000a\n"), ("1-4/serial", "A\n"),
                               ("1-4/product", "Probe\n"), ("1-4:1.0/interface", "CMSIS-DAP v2\n"),
                               ("1-4:1.1/tty/ttyACM0/dev", ""), ("1-4.1/idVendor", "10c4"), ("1-4.1/idProduct", "ea60"),
                               ("1-4.1:1.0/ttyUSB0/dev", "")]:
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(text)
            self.assertEqual(usb.from_sysfs(root), [
                usb.Device("2e8a:000a", "A", ("Probe", "CMSIS-DAP v2"), ("/dev/ttyACM0",)),
                usb.Device("10c4:ea60", "", (), ("/dev/ttyUSB0",)),
            ])


def resolve(**fields):
    return resolve_host({"console": "usb", **fields})


class Values(unittest.TestCase):
    def test_consoles_are_checked(self):
        self.assertEqual(resolve_host({"console": "none"}), ("none", (), None))
        for wrong, message in [({}, "missing key `console`"), ({"console": "uart0"}, "expected one of usb, uart")]:
            with self.assertRaisesRegex(Error, message):
                resolve_host(wrong)

    def test_usb_ids_are_one_or_several(self):
        self.assertEqual(resolve(usb_id="303a:1001")[1], ("303a:1001",))
        self.assertEqual(resolve(usb_id=["10c4:ea60", "1a86:55d4"])[1], ("10c4:ea60", "1a86:55d4"))
        for wrong in ("303A:1001", "303a", 5, ["303a:1001", 5]):
            with self.assertRaisesRegex(Error, "host.usb_id"):
                resolve(usb_id=wrong)

    def test_debuggers_are_checked(self):
        self.assertEqual(resolve(debugger={"interface": "jlink", "speed": 1000})[2], Debugger("jlink", 1000))
        for wrong, message in [({"interface": "jlink"}, "missing key `speed`"),
                               ({"interface": 1, "speed": 1}, "host.debugger.interface is `1`"),
                               ({"interface": "jlink", "speed": "1"}, "host.debugger.speed is `1`"),
                               ({"interface": "jlink", "speed": 1, "serial": "x"}, "unknown key `serial`")]:
            with self.assertRaisesRegex(Error, message):
                resolve(debugger=wrong)


if __name__ == "__main__":
    unittest.main()
