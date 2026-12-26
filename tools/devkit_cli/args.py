# The commands of the CLI, each with its arguments, by which they are parsed and
# described.
import argparse
import textwrap

from .error import Error
from .terminal import style

GROUPS = {}
COMMANDS = {}


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Error(f"{message}\n{self.format_usage().rstrip()}")


def arg(*names, **options):
    """An argument of a command, as `ArgumentParser.add_argument` takes it."""
    return names, options


def command(group, name, *args, rest=None):
    """Makes a function a command, with its docstring as the description. It
    gets the parsed arguments. With `rest`, what followed `--` is a list in
    `args.rest`; for the others, it is an error."""
    def mark(function):
        parser = Parser(prog=f"devkit {name}", description=" ".join(function.__doc__.split()), allow_abbrev=False,
                        add_help=False)
        parser.add_argument("-h", "--help", action="help", help=argparse.SUPPRESS)
        for names, options in args:
            parser.add_argument(*names, **options)
        if rest:
            parser.usage = f"{parser.format_usage().removeprefix('usage: ').rstrip()} [-- {rest}]"
        parser.set_defaults(function=function, takes_rest=rest is not None)
        COMMANDS[name] = parser
        GROUPS.setdefault(group, []).append(parser)
        return function
    return mark


def overview():
    lines = ["usage: devkit [-C dir] <command> [args]", "       devkit <command> --help"]
    for group, parsers in GROUPS.items():
        lines += ["", style(f"{group}:", "bold")]
        for parser in parsers:
            usage = " ".join(parser.format_usage().split()).removeprefix("usage: devkit ")
            name = usage.split()[0]
            first, *others = textwrap.wrap(usage, 90, initial_indent="  ", subsequent_indent="      ")
            lines += [first.replace(name, style(name, "bold", "cyan"), 1), *others]
            lines += textwrap.wrap(parser.description, 80, initial_indent="          ", subsequent_indent="          ")
    return "\n".join(lines)


def parse(name, args):
    if name not in COMMANDS:
        raise Error(f"unknown command `{name}`\n{overview()}")
    parser = COMMANDS[name]
    # argparse would take what follows for arguments of the command.
    at = args.index("--") if "--" in args else len(args)
    parsed = parser.parse_intermixed_args(args[:at])
    if args[at:] and not parsed.takes_rest:
        parser.error("nothing can follow `--`")
    parsed.rest = args[at + 1:]
    return parsed
