# How the ports of consoles are chosen, and programs are shown and controlled
# through the extension module of the devShell, with a hub that is a script.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_console.py`.
import contextlib
import io
import os
import re
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from devkit_cli import cockpit, console, monitor, process, usb
from devkit_cli.console import Port, Wanted
from devkit_cli.error import Error

VERSION = b"\x04"
# Requests and events of tools/devkit_console/protocol/src/wire.rs.
SUBSCRIBE, INPUT, COMMAND, LOCK, START = 0, 1, 2, 3, 5
HELLO, PACKET, RAW, ENDED, ANSWER, FAILURE = 0, 1, 2, 5, 7, 8
STDIO = 6


def described(name, takes="", about=""):
    """What `help` answers of a command, with its schema."""
    schema = f"{name}\n\n{takes}\n{about}".encode()
    return struct.pack("<B", len(name)) + name.encode() + struct.pack("<BH", 1, len(schema)) + schema


WAIT = described("wait", "ms integer 0 9\n", "Waits.")
# The schema is in the ELF file.
COUNT = b"\x05count\x00\x00\x00\x00\x00"


class Hub:
    """Answers one client after another: commands with their names in capitals and
    `data`, `bad` with an error, and `help` with `commands`. Sends `events` once
    somebody subscribes."""

    def __init__(self, path, version=VERSION):
        self.requests = []
        self.events = []
        self.data = b"\xff\x00"
        self.commands = {"wait": WAIT, "count": COUNT, "take": described("take", "-> image/png\n"),
                         "list": described("list", "-> text/plain\n")}
        self.version = version
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(str(path))
        self.listener.listen()
        self.thread = threading.Thread(target=self.serve, daemon=True)
        self.thread.start()

    def serve(self):
        while True:
            try:
                connection, _ = self.listener.accept()
            except OSError:
                return
            with connection, connection.makefile("rwb") as stream, contextlib.suppress(OSError, struct.error):
                self.talk(stream)

    def talk(self, stream):
        def send(kind, content):
            stream.write(struct.pack("<IB", 1 + len(content), kind) + content)
            stream.flush()

        send(HELLO, self.version + b"hub")
        while True:
            length, kind = struct.unpack("<IB", stream.read(5))
            content = stream.read(length - 1)
            self.requests.append((kind, content))
            if kind in (SUBSCRIBE, LOCK):
                send(ANSWER, content[:4] + bytes(4))
            if kind == SUBSCRIBE:
                for event in self.events:
                    send(*event)
            if kind == COMMAND:
                id, end = content[:4], 5 + content[4]
                name, arguments = content[5:end], content[end:]
                data = self.data
                if name == b"help":
                    # Of all, or of the one that the text between two bytes names.
                    asked = arguments[1:-1].decode()
                    data = self.commands.get(asked, described(asked)) if asked else b"".join(self.commands.values())
                    if asked and data == COUNT:
                        data = b""
                else:
                    send(RAW, b"[" + name + b"]\n")
                if name == b"bad":
                    send(FAILURE, id + b"it is bad")
                else:
                    send(ANSWER, id + struct.pack("<I", len(name)) + name.upper() + data)

    def called(self):
        """The commands so far, without `help`."""
        calls = [content[4:] for kind, content in self.requests if kind == COMMAND]
        return [call for call in calls if not call.startswith(b"\x04help")]


