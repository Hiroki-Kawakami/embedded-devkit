# What a target needs for its programs, and where they and the partitions go.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_target.py`.
import unittest
from types import SimpleNamespace

from devkit_cli import generate
from devkit_cli.error import Error
from devkit_cli.target import Memory, resolve

APP = {"main_stack_size": 1024, "interrupt_stack_size": 512, "code": {}}
BOOT = {"crate": "boot", "profile": "release"}
FLASH = {"offset": 0, "length": 0x3000}
RAM = {"memory": "sram", "offset": 0x800, "length": 0x400}


def target(programs=None, flash=None, ram=None, program=None, layer="app", **fields):
    """A target, for the `program` that it is evaluated for, of a project of the
    `layer`."""
    layers = {"project": {"layer": layer}}
    return resolve(SimpleNamespace(root="project", program=program, config={}, layers=layers, target={
        "board": "b", "soc": "s", "arch": "a", "archs": ["a"], "triple": "t", "toolchain": "nightly",
        "memory": {"flash": {"origin": 0x10000, "length": 0x10000, "xip": True},
                   "sram": {"origin": 0x80000, "length": 0x1000}},
        "boot_modes": {"xip": {"code": "flash", "data": "sram"}}, "boot_mode": "xip",
        "partition_align": {"app": 0x1000, "data": 0x1000}, "code_memory": {"ram": "sram"},
        "max_cores": 1, "cores": 1, "host": {"console": "none"},
        "programs": {"app": APP, "boot": BOOT} if programs is None else programs,
        "layout": {"flash": {"boot": FLASH, "partition_table": {"offset": 0x3000}} if flash is None else flash,
                   "ram": {"boot": RAM} if ram is None else ram},
        **fields}))


class Programs(unittest.TestCase):
    def test_the_application_is_one_and_comes_last(self):
        resolved = target()
        self.assertEqual(list(resolved.programs), ["boot", "app"])
        self.assertEqual(resolved.programs["app"].crate, "project")
        self.assertEqual(resolved.layout.flash, {
            "partition_table": Memory("flash", 0x13000, 0x1000, True),
            "boot": Memory("flash", 0x10000, 0x3000, True),
            "app": Memory("flash", 0x14000, 0xc000, True),
        })
        self.assertEqual(resolved.layout.ram, {"boot": Memory("sram", 0x80800, 0x400)})

    def test_the_application_can_be_another_crate(self):
        programs = {"app": {**APP, "crate": "main"}, "boot": BOOT}
        for layer in ("app", "project"):
            self.assertEqual(target(programs, layer=layer).programs["app"].crate, "main")
        with self.assertRaisesRegex(Error, "program `app`: `crate` is not set"):
            target(layer="project")

    def test_there_can_be_only_the_application(self):
        resolved = target({"app": APP}, {"partition_table": {"offset": 0}}, {})
        self.assertEqual(resolved.layout.flash["app"].origin, 0x11000)

    def test_partitions_come_after_all_of_the_layout(self):
        flash = {"boot": FLASH, "partition_table": {"offset": 0x3000}, "radio": {"offset": 0x4000, "length": 0x2000}}
        resolved = target({"app": APP, "boot": BOOT, "radio": {"crate": "radio"}}, flash, {"boot": RAM, "radio": RAM})
        self.assertEqual(resolved.layout.flash["app"].origin, 0x16000)

    def test_only_those_with_their_own_settings_are_apart(self):
        self.assertFalse(target().programs["boot"].apart)
        for own in ({"arch": "other"}, {"config": {}}):
            self.assertTrue(target({"app": APP, "boot": {**BOOT, **own}}).programs["boot"].apart)
        self.assertEqual(target(program="boot", arch="other").arch_name, "other")
        with self.assertRaisesRegex(Error, "arch `other`: soc `s` has a"):
            target(arch="other")

    def test_what_they_cannot_be(self):
        for programs, error in [
            ({"boot": BOOT}, "there is no program `app`"),
            ({"app": APP, "Boot": BOOT}, "program `Boot`: expected lowercase words"),
            ({"app": APP, "partition_table": BOOT}, "the name is reserved"),
            ({"app": APP, "boot": {**BOOT, "profile": "fast"}}, "`fast`; expected one of release, debug"),
            ({"app": APP, "boot": {**BOOT, "main_stack_size": 1024}}, "unknown key `main_stack_size`"),
            ({"app": {**APP, "profile": "debug"}, "boot": BOOT}, "program `app`: unknown key `profile`"),
            ({"app": {**APP, "arch": "a"}, "boot": BOOT}, "program `app`: `arch` is that of the target"),
            ({"app": {**APP, "main_stack_size": 1}, "boot": BOOT}, "main_stack_size is `1`"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                target(programs)

    def test_where_they_cannot_be(self):
        table = {"offset": 0x3000}
        for flash, ram, error in [
            ({"boot": FLASH}, None, "layout.flash.partition_table is not set"),
            ({"partition_table": table}, None, "layout.flash.boot is not set"),
            (None, {}, "layout.ram.boot is not set"),
            ({"boot": FLASH, "partition_table": table, "x": FLASH}, None, "layout.flash: there is no program `x`"),
            ({"boot": FLASH, "partition_table": table, "app": FLASH}, None, "say where the application goes"),
            ({"boot": {**FLASH, "length": 0x3001}, "partition_table": table}, None,
             "`boot` and `partition_table` overlap"),
            ({"boot": {**FLASH, "length": 0x10001}, "partition_table": table}, None,
             "boot does not fit in memory `flash`"),
            (None, {"boot": {**RAM, "length": 0x801}}, "layout.ram.boot does not fit in memory `sram`"),
            (None, {"boot": {**RAM, "memory": "flash"}}, "memory `flash` is not writable"),
            (None, {"boot": {**RAM, "memory": "ram"}}, "no memory `ram`"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                target(None, flash, ram)

    def test_the_code_knows_where_they_are(self):
        lines = "\n".join(generate.target_module(target(), {}))
        self.assertRegex(lines, r"pub mod layout \{[^}]*pub mod flash \{[^}]*BOOT: Range<usize> = 0x10000..0x13000;")
        self.assertRegex(lines, r"pub mod ram \{[^}]*BOOT: Range<usize> = 0x80800..0x80c00;")
        self.assertRegex(lines, r"pub mod programs \{\s+pub mod app \{\s+pub const MAIN_STACK_SIZE: u32 = 1024;")


if __name__ == "__main__":
    unittest.main()
