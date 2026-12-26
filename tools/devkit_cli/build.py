# Runs the steps of a build, of which most compile a crate with rustc: each once
# what it needs from others is there, in parallel, skipping those whose inputs
# are as they were.
import contextlib
import json
import os
import subprocess
import sys
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path

from . import lock
from .changes import Hashes, changed_since, fingerprint
from .error import Error

EDITION = "2024"
OPT_LEVELS = {"0", "1", "2", "3", "s", "z"}
# The files in the directories for the linker that it may read.
LINKER_INPUTS = {".x", ".ld", ".a", ".o"}


@dataclass(eq=False)
class Step:
    """A command that makes `outputs` from `files`, some of which `needs`
    make."""
    name: str
    args: list
    files: list
    outputs: list
    stamp: Path
    needs: list = field(default_factory=list)

    # Builds of other targets may make the same files.
    shared = True
    verb = None

    def command(self):
        return self.args

    def inputs(self):
        return self.files, []

    @property
    def made_of(self):
        """The steps whose inputs are also those of this one."""
        return []

    def waits_for_all_of(self, step):
        return True


@dataclass(eq=False)
class Unit:
    """A step that compiles a crate."""
    # The path of rustc, or of clippy-driver to `lint`.
    program: str
    name: str
    kind: str
    source: Path
    host: bool
    out: Path
    flags: list
    # (unit, the name the code uses for it)
    deps: list = field(default_factory=list)
    # The steps that make files that the source includes.
    after: list = field(default_factory=list)
    # For a bin or test: what the linker gets, besides the flags, and the
    # directories of its scripts, which dep-info leaves out.
    link: list = field(default_factory=list)
    link_dirs: list = field(default_factory=list)
    # Checked by clippy rather than built.
    lint: bool = False

    shared = False

    @property
    def verb(self):
        return "checking" if self.lint else "compiling"

    @property
    def made_of(self):
        return [dep for dep, _ in self.deps]

    @property
    def needs(self):
        return self.made_of + self.after

    @property
    def links(self):
        """Whether it needs the full outputs of its dependencies, not just
        their metadata."""
        return not self.lint and self.kind in ("bin", "test", "proc-macro")

    @property
    def output(self):
        if self.lint:
            return self.dep_info
        if self.kind in ("bin", "test"):
            return self.out / self.name
        if self.kind == "proc-macro":
            suffix = ".dylib" if sys.platform == "darwin" else ".so"
            return self.out / f"lib{self.name}{suffix}"
        return self.out / f"lib{self.name}.rlib"

    @property
    def outputs(self):
        return [self.output]

    @property
    def metadata(self):
        return self.out / f"lib{self.name}.rmeta" if self.kind == "lib" else self.output

    @property
    def dep_info(self):
        return self.out / f"{self.name}.d"

    @property
    def stamp(self):
        return self.out / f"{self.name}.fingerprint"

    @property
    def diagnostics(self):
        """What clippy said, shown again while the unit is fresh."""
        return self.out / f"{self.name}.clippy"

    def command(self):
        args = [self.program, "--crate-name", self.name, "--edition", EDITION, "--crate-type", crate_type(self.kind),
                "--error-format=json", "--json=diagnostic-rendered-ansi,artifacts", "--out-dir", str(self.out)]
        if self.lint:
            args.append("--emit=dep-info,metadata")
        else:
            args.append("--emit=dep-info,metadata,link" if self.kind == "lib" else "--emit=dep-info,link")
        if self.kind == "test":
            args.append("--test")
        if self.kind == "proc-macro":
            args += ["--extern", "proc_macro"]
        for dep, name in self.deps:
            path = dep.output if self.links or dep.kind == "proc-macro" else dep.metadata
            args += ["--extern", f"{name}={path}"]
        # rustc looks for the crates below the direct dependencies by name.
        for dir in dict.fromkeys(u.out for u in order([self])[:-1] if isinstance(u, Unit)):
            args += ["-L", f"dependency={dir}"]
        return args + self.flags + self.link + [str(self.source)]

    def inputs(self):
        """The files that its last build read, and the names of the environment
        variables, from its dep-info. None if there is none."""
        try:
            text = self.dep_info.read_text()
        except OSError:
            return None
        files, variables = [], []
        for line in text.splitlines():
            if line.startswith(ENV_DEP):
                variables.append(line.removeprefix(ENV_DEP).partition("=")[0])
                continue
            target, _, rest = line.partition(": ")
            if not rest and target.endswith(":"):
                files.append(target[:-1].replace("\\ ", " "))
        for dir in self.link_dirs:
            files += sorted(str(p) for p in Path(dir).glob("*") if p.suffix in LINKER_INPUTS)
        return files, variables

    def waits_for_all_of(self, step):
        return self.links or not isinstance(step, Unit) or step.kind != "lib"


ENV_DEP = "# env-dep:"


def crate_type(kind):
    return {"lib": "rlib", "bin": "bin", "proc-macro": "proc-macro", "test": "bin"}[kind]


