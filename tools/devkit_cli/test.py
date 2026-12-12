# `devkit test`: the tests of crates, built and run for each of their
# test_targets. One without a board is for the host.
import subprocess

from . import build, generate
from .context import target_checks, toolchain
from .error import Error
from .evaluate import evaluate
from .plan import Plan

HOST_TOOLCHAIN = "nightly"


def run(index, work, names, only_target, test_args):
    if not names:
        names = sorted(n for n, c in index.crates.items() if c.test_targets)
    rustc = toolchain(HOST_TOOLCHAIN)["rustc"]
    failed, ran = [], 0
    for name in names:
        crate = index.get(name)
        targets = [t for t in crate.test_targets if only_target in (None, t)]
        if not targets:
            if only_target is None:
                raise Error(f"crate `{name}` has no test_targets")
            continue
        for target in targets:
            label = f"{name} ({target})"
            dir = work / "test" / name / target
            evaluation = evaluate(index, dir, name, target, kind="test_targets")
            if "board" in evaluation.target:
                raise Error(f"{label}: test targets with a board are not supported yet")
            source = dir / "devkit_config.rs"
            generate.write_if_changed(source, generate.devkit_config(evaluation, evaluation.closure(name), None))
            plan = Plan(evaluation, index, "debug", dir, source, checks=target_checks(index, None))
            program = build.build(rustc, plan.unit(name, host=True, test=True))
            print(f"     running {label}", flush=True)
            ran += 1
            if subprocess.run([str(program), *test_args]).returncode != 0:
                failed.append(label)
    if only_target is not None and ran == 0:
        raise Error(f"no crate has a test target `{only_target}`")
    if failed:
        raise Error(f"tests failed: {', '.join(failed)}")
