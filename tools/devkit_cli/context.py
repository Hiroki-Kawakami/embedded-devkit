# A target of a project: its evaluation and the builds of its application and
# bootloader.
import os
import tomllib
from dataclasses import replace
from pathlib import Path

from . import build, generate, lock, resources
from .error import Error
from .evaluate import evaluate
from .partitions import for_resources
from .plan import Plan
from .target import resolve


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


class Target:
    def __init__(self, project, name):
        self.project = project
        self.name = name
        self.dir = project.work / name
        self.evaluation = evaluate(project.index, self.dir, project.app.name, name)
        self.resolved = resolve(self.evaluation, project.root)
        self.rustc = toolchain(self.resolved.toolchain)["rustc"]
        self.image_dir = project.root / "target" / "image" / name

    def lock(self):
        """To hold while writing builds, images or generated files."""
        return lock.held(self.dir / "build.lock", f"another build of {self.name}")

    @property
    def crates(self):
        """The crates of the application and the bootloader."""
        names = []
        for root in self.evaluation.roots:
            names += [c for c in self.evaluation.closure(root) if c not in names]
        return names

    def plan(self, profile, generated, app=True):
        out = self.dir / profile
        source = out / "devkit_config.rs"
        generate.write_if_changed(source, generate.devkit_config(self.evaluation, self.crates, self.resolved))
        return Plan(self.evaluation, self.project.index, profile, out, source, self.resolved.triple,
                    self.resolved.custom_target, target_cfgs(self.resolved),
                    target_checks(self.project.index, self.resolved), [generated], self.project.work,
                    app and bool(for_resources(self.resolved.partitions)))

    def elf(self, profile):
        """Where `build_app` leaves the application."""
        return self.dir / profile / self.project.app.name

    def build_app(self, profile):
        """The ELF of the application, and `resolved` with the images of
        resources in its partitions."""
        generated = self.dir / "generated" / "app"
        generate.write_linker_files(generated, self.resolved, generate.app_memory(self.resolved),
                                    self.resolved.ram_groups)
        plan = self.plan(profile, generated)
        root = plan.unit(self.project.app.name)
        partitions = resources.place(plan.resources.values(), self.resolved.partitions,
                                     self.dir / "resources.partition")
        return build.build(self.rustc, root), replace(self.resolved, partitions=partitions)

    def lint(self, profile, crates, args):
        """Checks `crates` of the application or the bootloader with clippy."""
        clippy = toolchain(self.resolved.toolchain)["clippy-driver"]
        plan = self.plan(profile, self.dir / "generated" / "app")
        for crate in crates:
            if crate not in self.crates:
                raise Error(f"crate `{crate}` is not part of target `{self.name}`")
            build.build(self.rustc, plan.lint_unit(crate, args), clippy=clippy)

    def build_bootloader(self):
        """The bootloader is always built for release."""
        generated = self.dir / "generated" / "bootloader"
        generate.write_linker_files(generated, self.resolved, generate.bootloader_memory(self.resolved), [])
        crate = self.resolved.bootloader_crate
        if self.evaluation.crates.get(crate, {}).get("kind") != "bin":
            raise Error(f"bootloader `{crate}` is not a crate of kind bin")
        root = self.plan("release", generated, app=False).unit(crate)
        return build.build(self.rustc, root)
