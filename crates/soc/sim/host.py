# Running on the host, in the simulator.
import subprocess
from dataclasses import replace

from devkit_cli import console, process
from devkit_cli.error import Error
from devkit_cli.host import images, runner


def app(build):
    return build.dir / "app.sim"


def app_image(scope, builder, partition):
    """Nothing is stored: the simulator starts the ELF of the application."""
    return replace(images.app_image(scope, builder, partition), make=None)


def make_images(build):
    """Writes `app.sim`, all that the simulator needs, in the format of `Image`
    of tools/devkit_simulator. There is no bootloader."""
    r = build.resolved
    flash, soc = r.memory["flash"], r.config["soc"]
    ram = [(m.origin, m.length) for m in r.memory.values() if not m.xip]
    if soc["psram_size"]:
        ram.append((soc["psram_address"], soc["psram_size"]))
    lines = ["devkit-simulator 1", f"isa {r.arch_name}", f"cores {r.cores}",
             *(f"ram {origin:#x} {length:#x}" for origin, length in ram),
             f"flash {flash.origin:#x} {flash.length:#x}"]
    data = []
    for content in build.contents:
        kind = "table" if content.name == "partitions" else "data"
        lines.append(f"{kind} {content.offset:#x} {content.room:#x} {len(content.data)}")
        data.append(content.data)
    data.append(build.elf.read_bytes())
    lines.append(f"elf {len(data[-1])}")
    file = "\n".join(lines).encode() + b"\n\n" + b"".join(data)

    # Replaced at once and only if it changes, for those who watch it.
    path = app(build)
    if not path.is_file() or path.read_bytes() != file:
        path.parent.mkdir(parents=True, exist_ok=True)
        new = path.with_suffix(".new")
        new.write_bytes(file)
        new.replace(path)


@runner("simulator", default=True, takes_args=True)
def run_simulator(build, args, scripted, view):
    """The simulator waits for a client to start the program."""
    if not app(build).is_file():
        raise Error("there is no build of the target; make one with `devkit build`")
    options = [*(["--skip-idle"] if scripted else []), *(["--view", view] if view else [])]
    # In a group of its own, as a Ctrl-C would end it before its client.
    child = process.popen([process.tool("devkit-simulator"), "--flash", build.work / "flash.bin",
                           "--state", build.work / "state", "--socket", console.socket_path(build.work),
                           "--attached", *options, *args, app(build)],
                          stdout=subprocess.PIPE, process_group=0)
    if not child.stdout.readline():
        child.wait()
        raise Error("the simulator did not start")
    try:
        yield
    finally:
        child.wait()
