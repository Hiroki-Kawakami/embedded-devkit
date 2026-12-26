# Boot modes in which a runner loads programs into RAM itself, instead of having
# the bootloader load them from the flash: those with `load`, a list of the
# programs. See docs/boot.md.
from ..error import Error, check_keys

BOOTLOADER = "bootloader"


def loaded(build):
    """The programs that the runner loads into RAM, or none."""
    where = f"boot mode `{build.boot_mode}`"
    check_keys(where, build.boot, {"load"})
    programs = list(dict.fromkeys(build.boot.get("load", [])))
    if not programs:
        return []
    for program in programs:
        if program not in build.programs:
            raise Error(f"{where}: load: there is no program `{program}`")
    for program in (BOOTLOADER, build.resolved.app):
        if program not in programs:
            raise Error(f"{where}: load needs `{program}`, without which nothing starts")
    if build.resolved.code.xip:
        raise Error(f"{where}: what is loaded cannot have its code in `{build.resolved.code.name}`")
    return programs


def not_loaded(build, programs):
    """What is still to be stored in the flash if `programs` are loaded."""
    return [c for c in build.contents if not c.programs or not set(c.programs) <= set(programs)]