@unittest.skipUnless(os.environ.get("DEVKIT_HOST_TOOLS"), "needs the module of the devShell")
class Viewers(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory(dir="/tmp")))
        self.enterContext(mock.patch.dict(os.environ, {"XDG_RUNTIME_DIR": str(self.dir)}))
        self.hub = Hub(console.socket_path(self.dir))
        self.addCleanup(self.hub.listener.close)
        self.connection = console.Socket(self.dir)
        self.out = io.BytesIO()
        self.enterContext(mock.patch("sys.stdout", io.TextIOWrapper(self.out, write_through=True)))
        self.enterContext(mock.patch("sys.stdin", None))

    def text(self):
        return self.out.getvalue().decode()

    def script(self, text):
        file = self.dir / "script"
        file.write_text(text)
        return monitor.show(self.connection, monitor.Script(self.dir / "elf", file))

    def test_the_status_is_that_of_the_program(self):
        self.hub.events = [(RAW, b"rom\n"), (PACKET, bytes([STDIO]) + b"out\n"), (ENDED, b"\x07it is over")]
        self.assertEqual(monitor.show(self.connection, monitor.Monitor(self.dir / "elf")), 7)
        self.assertEqual(self.text(), "rom\nout\n--- it is over\n")

    def test_only_what_is_wanted_is_shown(self):
        self.hub.events = [(RAW, b"rom\n"), (PACKET, bytes([STDIO]) + b"out\n"), (ENDED, b"\x00it is over")]
        monitor.show(self.connection, monitor.Monitor(self.dir / "elf", output=False))
        self.assertEqual(self.text(), "rom\n--- it is over\n")

    def test_what_is_refused_is_told(self):
        self.hub.events = [(FAILURE, bytes(4) + b"not now"), (ENDED, b"\x00it is over")]
        monitor.show(self.connection, monitor.Monitor(self.dir / "elf"))
        self.assertEqual(self.text(), "--- not now\n--- it is over\n")

    def test_scripts(self):
        self.assertEqual(self.script("one\nquit\nbad\n"), 0)
        self.assertEqual(self.text(), "[one]\n--- ONE\n[quit]\n")
        self.assertEqual([kind for kind, _ in self.hub.requests][:2], [LOCK, SUBSCRIBE])
        self.assertEqual(self.hub.called(), [b"\x03one", b"\x04quit"])
        with self.assertRaisesRegex(Error, "script: line 2: it is bad"):
            self.script("one\nbad\ntwo")
        with self.assertRaisesRegex(Error, "none: No such file|No such file.*none"):
            monitor.Script(self.dir / "elf", self.dir / "none")

    def test_commands(self):
        monitor.command(self.connection, ["one"], self.dir / "elf")
        self.assertEqual((self.text(), self.hub.called()), ("ONE\n", [b"\x03one"]))
        with self.assertRaisesRegex(Error, "it is bad"):
            monitor.command(self.connection, ["two", "bad", "three"], self.dir / "elf")
        self.assertEqual(self.text(), "ONE\nTWO\n")

    def test_only_what_commands_take_is_sent(self):
        monitor.command(self.connection, ["wait 3"], self.dir / "elf")
        self.assertEqual(self.hub.called(), [b"\x04wait\x05\x03"])
        for line, error in [("wait 10", "`10` is not MS"), ("wait", "MS is missing"), ("wait 1 2", "`2` is more"),
                            ("count", "ELF file is not that"), ("wait 3 > a", "no data"), ("wait \"", "quoted")]:
            with self.assertRaisesRegex(Error, error):
                monitor.command(self.connection, [line], self.dir / "elf")
        self.assertEqual(len(self.hub.called()), 1)

    def test_help_tells_what_commands_take(self):
        self.hub.commands = {"wait": WAIT}
        self.hub.events = [(RAW, b"rom\n")]
        monitor.command(self.connection, ["help"], self.dir / "elf")
        text = "wait MS\n    Waits.\n    MS: an integer from 0 to 9\n"
        self.assertEqual(self.text(), text)
        monitor.command(self.connection, ["help wait"], self.dir / "elf")
        self.assertEqual(self.text(), text * 2)
        self.script("help")
        self.assertIn("".join(f"--- {line}\n" for line in text.splitlines()), self.text())

    def test_help_without_the_elf_file_has_the_names(self):
        monitor.command(self.connection, ["help"], self.dir / "elf")
        self.assertEqual(self.text(), "HELP\n")

    def test_files_are_written_where_the_command_is_given(self):
        self.enterContext(contextlib.chdir(self.dir))
        monitor.command(self.connection, ["take > my pic.png"], self.dir / "elf")
        self.assertEqual((self.text(), Path("my pic.png").read_bytes()), ("TAKE\n", b"\xff\x00"))
        self.script("take > b")
        self.assertEqual(Path("b").read_bytes(), b"\xff\x00")
        with self.assertRaisesRegex(Error, "script: line 2: none/c.png: "):
            self.script("one\ntake > none/c.png")

    def test_data_is_shown_if_it_is_text(self):
        monitor.command(self.connection, ["take"], self.dir / "elf")
        self.assertEqual(self.text(), "TAKE\n2 bytes of image/png, for a file with `take > FILE`\n")
        self.hub.data = b"a\nb"
        self.script("list")
        self.assertIn("--- LIST\n--- a\n--- b\n", self.text())

    def test_the_program_starts_once_somebody_listens(self):
        self.hub.events = [(ENDED, b"\x03it is over")]
        notes = []

        def launch(port):
            notes.append("ready")
            try:
                yield
            finally:
                notes.append("over")

        self.assertEqual(self.connection.run(launch, False, monitor.Monitor(self.dir / "elf")), 3)
        self.assertEqual(notes, ["ready", "over"])
        self.assertEqual([kind for kind, _ in self.hub.requests][0], SUBSCRIBE)

    def test_other_versions_are_not_used(self):
        Hub(self.dir / "old", version=b"/")
        port = Port("/dev/a", socket=str(self.dir / "old"))
        with self.assertRaisesRegex(Error, "/dev/a: other tools use it, which are of another version"):
            console.connect(port)

    def test_the_window_is_there_before_the_program(self):
        tool = self.dir / "cockpit"
        tool.write_text(f'#!/bin/sh\necho "$@" > {self.dir}/args\necho ready\nexit 4\n')
        tool.chmod(0o700)
        target = SimpleNamespace(app_crate="app", name="t", resolved=SimpleNamespace(console="socket"))

        def launch(port):
            yield

        with mock.patch.object(process, "tool", lambda name, how=None: tool):
            window = cockpit.Cockpit("elf", target, "release", cockpit.Actions(None), cockpit.Talk(), "board",
                                     [("Port", "p")], "view", level="warn", output=False)
            self.assertEqual(self.connection.run(launch, False, window), 4)
            tool.write_text("#!/bin/sh\n")
            with self.assertRaisesRegex(Error, "the cockpit did not start"):
                self.connection.run(launch, False, window)
        self.assertEqual((self.dir / "args").read_text(),
                         f"--socket {console.socket_path(self.dir)} --elf elf --symbolizer {tool} "
                         f"--title app --subtitle t, release --device board --fact Port=p --view view "
                         f"--level warn --no-output\n")
        self.assertEqual([kind for kind, _ in self.hub.requests], [START])

    def test_nothing_is_left_to_tell_a_closed_window(self):
        reading, writing = os.pipe()
        os.close(reading)
        talk = cockpit.Talk()
        talk.attach(stream := os.fdopen(writing, "w"))
        talk.say("a")
        talk.say("b")
        self.assertTrue(stream.closed)

    def test_the_window_asks_for_what_is_to_be_done(self):
        tool = self.dir / "cockpit"
        tool.write_text(f"""#!/bin/sh
echo ready
heard() {{ while read a; do echo "$a" >> {self.dir}/said; case "$a" in done*|failed*) break; esac; done; }}
heard
for ask in reset reset download run; do echo $ask; heard; done
""")
        tool.chmod(0o700)
        target = SimpleNamespace(app_crate="app", name="t", resolved=SimpleNamespace(console="usb"))
        with mock.patch.object(process, "tool", lambda name, how=None: tool):
            talk = cockpit.Talk()
            talk.say("before\n")

            def run(phase):
                phase("building")
                talk.progress(1, 2, "app")
                raise Error("it does not build")

            reset = mock.Mock(side_effect=[None, Error("it is\nbusy")])
            actions = cockpit.Actions(run, reset, lambda: talk.say("  a\nb\n"))
            with contextlib.redirect_stderr(io.StringIO()):
                window = cockpit.Cockpit("elf", target, "release", actions, talk)
                self.assertEqual(monitor.show(self.connection, window), 0)
        said = re.sub(r"[\d.]+$", "S", (self.dir / "said").read_text(), flags=re.M).splitlines()
        self.assertEqual(said, ["say before", "done S", "done S", "failed it is busy", "phase writing", "say   a",
                                "say b", "done S", "phase building", "progress 1 2 app", "failed it does not build"])

    def test_no_simulator(self):
        with self.assertRaisesRegex(Error, "the simulator does not run"):
            monitor.command(console.Socket(self.dir / "none"), ["one"], self.dir / "elf")


