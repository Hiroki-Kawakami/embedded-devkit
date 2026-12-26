# The resources of crates: how devkit-resgen makes them from the definition that a
# crate names in `resources`, and their place in their partition. See
# docs/resources.md.
import json
import subprocess
from dataclasses import dataclass, replace
from pathlib import Path

from . import lock
from .build import Step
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
    # What makes the source and all that it includes.
    steps: list
    # What a partition holds of them.
    image: Path | None = None


def plan(crate, dir, definition, work, apart):
    """What makes the resources of `crate`, in `dir`, from `definition`, below
    `work`. With `apart`, they are for a partition, but for those that the
    definition embeds."""
    path = dir / definition
    if not path.is_file():
        raise Error(f"crate `{crate}`: resources: {path} not found")
    resgen = tool("devkit-resgen", "set `resources = true` in mkShell")
    bundled = devkit_src() / "tools" / "devkit_resgen"
    out = work / "resources" / crate / Path(definition).as_posix().replace("/", "_")
    out.mkdir(parents=True, exist_ok=True)

    def step(action, name, inputs, outputs, needs=()):
        command = [resgen, action, str(path), str(bundled), str(out), *([name] if name else [])]
        # The value of the definition rather than its source, which may import
        # other files.
        return Step(f"{name or action} of the resources of {crate}", command, [out / "definition.json", *inputs],
                    outputs, out / "stamps" / "-".join(command[1:2] + command[5:]), list(needs))

    # Those of all targets go to the same place.
    with lock.held(out / "inputs.lock"):
        if subprocess.run([resgen, "inputs", str(path), str(bundled), str(out)]).returncode != 0:
            raise Error(f"crate `{crate}`: devkit-resgen failed for {path}")
        made = json.loads((out / "inputs.json").read_text())
    bin = out / BIN_DIR

    entries = [step("entry", name, inputs, [bin / f"{name}.bin"])
               for name, inputs in made["entries"].items()]
    if not apart or not made["movable"]:
        source = out / "embedded.rs"
        return Resources(crate, source, made["crates"], [step("embedded", None, [], [source]), *entries])
    source, image = out / "partition.rs", out / "partition.bin"
    partition = step("partition", None, [bin / f"{n}.bin" for n in made["movable"]], [source, image], entries)
    return Resources(crate, source, [*made["crates"], "devkit"], [*entries, partition], image)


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
