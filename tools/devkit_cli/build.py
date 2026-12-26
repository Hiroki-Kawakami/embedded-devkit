# Builds crates with rustc: each crate once its dependencies have their
# metadata, in parallel, skipping those whose inputs are as they were.
import hashlib
import json
import os
import subprocess
import sys
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path

from .error import Error

EDITION = "2024"
OPT_LEVELS = {"0", "1", "2", "3", "s", "z"}


@dataclass(eq=False)
class Unit:
    name: str
    kind: str
    source: Path
    host: bool
    out: Path
    flags: list
    # (unit, the name the code uses for it)
    deps: list = field(default_factory=list)
    # For a bin or test: what the linker gets, besides the flags, and the
    # directories of its scripts, which dep-info leaves out.
    link: list = field(default_factory=list)
    link_dirs: list = field(default_factory=list)
    # Checked by clippy rather than built.
    lint: bool = False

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


def crate_type(kind):
    return {"lib": "rlib", "bin": "bin", "proc-macro": "proc-macro", "test": "bin"}[kind]


def command(rustc, unit, clippy=None):
    program = clippy if unit.lint else rustc
    args = [program, "--crate-name", unit.name, "--edition", EDITION, "--crate-type", crate_type(unit.kind),
            "--error-format=json", "--json=diagnostic-rendered-ansi,artifacts", "--out-dir", str(unit.out)]
    if unit.lint:
        args.append("--emit=dep-info,metadata")
    else:
        args.append("--emit=dep-info,metadata,link" if unit.kind == "lib" else "--emit=dep-info,link")
    if unit.kind == "test":
        args.append("--test")
    if unit.kind == "proc-macro":
        args += ["--extern", "proc_macro"]
    for dep, name in unit.deps:
        path = dep.output if unit.links or dep.kind == "proc-macro" else dep.metadata
        args += ["--extern", f"{name}={path}"]
    # rustc looks for the crates below the direct dependencies by name.
    for dir in dict.fromkeys(u.out for u in order(unit)[:-1]):
        args += ["-L", f"dependency={dir}"]
    return args + unit.flags + unit.link + [str(unit.source)]


