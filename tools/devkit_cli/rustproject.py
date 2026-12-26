# rust-project.json, with which rust-analyzer knows the crates of a target as
# the CLI builds them.
import json
import subprocess

from . import build


def cfgs(unit):
    flags = unit.flags
    return [flags[i + 1] for i, flag in enumerate(flags[:-1]) if flag == "--cfg"]


def write(target, profile):
    """Writes rust-project.json for the programs of `target`, building the
    procedural macros that rust-analyzer runs and the sources of resources."""
    plans = [(group, target.plan(group, group.programs, profile)) for group in target.groups]
    triples, steps = {}, []
    for group, plan in plans:
        for step in build.order([plan.unit(p.crate) for p in group.programs]):
            steps.append(step)
            triples[step] = group.resolved.triple
    units = [s for s in steps if isinstance(s, build.Unit)]
    build.build([s for s in steps if s not in units or s.kind == "proc-macro"], target.dir,
                title="what rust-analyzer needs")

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
            crate["target"] = triples[unit]
        if unit.kind == "proc-macro":
            crate["proc_macro_dylib_path"] = str(unit.output)
        crates.append(crate)

    sysroot = subprocess.run([plans[0][1].tools["rustc"], "--print", "sysroot"], capture_output=True, text=True,
                             check=True).stdout.strip()
    project = {
        "sysroot": sysroot,
        "sysroot_src": f"{sysroot}/lib/rustlib/src/rust/library",
        "crates": crates,
    }
    path = target.project.root / "rust-project.json"
    path.write_text(json.dumps(project, indent=2) + "\n")
    return path
