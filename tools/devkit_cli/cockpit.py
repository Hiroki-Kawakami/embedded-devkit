# The window of the program behind a connection of console.py. See
# docs/cockpit.md.
import contextlib
import subprocess
import threading
import time
from dataclasses import dataclass
from typing import Callable

from . import process, terminal
from .error import Error

TOOL = "devkit-cockpit"
MISSING = "it is there on macOS, unless mkShell has `cockpit = false`"


def is_there():
    return TOOL in process.tools()


@dataclass(frozen=True)
class Actions:
    """What the window asks for. `run` gets what to call with the name of each
    phase. None for what the window does itself."""
    run: Callable
    reset: Callable | None = None
    download: Callable | None = None


class Talk:
    """Tells the window what is said on the terminal, as the `listener` of
    terminal.py. What comes before the window is kept for it."""

    def __init__(self):
        self.lock = threading.Lock()
        self.kept = []
        self.stream = None
        self.began = time.monotonic()

    def attach(self, stream):
        with self.lock:
            self.stream = stream
            for line in self.kept:
                self.write(line)

    def write(self, line):
        if self.stream.closed:
            return
        try:
            self.stream.write(line)
            self.stream.flush()
        except BrokenPipeError:
            # The window is closed. The line stays in the buffer, and would fail
            # again whenever Python closes the stream.
            with contextlib.suppress(BrokenPipeError):
                self.stream.close()

    def send(self, word, text=""):
        line = f"{word} {text}".rstrip() + "\n"
        with self.lock:
            if self.stream:
                self.write(line)
            else:
                self.kept.append(line)

    def say(self, text):
        for line in text.removesuffix("\n").split("\n"):
            self.send("say", line)

    def progress(self, done, total, name):
        self.send("progress", f"{done} {total} {name}")

    def phase(self, name):
        """"building" or "writing"."""
        if name == "building":
            self.began = time.monotonic()
        self.send("phase", name)

    def done(self):
        self.send("done", f"{time.monotonic() - self.began:.1f}")

    def failed(self, error):
        self.send("failed", " ".join(terminal.plain(str(error)).split()))


class Cockpit:
    """As a `Viewer` of monitor.py, until the window is closed. `facts` are what
    it shows about the device, (name, value), and `device` what it calls it.
    `view` is the socket for the screen of a simulator, and `case` the picture of
    what the screen is in."""

    def __init__(self, elf, target, profile, actions, talk, device=None, facts=(), view=None, case=None, level=None,
                 module="", logs=True, output=True):
        self.tool = process.tool(TOOL, MISSING)
        self.elf = elf
        self.actions = actions
        self.talk = talk
        self.view = view
        self.options = ["--title", target.app_crate, "--subtitle", f"{target.name}, {profile}",
                        *(["--device", device] if device else []),
                        *(o for name, value in facts for o in ("--fact", f"{name}={value}")),
                        *(["--view", view] if view else []), *(["--case", case] if case else []),
                        *(["--level", level] if level else []), *(["--module", module] if module else []),
                        *([] if logs else ["--no-logs"]), *([] if output else ["--no-output"]),
                        *(["--asks-reset"] if actions.reset else [])]

    def listen(self, client, waits=False):
        self.child = process.popen([self.tool, "--socket", client.path, "--elf", self.elf,
                                    "--symbolizer", process.tool("llvm-symbolizer"), *self.options],
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        if not self.child.stdout.readline():
            self.child.wait()
            raise Error("the cockpit did not start")
        self.talk.attach(self.child.stdin)

    def show(self, client):
        """Returns the status. Does what each line of the window asks for."""
        self.talk.done()
        for line in self.child.stdout:
            self.talk.began = time.monotonic()
            try:
                match line.strip():
                    case "reset":
                        self.actions.reset()
                    case "download":
                        self.talk.phase("writing")
                        self.actions.download()
                    case "run":
                        self.actions.run(self.talk.phase)
            except (Error, OSError) as e:
                terminal.say("error:", str(e), "red")
                self.talk.failed(e)
            else:
                self.talk.done()
        return self.child.wait()