def order(roots):
    """`roots` and what they need, after what each needs."""
    done, out = set(), []

    def visit(step):
        if step in done:
            return
        done.add(step)
        for need in step.needs:
            visit(need)
        out.append(step)

    for root in roots:
        visit(root)
    return out


class Fingerprints:
    def __init__(self, hashes):
        self.hashes = hashes
        # Of the steps that others are made of. Until it is done, a step has
        # none to pass on.
        self.known = {}

    def of(self, step):
        """None if it is not known what `step` reads, or a file is missing."""
        read = step.inputs()
        if read is None:
            return None
        below = [self.known.get(s, f"dirty:{s.name}") for s in step.made_of]
        return fingerprint([*step.command(), *below], *read, self.hashes)

    def is_fresh(self, step):
        """Whether `step` would make what it made before."""
        try:
            stored = step.stamp.read_text()
        except OSError:
            return False
        if not all(o.exists() for o in step.outputs) or self.of(step) != stored:
            return False
        self.known[step] = stored
        return True

    def settle(self, step, start):
        """Keeps the fingerprint of `step`, which began at `start`, unless it
        may have read something else."""
        read = step.inputs()
        if read is None or changed_since(read[0], start):
            return
        made = self.of(step)
        if made is not None:
            self.known[step] = made
            step.stamp.write_text(made)


def build(roots, work, jobs=None):
    """Runs the steps `roots` and those that they need. `work` is a directory
    for what is known about files."""
    steps = order(roots)
    hashes = Hashes(work / "hashes.json")
    prints, dirty = Fingerprints(hashes), {}
    for step in steps:
        for path in (step.stamp, *step.outputs):
            path.parent.mkdir(parents=True, exist_ok=True)
        if any(need in dirty for need in step.needs) or not prints.is_fresh(step):
            dirty[step] = None
        elif isinstance(step, Unit) and step.lint and step.diagnostics.exists():
            sys.stderr.write(step.diagnostics.read_text())
    errors = []
    if dirty:
        started, errors = run(list(dirty), prints, jobs or os.cpu_count() or 4)
        # Those that were built are not built again after a failure elsewhere.
        for step in dirty:
            if step in started and not step.shared:
                prints.settle(step, started[step])
    hashes.save()
    if errors:
        raise Error(f"could not build {', '.join(errors)}")


def run(steps, prints, jobs):
    """Runs `steps`. Returns when each that succeeded began, in ns, and what
    failed."""
    started = {}
    metadata = {s: threading.Event() for s in steps}
    done = {s: threading.Event() for s in steps}
    said = {s: [] for s in steps}
    failed = threading.Event()
    slots = threading.Semaphore(jobs)
    output = threading.Lock()
    errors = []

    def wait(event):
        while not event.wait(0.05):
            if failed.is_set():
                return False
        return True

    def make(step):
        try:
            # Linking takes the whole outputs of all crates below, not just
            # those of the direct dependencies.
            needs = order([step])[:-1] if isinstance(step, Unit) and step.links else step.needs
            for need in needs:
                if need in done and not wait(done[need] if step.waits_for_all_of(need) else metadata[need]):
                    return
            with slots:
                if failed.is_set():
                    return
                if step.shared:
                    with lock.held(step.stamp.with_name(f"{step.stamp.name}.lock")):
                        # Another build may have made it meanwhile.
                        succeeded = prints.is_fresh(step) or execute(step)
                        if succeeded and step in started:
                            prints.settle(step, started[step])
                else:
                    succeeded = execute(step)
            if not succeeded:
                errors.append(step.name)
                failed.set()
                return
            metadata[step].set()
            done[step].set()
        except Exception as e:
            errors.append(f"{step.name}: {e}")
            failed.set()

    def execute(step):
        if step.verb:
            with output:
                print(f"{step.verb:>12} {step.name}{' (host)' if step.host else ''}", file=sys.stderr)
        # What this leaves if it is interrupted is not what the fingerprint is
        # of.
        step.stamp.unlink(missing_ok=True)
        started[step] = time.time_ns()
        process = subprocess.Popen(step.command(), stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True)
        for line in process.stderr:
            report(step, line)
        if process.wait() != 0:
            return False
        if isinstance(step, Unit) and step.lint:
            step.diagnostics.write_text("".join(said[step]))
        return True

    def report(step, line):
        message = None
        with contextlib.suppress(ValueError):
            message = json.loads(line)
        if not isinstance(message, dict):
            with output:
                sys.stderr.write(line)
        elif message.get("emit") == "metadata":
            metadata[step].set()
        elif message.get("$message_type") == "diagnostic" and message.get("rendered"):
            said[step].append(message["rendered"])
            with output:
                sys.stderr.write(message["rendered"])

    threads = [threading.Thread(target=make, args=(s,)) for s in steps]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    return {s: started[s] for s in steps if s in started and done[s].is_set()}, errors
