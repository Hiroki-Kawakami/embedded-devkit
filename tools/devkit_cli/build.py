# Runs the steps of a build, of which most compile a crate with rustc: each once
# what it needs from others is there, in parallel, skipping those whose inputs
# are as they were.
import contextlib
import json
import os
import shutil
import subprocess
import sys
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path

from . import lock, terminal
from .changes import Hashes, changed_since, fingerprint
from .error import Error
from .terminal import Progress, err, style

EDITION = "2024"
OPT_LEVELS = {"0", "1", "2", "3", "s", "z"}
# The files in the directories for the linker that it may read.
LINKER_INPUTS = {".x", ".ld", ".a", ".o"}


class Action:
    """What all steps have, besides `name`, `needs`, `outputs`, `stamp`,
    `command()` and `inputs()`."""
    # Whether builds of other targets may make the same files.
    shared = False
    # What to say when it starts.
    verb = None
    # The steps whose inputs are also those of this one.
    made_of = ()

    @property
    def diagnostics(self):
        """What the command said, shown again while the step is fresh."""
        return self.stamp.with_name(f"{self.stamp.name}.diagnostics")

    def waits(self):
        """The steps to wait for, each with whether it has to end, or only to
        have its metadata."""
        return [(need, True) for need in self.needs]

    def prepare(self):
        """Before the command."""

    def finish(self):
        """After the command, if it succeeded."""


@dataclass(eq=False)
class Step(Action):
    """A command that makes `outputs` from `files`, some of which `needs`
    make."""
    name: str
    args: list
    files: list
    outputs: list
    stamp: Path
    needs: list = field(default_factory=list)

    shared = True

    def command(self):
        return self.args

    def inputs(self):
        return self.files, []


@dataclass(eq=False)
class Unit(Action):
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
    shared: bool = False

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
    def below(self):
        """All steps that it needs, also by way of others."""
        return order([self])[:-1]

    def path_of(self, dep):
        """What it reads of `dep`."""
        return dep.output if self.links or dep.kind == "proc-macro" else dep.metadata

    def library_dirs(self):
        """Where rustc looks for the crates below the direct dependencies, by
        name."""
        return [u.out for u in self.below if isinstance(u, Unit)]

    def outputs_flags(self):
        kinds = "metadata" if self.lint else "metadata,link" if self.kind == "lib" else "link"
        return ["--out-dir", str(self.out), f"--emit=dep-info,{kinds}"]

    def command(self):
        args = rustc(self.program, self.name, crate_type(self.kind)) + self.outputs_flags()
        if self.kind == "test":
            args.append("--test")
        if self.kind == "proc-macro":
            args += ["--extern", "proc_macro"]
        for dep, name in self.deps:
            args += ["--extern", f"{name}={self.path_of(dep)}"]
        for dir in dict.fromkeys(self.library_dirs()):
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
        return files + linker_inputs(self.link_dirs), variables

    def waits(self):
        # Linking takes the whole outputs of all crates below, not just those
        # of the direct dependencies.
        if self.links:
            return [(step, True) for step in self.below]
        return [(step, not is_library(step)) for step in self.needs]


class Unlinked(Unit):
    """Compiles a program without linking it, which only takes the metadata of
    its libraries."""
    links = False

    @property
    def parts(self):
        return self.out / "parts" / self.name

    @property
    def rlibs(self):
        """Links to the libraries, or what stands for them while it compiles:
        rustc only takes a program whose libraries are all there."""
        return self.parts / "rlibs"

    @property
    def objects(self):
        return self.parts / "objects"

    @property
    def linked(self):
        """Where rustc puts the program and what it needs to link it."""
        return self.parts / "linked"

    @property
    def output(self):
        """What rustc links it from."""
        return self.objects / f"{self.name}.rlink"

    @property
    def libraries(self):
        return [step for step in self.below if is_library(step) and not step.host]

    def path_of(self, dep):
        return self.rlibs / dep.output.name if is_library(dep) else dep.output

    def library_dirs(self):
        return [self.rlibs, *(u.out for u in self.below if isinstance(u, Unit) and u not in self.libraries)]

    def outputs_flags(self):
        return ["--out-dir", str(self.objects), "-Zno-link",
                f"--emit=dep-info={self.dep_info},link={self.linked / self.name}"]

    def prepare(self):
        for dir in (self.objects, self.rlibs):
            shutil.rmtree(dir, ignore_errors=True)
            dir.mkdir(parents=True)
        for unit in self.libraries:
            (self.rlibs / unit.output.name).write_bytes(archive("lib.rmeta", unit.metadata.read_bytes()))


