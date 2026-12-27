# Shows and controls the program behind a connection of console.py. See
# docs/console.md.
import contextlib
import errno
import os
import signal
import sys
import threading
import time

from . import process, terminal
from .console import errors, module
from .error import Error

LEVELS = ("error", "warn", "info", "debug", "trace")
READ_INTERVAL = 0.5
# The commands whose data is known here: what to show of an answer rather than its
# text, or None.
ANSWERS = {"help": lambda printer, event: printer.help(event)}


def answers(line):
    return ANSWERS.get(line.strip().partition(" ")[0])


class Viewer:
    """Prints what the program sends. `elf` is its ELF file, and `shown` what to
    show of it, as the options of `Printer`."""

    def __init__(self, elf, **shown):
        self.elf = elf
        self.shown = shown

    def listen(self, client, waits=False):
        """Has `client` get everything from now on, for `show`. With `waits`,
        what others do now comes to its end first, rather than being an error."""
        self.printer = module().Printer(self.elf, process.tool("llvm-symbolizer"), color=terminal.out.styled,
                                        **self.shown)
        client.answer(client.subscribe())

    def write(self, text):
        sys.stdout.buffer.write(text)
        sys.stdout.buffer.flush()

    def see(self, event):
        """What comes before an answer."""
        self.write(self.printer.event(event))

    def answer(self, client, id):
        while (event := client.next()).answer != id:
            self.see(event)
        return event

    def carry_out(self, client, line):
        """What to show of the answer to a command."""
        event = self.answer(client, client.command(line))
        text = event.result()
        show = answers(line)
        return show and show(self.printer, event) or text


class Monitor(Viewer):
    """Prints it until the program ends, or a Ctrl-C, and sends it what is typed."""

    def show(self, client):
        """Returns the status."""
        if sys.stdin and sys.stdin.isatty():
            threading.Thread(target=send_lines, args=[client.input()], daemon=True).start()
        with contextlib.suppress(KeyboardInterrupt):
            while True:
                event = client.next()
                if event.answer == 0:
                    self.refused(event)
                self.write(self.printer.event(event))
                if event.ended is not None:
                    return event.ended
        return 0

    def refused(self, event):
        try:
            event.result()
        except module().ConsoleError as e:
            self.write(self.printer.notice(str(e)))


def send_lines(input):
    """Sends what is typed, until its end."""
    # Would stop the whole process while it is in the background.
    signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGTTIN])
    with contextlib.suppress(module().ConsoleError):
        while True:
            try:
                # Not through sys.stdin, whose lock Python needs to exit.
                line = os.read(0, 4096)
            except OSError as e:
                if e.errno != errno.EIO:
                    return
                time.sleep(READ_INTERVAL)
                continue
            if not line:
                return
            input.send(line)


class Script(Viewer):
    """Carries out the commands in a file, and prints the rest meanwhile."""

    def __init__(self, elf, file, **shown):
        super().__init__(elf, **shown)
        self.file = file
        try:
            with open(file, encoding="utf-8") as lines:
                self.lines = [line.rstrip("\n") for line in lines]
        except (OSError, UnicodeError) as e:
            raise Error(f"{file}: {e}")

    def listen(self, client, waits=False):
        self.lock = client.lock_script(wait=waits)
        super().listen(client, waits)

    def show(self, client):
        """Ends at an error, or at `quit`. Returns the status."""
        self.answer(client, self.lock).result()
        # The program may be over at the end, which is an error.
        for number, line in enumerate([*self.lines, ""], 1):
            try:
                text = self.carry_out(client, line)
            except module().ConsoleError as e:
                if line.strip() == "quit":
                    return 0
                where = f"line {number}" if number <= len(self.lines) else "at its end"
                raise Error(f"{self.file}: {where}: {e}")
            if line.strip() == "quit":
                return 0
            for part in text.splitlines():
                self.write(self.printer.notice(part))
        return 0


class Answers(Viewer):
    """Only what commands answer. Listens only if that needs the ELF file."""

    printer = None

    def see(self, event):
        if self.printer:
            # Some tell which program it is.
            self.printer.event(event)


@errors()
def show(connection, viewer):
    """Has the `viewer` show the program that runs. Returns the status."""
    with contextlib.closing(connection.connect()) as client:
        viewer.listen(client)
        return viewer.show(client)


@errors()
def command(connection, lines, elf):
    """Carries out the commands `lines`, and prints only their answers. `elf` is
    the ELF file of the program."""
    viewer = Answers(elf)
    with contextlib.closing(connection.connect()) as client:
        if len(lines) > 1:
            client.answer(client.lock_script())
        if any(map(answers, lines)):
            viewer.listen(client)
        for line in lines:
            try:
                text = viewer.carry_out(client, line)
            except module().ConsoleError:
                if line.strip() != "quit":
                    raise
            if line.strip() == "quit":
                return
            if text:
                print(text)
