import codecs
import contextlib
import os
import subprocess
import termios
import tomllib
from pathlib import Path

from . import terminal
from .error import Error


def run(args, cwd=None, env=None, shows_progress=False):
    """Runs a command that has to succeed; `env` is added to the environment.
    What it says is only shown if it fails, or on a terminal if it
    `shows_progress`."""
    shown = terminal.shows_tools(shows_progress)
    output = {} if shown else {"stdout": subprocess.PIPE, "stderr": subprocess.STDOUT}
    env = {**os.environ, **(env or {})}
    with terminal.screen() if shows_progress and not shown else contextlib.nullcontext() as screen:
        if screen:
            status = draw(args, screen, cwd=cwd, env=env)
            said = "\n".join(screen.lines)
        else:
            try:
                done = subprocess.run(args, cwd=cwd, env=env, **output)
            except FileNotFoundError:
                raise Error(f"{args[0]} is not in this devShell")
            status, said = done.returncode, (done.stdout or b"").decode(errors="replace")
    if status != 0:
        fail(args, status, said)


def draw(args, screen, **options):
    """Runs a command on a terminal of its own, which `screen` shows, and
    returns its status. Tools only draw their progress on a terminal."""
    ours, theirs = os.openpty()
    with open(ours, "rb", buffering=0) as output:
        try:
            termios.tcsetwinsize(theirs, screen.size())
            child = popen(args, stdout=theirs, stderr=theirs, **options)
        finally:
            os.close(theirs)
        decoder = codecs.getincrementaldecoder("utf-8")("replace")
        with child:
            # Linux has an error for the end, once nobody has the other side.
            with contextlib.suppress(OSError):
                while data := output.read(4096):
                    screen.feed(decoder.decode(data))
    return child.returncode


def fail(args, status, said):
    if said:
        terminal.err.write(said)
    raise Error(f"{Path(args[0]).name} failed ({status})")


def popen(args, **options):
    try:
        return subprocess.Popen([str(a) for a in args], **options)
    except FileNotFoundError:
        raise Error(f"{args[0]} is not in this devShell")


@contextlib.contextmanager
def paused(args, mark):
    """Runs a command that has to succeed, and that says `mark` once it waits
    for a line: that comes at the end of `with`, or the end of its standard
    input after an error there. What it says is only shown if it fails."""
    said = []

    def read():
        """Whether it said `mark` before its end."""
        for line in child.stdout:
            if terminal.verbose:
                terminal.err.write(line)
            else:
                said.append(line)
            if line.strip() == mark:
                return True
        return False

    def end():
        read()
        if child.wait() != 0:
            fail(args, child.returncode, "".join(said))

    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                          errors="replace") as child:
        if not read():
            end()
            raise Error(f"{Path(args[0]).name} ended too early")
        try:
            yield
        except BaseException:
            child.stdin.close()
            read()
            raise
        with contextlib.suppress(BrokenPipeError):
            child.stdin.write("\n")
            child.stdin.close()
        end()


def tools():
    """The path of each host tool of the devShell, by its name."""
    path = os.environ.get("DEVKIT_HOST_TOOLS")
    if not path:
        raise Error("DEVKIT_HOST_TOOLS is not set; run inside the devShell")
    return tomllib.loads(Path(path).read_text())


def tool(name, how="add a soc that needs it to the socs of mkShell"):
    """The path of the host tool `name`. `how` is what adds it to the devShell."""
    path = tools().get(name)
    if path is None:
        raise Error(f"host tool `{name}` is not in this devShell; {how}")
    return path
