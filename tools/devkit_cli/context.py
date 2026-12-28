# A target of a project: its evaluation and the build of its programs.
import os
import tomllib
from dataclasses import dataclass, replace
from pathlib import Path

from . import build, generate, lock, partitions, resources
from .builder import Builder, Outputs
from .error import Error
from .evaluate import evaluate
from .host import Scope, load as load_host
from .plan import Plan
from .summary import title
from .target import resolve


CASE = "case.svg"


def toolchain(name):
    path = os.environ.get("DEVKIT_TOOLCHAINS")
    if not path:
        raise Error("DEVKIT_TOOLCHAINS is not set; run inside the devShell")
    toolchains = tomllib.loads(Path(path).read_text())
    if name not in toolchains:
        raise Error(f"toolchain `{name}` is not in this devShell; add a soc that needs it to the socs of mkShell")
    return toolchains[name]


def target_cfgs(resolved):
    cfgs = [("devkit_arch", resolved.arch_name), ("devkit_soc", resolved.soc_name),
            ("devkit_board", resolved.board_name), ("devkit_boot_mode", resolved.boot_mode),
            ("devkit_cores", resolved.cores)]
    return cfgs + [("devkit_has", value) for value in resolved.has]


def target_checks(index, resolved):
    """Every arch, soc and board, so code for other targets does not warn."""
    def names(layer):
        return sorted(n[len(layer) + 1:] for n in index.crates if n.startswith(layer + "_"))

    def values(items):
        return ", ".join(f'"{v}"' for v in items)

    checks = [f"cfg(devkit_{layer}, values({values(names(layer))}))" for layer in ("arch", "soc", "board")]
    if resolved is None:
        return checks + [f"cfg({c}, values(any()))" for c in ("devkit_boot_mode", "devkit_cores", "devkit_has")]
    return checks + [
        f"cfg(devkit_boot_mode, values({values(resolved.boot_modes)}))",
        f"cfg(devkit_cores, values({values(range(1, resolved.max_cores + 1))}))",
        f"cfg(devkit_has, values({values(resolved.has)}))" if resolved.has else "cfg(devkit_has, values(any()))",
    ]


@dataclass(frozen=True)
class Group:
    """Programs of a target that have the same settings."""
    evaluation: object
    resolved: object
    programs: list
    # Of what is built for them.
    dir: Path

    @property
    def crates(self):
        """The crates of the programs."""
        names = []
        for program in self.programs:
            names += [c for c in self.evaluation.closure(program.crate) if c not in names]
        return names


class Target:
    def __init__(self, project, name):
        self.project = project
        self.name = name
        self.dir = project.work / name
        self.evaluation = evaluate(project.index, self.dir, project.definition.name, name)
        self.host = load_host(project, self.evaluation)
        self.resolved = self.place(resolve(self.evaluation))
        self.image_dir = project.root / "target" / "image" / name
        programs = self.resolved.programs.values()
        self.groups = [Group(self.evaluation, self.resolved, [p for p in programs if not p.apart], self.dir)]
        for program in programs:
            if program.apart:
                dir = self.dir / "programs" / program.name
                evaluation = evaluate(project.index, dir, project.definition.name, name, program=program.name)
                own = resolve(evaluation)
                resolved = replace(own, **{key: getattr(self.resolved, key) for key in ("partitions", "stored", "app")})
                self.groups.append(Group(evaluation, resolved, [own.programs[program.name]], dir))

    def place(self, resolved):
        """`resolved` with its partitions, as the host.py files describe them."""
        root = self.project.root
        self.outputs = Outputs(resolved.programs)

        def program(name, type):
            entry = {"name": name, "type": type, "program": name}
            where = f"layout.flash.{name}"
            builder = Builder(where, self.outputs)
            return self.host.describe(Scope(where, resolved, root, root), builder, entry), builder.programs

        def partition(entry):
            entry = dict(entry)
            by = entry.pop(partitions.SET_BY, None)
            dir = self.project.index.get(by).dir if by else root
            where = f"partition `{entry['name']}`"
            builder = Builder(where, self.outputs)
            return self.host.describe_partition(Scope(where, resolved, dir, root), builder, entry), builder.programs

        return partitions.place(resolved, self.evaluation.target.get("partitions"), program, partition)

    @property
    def app_crate(self):
        return self.resolved.programs[self.resolved.app].crate

    def lock(self):
        """To hold while writing builds, images or generated files."""
        return lock.held(self.dir / "build.lock", f"another build of {self.name}")

    def plan(self, group, programs, profile):
        """The plan for `programs` of `group`."""
        link_dirs = {}
        for program in programs:
            if group.evaluation.crates[program.crate]["kind"] != "bin":
                raise Error(f"program `{program.name}`: `{program.crate}` is not a crate of kind bin")
            if program.crate in link_dirs:
                raise Error(f"program `{program.name}`: `{program.crate}` is also the crate of another program")
            generated = self.dir / "generated" / program.name
            generate.write_linker_files(generated, group.resolved, program)
            link_dirs[program.crate] = [generated]
        out = group.dir / profile
        source = out / "devkit_config.rs"
        generate.write_if_changed(source, generate.devkit_config(group.evaluation, group.crates, group.resolved))
        resolved = group.resolved
        return Plan(group.evaluation, self.project.index, toolchain(resolved.toolchain), profile, out, source,
                    resolved.triple, resolved.custom_target, resolved.unwind_tables, target_cfgs(resolved),
                    target_checks(self.project.index, resolved), link_dirs, self.project.work,
                    self.outputs.resources_apart)

    def elf(self, profile):
        """Where `build` leaves the application."""
        return self.dir / profile / self.app_crate

    def case(self):
        """The picture of what the screen of the board is in, or None. That of a
        board replaces those of the boards that it extends."""
        layers = self.evaluation.layers
        boards = sorted((n for n in layers if layers[n]["layer"] == "board"), key=lambda n: -layers[n]["rank"])
        paths = [self.project.index.get(name).dir / CASE for name in boards]
        return next((path for path in paths if path.is_file()), None)

    def title(self, profile):
        return title(self.app_crate, self.name, profile)

    def build(self, profile):
        """Leaves what was made in `outputs`. Returns the ELF of each program, by
        its name, and whether anything had to be built."""
        plans, steps = [], {}
        for group in self.groups:
            by_profile = {}
            for program in group.programs:
                by_profile.setdefault(program.profile or profile, []).append(program)
            for own, programs in by_profile.items():
                plan = self.plan(group, programs, own)
                plans.append(plan)
                steps |= {p.name: plan.program(p.crate) for p in programs}
        changed = build.build(steps.values(), self.dir, title=self.title(profile))
        made = {name: r for plan in plans for name, r in plan.resources.items()}
        self.outputs.elfs = {name: step.output for name, step in steps.items()}
        self.outputs.resources = resources.join(made.values())
        return self.outputs.elfs, changed

    def lint(self, profile, crates, args):
        """Checks `crates` of the programs with clippy."""
        plans = [(group.crates, self.plan(group, group.programs, profile)) for group in self.groups]
        units = []
        for crate in crates:
            plan = next((plan for names, plan in plans if crate in names), None)
            if plan is None:
                raise Error(f"crate `{crate}` is not part of target `{self.name}`")
            units.append(plan.lint_unit(crate, args))
        build.build(units, self.dir, title=self.title(profile), verb="Checking")
