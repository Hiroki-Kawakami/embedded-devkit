# What the CLI says: with styles and a line that is drawn again and again on a
# terminal, and as plain lines anywhere else.
import contextlib
import os
import re
import sys
import threading
import time

STYLES = {"bold": 1, "dim": 2, "red": 31, "green": 32, "yellow": 33, "cyan": 36}
ESCAPE = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")
DRAWN = re.compile(ESCAPE.pattern + r"|[\r\n]|[^\x1b\r\n]+")
CUT_ESCAPE = re.compile(r"(\x1b(\[[0-9;?]*)?)?\Z")
BAR_WIDTH = 20
# From how many columns on the progress has a bar of that width.
WIDE = 100
FALLBACK_SIZE = (80, 24)
SCREEN_LINES = 6
SCREEN_INDENT = "    "
REDRAW_SECONDS = 0.1

# Whether to show what tools say while nothing is wrong, and each crate.
verbose = False

_lock = threading.RLock()
_progress = None
# Gets what is said here too, in styles, with `say(text)`, and each step of a
# progress, with `progress(done, total, name)`.
_listener = None


def listen(listener):
    global _listener
    _listener = listener


class Stream:
    """One of the standard streams, which may be another at any time."""

    def __init__(self, name):
        self.name = name

    @property
    def file(self):
        return getattr(sys, self.name)

    @property
    def live(self):
        """Whether it is a terminal that can draw over what it shows."""
        return self.file.isatty() and os.environ.get("TERM") != "dumb"

    @property
    def styled(self):
        return self.live and not os.environ.get("NO_COLOR")

    def write(self, text):
        """Writes whole lines, above the progress."""
        if not text.endswith("\n"):
            text += "\n"
        with _lock:
            if _progress:
                _progress.clear()
            self.file.write(text if self.styled else plain(text))
            self.file.flush()
            if _progress:
                _progress.draw()
            if _listener:
                _listener.say(text)


out = Stream("stdout")
err = Stream("stderr")


def style(text, *names):
    """`text` in styles, which a stream leaves out where it has none."""
    return f"\x1b[{';'.join(str(STYLES[name]) for name in names)}m{text}\x1b[0m" if text and names else text


def plain(text):
    return ESCAPE.sub("", text)


def bar(part, *names, width=BAR_WIDTH):
    """A bar of which `part`, from 0 to 1, is filled."""
    filled = min(width, max(0, round(part * width)))
    return style("━" * filled, *names) + style("─" * (width - filled), "dim")


def trace(text):
    """Writes to `err` what the progress shows on a terminal."""
    if verbose or not err.live:
        err.write(text)
    elif _listener:
        _listener.say(text)


def shows_tools(shows_progress=False):
    """Whether tools have the terminal, which their output cannot be told to a
    listener from."""
    return verbose or shows_progress and out.live and not _listener


def seconds(since):
    return f"{time.monotonic() - since:.1f}s"


def say(verb, text, *names, stream=err):
    stream.write(f"  {style(verb, 'bold', *names)} {text}")


def cut(text, width):
    """The first `width` characters of `text`, and all of its styles."""
    parts = []
    end = 0
    for escape in [*ESCAPE.finditer(text), None]:
        shown = text[end:escape.start() if escape else None][:width]
        width -= len(shown)
        parts += [shown, escape.group() if escape else ""]
        end = escape.end() if escape else end
    return "".join(parts)


class Screen:
    """The lines that a tool draws on a terminal of its own, as far as tools draw
    over what they show: whole lines."""

    def __init__(self):
        self.lines = [""]
        self.row = 0
        self.returned = False
        self.rest = ""

    def feed(self, text):
        with _lock:
            self.take(self.rest + text)

    def take(self, text):
        # The start of an escape sequence, whose end is still to come.
        self.rest = CUT_ESCAPE.search(text).group()
        for part in DRAWN.findall(text.removesuffix(self.rest)):
            if part == "\n":
                self.row += 1
                self.lines += [""] * (self.row + 1 - len(self.lines))
                self.returned = False
            elif part == "\r":
                self.returned = True
            elif part.startswith("\x1b") and part[-1] == "A":
                self.row = max(0, self.row - int(part[2:-1] or 1))
            elif part.startswith("\x1b") and part[-1] == "K":
                self.lines[self.row] = ""
            elif not part.startswith("\x1b") or part[-1] == "m":
                if self.returned:
                    self.lines[self.row] = ""
                    self.returned = False
                self.lines[self.row] += part

    def size(self):
        """Rows and columns, as much as is shown of them."""
        width, height = size()
        return height, max(1, width - 1 - len(SCREEN_INDENT))

    def last(self, count):
        shown = [line for line in self.lines if plain(line).strip()]
        return shown[-count:] if count > 0 else []


