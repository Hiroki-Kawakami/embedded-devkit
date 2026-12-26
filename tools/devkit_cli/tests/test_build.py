# When crates are built again and in which order, with a stand-in for rustc.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_build.py`.
import contextlib
import io
import os
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock

from devkit_cli import lock
from devkit_cli.build import Step, Unit, build
from devkit_cli.error import Error

# Each line of a source is something to do. Its output is the source and the
# outputs of its dependencies. Each run adds the name of the crate to `log`.
RUSTC = """#!{python}
import json, os, sys, time
from pathlib import Path
args = sys.argv[1:]
option = lambda name: args[args.index(name) + 1]
name, kind, out, source = option("--crate-name"), option("--crate-type"), Path(option("--out-dir")), Path(args[-1])
base = source.parent
with open(base / "log", "a") as log:
    log.write(name + "\\n")
text = source.read_text()
lines = text.splitlines()
files, variables = [source], []
for line in lines:
    do, _, what = line.partition(" ")
    if do == "include":
        files.append(base / what)
        text += (base / what).read_text()
    elif do == "env":
        variables.append(what)
        text += str(os.environ.get(what))
externs = [args[i + 1].partition("=")[2] for i, a in enumerate(args) if a == "--extern"]
text += "".join(Path(e).read_text() for e in externs if e)
output = out / (name if kind == "bin" else f"lib{{name}}.rlib")
(out / f"{{name}}.d").write_text(
    "".join(f"{{output}}: {{f}}\\n\\n{{f}}:\\n".replace("\\\\ ", " ") for f in files)
    + "".join(f"# env-dep:{{v}}" + (f"={{os.environ[v]}}" if v in os.environ else "") + "\\n" for v in variables))
if kind == "rlib":
    (out / f"lib{{name}}.rmeta").write_text(text)
    print(json.dumps({{"$message_type": "artifact", "emit": "metadata"}}), file=sys.stderr, flush=True)
output.write_text(text)
for line in lines:
    do, _, what = line.partition(" ")
    if do == "edit":
        (base / what).write_text("edited")
    elif do == "fail":
        sys.exit(1)
    elif do == "await":
        end = time.monotonic() + 10
        while what not in (base / "log").read_text().split():
            if time.monotonic() > end:
                sys.exit(1)
            time.sleep(0.01)
"""


