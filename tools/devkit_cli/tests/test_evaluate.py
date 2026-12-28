# The rules of devkit.ncl's evaluation, on small builds written inline.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_evaluate.py`.
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import devkit_cli.evaluate
from devkit_cli import nickel
from devkit_cli.error import Error
from devkit_cli.index import Crate, Index
from devkit_cli.partitions import SET_BY

SOC = """fun devkit => devkit.soc {
  name = "soc_s",
  dependencies = ["arch", "driver_d"],
  archs = ["a1", "a2"], arch = "a1",
  memory = { flash = { origin = 0x100, xip = true } },
  has = ["soc"],
  options.soc = {
    cores = devkit.choice [1, 2] { default = 2 },
    clock = devkit.int { range = [1, 100] },
  },
  config.driver_d.generation = devkit.fixed "v1",
  rustc.cfg.s_multicore = devkit.config.soc.cores > 1,
}"""
DRIVER = """fun devkit => devkit.crate {
  name = "driver_d",
  options = { driver_d.generation = devkit.choice ["v1", "v2"] {} },
  rustc.cfg.d_generation = devkit.options.driver_d.generation,
}"""
ARCH = 'fun devkit => devkit.crate { name = "arch_a1", triple = "t1" }'
ARCH2 = 'fun devkit => devkit.crate { name = "arch_a2", triple = "t2" }'
BASE = """fun devkit => devkit.board {
  name = "board_base", soc = "s",
  memory.flash.length = 0x1000,
  has = ["base"],
  config.soc.clock = 10,
}"""
BOARD = """fun devkit => devkit.board {
  name = "board_b", extends = "base",
  has = ["b"],
  config.soc.clock = 20,
}"""


def app(targets, extra=""):
    return f'fun devkit => devkit.app {{ name = "app", {extra} targets = {{ {targets} }} }}'


FILES = {"soc_s": SOC, "driver_d": DRIVER, "arch_a1": ARCH, "board_base": BASE, "board_b": BOARD}


def evaluate(files, root="app", target="t", kind="targets", program=None):
    record = "{\n" + "".join(f"  {nickel.literal(n)} = {source},\n" for n, source in files.items()) + "}"
    source = nickel.entry(
        f"let r = devkit.evaluate {{ files = {record}, root = {nickel.literal(root)}, "
        f"target = {nickel.literal(target)}, kind = {nickel.literal(kind)}, "
        f"program = {'null' if program is None else nickel.literal(program)} }} in "
        "{ target = r.target, config = r.config, declared = r.declared, crates = r.crates, layers = r.layers, "
        "closure = r.closure }")
    with tempfile.TemporaryDirectory() as dir:
        return nickel.export(source, Path(dir) / "test.ncl")


