import os
import subprocess
import tomllib
from pathlib import Path

from .error import Error


def run(args, cwd=None, env=None):
    """Runs a command that has to succeed; `env` is added to the environment."""
    try:
        code = subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})}).returncode
    except FileNotFoundError:
        raise Error(f"{args[0]} is not in this devShell")
    if code != 0:
        raise Error(f"{Path(args[0]).name} failed ({code})")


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