class Build(unittest.TestCase):
    """`app` uses `middle`, which uses `base`, and `other`."""

    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.rustc = self.dir / "rustc"
        self.rustc.write_text(RUSTC.format(python=sys.executable))
        self.rustc.chmod(0o755)
        self.enterContext(mock.patch.dict(os.environ))
        os.environ.pop("TEST_VALUE", None)
        for name in ["base", "middle", "other", "app"]:
            self.write(name, name)
        self.flags = {}

    def write(self, name, text):
        (self.dir / f"{name}.rs").write_text(text)

    def unit(self, name, kind, *deps):
        return Unit(str(self.rustc), name, kind, self.dir / f"{name}.rs", False, self.dir / "out",
                    self.flags.get(name, []), [(dep, dep.name) for dep in deps])

    def build(self, fails=None, after=(), more=()):
        """Builds `app`, with the steps `after` before `other`, and the units
        `more`. Returns what was compiled."""
        base = self.unit("base", "lib")
        other = self.unit("other", "lib")
        other.after = list(after)
        app = self.unit("app", "bin", self.unit("middle", "lib", base), other)
        app.link_dirs = [self.dir]
        log = self.dir / "log"
        log.write_text("")
        with contextlib.redirect_stderr(io.StringIO()):
            if fails:
                with self.assertRaisesRegex(Error, fails):
                    build([app, *more], self.dir)
            else:
                build([app, *more], self.dir)
                self.output = app.output.read_text()
        return sorted(log.read_text().split())

    def copy(self, source, output):
        """A step that copies a file, and adds its name to `log`."""
        source, output = self.dir / source, self.dir / output
        script = f"echo {output.name} >> {self.dir}/log && cp {source} {output}"
        return Step(output.name, ["sh", "-c", script], [source], [output], self.dir / "stamps" / output.name)

    def test_only_what_changed_and_what_uses_it(self):
        self.assertEqual(self.build(), ["app", "base", "middle", "other"])
        self.assertEqual(self.build(), [])
        self.write("other", "changed")
        self.assertEqual(self.build(), ["app", "other"])
        self.assertIn("changed", self.output)
        self.write("base", "changed too")
        self.assertEqual(self.build(), ["app", "base", "middle"])
        self.flags["middle"] = ["-C", "opt-level=0"]
        self.assertEqual(self.build(), ["app", "middle"])
        self.write("base", "changed too")
        self.assertEqual(self.build(), [])

    def test_files_that_a_crate_includes(self):
        (self.dir / "data").write_text("1")
        self.write("other", "include data")
        self.build()
        (self.dir / "data").write_text("2")
        self.assertEqual(self.build(), ["app", "other"])

    def test_files_that_the_linker_reads(self):
        self.build()
        for name in ["script.x", "rom.ld", "libblob.a"]:
            (self.dir / name).write_text("")
            self.assertEqual(self.build(), ["app"], name)
        (self.dir / "README.md").write_text("")
        self.assertEqual(self.build(), [])

    def test_steps_that_make_what_a_crate_includes(self):
        (self.dir / "data").write_text("1")
        self.write("other", "include made")

        def steps():
            half = self.copy("data", "half")
            made = self.copy("half", "made")
            made.needs = [half]
            return [half, made]

        self.assertEqual(self.build(after=steps()), ["app", "base", "half", "made", "middle", "other"])
        self.assertIn("1", self.output)
        self.assertEqual(self.build(after=steps()), [])
        (self.dir / "data").write_text("2")
        self.assertEqual(self.build(after=steps()), ["app", "half", "made", "other"])
        self.assertIn("2", self.output)
        (self.dir / "data").unlink()
        self.assertIn("half", self.build(after=steps(), fails="could not build half"))

    def test_a_step_that_two_crates_need_apart_runs_once(self):
        (self.dir / "data").write_text("1")
        self.write("second", "include made")
        self.write("other", "include made")
        second = self.unit("second", "lib")
        second.after = [self.copy("data", "made")]
        self.assertEqual(self.build(after=[self.copy("data", "made")], more=[second]),
                         ["app", "base", "made", "middle", "other", "second"])

    def test_several_programs_share_their_crates(self):
        self.write("second", "second")
        second = self.unit("second", "bin", self.unit("base", "lib"))
        self.build()
        self.assertEqual(self.build(more=[second]), ["second"])
        self.assertEqual(self.build(more=[second]), [])

    def test_environment_variables(self):
        self.write("other", "env TEST_VALUE")
        self.build()
        for value in ["a", "b", "", None]:
            if value is None:
                del os.environ["TEST_VALUE"]
            else:
                os.environ["TEST_VALUE"] = value
            self.assertEqual(self.build(), ["app", "other"], value)
            self.assertEqual(self.build(), [], value)

    def test_going_back_after_a_build_that_did_not_end(self):
        self.build()
        self.write("other", "fail")
        self.assertIn("other", self.build(fails="could not build other"))
        self.write("other", "other")
        self.assertIn("other", self.build())
        self.assertNotIn("fail", self.output)

    def test_what_was_built_before_a_failure_stays(self):
        self.write("middle", "fail")
        self.assertIn("base", self.build(fails="could not build middle"))
        self.write("middle", "middle")
        self.assertNotIn("base", self.build())

    def test_a_file_that_changes_while_it_is_compiled(self):
        self.write("other", "edit other.rs")
        self.build()
        self.assertNotIn("edited", self.output)
        self.assertEqual(self.build(), ["app", "other"])
        self.assertIn("edited", self.output)
        self.assertEqual(self.build(), [])

    def test_a_crate_starts_once_there_is_metadata(self):
        self.write("base", "await middle")
        self.assertEqual(self.build(), ["app", "base", "middle", "other"])


class Locks(unittest.TestCase):
    def test_one_at_a_time(self):
        path = Path(self.enterContext(tempfile.TemporaryDirectory())) / "below" / "lock"
        said, waiting, got = io.StringIO(), threading.Event(), []
        said.flush = waiting.set

        def other():
            with lock.held(path, "another build"):
                got.append("other")

        thread = threading.Thread(target=other)
        with contextlib.redirect_stderr(said), lock.held(path, "nobody"):
            thread.start()
            self.assertTrue(waiting.wait(10))
            got.append("first")
        thread.join(10)
        self.assertEqual(got, ["first", "other"])
        self.assertEqual(said.getvalue().split(), "waiting for another build".split())


if __name__ == "__main__":
    unittest.main()
