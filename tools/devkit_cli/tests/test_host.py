# How the host.py files of a target take each other's place, and what `host` of
# its devkit.ncl files does.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_host.py`.
import os
import unittest
from types import SimpleNamespace
from unittest import mock

from devkit_cli import monitor
from devkit_cli.error import Error
from devkit_cli.host import Host, flasher, runner
from devkit_cli.target import Debugger, resolve_host


def module(*functions, **others):
    return SimpleNamespace(**{f.__name__: f for f in functions}, **others)


@runner("usb", default=True)
def run_usb(build, port):
    return ["soc", build, port]


@runner("swd", uses_port=False)
def run_swd(build):
    return ["soc swd"]


@flasher("usb")
def flash_usb(build, port):
    return ["soc flash"]


SOC = module(run_usb, run_swd, flash_usb, write_release="soc", bootloader_image="soc")


class Layers(unittest.TestCase):
    def test_a_later_file_replaces_and_adds(self):
        @runner("swd", uses_port=False)
        def run_swd(build):
            return ["board"]

        @runner("jtag")
        def run_jtag(build, port):
            pass

        host = Host([SOC, module(run_swd, run_jtag, write_release="board")])
        self.assertEqual(sorted(host.runners), ["jtag", "swd", "usb"])
        self.assertEqual(host.runners["swd"]("b"), ["board"])
        self.assertEqual(host.runners["usb"]("b", "p"), ["soc", "b", "p"])
        self.assertEqual((host.find("write_release"), host.find("bootloader_image")), ("board", "soc"))
        self.assertIsNone(host.find("make_images"))

    def test_the_last_default_counts(self):
        @runner("usb")
        def run_usb(build, port):
            pass

        @runner("jtag", default=True)
        def run_jtag(build, port):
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
        test = self

        class Lent:
            def __init__(self, options, shared):
                test.lent.append((options, "shared" if shared else "closed"))
                self.port = test.found

            def __enter__(self):
                return self

            def __exit__(self, *_):
                pass

        self.enterContext(mock.patch.object(monitor, "Lent", Lent))
        self.enterContext(mock.patch.dict(os.environ))
        os.environ.pop("TOOL_PORT", None)

    def connect(self, console, port=None, usb_ids=("1:2", "3:4"), needed=False):
        target = SimpleNamespace(resolved=SimpleNamespace(console=console, usb_ids=usb_ids), dir="dir")
        host = Host([module(PORT_VARIABLE="TOOL_PORT")])
        return (host.console if needed else host.connection)(target, port)

    def ports(self, connection, uses_port):
        """What is lent, and the port that the tool gets."""
        self.lent.clear()
        got = []
        connection.flash(got.append, uses_port)
        return self.lent, got[0]

    def test_usb(self):
        ids = ["--usb", "1:2,3:4"]
        self.assertEqual(self.connect("usb").options, ids)
        self.assertEqual(self.ports(self.connect("usb"), True), ([(ids, "closed")], "/dev/found"))
        self.assertEqual(self.ports(self.connect("usb"), False), ([(ids, "shared")], None))
        os.environ["TOOL_PORT"] = "variable"
        self.assertEqual(self.connect("usb").options, ["--port", "variable"])
        self.assertEqual(self.connect("usb", "p").options, ["--port", "p"])

    def test_uart(self):
        uart, usb = ["--port", "p"], ["--usb", "1:2,3:4"]
        self.assertEqual(self.ports(self.connect("uart", "p"), True), ([(uart, "shared"), (usb, "closed")], "/dev/found"))
        self.assertEqual(self.ports(self.connect("uart", "p"), False), ([(uart, "shared")], None))
        self.assertEqual(self.ports(self.connect("uart"), True), ([(usb, "closed")], "/dev/found"))
        os.environ["TOOL_PORT"] = "variable"
        self.assertEqual(self.ports(self.connect("uart"), True)[0], [(["--port", "variable"], "closed")])
        with self.assertRaisesRegex(Error, "is a UART; name the serial port"):
            self.connect("uart", needed=True)

    def test_none(self):
        self.assertEqual(self.ports(self.connect("none", "p"), True), ([(["--port", "p"], "closed")], "/dev/found"))
        self.assertEqual(self.ports(self.connect("none"), False), ([], None))
        self.assertEqual(self.connect("none").run(lambda port: None, False, None), 0)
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
        self.assertEqual(self.connect("socket").options[0], "--socket")
        with self.assertRaisesRegex(Error, "no serial port"):
            self.connect("socket", "p")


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
