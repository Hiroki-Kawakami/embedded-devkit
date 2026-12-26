# `devkit test`: the tests of crates, built and run for each of their
# test_targets. One without a board is for the host. `devkit clippy --tests`
# checks them with clippy instead.
import subprocess

from . import build, generate, lock
from .context import target_checks, toolchain
from .error import Error
from .evaluate import evaluate
from .plan import Plan
from .summary import title
from .terminal import out, say

HOST_TOOLCHAIN = "nightly"


def run(index, work, names, only_target, args, lint=False):
    """`args` go to the test programs, or to clippy if `lint`."""
    if not names:
        names = sorted(n for n, c in index.crates.items() if c.test_targets)
    tools = toolchain(HOST_TOOLCHAIN)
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
            with lock.held(dir / "build.lock", f"another build of {label}"):
                generate.write_if_changed(source, generate.devkit_config(evaluation, evaluation.closure(name), None))
                plan = Plan(evaluation, index, tools, "debug", dir, source, checks=target_checks(index, None),
                            work=work)
                ran += 1
                if lint:
                    try:
                        build.build([plan.lint_unit(name, args, host=True, test=True)], dir, title=title(name, target),
                                    verb="Checking")
                        say("Checked", title(name, target), "green")
                    except Error:
                        failed.append(label)
                    continue
                program = plan.unit(name, host=True, test=True)
                build.build([program], dir, title=title(name, target))
            say("Running", title(name, target), "cyan", stream=out)
            if subprocess.run([str(program.output), *args]).returncode != 0:
                failed.append(label)
    if only_target is not None and ran == 0:
        raise Error(f"no crate has a test target `{only_target}`")
    if failed:
        raise Error("clippy failed: " if lint else "tests failed: ", ", ".join(failed))
