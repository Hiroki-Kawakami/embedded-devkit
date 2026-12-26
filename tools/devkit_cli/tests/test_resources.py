# When resources are made again and where they go, with a stand-in for
# devkit-resgen.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_resources.py`.
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from devkit_cli import partitions, resources
from devkit_cli.build import build
from devkit_cli.error import Error
from devkit_cli.resources import Resources, place

# The definition is {entry: {"file", "embed"}} in JSON, and its value the same
# without the spaces. Each run adds a line to `runs` next to it.
RESGEN = """#!{python}
import json, sys
from pathlib import Path
action, definition, bundled, out, *name = sys.argv[1:]
definition, out = Path(definition), Path(out)
entries = json.loads(definition.read_text())
base = definition.parent
movable = [n for n, e in entries.items() if not e.get("embed")]
if action == "inputs":
    (out / "definition.json").write_text(json.dumps(entries))
    (out / "inputs.json").write_text(json.dumps({{
        "crates": ["devkit_gfx"], "movable": movable,
        "entries": {{n: [str(base / e["file"])] for n, e in entries.items()}},
    }}))
    sys.exit()
with open(base / "runs", "a") as runs:
    runs.write(" ".join([action, *name]) + "\\n")
bin = out / "resgen"
bin.mkdir(exist_ok=True)
if action == "embedded":
    (out / "embedded.rs").write_text("")
elif action == "entry":
    data = (base / entries[name[0]]["file"]).read_text()
    if data == "bad":
        sys.exit(1)
    (bin / f"{{name[0]}}.bin").write_text(data)
elif action == "partition":
    (out / "partition.bin").write_text("".join((bin / f"{{n}}.bin").read_text() for n in movable))
    (out / "partition.rs").write_text("")
"""


class Generate(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)
        self.use_tool("resgen")
        for name in ("a", "b", "c"):
            (self.dir / name).write_text(name)
        self.define({"a": {"file": "a", "embed": True}, "b": {"file": "b"}, "c": {"file": "c"}})

    def use_tool(self, name):
        tool = self.dir / name
        tool.write_text(RESGEN.format(python=sys.executable))
        tool.chmod(0o755)
        tools = self.dir / "tools.toml"
        tools.write_text(f'devkit-resgen = "{tool}"\n')
        environment = mock.patch.dict(os.environ, {"DEVKIT_HOST_TOOLS": str(tools), "DEVKIT_SRC": str(self.dir)})
        environment.start()
        self.addCleanup(environment.stop)

    def define(self, entries):
        (self.dir / "r.ncl").write_text(json.dumps(entries))

    def generate(self, apart=True):
        """The resources, and what was run for them."""
        runs = self.dir / "runs"
        runs.unlink(missing_ok=True)
        made = resources.plan("app", self.dir, "r.ncl", self.dir / "work", apart)
        with contextlib.redirect_stderr(io.StringIO()):
            build(made.steps, self.dir / "work")
        return made, sorted(runs.read_text().splitlines()) if runs.exists() else []

    def test_everything_is_made_once(self):
        made, runs = self.generate()
        self.assertEqual(runs, ["entry a", "entry b", "entry c", "partition"])
        self.assertEqual(made.image.read_text(), "bc")
        self.assertEqual(made.crates, ["devkit_gfx", "devkit"])
        self.assertEqual(self.generate()[1], [])

    def test_embedded_resources_share_the_entries(self):
        apart, _ = self.generate()
        made, runs = self.generate(apart=False)
        self.assertEqual(runs, ["embedded"])
        self.assertIsNone(made.image)
        self.assertNotEqual(made.source, apart.source)
        self.assertEqual(self.generate()[1], [])

    def test_nothing_goes_to_a_partition_if_all_is_embedded(self):
        self.define({"a": {"file": "a", "embed": True}})
        made, runs = self.generate()
        self.assertEqual(runs, ["embedded", "entry a"])
        self.assertIsNone(made.image)

    def test_a_changed_file_makes_only_what_is_made_from_it(self):
        self.generate()
        (self.dir / "a").write_text("new")
        self.assertEqual(self.generate()[1], ["entry a"])
        (self.dir / "b").write_text("new")
        made, runs = self.generate()
        self.assertEqual(runs, ["entry b", "partition"])
        self.assertEqual(made.image.read_text(), "newc")

    def test_a_missing_output_is_made_again(self):
        made, _ = self.generate()
        (made.source.parent / "resgen" / "a.bin").unlink()
        self.assertEqual(self.generate()[1], ["entry a"])

    def test_the_definition_and_the_tool_make_everything_again(self):
        self.generate(apart=False)
        self.define({"a": {"file": "a"}, "b": {"file": "b"}})
        self.assertEqual(self.generate(apart=False)[1], ["embedded", "entry a", "entry b"])
        self.use_tool("resgen2")
        self.assertEqual(self.generate(apart=False)[1], ["embedded", "entry a", "entry b"])

    def test_a_definition_of_the_same_value_makes_nothing_again(self):
        self.generate()
        definition = self.dir / "r.ncl"
        definition.write_text(definition.read_text() + "\n\n")
        self.assertEqual(self.generate()[1], [])

    def test_a_failure_is_tried_again(self):
        (self.dir / "a").write_text("bad")
        for _ in range(2):
            with self.assertRaisesRegex(Error, "could not build a of the resources of app"):
                self.generate()

    def test_missing_files_are_errors(self):
        (self.dir / "a").unlink()
        with self.assertRaisesRegex(Error, "could not build a of the resources of app"):
            self.generate()
        with self.assertRaisesRegex(Error, "none.ncl not found"):
            resources.plan("app", self.dir, "none.ncl", self.dir / "work", True)


class Place(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)

    def made(self, crate, data=None):
        image = None
        if data is not None:
            image = self.dir / crate
            image.write_bytes(data)
        return Resources(crate, self.dir / "source.rs", [], [], image)

    def partitions(self, *entries):
        app = {"name": "app", "type": "app", "size": 0x1000}
        return partitions.resolve([app, *entries], 0, 0x10000, {"app": 0x1000, "data": 0x1000})

    def place(self, *made):
        assets = {"name": "assets", "type": "resources", "size": 0x1000}
        return place(made, self.partitions(assets), self.dir / "placed")

    def test_the_images_of_crates_follow_each_other(self):
        app, assets = self.place(self.made("app", b"app"), self.made("d"), self.made("ui", b"ui"))
        self.assertIsNone(app.image)
        self.assertEqual(assets.image.read_bytes(), b"appui")

    def test_a_partition_can_stay_without_resources(self):
        self.assertIsNone(self.place(self.made("app"))[1].image)

    def test_together_they_have_to_fit(self):
        with self.assertRaisesRegex(Error, "`assets`: the resources are 0x1001 bytes; it has 0x1000"):
            self.place(self.made("app", bytes(0x1000)), self.made("ui", b"u"))

    def test_the_partition_is_one_and_without_an_image(self):
        entry = {"type": "resources", "size": 0x1000}
        with self.assertRaisesRegex(Error, "only one of type `resources`"):
            self.partitions({"name": "a", **entry}, {"name": "b", **entry})
        with self.assertRaisesRegex(Error, "only data and nvs partitions have an `image`"):
            self.partitions({"name": "a", "image": "x", **entry})


if __name__ == "__main__":
    unittest.main()
