# What the CLI says: with styles and a line that is drawn again and again on a
# terminal, and as plain lines anywhere else.
import contextlib
import os
import re
import sys
import threading
import time

STYLES = {"bold": 1, "dim": 2, "red": 31, "green": 32, "yellow": 33, "cyan": 36}
ESCAPE = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
BAR_WIDTH = 20
# From how many columns on the progress has a bar of that width.
WIDE = 100
FALLBACK_WIDTH = 80
REDRAW_SECONDS = 0.1

# Whether to show what tools say while nothing is wrong, and each crate.
verbose = False

_lock = threading.RLock()
_progress = None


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


def seconds(since):
    return f"{time.monotonic() - since:.1f}s"


def say(verb, text, *names, stream=err):
    stream.write(f"  {style(verb, 'bold', *names)} {text}")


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
        try:
            width = os.get_terminal_size(err.file.fileno()).columns or FALLBACK_WIDTH
        except OSError:
            width = FALLBACK_WIDTH
        # A character in the last column would make some terminals wrap.
        line = self.line(width - 1)
        err.file.write(f"\r{line if err.styled else plain(line)}\x1b[K")
        err.file.flush()

    def clear(self):
        err.file.write("\r\x1b[K")


@contextlib.contextmanager
def task(doing, did, what, shows_progress=False):
    """Says that `what` is being done, and then that it was. The tools within
    `with` have the terminal if they show their own progress."""
    began = time.monotonic()
    if err.live and not (verbose or shows_progress and out.live):
        with Progress(doing, what):
            yield
    else:
        say(doing, what, "cyan")
        yield
    say(did, f"{what} in {seconds(began)}", "green")
