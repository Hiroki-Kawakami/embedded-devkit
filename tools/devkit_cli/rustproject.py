# rust-project.json, with which rust-analyzer knows the crates of a target as
# the CLI builds them.
import json
import subprocess

from . import build


def cfgs(unit):
    flags = unit.flags
    return [flags[i + 1] for i, flag in enumerate(flags[:-1]) if flag == "--cfg"]


def write(target, profile):
    """Writes rust-project.json for the application and the bootloader of
    `target`, building the procedural macros that rust-analyzer runs."""
    plan = target.plan(profile, target.dir / "generated" / "app")
    units = []
    for root in target.evaluation.roots:
        for unit in build.order(plan.unit(root)):
            if unit not in units:
                units.append(unit)
    for unit in units:
        if unit.kind == "proc-macro":
            build.build(target.rustc, unit)

    numbers = {unit: i for i, unit in enumerate(units)}
    crates = []
    for unit in units:
        crate = {
            "display_name": unit.name,
            "root_module": str(unit.source),
            "edition": build.EDITION,
            "deps": [{"crate": numbers[dep], "name": name} for dep, name in unit.deps],
            "cfg": cfgs(unit),
            "is_workspace_member": True,
            "is_proc_macro": unit.kind == "proc-macro",
        }
        if not unit.host:
            crate["target"] = target.resolved.triple
        if unit.kind == "proc-macro":
            crate["proc_macro_dylib_path"] = str(unit.output)
        crates.append(crate)

    sysroot = subprocess.run([target.rustc, "--print", "sysroot"], capture_output=True, text=True,
                             check=True).stdout.strip()
    project = {
        "sysroot": sysroot,
        "sysroot_src": f"{sysroot}/lib/rustlib/src/rust/library",
        "crates": crates,
    }
    path = target.project.root / "rust-project.json"
    path.write_text(json.dumps(project, indent=2) + "\n")
    return path
