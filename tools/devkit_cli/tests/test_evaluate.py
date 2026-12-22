# The rules of devkit.ncl's evaluation, on small builds written inline.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_evaluate.py`.
import tempfile
import unittest
from pathlib import Path

from devkit_cli import nickel
from devkit_cli.error import Error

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


def evaluate(files, root="app", target="t", kind="targets"):
    record = "{\n" + "".join(f"  {nickel.literal(n)} = {source},\n" for n, source in files.items()) + "}"
    source = nickel.entry(
        f"let r = devkit.evaluate {{ files = {record}, root = {nickel.literal(root)}, "
        f"target = {nickel.literal(target)}, kind = {nickel.literal(kind)} }} in "
        "{ target = r.target, config = r.config, declared = r.declared, crates = r.crates, layers = r.layers }")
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
