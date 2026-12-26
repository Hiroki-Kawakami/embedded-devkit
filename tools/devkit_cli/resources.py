# The resources of crates: runs devkit-resgen for the definition that a crate
# names in `resources`, and places them in their partition. See
# docs/resources.md.
import hashlib
import json
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, replace
from pathlib import Path

from .error import Error
from .index import devkit_src
from .partitions import for_resources
from .process import tool

# Where devkit-resgen puts what the generated crate includes.
BIN_DIR = "resgen"


@dataclass(frozen=True)
class Resources:
    crate: str
    # The generated crate's source, and the crates that it uses.
    source: Path
    crates: list
    # What a partition holds of them.
    image: Path | None = None


class Step:
    """One run of devkit-resgen, skipped while its inputs are as they were."""

    def __init__(self, command, inputs, outputs, stamp):
        self.command = command
        self.inputs = inputs
        self.outputs = outputs
        self.stamp = stamp

    def fingerprint(self):
        h = hashlib.sha256("\0".join(self.command).encode())
        for path in self.inputs:
            try:
                h.update(f"\0{path}\0".encode() + hashlib.sha256(Path(path).read_bytes()).digest())
            except OSError as e:
                raise Error(f"resources: {e}")
        return h.hexdigest()

    def run(self):
        print_ = self.fingerprint()
        if self.stamp.is_file() and self.stamp.read_text() == print_ and all(o.is_file() for o in self.outputs):
            return
        # What this leaves if it is interrupted is not what the fingerprint is of.
        self.stamp.unlink(missing_ok=True)
        if subprocess.run(self.command).returncode != 0:
            raise Error(f"devkit-resgen failed for {self.command[2]}")
        self.stamp.parent.mkdir(parents=True, exist_ok=True)
        self.stamp.write_text(print_)


def generate(crate, dir, definition, work, apart):
    """Makes the resources of `crate`, in `dir`, from `definition`, below
    `work`. With `apart`, they are for a partition, but for those that the
    definition embeds."""
    path = dir / definition
    if not path.is_file():
        raise Error(f"crate `{crate}`: resources: {path} not found")
    resgen = tool("devkit-resgen", "set `resources = true` in mkShell")
    bundled = devkit_src() / "tools" / "devkit_resgen"
    out = work / "resources" / crate / Path(definition).as_posix().replace("/", "_")
    out.mkdir(parents=True, exist_ok=True)

    def step(action, name, inputs, outputs):
        command = [resgen, action, str(path), str(bundled), str(out), *([name] if name else [])]
        # The value of the definition rather than its source, which may import
        # other files.
        return Step(command, [out / "definition.json", *inputs], outputs,
                    out / "stamps" / "-".join(command[1:2] + command[5:]))

    if subprocess.run([resgen, "inputs", str(path), str(bundled), str(out)]).returncode != 0:
        raise Error(f"crate `{crate}`: devkit-resgen failed for {path}")
    made = json.loads((out / "inputs.json").read_text())
    bin = out / BIN_DIR

    steps = [step("entry", name, inputs, [bin / f"{name}.bin"])
             for name, inputs in made["entries"].items()]
    if not apart or not made["movable"]:
        source = out / "embedded.rs"
        run_all([step("embedded", None, [], [source]), *steps])
        return Resources(crate, source, made["crates"])
    run_all(steps)
    source, image = out / "partition.rs", out / "partition.bin"
    step("partition", None, [bin / f"{n}.bin" for n in made["movable"]], [source, image]).run()
    return Resources(crate, source, [*made["crates"], "devkit"], image)


def run_all(steps):
    with ThreadPoolExecutor(os.cpu_count() or 4) as pool:
        for done in [pool.submit(step.run) for step in steps]:
            done.result()


def place(made, partitions, path):
    """`partitions` with what is for that of type `resources` of `made`, the
    resources of a build, which goes to `path`: the image of each crate, one
    after the other."""
    images = [r.image.read_bytes() for r in made if r.image is not None]
    if not images:
        return partitions
    [partition] = for_resources(partitions)
    data = b"".join(images)
    if len(data) > partition.size:
        raise Error(f"partition `{partition.name}`: the resources are {len(data):#x} bytes; it has {partition.size:#x}")
    path.write_bytes(data)
    return [replace(p, image=path) if p is partition else p for p in partitions]