class Evaluate(unittest.TestCase):
    def build(self, targets='t = { board = "b" }', extra=""):
        return evaluate({**FILES, "app": app(targets, extra)})

    def test_later_layers_override(self):
        r = self.build()
        self.assertEqual(r["config"]["soc"], {"cores": 2, "clock": 20})
        self.assertEqual(r["target"]["memory"]["flash"], {"origin": 0x100, "xip": True, "length": 0x1000})
        r = self.build('t = { board = "b", config.soc.clock = 30 }', 'config.soc.clock = 25,')
        self.assertEqual(r["config"]["soc"]["clock"], 30)

    def test_boards_extending_come_after_their_base(self):
        r = self.build()
        self.assertLess(r["layers"]["board_base"]["rank"], r["layers"]["board_b"]["rank"])
        self.assertEqual(r["layers"]["soc_s"]["rank"], -200)

    def test_lists_concatenate_unless_replaced(self):
        r = self.build('t = { board = "b", has = ["t"] }')
        self.assertEqual(r["target"]["has"], ["soc", "base", "b", "t"])
        r = self.build('t = { board = "b", has = devkit.replace ["t"] }')
        self.assertEqual(r["target"]["has"], ["t"])

    def test_values_follow_what_they_depend_on(self):
        r = self.build('t = { board = "b", config.soc.cores = 1 }')
        self.assertEqual(r["crates"]["soc_s"]["rustc"]["cfg"]["s_multicore"], {"value": False})
        r = self.build()
        self.assertEqual(r["crates"]["soc_s"]["rustc"]["cfg"]["s_multicore"], {"value": True})

    def test_options_give_cfgs_their_values(self):
        cfg = self.build()["crates"]["driver_d"]["rustc"]["cfg"]["d_generation"]
        self.assertEqual(cfg, {"value": "v1", "values": ["v1", "v2"]})

    def test_fixed_values_cannot_change_from_positive_priorities(self):
        with self.assertRaisesRegex(Error, "config.driver_d.generation` is fixed"):
            self.build('t = { board = "b", config.driver_d.generation = "v2" }')
        self.assertEqual(self.build('t = { board = "b", config.driver_d.generation = "v1" }')["config"]["driver_d"],
                         {"generation": "v1"})

    def test_fixed_values_change_from_negative_priorities_and_stay_fixed(self):
        board = BOARD.replace("has = [\"b\"],", 'has = ["b"], config.driver_d.generation = "v2",')
        files = {**FILES, "board_b": board, "app": app('t = { board = "b" }')}
        self.assertEqual(evaluate(files)["config"]["driver_d"]["generation"], "v2")
        files["app"] = app('t = { board = "b", config.driver_d.generation = "v1" }')
        with self.assertRaisesRegex(Error, "is fixed"):
            evaluate(files)

    def test_same_priority_has_to_agree(self):
        other = 'fun devkit => devkit.crate { name = "other", config.soc.clock = 5 }'
        files = {**FILES, "other": other, "driver_d": DRIVER.replace("options =", "config.soc.clock = 6, options =")}
        files["app"] = app('t = { board = "b" }')
        with self.assertRaisesRegex(Error, "layers of the same priority"):
            evaluate(files)

    def test_settings_are_set_by_their_namespace(self):
        base = BASE.replace("has =", 'options.board.console = devkit.choice ["a", "b"] { default = "a" }, has =')
        files = {**FILES, "board_base": base, "app": app('t = { board = "b", config.board.console = "b" }')}
        self.assertEqual(evaluate(files)["config"]["board"], {"console": "b"})

    def test_a_setting_has_a_namespace(self):
        files = {**FILES, "driver_d": DRIVER.replace("driver_d.generation =", "generation ="),
                 "app": app('t = { board = "b" }')}
        with self.assertRaisesRegex(Error, "options.generation has to be in a namespace"):
            evaluate(files)

    def test_a_setting_has_one_declaration(self):
        files = {**FILES, "board_b": BOARD.replace("has =", "options.soc.clock = devkit.int {}, has ="),
                 "app": app('t = { board = "b" }')}
        with self.assertRaisesRegex(Error, "config `soc.clock` is declared by both crate `board_b` and crate `soc_s`"):
            evaluate(files)

    def test_reserved_names_are_the_target_crates(self):
        files = {**FILES, "arch_a2": ARCH2, "app": app('t = { board = "b", arch = "a2" }')}
        del files["arch_a1"]
        r = evaluate(files)
        self.assertEqual(r["target"]["triple"], "t2")
        deps = r["crates"]["soc_s"]["dependencies"]
        self.assertIn({"crate": "arch_a2", "name": "arch"}, deps)
        self.assertIn({"crate": "board_b", "name": "board"}, r["crates"]["app"]["dependencies"])
        self.assertIn({"crate": "board_base", "name": "board_base"}, r["crates"]["board_b"]["dependencies"])

    def test_programs_can_have_an_arch_and_settings_of_their_own(self):
        programs = """programs = {
          boot = { crate = "boot" },
          radio = { crate = "radio", arch = "a2", config = { driver_d.generation = "v2", soc.cores = 1 } },
        },"""
        files = {**FILES, "arch_a2": ARCH2, "soc_s": SOC.replace("has =", programs + " has ="),
                 "app": app('t = { board = "b" }')}
        r = evaluate({n: f for n, f in files.items() if n != "arch_a2"})
        self.assertEqual((r["target"]["arch"], r["target"]["triple"]), ("a1", "t1"))
        self.assertEqual(r["closure"]["programs"], ["boot"])

        del files["arch_a1"]
        r = evaluate(files, program="radio")
        self.assertEqual((r["target"]["arch"], r["target"]["triple"]), ("a2", "t2"))
        self.assertEqual(r["closure"]["programs"], ["radio"])
        self.assertEqual(r["config"], {"driver_d": {"generation": "v2"}, "soc": {"cores": 1, "clock": 20}})
        self.assertEqual(r["crates"]["soc_s"]["rustc"]["cfg"]["s_multicore"], {"value": False})
        self.assertIn({"crate": "arch_a2", "name": "arch"}, r["crates"]["soc_s"]["dependencies"])

    def from_files(self, files, root="app", program=None):
        """As the CLI does it, with each file in a directory of its name."""
        files = {**files, "devkit": 'fun devkit => devkit.crate { name = "devkit" }'}
        with tempfile.TemporaryDirectory() as dir:
            crates = {}
            for name, text in files.items():
                path = Path(dir) / name / "devkit.ncl"
                path.parent.mkdir()
                path.write_text(text)
                crates[name] = Crate(name, Path("/") / name, None, [], None, [])
            # The paths of what it finds do not depend on the directory.
            with mock.patch.object(Crate, "file", property(lambda c: Path(dir) / c.name / "devkit.ncl")):
                return devkit_cli.evaluate.evaluate(Index(crates), Path(dir), root, "t", program=program)

    def thread(self, setting, target=""):
        driver = DRIVER.replace("rustc.cfg", f"options.d.thread = devkit.thread {setting}, rustc.cfg")
        return self.from_files({**FILES, "driver_d": driver, "app": app(f't = {{ board = "b", {target} }}')})

    def test_a_thread_is_set_field_by_field(self):
        setting = "{ stack_size = 4096, priority = 5 }"
        default = {"stack_size": 4096, "priority": 5, "core": "any"}
        self.assertEqual(self.thread(setting).config["d"]["thread"], default)
        found = self.thread(setting, "config.d.thread = { priority = 8, core = 1 }").config["d"]["thread"]
        self.assertEqual(found, {**default, "priority": 8, "core": 1})
        self.assertEqual(self.thread("{ stack_size = 4096, priority = 5, core = 0 }").config["d"]["thread"]["core"], 0)

    def test_a_thread_has_what_it_needs(self):
        setting = "{ stack_size = 4096, priority = 5 }"
        for target, error in [
            ("config.d.thread.stack_size = 100", "config `d.thread.stack_size` is `100`"),
            ("config.d.thread.priority = 32", "config `d.thread.priority` is `32`"),
            ("config.d.thread.core = -1", "config `d.thread.core` is `-1`"),
            ("config.d.thread.name = 1", "config `d.thread`: unknown key `name`"),
            ("config.d.thread = 4096", "config `d.thread` is `4096`"),
        ]:
            with self.subTest(target), self.assertRaisesRegex(Error, error):
                self.thread(setting, target)
        with self.assertRaisesRegex(Error, "config `d.thread`: missing key `priority`"):
            self.thread("{ stack_size = 4096 }")

    def partitions(self, main, project="", target=""):
        files = {**FILES, "main": f'fun devkit => devkit.app {{ name = "main", {main} }}',
                 "devkit.project": f'fun devkit => devkit.project {{ programs.app.crate = "main", {project} '
                                   f'targets.t = {{ board = "b", {target} }} }}'}
        return self.from_files(files, "devkit.project").target["partitions"]

    def test_partitions_name_the_file_that_sets_them(self):
        found = self.partitions('partitions = [{ name = "a", x = { y = 1 } }, { name = "b" }],',
                                'partitions = [{ name = "c" }],', 'partitions = [{ name = "d" }]')
        self.assertEqual(found, [{"name": "c", SET_BY: "devkit.project"}, {"name": "a", "x": {"y": 1}, SET_BY: "main"},
                                 {"name": "b", SET_BY: "main"}, {"name": "d", SET_BY: "devkit.project"}])
        found = self.partitions('partitions = [{ name = "a" }]', target='partitions = devkit.replace [{ name = "d" }]')
        self.assertEqual(found, [{"name": "d", SET_BY: "devkit.project"}])

    def test_the_crates_of_a_program_are_found_from_the_root(self):
        soc = SOC.replace("has =", 'programs.radio = { crate = "radio", arch = "a2" }, has =')
        radio = 'fun devkit => devkit.crate { name = "radio", kind = "bin", dependencies = ["soc"] }'
        files = {**FILES, "arch_a2": ARCH2, "soc_s": soc, "radio": radio, "app": app('t = { board = "b" }'),
                 "devkit": 'fun devkit => devkit.crate { name = "devkit" }'}
        found = {program: self.from_files(files, program=program) for program in (None, "radio")}
        self.assertEqual(set(files) - set(found[None].crates), {"arch_a2", "radio"})
        self.assertEqual(set(files) - set(found["radio"].crates), {"arch_a1"})

    def project(self, targets, extra=""):
        main = 'fun devkit => devkit.app { name = "main", config.soc.clock = 40, stack = 40, has = ["main"] }'
        project = f"fun devkit => devkit.project {{ {extra} targets = {{ {targets} }} }}"
        return evaluate({**FILES, "main": main, "devkit.project": project}, root="devkit.project")

    def test_an_app_comes_between_the_project_and_the_target(self):
        r = self.project('t = { board = "b", stack = 50 }', "config.soc.clock = 30, stack = 30, has = [\"project\"],")
        self.assertEqual((r["config"]["soc"]["clock"], r["target"]["stack"]), (40, 50))
        self.assertEqual(r["target"]["has"], ["soc", "base", "b", "project", "main"])
        r = self.project('t = { board = "b" }', "length = 30,")
        self.assertEqual((r["target"]["stack"], r["target"]["length"]), (40, 30))

    def test_an_app_overrides_the_one_that_has_the_targets(self):
        main = 'fun devkit => devkit.app { name = "main", stack = 40 }'
        r = evaluate({**FILES, "main": main, "app": app('t = { board = "b" }', "stack = 30,")})
        self.assertEqual(r["target"]["stack"], 40)

    def test_a_project_has_nothing_of_a_crate(self):
        for field in ('name = "x"', "dependencies = []", "options = {}", "rustc = {}", 'kind = "bin"'):
            with self.subTest(field), self.assertRaisesRegex(Error, "is for a crate, which a devkit.project is not"):
                self.project('t = { board = "b" }', field + ",")
        with self.assertRaisesRegex(Error, "`rustc` is for a crate"):
            self.project('t = { board = "b", rustc.cfg.x = true }')

    def test_what_only_an_app_has_is_no_field_of_the_target(self):
        names = 'external_crates = ["../shared"]'
        self.assertNotIn("external_crates", self.build(extra=names + ",")["target"])
        # The CLI does not know it there.
        self.assertIn("external_crates", self.build(f't = {{ board = "b", {names} }}')["target"])

    def test_target_parts_belong_to_the_root(self):
        r = self.build('t = { board = "b", rustc.cfg.t_only = true, dependencies = ["driver_d"] }')
        self.assertEqual(r["crates"]["app"]["rustc"]["cfg"]["t_only"], {"value": True})
        self.assertIn({"crate": "driver_d", "name": "driver_d"}, r["crates"]["app"]["dependencies"])

    def test_resources_belong_to_their_crate_and_follow_the_target(self):
        r = self.build('t = { board = "b" }', 'resources = "a.ncl",')
        self.assertEqual(r["crates"]["app"]["resources"], "a.ncl")
        self.assertIsNone(r["crates"]["driver_d"]["resources"])
        r = self.build('t = { board = "b", resources = "b.ncl" }', 'resources = "a.ncl",')
        self.assertEqual(r["crates"]["app"]["resources"], "b.ncl")

    def test_a_file_has_its_crate_name(self):
        files = {**FILES, "driver_d": DRIVER.replace('"driver_d"', '"driver_x"'), "app": app('t = { board = "b" }')}
        with self.assertRaisesRegex(Error, "has the name `driver_x`"):
            evaluate(files)


if __name__ == "__main__":
    unittest.main()
