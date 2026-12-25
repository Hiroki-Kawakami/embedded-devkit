# How the host.py files of a target take each other's place, and `host` of its
# devkit.ncl files.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_host.py`.
import unittest
from types import SimpleNamespace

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


class Values(unittest.TestCase):
    def test_usb_ids_are_one_or_several(self):
        self.assertEqual(resolve_host({}), ((), None))
        self.assertEqual(resolve_host({"usb_id": "303a:1001"}), (("303a:1001",), None))
        self.assertEqual(resolve_host({"usb_id": ["10c4:ea60", "1a86:55d4"]})[0], ("10c4:ea60", "1a86:55d4"))
        for wrong in ("303A:1001", "303a", 5, ["303a:1001", 5]):
            with self.assertRaisesRegex(Error, "host.usb_id"):
                resolve_host({"usb_id": wrong})

    def test_debuggers_are_checked(self):
        self.assertEqual(resolve_host({"debugger": {"interface": "jlink", "speed": 1000}})[1], Debugger("jlink", 1000))
        for wrong, message in [({"interface": "jlink"}, "missing key `speed`"),
                               ({"interface": 1, "speed": 1}, "host.debugger.interface is `1`"),
                               ({"interface": "jlink", "speed": "1"}, "host.debugger.speed is `1`"),
                               ({"interface": "jlink", "speed": 1, "serial": "x"}, "unknown key `serial`")]:
            with self.assertRaisesRegex(Error, message):
                resolve_host({"debugger": wrong})


if __name__ == "__main__":
    unittest.main()
