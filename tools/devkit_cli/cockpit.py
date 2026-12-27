# The window of the program behind a connection of console.py. See
# docs/cockpit.md.
import contextlib
import os
import subprocess

from . import process
from .error import Error

TOOL = "devkit-cockpit"
MISSING = "it is there on macOS, unless mkShell has `cockpit = false`"


def is_there():
    return TOOL in process.tools()


class Cockpit:
    """As a `Viewer` of monitor.py, until the window is closed. `reset` resets the
    board, or is None if a command has to."""

    def __init__(self, elf, target, profile, reset, level=None, module="", logs=True, output=True):
        self.tool = process.tool(TOOL, MISSING)
        self.elf = elf
        self.reset = reset
        self.title = f"{target.app_crate} ({target.name}, {profile})"
        if target.resolved.console == "socket":
            self.title += f" {os.getpid()}"
        self.options = [*(["--level", level] if level else []), *(["--module", module] if module else []),
                        *([] if logs else ["--no-logs"]), *([] if output else ["--no-output"]),
                        *(["--asks-reset"] if reset else [])]

    def listen(self, client, waits=False):
        self.child = process.popen([self.tool, "--socket", client.path, "--elf", self.elf,
                                    "--symbolizer", process.tool("llvm-symbolizer"), "--title", self.title,
                                    *self.options], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        if not self.child.stdout.readline():
            self.child.wait()
            raise Error("the cockpit did not start")

    def show(self, client):
        """Returns the status. Resets the board for each line `reset`, and answers
        with an error or an empty line."""
        for _ in self.child.stdout:
            error = ""
            try:
                self.reset()
            except Error as e:
                error = " ".join(str(e).split())
            with contextlib.suppress(BrokenPipeError):
                self.child.stdin.write(f"{error}\n")
                self.child.stdin.flush()
        return self.child.wait()
