import os
import subprocess
import tomllib
from pathlib import Path

from . import terminal
from .error import Error


def run(args, cwd=None, env=None, shows_progress=False):
    """Runs a command that has to succeed; `env` is added to the environment.
    What it says is only shown if it fails, or on a terminal if it
    `shows_progress`."""
    shown = terminal.verbose or shows_progress and terminal.out.live
    output = {} if shown else {"stdout": subprocess.PIPE, "stderr": subprocess.STDOUT}
    try:
        done = subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})}, **output)
    except FileNotFoundError:
        raise Error(f"{args[0]} is not in this devShell")
    if done.returncode != 0:
        if done.stdout:
            terminal.err.write(done.stdout.decode(errors="replace"))
        raise Error(f"{Path(args[0]).name} failed ({done.returncode})")


def tool(name, how="add a soc that needs it to the socs of mkShell"):
    """The path of the host tool `name` of the devShell. `how` is what adds it
    there."""
    path = os.environ.get("DEVKIT_HOST_TOOLS")
    if not path:
        raise Error("DEVKIT_HOST_TOOLS is not set; run inside the devShell")
    tools = tomllib.loads(Path(path).read_text())
    if name not in tools:
        raise Error(f"host tool `{name}` is not in this devShell; {how}")
    return tools[name]
