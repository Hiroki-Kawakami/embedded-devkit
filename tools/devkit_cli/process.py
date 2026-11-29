import os
import subprocess

from .error import Error


def run(args, cwd=None, env=None):
    """Runs a command that has to succeed; `env` is added to the environment."""
    try:
        code = subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})}).returncode
    except FileNotFoundError:
        raise Error(f"{args[0]} is not in this devShell")
    if code != 0:
        raise Error(f"{args[0]} failed ({code})")
