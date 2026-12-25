# Running on the host, in the simulator.
import subprocess

from devkit_cli import monitor, partitions, process
from devkit_cli.error import Error
from devkit_cli.host import runner

CONSOLE = "socket"


def app(build):
    return build.dir / "app.sim"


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
        kind, room = "table", partitions.TABLE_SIZE
        if content.name != "partitions":
            kind, room = "data", next(p.size for p in r.partitions if p.offset == content.offset)
        lines.append(f"{kind} {content.offset:#x} {room:#x} {len(content.data)}")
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


@runner("simulator", default=True, takes_args=True, uses_port=False)
def run_simulator(build, args, scripted):
    """Returns the simulator, which waits for a client to start the program."""
    options = ["--skip-idle"] if scripted else []
    child = monitor.popen([process.tool("devkit-simulator"), "--flash", build.work / "flash.bin",
                           "--socket", monitor.socket_path(build.work), "--attached", *options, *args, app(build)],
                          stdout=subprocess.PIPE)
    if not child.stdout.readline():
        child.wait()
        raise Error("the simulator did not start")
    return child