@contextlib.contextmanager
def screen():
    """Shows below the progress, within `with`, what is fed to the screen. None
    if there is no progress to be seen."""
    progress = _progress
    if not progress:
        yield None
        return
    progress.screen = Screen()
    try:
        yield progress.screen
    finally:
        with _lock:
            progress.clear()
            progress.screen = None
            progress.draw()


def size():
    try:
        size = os.get_terminal_size(err.file.fileno())
        return size.columns or FALLBACK_SIZE[0], size.lines or FALLBACK_SIZE[1]
    except OSError:
        return FALLBACK_SIZE


class Progress:
    """The line that shows, within `with`, what goes on. Nothing if this is not
    a terminal. `total` is the number of steps, if there are any."""

    def __init__(self, verb, title, total=0):
        self.verb = verb
        self.title = title
        self.total = total
        self.done = 0
        self.names = []
        self.began = time.monotonic()
        self.ended = threading.Event()
        self.thread = None
        self.screen = None

    def __enter__(self):
        global _progress
        if err.live:
            with _lock:
                _progress = self
                self.draw()
            self.thread = threading.Thread(target=self.keep_drawing, daemon=True)
            self.thread.start()
        return self

    def __exit__(self, *_):
        global _progress
        if self.thread:
            self.ended.set()
            self.thread.join()
            with _lock:
                self.clear()
                err.file.flush()
                _progress = None

    def keep_drawing(self):
        while not self.ended.wait(REDRAW_SECONDS):
            with _lock:
                self.draw()

    @contextlib.contextmanager
    def step(self, name):
        """Names a step while it runs."""
        with _lock:
            self.names.append(name)
            if _listener:
                _listener.progress(self.done, self.total, name)
        try:
            yield
        finally:
            with _lock:
                self.names.remove(name)
                self.done += 1

    def line(self, width):
        line = f"  {style(self.verb, 'bold', 'cyan')} {self.title}"
        if self.total:
            bar_width = BAR_WIDTH if width >= WIDE else BAR_WIDTH // 2
            line += f"  {bar(self.done / self.total, 'cyan', width=bar_width)}  {self.done}/{self.total}"
        line += f"  {style(seconds(self.began), 'dim')}"
        room = width - len(plain(line))
        if room < 0:
            return plain(line)[:width]
        names = "  " + ", ".join(dict.fromkeys(self.names))
        if len(names) > room:
            names = names[:max(0, room - 1)] + "…"[:room]
        return line + style(names, "dim")

    def draw(self):
        width, height = size()
        # A character in the last column would make some terminals wrap.
        line = self.line(width - 1)
        drawn = f"\r{line if err.styled else plain(line)}\x1b[K"
        if self.screen:
            below = self.screen.last(min(SCREEN_LINES, height - 2))
            for line in below:
                line = SCREEN_INDENT + cut(line, width - 1 - len(SCREEN_INDENT))
                drawn += f"\n{line}\x1b[0m\x1b[K" if err.styled else f"\n{plain(line)}\x1b[K"
            # The cursor stays in the line of the progress, for `clear`.
            drawn += "\x1b[J" + (f"\x1b[{len(below)}A" if below else "")
        err.file.write(drawn)
        err.file.flush()

    def clear(self):
        err.file.write("\r\x1b[J" if self.screen else "\r\x1b[K")


@contextlib.contextmanager
def task(doing, did, what, shows_progress=False):
    """Says that `what` is being done, and then that it was. The tools within
    `with` have the terminal if they show their own progress."""
    began = time.monotonic()
    if err.live and not shows_tools(shows_progress):
        with Progress(doing, what):
            yield
    else:
        say(doing, what, "cyan")
        yield
    say(did, f"{what} in {seconds(began)}", "green")
