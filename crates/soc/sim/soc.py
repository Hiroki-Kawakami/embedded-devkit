# Running on the host, in the simulator.
import subprocess
import sys

from devkit_cli import partitions, process
from devkit_cli.error import Error
from devkit_cli.soc import Soc, runner

ERASED = b"\xff"


class Sim(Soc):
    @property
    def isa(self):
        return self.resolved.arch_name

    def build(self, elf):
        """Without a bootloader or images: the simulator takes the ELF."""
        self.contents = self.data_contents()

    def update_flash(self, path):
        """Writes what the application may read from the flash to the file,
        and leaves the rest as programs left it. Without a file, or if the
        partitions have changed, the rest is erased."""
        size = self.resolved.memory["flash"].length
        flash = bytearray(path.read_bytes() if path.is_file() else b"")
        table = next(c for c in self.contents if c.name == "partitions")
        if len(flash) != size or flash[table.offset:table.offset + len(table.data)] != table.data:
            flash = bytearray(ERASED * size)
        for content in self.contents:
            # The rest of an erased partition reads as erased.
            room = next((p.size for p in self.resolved.partitions if p.offset == content.offset), partitions.TABLE_SIZE)
            flash[content.offset:content.offset + room] = content.data.ljust(room, ERASED)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(flash)

    @runner("simulator", default=True, takes_args=True)
    def run_simulator(self, elf):
        r = self.resolved
        flash = r.memory["flash"]
        flash_file = self.target.dir / "flash.bin"
        self.update_flash(flash_file)
        args = [process.tool("devkit-simulator"), "--isa", self.isa, "--cores", str(r.cores),
                "--flash", f"{flash.origin:#x}:{flash.length:#x}:{flash_file}"]
        ram = [(m.origin, m.length) for m in r.memory.values() if not m.xip]
        soc = r.config["soc"]
        if soc["psram_size"]:
            ram.append((soc["psram_address"], soc["psram_size"]))
        for origin, length in ram:
            args += ["--ram", f"{origin:#x}:{length:#x}"]
        try:
            status = subprocess.run([*args, *self.args, str(elf)]).returncode
        except FileNotFoundError:
            raise Error(f"{args[0]} is not in this devShell")
        except KeyboardInterrupt:
            status = 130
        # The program's own, which need not mean that it failed.
        if status:
            sys.exit(status)


SOC = Sim