class Instances(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory(dir="/tmp")))
        self.enterContext(mock.patch.dict(os.environ, {"XDG_RUNTIME_DIR": str(self.dir)}))
        self.own = console.socket_path("a")

    def listen(self, path):
        listener = self.enterContext(socket.socket(socket.AF_UNIX))
        listener.bind(str(path))
        listener.listen()

    def other(self, id):
        return self.own.with_name(self.own.name.replace(f"-{os.getpid()}.", f"-{id}."))

    def test_one_is_chosen(self):
        with self.assertRaisesRegex(Error, "the simulator does not run"):
            console.Socket("a").path()
        self.listen(self.own)
        self.assertEqual(console.Socket("a").path(), self.own)
        self.assertEqual(console.instances("b"), {})
        parent = self.other(os.getppid())
        self.listen(parent)
        with self.assertRaisesRegex(Error, rf"(?s)with --instance:.*\n  {os.getppid()}\b"):
            console.Socket("a").path()
        self.assertEqual(console.Socket("a", os.getppid()).path(), parent)
        with self.assertRaisesRegex(Error, "no instance 1 "):
            console.Socket("a", 1).path()

    def test_what_killed_ones_left_is_removed(self):
        ended = subprocess.Popen([sys.executable, "-c", ""])
        ended.wait()
        left = self.other(ended.pid)
        with socket.socket(socket.AF_UNIX) as listener:
            listener.bind(str(left))
            listener.listen()
            # The simulator goes on for other clients.
            self.assertEqual(console.instances("a"), {ended.pid: left})
        self.assertEqual(console.instances("a"), {})
        self.assertFalse(left.exists())


