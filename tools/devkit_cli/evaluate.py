# One evaluation of the devkit.ncl files of a build: the crates that it takes,
# found by evaluating again until they stay the same, then everything about
# them.
from dataclasses import dataclass

from . import nickel
from .error import Error

MAX_ROUNDS = 20
IN_PROJECT = "$project/"


@dataclass
class Evaluation:
    root: str
    # The program of the target that it is for, with its own settings. None if
    # it is for all that have none.
    program: str | None
    target: dict
    # The value of each setting, by namespace.
    config: dict
    # The crate that declares each setting, by namespace.
    declared: dict
    # Each crate: kind, dependencies ([{crate, name}]), resources, options and
    # rustc.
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


def source(paths, root, target, kind, program, select):
    def optional(value):
        return "null" if value is None else nickel.literal(value)

    call = (f"devkit.evaluate {{\n  files = {nickel.files_record(paths)},\n  root = {nickel.literal(root)},\n"
            f"  target = {optional(target)},\n  kind = {nickel.literal(kind)},\n  program = {optional(program)},\n}}")
    return nickel.entry(f"let r = {call} in\n{select}")


def evaluate(index, work, root, target, kind="targets", program=None):
    """`root`, a crate or a project, built for `target`, an entry of its
    `targets` (or `test_targets`, by `kind`), or for none. With `program`, one
    of the target's `programs`, as that one has it."""
    included = {root}
    for _ in range(MAX_ROUNDS):
        paths = {name: index.get(name).file for name in included}
        closure = nickel.export(source(paths, root, target, kind, program, "r.closure"), work / "closure.ncl")
        needed, stack = set(), [(r, None) for r in [root, *closure["programs"]]]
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

    select = "{ target = r.target, config = r.config, declared = r.declared, crates = r.crates, layers = r.layers }"
    data = nickel.export(source(paths, root, target, kind, program, select), work / "evaluate.ncl")
    find_images(data["target"], index, root)
    evaluation = Evaluation(root, program, data["target"], data["config"], data["declared"], data["crates"],
                            data["layers"])
    check_config(evaluation)
    return evaluation


def find_images(target, index, root):
    """Makes the `image` of each partition a path: from the directory of the
    devkit.ncl that sets it, or from that of `root` after `IN_PROJECT`."""
    for entry in target.get("partitions") or []:
        image = entry.get("image")
        if image is None:
            continue
        if not isinstance(image, dict):
            raise Error(f"partition `{entry.get('name')}`: image is `{image}`; expected a path")
        dir, path = index.get(image["from"]).dir, image["path"]
        if path.startswith(IN_PROJECT):
            dir, path = index.get(root).dir, path.removeprefix(IN_PROJECT)
        elif path.startswith("$"):
            raise Error(f"partition `{entry.get('name')}`: image `{path}`: only `{IN_PROJECT}` can be at its start")
        entry["image"] = dir / path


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


def check_config(evaluation):
    for space, values in evaluation.config.items():
        for key in values:
            if key not in evaluation.declared.get(space, {}):
                raise Error(f"config `{space}.{key}`: no crate of the build declares it")
    for space, crates in evaluation.declared.items():
        values = evaluation.config.get(space, {})
        for key, crate in crates.items():
            if key not in values:
                raise Error(f"config `{space}.{key}` is not set")
            check_value(f"{space}.{key}", evaluation.crates[crate]["options"][space][key], values[key])
