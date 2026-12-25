# Running on the host, in the simulator.
import subprocess
from pathlib import Path

from devkit_cli import monitor, partitions, process
from devkit_cli.error import Error
from devkit_cli.soc import Soc, runner


class Sim(Soc):
    @property
    def isa(self):
        return self.resolved.arch_name

    @property
    def app(self):
        return self.image_dir / "app.sim"

    def build(self, elf):
        """Writes `app.sim`, all that the simulator needs, in the format of
        `Image` of tools/devkit_simulator. There is no bootloader."""
        r = self.resolved
        flash, soc = r.memory["flash"], r.config["soc"]
        ram = [(m.origin, m.length) for m in r.memory.values() if not m.xip]
        if soc["psram_size"]:
            ram.append((soc["psram_address"], soc["psram_size"]))
        lines = ["devkit-simulator 1", f"isa {self.isa}", f"cores {r.cores}",
                 *(f"ram {origin:#x} {length:#x}" for origin, length in ram),
                 f"flash {flash.origin:#x} {flash.length:#x}"]
        data = []
        self.contents = self.data_contents()
        for content in self.contents:
            kind, room = "table", partitions.TABLE_SIZE
            if content.name != "partitions":
                kind, room = "data", next(p.size for p in r.partitions if p.offset == content.offset)
            lines.append(f"{kind} {content.offset:#x} {room:#x} {len(content.data)}")
            data.append(content.data)
        data.append(Path(elf).read_bytes())
        lines.append(f"elf {len(data[-1])}")
        file = "\n".join(lines).encode() + b"\n\n" + b"".join(data)

        # Replaced at once and only if it changes, for those who watch it.
        if not self.app.is_file() or self.app.read_bytes() != file:
            self.image_dir.mkdir(parents=True, exist_ok=True)
            new = self.app.with_suffix(".new")
            new.write_bytes(file)
            new.replace(self.app)
        print(f"    images in {self.image_dir}", flush=True)

    @property
    def socket(self):
        return monitor.socket_path(self.target.dir)

    def connection(self, port):
        if port:
            raise Error("the simulator has no serial port")
        return ["--socket", self.socket]

    @runner("simulator", default=True, takes_args=True)
    def run_simulator(self, elf):
        """Returns the simulator, which waits for a client to start the
        program."""
        child = monitor.popen([process.tool("devkit-simulator"), "--flash", self.target.dir / "flash.bin",
                               "--socket", self.socket, "--attached", *self.args, self.app], stdout=subprocess.PIPE)
        if not child.stdout.readline():
            child.wait()
            raise Error("the simulator did not start")
        return child

    def start(self, method, elf, port, show):
        if self.script:
            self.args = ["--skip-idle", *self.args]
        simulator = method(self, elf)
        try:
            return monitor.execute([*show, "--start"])
        finally:
            monitor.wait(simulator)


SOC = Sim
