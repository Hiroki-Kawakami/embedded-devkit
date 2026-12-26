# The units that build a crate of an evaluation: the rustc flags of each crate,
# from its own settings, those of the target and the profile.
from dataclasses import dataclass, field
from pathlib import Path

from . import lock, resources
from .build import OPT_LEVELS, Unit
from .error import Error, check_keys

PROFILES = ("release", "debug")
RUSTC_KEYS = {"opt_level", "codegen_units", "lto", "link_args", "link_search", "cfg"}
DEVKIT_CFGS = ("devkit_arch", "devkit_soc", "devkit_board", "devkit_boot_mode", "devkit_cores", "devkit_has")


def quoted(values):
    return ", ".join(f'"{v}"' for v in values)


@dataclass
class Plan:
    """`triple` is None for the host. `target_cfgs` are (name, value) for every
    crate, and `checks` their `--check-cfg`s."""
    evaluation: object
    index: object
    profile: str
    out: Path
    config_source: Path
    triple: str | None = None
    custom_target: bool = False
    target_cfgs: list = field(default_factory=list)
    checks: list = field(default_factory=list)
    link_dirs: list = field(default_factory=list)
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
        return flags

    def config_unit(self, host):
        key = ("devkit_config", host)
        if key not in self.units:
            out = self.out / "host" if host and self.triple is not None else self.out
            self.units[key] = Unit("devkit_config", "lib", self.config_source, host, out, self.common(host))
        return self.units[key]

    def resources_unit(self, name, host):
        """The crate of the resources of `name`, made first."""
        key = (f"{name}_resources", host)
        if key in self.units:
            return self.units[key]
        if name not in self.resources:
            definition = self.evaluation.crates[name]["resources"]
            # Those of all targets go to the same place.
            with lock.held(self.work / "resources" / name / "build.lock", f"another build of the resources of {name}"):
                self.resources[name] = resources.generate(name, self.index.get(name).dir, definition, self.work,
                                                          self.resources_apart)
        made = self.resources[name]
        out = self.out / "host" if host and self.triple is not None else self.out
        unit = Unit(key[0], "lib", made.source, host, out, self.common(host))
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
        flags = self.common(host, self.opt_level(name, rustc))
        if "codegen_units" in rustc:
            flags += ["-C", f"codegen-units={rustc['codegen_units']}"]
        if kind == "proc-macro":
            flags += self.cfg_flags_host_checks()
        else:
            flags += self.cfg_flags(name)
        out = self.out / "host" if host and self.triple is not None else self.out
        unit = Unit(name, kind, source, host, out, flags)
        self.units[key] = unit
        for dep in {(d["crate"], d["name"]): d for d in info["dependencies"]}.values():
            unit.deps.append((self.unit(dep["crate"], host), dep["name"]))
        if kind != "proc-macro":
            unit.deps.append((self.config_unit(host), "devkit_config"))
        if info["resources"] is not None:
            unit.deps.append((self.resources_unit(name, host), "resources"))
        if kind in ("bin", "test"):
            unit.link, unit.link_dirs = self.link_flags(name, rustc, host)
        return unit

    def lint_unit(self, name, args, host=False, test=False):
        """A unit that clippy checks `name` in, with the same flags and the
        dependencies of the unit that builds it, and `args` for clippy."""
        unit = self.unit(name, host, test)
        out = self.out / "clippy" / ("host" if unit.host and self.triple is not None else "")
        return Unit(unit.name, unit.kind, unit.source, unit.host, out, unit.flags + list(args), list(unit.deps),
                    lint=True)

    def cfg_flags_host_checks(self):
        return [f for check in ["cfg(test)", *self.checks] for f in ("--check-cfg", check)]

    def link_flags(self, name, rustc, host):
        """The flags of the linker and the directories it looks in."""
        flags, dirs = [], []
        if "lto" in rustc:
            lto = rustc["lto"]
            flags += ["-C", f"lto={'fat' if lto is True else 'off' if lto is False else lto}"]
        if host:
            return flags, dirs
        for crate in reversed(self.evaluation.closure(name)):
            own = self.evaluation.crates[crate]["rustc"]
            dir = self.index.get(crate).dir
            dirs += [dir / path for path in own.get("link_search", [])]
            for arg in own.get("link_args", []):
                flags += ["-C", f"link-arg={arg}"]
        dirs += self.link_dirs
        for dir in dirs:
            flags += ["-L", f"native={dir}"]
        return flags, dirs