class Hashes:
    """Hashes of files, kept by their size and time of change."""

    def __init__(self, path):
        self.path = path
        try:
            self.known = json.loads(path.read_text())
        except (OSError, ValueError):
            self.known = {}
        self.lock = threading.Lock()

    def get(self, path):
        try:
            st = os.stat(path)
        except OSError:
            return None
        key = f"{st.st_mtime_ns}:{st.st_size}"
        with self.lock:
            entry = self.known.get(str(path))
            if entry and entry[0] == key:
                return entry[1]
        digest = hashlib.sha256(Path(path).read_bytes()).hexdigest()
        with self.lock:
            self.known[str(path)] = [key, digest]
        return digest

    def save(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self.path.write_text(json.dumps(self.known))


ENV_DEP = "# env-dep:"


def inputs(unit):
    """The files that the last build of `unit` read, and the names of the
    environment variables, from its dep-info. None if there is none."""
    try:
        text = unit.dep_info.read_text()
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
    for dir in unit.link_dirs:
        files += sorted(str(p) for p in Path(dir).glob("*.x"))
    return files, variables


def changed_since(unit, start):
    """Whether a file that the build of `unit` read may have changed since
    `start`, the time in ns when it began."""
    def changed(path):
        try:
            # Unlike the time of modification, it is also that of a file that
            # was moved or copied here.
            return os.stat(path).st_ctime_ns >= start
        except OSError:
            return True
    read = inputs(unit)
    return read is None or any(changed(path) for path in read[0])


def fingerprint(rustc, unit, prints, hashes, clippy):
    h = hashlib.sha256()
    h.update("\0".join(command(rustc, unit, clippy)).encode())
    for dep, _ in unit.deps:
        h.update(prints[dep].encode())
    read = inputs(unit)
    if read is None:
        return None
    files, variables = read
    for name in variables:
        h.update(f"{name}\0{os.environ.get(name)!r}\n".encode())
    for path in files:
        digest = hashes.get(path)
        if digest is None:
            return None
        h.update(f"{path}\0{digest}\n".encode())
    return h.hexdigest()


def order(root):
    """`root` and what it depends on, dependencies first."""
    done, out = set(), []

    def visit(unit):
        if unit in done:
            return
        done.add(unit)
        for dep, _ in unit.deps:
            visit(dep)
        out.append(unit)

    visit(root)
    return out


def build(rustc, root, jobs=None, clippy=None):
    """Builds `root` and its dependencies, and returns `root`'s output. Units
    to lint take `clippy`, the path of clippy-driver."""
    units = order(root)
    hashes = Hashes(root.out / "hashes.json")
    prints, dirty = {}, []
    for unit in units:
        unit.out.mkdir(parents=True, exist_ok=True)
        print_ = fingerprint(rustc, unit, prints, hashes, clippy)
        try:
            stored = unit.stamp.read_text()
        except OSError:
            stored = None
        fresh = print_ is not None and print_ == stored and unit.output.exists() and \
            not any(dep in dirty for dep, _ in unit.deps)
        # Until it is built, a dirty unit has no fingerprint to pass on.
        prints[unit] = print_ if fresh else f"dirty:{unit.name}"
        if not fresh:
            dirty.append(unit)
        elif unit.lint and unit.diagnostics.exists():
            sys.stderr.write(unit.diagnostics.read_text())
    errors = []
    if dirty:
        built, errors = run(rustc, dirty, jobs or os.cpu_count() or 4, clippy)
        # Those that were built are not built again after a failure elsewhere.
        for unit in dirty:
            if unit not in built:
                continue
            unit_print = None
            if not changed_since(unit, built[unit]):
                unit_print = fingerprint(rustc, unit, prints, hashes, clippy)
            if unit_print is not None:
                unit.stamp.write_text(unit_print)
            prints[unit] = unit_print or f"dirty:{unit.name}"
    hashes.save()
    if errors:
        raise Error(f"could not compile {', '.join(errors)}")
    return root.output


def run(rustc, units, jobs, clippy):
    """Builds `units`. Returns when each that was built began, in ns, and what
    failed."""
    started = {}
    metadata = {u: threading.Event() for u in units}
    done = {u: threading.Event() for u in units}
    said = {u: [] for u in units}
    failed = threading.Event()
    slots = threading.Semaphore(jobs)
    output = threading.Lock()
    errors = []

    def wait(event):
        while not event.wait(0.05):
            if failed.is_set():
                return False
        return True

    def compile(unit):
        try:
            # Linking takes the whole outputs of all crates below, not just
            # those of the direct dependencies.
            needs = order(unit)[:-1] if unit.links else [dep for dep, _ in unit.deps]
            for dep in needs:
                if dep in done:
                    if not wait(done[dep] if unit.links or dep.kind != "lib" else metadata[dep]):
                        return
            with slots:
                if failed.is_set():
                    return
                with output:
                    verb = "checking" if unit.lint else "compiling"
                    print(f"{verb:>12} {unit.name}{' (host)' if unit.host else ''}", file=sys.stderr)
                # What this leaves if it is interrupted is not what the
                # fingerprint is of.
                unit.stamp.unlink(missing_ok=True)
                started[unit] = time.time_ns()
                process = subprocess.Popen(command(rustc, unit, clippy), stderr=subprocess.PIPE,
                                           stdout=subprocess.DEVNULL, text=True)
                for line in process.stderr:
                    report(unit, line, metadata)
                if process.wait() != 0:
                    errors.append(unit.name)
                    failed.set()
                    return
            if unit.lint:
                unit.diagnostics.write_text("".join(said[unit]))
            metadata[unit].set()
            done[unit].set()
        except Exception as e:
            errors.append(f"{unit.name}: {e}")
            failed.set()

    def report(unit, line, metadata):
        try:
            message = json.loads(line)
        except ValueError:
            with output:
                sys.stderr.write(line)
            return
        if message.get("emit") == "metadata":
            metadata[unit].set()
        elif message.get("$message_type") == "diagnostic" and message.get("rendered"):
            said[unit].append(message["rendered"])
            with output:
                sys.stderr.write(message["rendered"])

    threads = [threading.Thread(target=compile, args=(u,)) for u in units]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    return {u: started[u] for u in units if done[u].is_set()}, errors
