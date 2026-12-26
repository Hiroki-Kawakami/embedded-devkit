# Evaluation of devkit.ncl files with `nickel export`, through an entry file
# that the CLI writes.
import json
import subprocess
from pathlib import Path

from . import lock
from .error import Error

LIBRARY = Path(__file__).with_name("devkit.ncl")


def literal(text):
    """A Nickel string literal; JSON escapes are valid Nickel ones."""
    return json.dumps(str(text)).replace("%{", "\\%{")


def export(source, path):
    """Writes the Nickel `source` to `path` and returns its value."""
    with lock.held(path.with_suffix(".lock")):
        path.write_text(source)
        try:
            done = subprocess.run(["nickel", "export", "--format", "json", str(path)], capture_output=True, text=True)
        except FileNotFoundError:
            raise Error("nickel is not in this devShell")
    if done.returncode != 0:
        raise Error(message(done.stderr))
    return json.loads(done.stdout)


# What Nickel adds to every error from `std.fail_with`, which the library uses.
FAIL_WITH_NOTES = ("= This error comes from an explicit call to `std.fail_with`",
                   "= The provided message is blamed as a way to localize")


def message(stderr):
    """The parts of a Nickel error that say what and where: its first lines up
    to the first source location, and its notes."""
    lines = stderr.rstrip().splitlines()
    head = []
    for line in lines:
        head.append(line)
        if "┌─" in line:
            break
    if any("std.fail_with" in line for line in lines):
        # The location is in Nickel's library, not in a devkit.ncl.
        head = head[:-1]
    notes = [line for line in lines[len(head):] if line.lstrip().startswith("= ")
             and not line.lstrip().startswith(FAIL_WITH_NOTES)]
    return "\n".join(head + notes)


def entry(body):
    return f"let devkit = import {literal(LIBRARY)} in\n{body}\n"


def files_record(paths):
    return "{\n" + "".join(f"  {literal(name)} = import {literal(path)},\n" for name, path in sorted(paths.items())) + "}"