class Ports(unittest.TestCase):
    def setUp(self):
        self.shared = []
        devices = [usb.Device("1:2", "A", (), ("/dev/a",)), usb.Device("1:2", "B", (), ("/dev/b",)),
                   usb.Device("3:4", "", (), ("/dev/c",))]
        self.enterContext(mock.patch.object(usb, "devices", lambda: devices))
        self.enterContext(mock.patch.object(console, "shared_ports", lambda: self.shared))

    def test_names_and_ids(self):
        self.assertEqual(console.choose(Wanted("/dev/a")), Port("/dev/a", "1:2", "A"))
        self.assertEqual(console.choose(Wanted("B")), Port("/dev/b", "1:2", "B"))
        self.assertEqual(console.choose(Wanted(None, ("3:4", "5:6"))), Port("/dev/c", "3:4"))
        self.assertIsNone(console.choose(Wanted("C")))
        self.assertIsNone(console.choose(Wanted(None, ("5:6",))))
        # A port that is of no USB device.
        self.assertEqual(console.choose(Wanted("/dev/null")), Port("/dev/null"))
        with self.assertRaisesRegex(Error, r"(?s)with --port:\n  /dev/a \(serial number A\)\n  /dev/b"):
            console.choose(Wanted(None, ("1:2",)))

    def test_shared_ports_are_there_while_they_are_gone(self):
        gone = Port("/dev/d", "5:6", "D", "/s/d")
        self.shared = [Port("/dev/old", "1:2", "A", "/s/a"), Port("/dev/c", "3:4", "", "/s/c"), gone]
        self.assertEqual(console.choose(Wanted(None, ("5:6",))), gone)
        self.assertEqual(console.choose(Wanted("D")), gone)
        self.assertEqual(console.choose(Wanted("A")).path, "/dev/a")
        self.assertIsNone(console.choose(Wanted(None, ("3:4",))).socket)

    def test_missing_ports(self):
        with self.assertRaisesRegex(Error, "there is no serial port C"):
            console.wait_for(Wanted("C"), 0)
        with self.assertRaisesRegex(Error, "there is no serial port of the board"):
            console.wait_for(Wanted(None, ("5:6",)), 0)


class Sharing(unittest.TestCase):
    def share(self, script):
        """With a `serve` that is a shell script."""
        popen = process.popen
        with mock.patch.object(process, "tool", lambda name: name), \
                mock.patch.object(process, "popen", lambda args, **options: popen(["sh", "-c", script], **options)):
            return console.share(Port("/dev/a"), idle=True)

    def test_what_the_process_says(self):
        self.assertEqual(self.share("echo ready /s/a"), "/s/a")
        self.assertEqual(self.share("echo busy /s/a"), "/s/a")
        with self.assertRaisesRegex(Error, "/dev/a: it is busy"):
            self.share("echo /dev/a: it is busy")
        with self.assertRaisesRegex(Error, "cannot share /dev/a"):
            self.share("true")


if __name__ == "__main__":
    unittest.main()
