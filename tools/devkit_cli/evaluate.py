# One evaluation of the devkit.ncl files of a build: the crates that it takes,
# found by evaluating again until they stay the same, then everything about
# them.
from dataclasses import dataclass

from . import nickel
from .error import Error

MAX_ROUNDS = 20


@dataclass
class Evaluation:
    root: str
    # The root and, for a target, its bootloader.
    roots: list
    target: dict
    # The settings of each crate, by name.
    config: dict
    # Each crate: kind, dependencies ([{crate, name}]), options and rustc.
    crates: dict
    layers: dict

    def closure(self, root):
        """The crates that `root` needs, itself first."""
        order, stack = [], [root]
        while stack:
            name = stack.pop()
            if name in order:
                continue
            order.append(name)
            stack += [d["crate"] for d in reversed(self.crates[name]["dependencies"])]
        return order


def source(paths, root, target, kind, select):
    call = (f"devkit.evaluate {{\n  files = {nickel.files_record(paths)},\n  root = {nickel.literal(root)},\n"
            f"  target = {'null' if target is None else nickel.literal(target)},\n  kind = {nickel.literal(kind)},\n}}")
    return nickel.entry(f"let r = {call} in\n{select}")


def evaluate(index, work, root, target, kind="targets"):
    """`root` built for `target`, an entry of its `targets` (or `test_targets`,
    by `kind`), or for none."""
    included = {root}
    for _ in range(MAX_ROUNDS):
        paths = {name: index.get(name).file for name in included}
        closure = nickel.export(source(paths, root, target, kind, "r.closure"), work / "closure.ncl")
        roots = [root]
        if kind == "targets" and "bootloader" in closure["target"]:
            roots.append(closure["target"]["bootloader"])
        needed, stack = set(), [(r, None) for r in roots]
        while stack:
            name, by = stack.pop()
            if name in needed:
                continue
            index.get(name, by)
            needed.add(name)
            stack += [(d, name) for d in closure["dependencies"].get(name, [])]
        if needed == included:
            break
        included = needed
    else:
        raise Error(f"the crates of `{root}` do not settle; a dependency depends on what it changes")

    select = "{ target = r.target, config = r.config, crates = r.crates, layers = r.layers }"
    data = nickel.export(source(paths, root, target, kind, select), work / "evaluate.ncl")
    evaluation = Evaluation(root, roots, data["target"], data["config"], data["crates"], data["layers"])
    check_config(index, evaluation)
    return evaluation


def check_value(where, option, value):
    kind = option["kind"]
    if kind == "bool":
        ok = type(value) is bool
        expected = "true or false"
    elif kind == "int":
        low, high = option.get("range", [None, None])
        ok = type(value) is int and (low is None or low <= value) and (high is None or value <= high)
        expected = "an integer" + (f" from {low} to {high}" if low is not None else "")
    else:
        # True and 1.0 are equal to 1 in Python.
        ok = any(type(value) is type(v) and value == v for v in option["values"])
        expected = "one of " + ", ".join(map(str, option["values"]))
    if not ok:
        raise Error(f"config `{where}` is `{value}`; expected {expected}")


def check_config(index, evaluation):
    for crate, values in evaluation.config.items():
        if crate not in evaluation.crates:
            index.get(crate)
            continue
        options = evaluation.crates[crate]["options"]
        for key in values:
            if key not in options:
                raise Error(f"config `{crate}.{key}`: crate `{crate}` has no such option")
    for crate, info in evaluation.crates.items():
        values = evaluation.config.get(crate, {})
        for key, option in info["options"].items():
            if key not in values:
                raise Error(f"config `{crate}.{key}` is not set")
            check_value(f"{crate}.{key}", option, values[key])
