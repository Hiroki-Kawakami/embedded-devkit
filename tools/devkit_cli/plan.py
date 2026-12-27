# The units that build a crate of an evaluation: the rustc flags of each crate,
# from its own settings, those of the target and the profile.
from dataclasses import dataclass, field
from pathlib import Path

from . import resources
from .build import OPT_LEVELS, Link, Unit, Unlinked
from .error import Error, check_keys

PROFILES = ("release", "debug")
RUSTC_KEYS = {"opt_level", "codegen_units", "lto", "link_args", "link_search", "cfg"}
DEVKIT_CFGS = ("devkit_arch", "devkit_soc", "devkit_board", "devkit_boot_mode", "devkit_cores", "devkit_has")


def lto(rustc):
    value = rustc.get("lto", False)
    return "fat" if value is True else "off" if value is False else value


def quoted(values):
    return ", ".join(f'"{v}"' for v in values)


@dataclass
class Plan:
    """`tools` are the paths of a toolchain. `triple` is None for the host.
    `target_cfgs` are (name, value) for every crate, and `checks` their
    `--check-cfg`s."""
    evaluation: object
    index: object
    tools: dict
    profile: str
    out: Path
    config_source: Path
    triple: str | None = None
    custom_target: bool = False
    unwind_tables: bool = False
    target_cfgs: list = field(default_factory=list)
    checks: list = field(default_factory=list)
    # Where the linker finds what is only for one crate, by crate.
    link_dirs: dict = field(default_factory=dict)
    # Where the resources of crates go.
    work: Path | None = None
    # Whether a partition holds them, rather than the application.
    resources_apart: bool = False

    def __post_init__(self):
        self.units = {}
        self.visible = {}
        self.config = None
        # The resources of the crates that have a unit, by crate.
        self.resources = {}

    def common(self, host, opt_level=None):
        flags = ["-C", "debuginfo=2"]
        level = {"release": "3", "debug": "0"}[self.profile] if opt_level is None else opt_level
        flags += ["-C", f"opt-level={level}"]
        on = "on" if self.profile == "debug" else "off"
        flags += ["-C", f"debug-assertions={on}", "-C", f"overflow-checks={on}"]
        if not host and self.triple is not None:
            flags += ["--target", self.triple]
            if self.custom_target:
                flags.append("-Zunstable-options")
            if self.unwind_tables:
                flags += ["-C", "force-unwind-tables=yes"]
        return flags

    def new_unit(self, name, kind, source, host, flags):
        out = self.out / "host" if host and self.triple is not None else self.out
        return Unit(self.tools["rustc"], name, kind, source, host, out, flags)

    def config_unit(self, host):
        key = ("devkit_config", host)
        if key not in self.units:
            self.units[key] = self.new_unit("devkit_config", "lib", self.config_source, host, self.common(host))
        return self.units[key]

    def resources_unit(self, name, host):
        """The crate of the resources of `name`."""
        key = (f"{name}_resources", host)
        if key in self.units:
            return self.units[key]
        if name not in self.resources:
            definition = self.evaluation.crates[name]["resources"]
            self.resources[name] = resources.plan(name, self.index.get(name).dir, definition, self.work,
                                                  self.resources_apart)
        made = self.resources[name]
        unit = self.new_unit(key[0], "lib", made.source, host, self.common(host))
        unit.after = made.steps
        below = self.evaluation.closure(name)[1:]
        for crate in made.crates:
            if crate not in below:
                raise Error(f"crate `{name}`: its resources need `{crate}` in its dependencies")
            unit.deps.append((self.unit(crate, host), crate))
        self.units[key] = unit
        return unit

    def cfgs(self, name):
        """The cfgs that `name` sees: its own and those of the crates below it,
        as {cfg: (crate, value)}."""
        if name in self.visible:
            return self.visible[name]
        info = self.evaluation.crates[name]
        seen = {}
        for dep in info["dependencies"]:
            if self.evaluation.crates[dep["crate"]]["kind"] == "proc-macro":
                continue
            for cfg, entry in self.cfgs(dep["crate"]).items():
                seen.setdefault(cfg, entry)
        for cfg, value in info["rustc"].get("cfg", {}).items():
            if cfg in seen and seen[cfg][0] != name:
                raise Error(f"cfg `{cfg}` is defined by both `{seen[cfg][0]}` and `{name}`")
            if cfg.startswith("devkit_") and cfg in DEVKIT_CFGS:
                raise Error(f"crate `{name}`: cfg `{cfg}` is one that devkit sets")
            seen[cfg] = (name, value)
        self.visible[name] = seen
        return seen

    def cfg_flags(self, name):
        flags = []
        for cfg, (_, entry) in sorted(self.cfgs(name).items()):
            value = entry["value"]
            if type(value) is bool:
                if value:
                    flags += ["--cfg", cfg]
                flags += ["--check-cfg", f"cfg({cfg})"]
            else:
                flags += ["--cfg", f'{cfg}="{value}"']
                values = entry.get("values")
                flags += ["--check-cfg", f"cfg({cfg}, values({quoted(values)}))" if values else
                          f"cfg({cfg}, values(any()))"]
        for cfg, value in self.target_cfgs:
            flags += ["--cfg", f'{cfg}="{value}"']
        return flags + self.cfg_flags_host_checks()

    def opt_level(self, name, rustc):
        level = rustc.get("opt_level")
        if level is None:
            return None
        level = str(level)
        if level not in OPT_LEVELS:
            raise Error(f"crate `{name}`: rustc.opt_level `{level}`; expected one of {', '.join(sorted(OPT_LEVELS))}")
        return level

    def unit(self, name, host=False, test=False):
        key = (name, host, test)
        if key in self.units:
            return self.units[key]
        info = self.evaluation.crates[name]
        crate = self.index.get(name)
        kind = "test" if test else info["kind"]
        if kind not in ("lib", "bin", "proc-macro", "test"):
            raise Error(f"crate `{name}`: kind `{kind}`; expected lib, bin or proc-macro")
        host = host or kind == "proc-macro"
        rustc = info["rustc"]
        check_keys(f"crate `{name}` rustc", rustc, RUSTC_KEYS)
        source = crate.dir / "src" / ("main.rs" if kind == "bin" else "lib.rs")
        if not source.is_file():
            raise Error(f"crate `{name}`: {source} not found")
        if kind == "proc-macro":
            flags = ["-C", f"opt-level={self.opt_level(name, rustc) or 0}"]
        else:
            flags = self.common(host, self.opt_level(name, rustc))
        if "codegen_units" in rustc:
            flags += ["-C", f"codegen-units={rustc['codegen_units']}"]
        flags += ["--check-cfg", "cfg(test)"] if kind == "proc-macro" else self.cfg_flags(name)
        if kind in ("bin", "test") and "lto" in rustc:
            flags += ["-C", f"lto={lto(rustc)}"]
        unit = self.new_unit(name, kind, source, host, flags)
        if kind == "proc-macro" and not info["dependencies"] and self.work is not None:
            # Nothing of the target or the profile is in it.
            unit.out = self.work / "host" / Path(self.tools["rustc"]).parent.parent.name
            unit.shared = True
        self.units[key] = unit
        for dep in {(d["crate"], d["name"]): d for d in info["dependencies"]}.values():
            unit.deps.append((self.unit(dep["crate"], host), dep["name"]))
        if kind != "proc-macro":
            unit.deps.append((self.config_unit(host), "devkit_config"))
        if info["resources"] is not None:
            unit.deps.append((self.resources_unit(name, host), "resources"))
        if kind in ("bin", "test"):
            unit.link, unit.link_dirs = self.link_flags(name, host)
        return unit

    def program(self, name):
        """The step that makes the program `name`."""
        unit = self.unit(name)
        if lto(self.evaluation.crates[name]["rustc"]) != "off":
            # It takes the code of the libraries, not just their metadata.
            return unit
        apart = Unlinked(unit.program, unit.name, unit.kind, unit.source, unit.host, unit.out, unit.flags, unit.deps,
                         unit.after)
        return Link(apart, unit.link, unit.link_dirs)

    def lint_unit(self, name, args, host=False, test=False):
        """A unit that clippy checks `name` in, with the same flags and the
        dependencies of the unit that builds it, and `args` for clippy."""
        unit = self.unit(name, host, test)
        out = self.out / "clippy" / ("host" if unit.host and self.triple is not None else "")
        return Unit(self.tools["clippy-driver"], unit.name, unit.kind, unit.source, unit.host, out,
                    unit.flags + list(args), list(unit.deps), lint=True)

    def cfg_flags_host_checks(self):
        return [f for check in ["cfg(test)", *self.checks] for f in ("--check-cfg", check)]

    def link_flags(self, name, host):
        """The flags of the linker and the directories it looks in."""
        flags, dirs = [], []
        if host:
            return flags, dirs
        for crate in reversed(self.evaluation.closure(name)):
            own = self.evaluation.crates[crate]["rustc"]
            dir = self.index.get(crate).dir
            dirs += [dir / path for path in own.get("link_search", [])]
            for arg in own.get("link_args", []):
                flags += ["-C", f"link-arg={arg}"]
        dirs += self.link_dirs.get(name, [])
        for dir in dirs:
            flags += ["-L", f"native={dir}"]
        return flags, dirs