@dataclass(eq=False)
class Link(Action):
    """Links what `unit` compiled, with the `flags` for the linker, which finds
    its scripts in `dirs`."""
    unit: Unlinked
    flags: list
    dirs: list

    @property
    def name(self):
        return self.unit.name

    @property
    def needs(self):
        return [self.unit]

    @property
    def made_of(self):
        return [self.unit]

    @property
    def output(self):
        return self.unit.out / self.name

    @property
    def outputs(self):
        return [self.output]

    @property
    def stamp(self):
        return self.unit.out / f"{self.name}.link.fingerprint"

    def command(self):
        unit = self.unit
        # Without save-temps, rustc removes the objects, and could not link them
        # again.
        return [*rustc(unit.program, unit.name, "bin"), "--out-dir", str(unit.objects), *unit.flags, *self.flags,
                "-C", "save-temps", "-Zlink-only", str(unit.output)]

    def inputs(self):
        return linker_inputs(self.dirs), []

    def waits(self):
        return [(step, True) for step in [self.unit, *self.unit.below]]

    def prepare(self):
        shutil.rmtree(self.unit.linked, ignore_errors=True)
        self.unit.linked.mkdir()
        for library in self.unit.libraries:
            path = self.unit.rlibs / library.output.name
            path.unlink(missing_ok=True)
            path.symlink_to(library.output)

    def finish(self):
        (self.unit.linked / self.name).replace(self.output)
        shutil.rmtree(self.unit.linked)


ENV_DEP = "# env-dep:"


def is_library(step):
    return isinstance(step, Unit) and step.kind == "lib"


def linker_inputs(dirs):
    return [path for dir in dirs for path in sorted(str(p) for p in Path(dir).glob("*") if p.suffix in LINKER_INPUTS)]


def archive(name, data):
    """An `ar` archive with one file."""
    header = f"{name + '/':<16}{0:<12}{0:<6}{0:<6}{644:<8}{len(data):<10}`\n"
    return b"!<arch>\n" + header.encode() + data + b"\n" * (len(data) % 2)


def rustc(program, name, crate_type):
    return [program, "--crate-name", name, "--edition", EDITION, "--crate-type", crate_type,
            "--error-format=json", "--json=diagnostic-rendered-ansi,artifacts"]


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


def build(roots, work, jobs=None, title="", verb="Building"):
    """Runs the steps `roots` and those that they need, and returns whether
    there were any to run. `work` is a directory for what is known about files,
    and `title` what the progress calls all of it."""
    steps = order(roots)
    hashes = Hashes(work / "hashes.json")
    prints, dirty = Fingerprints(hashes), {}
    for step in steps:
        for path in (step.stamp, *step.outputs):
            path.parent.mkdir(parents=True, exist_ok=True)
        if any(need in dirty for need in step.needs) or not prints.is_fresh(step):
            dirty[step] = None
        else:
            repeat_diagnostics(step)
    errors = []
    if dirty:
        with Progress(verb, title, len(dirty)) as progress:
            started, errors = run(list(dirty), prints, jobs or os.cpu_count() or 4, progress)
        # Those that were built are not built again after a failure elsewhere.
        for step in dirty:
            if step in started and not step.shared:
                prints.settle(step, started[step])
    hashes.save()
    if errors:
        raise Error("could not build ", ", ".join(errors))
    return bool(dirty)


def repeat_diagnostics(step):
    if step.diagnostics.exists():
        err.write(step.diagnostics.read_text())


def run(steps, prints, jobs, progress):
    """Runs `steps`. Returns when each that succeeded began, in ns, and what
    failed."""
    started = {}
    metadata = {s: threading.Event() for s in steps}
    done = {s: threading.Event() for s in steps}
    said = {s: [] for s in steps}
    failed = threading.Event()
    slots = threading.Semaphore(jobs)
    errors = []

    def wait(event):
        while not event.wait(0.05):
            if failed.is_set():
                return False
        return True

    def make(step):
        try:
            for need, whole in step.waits():
                if need in done and not wait((done if whole else metadata)[need]):
                    return
            with slots:
                if failed.is_set():
                    return
                with progress.step(step.name):
                    succeeded = execute_shared(step) if step.shared else execute(step)
            if not succeeded:
                errors.append(step.name)
                failed.set()
                return
            metadata[step].set()
            done[step].set()
        except Exception as e:
            errors.append(f"{step.name}: {e}")
            failed.set()

    def execute_shared(step):
        with lock.held(step.stamp.with_name(f"{step.stamp.name}.lock")):
            # Another build may have made it meanwhile.
            if prints.is_fresh(step):
                repeat_diagnostics(step)
                return True
            succeeded = execute(step)
            if succeeded:
                prints.settle(step, started[step])
            return succeeded

    def execute(step):
        if step.verb and (terminal.verbose or not err.live):
            err.write(style(f"{step.verb:>12} {step.name}{' (host)' if step.host else ''}", "dim"))
        # What this leaves if it is interrupted is not what the fingerprint is
        # of.
        step.stamp.unlink(missing_ok=True)
        started[step] = time.time_ns()
        step.prepare()
        process = subprocess.Popen(step.command(), stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True)
        for line in process.stderr:
            report(step, line)
        if process.wait() != 0:
            return False
        if said[step]:
            step.diagnostics.write_text("".join(said[step]))
        else:
            step.diagnostics.unlink(missing_ok=True)
        step.finish()
        return True

    def report(step, line):
        message = None
        with contextlib.suppress(ValueError):
            message = json.loads(line)
        if not isinstance(message, dict):
            text = line
        elif message.get("emit") == "metadata":
            metadata[step].set()
            return
        elif message.get("$message_type") == "diagnostic" and message.get("rendered"):
            text = message["rendered"]
        else:
            return
        said[step].append(text)
        err.write(text)

    threads = [threading.Thread(target=make, args=(s,)) for s in steps]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    return {s: started[s] for s in steps if s in started and done[s].is_set()}, errors
