# Which crates a project has, and where it is found.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_project.py`.
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from devkit_cli.error import Error
from devkit_cli.main import crates_of
from devkit_cli.project import Project


class Crates(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.enterContext(mock.patch.dict(os.environ, {"DEVKIT_SRC": str(self.dir / "devkit")}))
        self.crate("devkit/crates/devkit", "devkit")
        self.app()

    def crate(self, dir, name, layer="crate", more=""):
        path = self.dir / dir / "devkit.ncl"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f'fun devkit => devkit.{layer} {{ name = "{name}", {more} }}')

    def app(self, more=""):
        self.crate("project", "product", "app", "targets.t = {}, " + more)

    def project(self, dir, fields):
        path = self.dir / dir / "devkit.ncl"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"fun devkit => devkit.project {{ {fields} }}")

    def names(self, dir="project"):
        return sorted(Project.find(self.dir / dir).index.crates)

    def test_its_own_and_those_in_crates(self):
        self.assertEqual(self.names(), ["devkit", "product"])
        self.crate("project/crates/main", "main")
        self.crate("project/crates/drivers/d", "d")
        self.crate("project/other", "other")
        self.assertEqual(self.names(), ["d", "devkit", "main", "product"])

    def test_those_in_directories_that_it_names(self):
        self.crate("shared/a", "a")
        self.crate("shared/b", "b")
        self.crate("one", "one")
        self.app(f'external_crates = ["../shared", "{self.dir}/one"]')
        self.assertEqual(self.names(), ["a", "b", "devkit", "one", "product"])

    def test_a_directory_can_be_named_twice(self):
        self.crate("project/crates/a", "a")
        self.app('external_crates = ["crates/a", "crates"]')
        self.assertEqual(self.names(), ["a", "devkit", "product"])

    def test_a_directory_has_to_have_some(self):
        self.app('external_crates = ["../none"]')
        with self.assertRaisesRegex(Error, "external_crates: there is no devkit.ncl in ../none"):
            self.names()

    def test_only_an_app_names_directories(self):
        self.crate("project/crates/a", "a", more='external_crates = [".."]')
        with self.assertRaisesRegex(Error, "`external_crates` has to be next to the `targets`"):
            self.names()

    def test_a_project_can_be_no_crate(self):
        self.crate("project/apps/main", "main", "app")
        self.crate("project/apps/test", "test", "app")
        self.crate("project/crates/a", "a")
        self.project("project", 'targets = { x = {}, y = {} }, default_target = "y"')
        for dir in ("project", "project/apps/main", "project/crates/a"):
            found = Project.find(self.dir / dir)
            self.assertEqual((found.root, found.target()), (self.dir / "project", "y"))
            self.assertEqual(sorted(found.index.crates), ["a", "devkit", "devkit.project", "main", "test"])

    def test_an_app_with_targets_is_a_project_of_its_own(self):
        self.crate("project/apps/main", "main", "app", "targets.own = {}")
        self.assertIn("main", self.names())
        self.assertEqual(Project.find(self.dir / "project/apps/main").target(), "own")

    def test_other_projects_are_no_crates(self):
        self.project("shared", "targets.t = {}")
        self.crate("shared/crates/a", "a")
        self.app('external_crates = ["../shared"]')
        self.assertEqual(self.names(), ["a", "devkit", "product"])

    def test_a_project_has_no_name_and_needs_targets(self):
        self.project("project", 'name = "x", targets.t = {}')
        with self.assertRaisesRegex(Error, "`name` is for a crate"):
            self.names()
        self.project("project", "")
        with self.assertRaisesRegex(Error, "has no targets"):
            Project.find(self.dir / "project").target()

    def test_two_crates_need_two_names(self):
        self.crate("project/crates/a", "devkit")
        with self.assertRaisesRegex(Error, "two crates are named `devkit`"):
            self.names()

    def test_it_is_found_from_its_crates(self):
        self.crate("project/crates/a", "a")
        project = Project.find(self.dir / "project/crates/a")
        self.assertEqual((project.root, project.definition.name), (self.dir / "project", "product"))
        (self.dir / "devkit.ncl").write_text("not a crate")
        self.assertEqual(self.names("project/crates/a"), ["a", "devkit", "product"])
        (self.dir / "devkit.ncl").unlink()
        with self.assertRaisesRegex(Error, "no devkit.ncl of a project"):
            Project.find(self.dir / "devkit")

    def test_crates_are_tested_without_a_project_but_not_with_a_broken_one(self):
        index, work = crates_of(self.dir / "devkit")
        self.assertEqual((sorted(index.crates), work), (["devkit"], self.dir / "devkit/target/devkit"))
        index, work = crates_of(self.dir / "project")
        self.assertEqual((sorted(index.crates), work), (["devkit", "product"], self.dir / "project/target/devkit"))
        self.app('external_crates = ["../none"]')
        with self.assertRaisesRegex(Error, "there is no devkit.ncl in ../none"):
            crates_of(self.dir / "project")
        (self.dir / "project/devkit.ncl").write_text("fun devkit => {")
        with self.assertRaisesRegex(Error, "project/devkit.ncl"):
            crates_of(self.dir / "project")


if __name__ == "__main__":
    unittest.main()
