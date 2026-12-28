# What a target needs for its programs, and where they and the partitions go.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_target.py`.
import unittest
from types import SimpleNamespace

from devkit_cli import generate
from devkit_cli.builder import Builder, Outputs
from devkit_cli.error import Error
from devkit_cli.image import Image
from devkit_cli.partitions import place
from devkit_cli.target import Memory, resolve

APP = {"main_stack_size": 1024, "interrupt_stack_size": 512, "code": {}}
BOOT = {"crate": "boot", "profile": "release"}
FLASH = {"offset": 0, "length": 0x3000}
RAM = {"memory": "sram", "offset": 0x800, "length": 0x400}


def target(programs=None, flash=None, ram=None, program=None, layer="app", **fields):
    """A target, for the `program` that it is evaluated for, of a project of the
    `layer`, without its partitions."""
    layers = {"project": {"layer": layer}}
    return resolve(SimpleNamespace(root="project", program=program, config={}, layers=layers, target={
        "board": "b", "soc": "s", "arch": "a", "archs": ["a"], "triple": "t", "toolchain": "nightly",
        "memory": {"flash": {"origin": 0x10000, "length": 0x10000, "xip": True},
                   "sram": {"origin": 0x80000, "length": 0x1000}},
        "boot_modes": {"xip": {"code": "flash", "data": "sram"}}, "boot_mode": "xip",
        "partition_align": {"*": 0x1000}, "code_memory": {"ram": "sram"},
        "max_cores": 1, "cores": 1, "host": {"console": "none"},
        "programs": {"app": APP, "boot": BOOT} if programs is None else programs,
        "layout": {"flash": {"boot": FLASH, "partition_table": {"offset": 0x3000}} if flash is None else flash,
                   "ram": {"boot": RAM} if ram is None else ram},
        **fields}))


# For each type, its kind, the offset of its programs and which they are.
TYPES = {
    "app": (0, 0x100, lambda entry: [entry.get("program", "app")]),
    "data": (1, 0, lambda entry: []),
    "core": (0x80, 0, lambda entry: [entry["program"]]),
    "pair": (0x81, 0, lambda entry: ["app", "core"]),
    "same": (0x80, 0, lambda entry: []),
}


def placed(partitions=None, programs=None, ram=None, **fields):
    """The target with its `partitions`, and `programs` besides the application
    and the bootloader."""
    programs = {"app": APP, "boot": BOOT, **(programs or {})}
    resolved = target(programs, ram={"boot": RAM, **(ram or {})}, **fields)
    outputs = Outputs(resolved.programs)

    def describe(where, kind, offset, names):
        builder = Builder(where, outputs)
        for name in names:
            builder.program(name, offset)
        return Image(kind), builder.programs

    def describe_partition(entry):
        kind, offset, names = TYPES[entry["type"]]
        return describe(f"partition `{entry['name']}`", kind, offset, names(entry))
    return place(resolved, partitions, lambda name, type: describe(f"layout.flash.{name}", None, 0, [name]),
                 describe_partition)


def partition(name, type, size=0x1000, **fields):
    return {"name": name, "type": type, "size": size, **fields}


class Partitions(unittest.TestCase):
    def test_the_application_has_all_by_default(self):
        [app] = placed().partitions
        self.assertEqual((app.name, app.type, app.offset, app.size), ("app", "app", 0x4000, 0xc000))

    def test_each_goes_after_the_last_as_its_type_is_aligned(self):
        align = {"app": 0x2000, "core": 0x4000, "*": 0x1000}
        found = placed([partition("a", "data"), partition("app", "app"), partition("b", "data"),
                        partition("c", "core", program="core")], {"core": {"crate": "core"}},
                       partition_align=align).partitions
        self.assertEqual([(p.name, p.offset) for p in found], [("a", 0x4000), ("app", 0x6000), ("b", 0x7000),
                                                               ("c", 0x8000)])
        with self.assertRaisesRegex(Error, "offset 0x5000 is not a multiple of 0x2000"):
            placed([partition("app", "app", offset=0x5000)], partition_align=align)

    def test_what_alignments_cannot_be(self):
        for align, error in [
            ({"app": 0x1000}, r"partition_align: missing key `\*`"),
            ({"app": 0x1800, "*": 0x1000}, r"partition_align.app is 0x1800; expected a multiple of 0x1000"),
            ({"*": 0}, "is `0`; expected an integer of at least 1"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                target(partition_align=align)

    def test_a_partition_can_have_several_programs(self):
        resolved = placed([partition("both", "pair")], {"core": {"crate": "core"}})
        self.assertEqual(resolved.stored["app"], resolved.stored["core"])

    def test_programs_are_linked_to_where_they_are_stored(self):
        resolved = placed([partition("one", "app"), partition("two", "core", program="core")],
                          {"core": {"crate": "core"}})
        self.assertEqual(resolved.stored, {
            "boot": Memory("flash", 0x10000, 0x3000, True), "app": Memory("flash", 0x14100, 0xf00, True),
            "core": Memory("flash", 0x15000, 0x1000, True)})
        code, *_ = generate.program_memory(resolved, resolved.programs["core"])
        self.assertEqual(code, resolved.stored["core"])

    def test_the_first_application_starts(self):
        both = [partition("one", "app", program="other"), partition("two", "app")]
        self.assertEqual(placed(both, {"other": {"crate": "other"}}).app, "other")
        self.assertEqual(placed(both[::-1], {"other": {"crate": "other"}}).app, "app")

    def test_only_types_of_projects_are_in_the_code(self):
        def lines(resolved):
            return "\n".join(generate.target_module(resolved, {}))

        self.assertNotIn("partition_kinds", lines(placed([partition("app", "app"), partition("a", "data")])))
        resolved = placed([partition("app", "app"), partition("a", "core", program="core")],
                          {"core": {"crate": "core"}})
        self.assertRegex(lines(resolved), r"pub mod partition_kinds \{\s+pub const CORE: u8 = 0x80;\s+\}")

    def test_what_they_cannot_be(self):
        app, core = partition("app", "app"), {"core": {"crate": "core"}}
        in_core = partition("c", "core", program="core")
        for partitions, programs, error in [
            ([], None, "there are none"),
            ([{"name": "a"}], None, "partition `a`: missing key `type`"),
            ([app, app], None, "there are two of that name"),
            ([partition("a", "data")], None, "program `app` is stored nowhere"),
            ([app], core, "program `core` is stored nowhere"),
            ([app, partition("b", "app")], None, "partition `b`: program `app` is already in partition `app`"),
            ([app, partition("b", "app", program="boot")], None, "program `boot` is already in layout.flash.boot"),
            ([app, in_core], None, "partition `c`: there is no program `core`"),
            ([app, in_core, partition("s", "same")], core, "type `same` has the kind 0x80 of type `core`"),
            ([app, partition("a", "data", size=0x800)], None, "is not a positive multiple"),
            ([app, partition("a", "data", offset=0x4000)], None, "overlaps what is before it"),
            ([app, partition("a", "data", size=0x10000)], None, "is beyond the flash"),
            ([{"name": "a", "type": "data"}, app], None, "only the last partition can leave out its size"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                placed(partitions, programs)


class Programs(unittest.TestCase):
    def test_those_without_a_place_in_ram_are_as_the_application(self):
        app = {"main_stack_size": 2048, "interrupt_stack_size": 1024, "code": {"kernel": "ram", "x": "normal"}}
        other = {"crate": "other", "main_stack_size": 4096, "code": {"x": "ram"}}
        programs = target({"app": app, "boot": BOOT, "other": other}).programs
        self.assertEqual((programs["other"].main_stack_size, programs["other"].interrupt_stack_size), (4096, 1024))
        self.assertEqual(programs["other"].ram_groups, ("ram", "kernel", "x"))
        self.assertEqual(programs["app"].ram_groups, ("ram", "kernel"))
        self.assertEqual((programs["boot"].main_stack_size, programs["boot"].ram_groups), (None, ()))
        with self.assertRaisesRegex(Error, "program `other`: code `x` is `far`; expected one of normal, ram"):
            target({"app": app, "boot": BOOT, "other": {**other, "code": {"x": "far"}}})

    def test_a_boot_mode_can_have_more_for_the_host(self):
        modes = {"ram": {"code": "sram", "data": "sram", "load": ["app"]}}
        resolved = target(boot_modes=modes, boot_mode="ram")
        self.assertEqual((resolved.boot, resolved.programs["app"].ram_groups), ({"load": ["app"]}, ()))
        self.assertEqual(target().boot, {})
        with self.assertRaisesRegex(Error, "boot mode `ram`: missing key `data`"):
            target(boot_modes={"ram": {"code": "sram"}}, boot_mode="ram")

    def test_the_application_is_one_and_comes_last(self):
        resolved = target()
        self.assertEqual(list(resolved.programs), ["boot", "app"])
        self.assertEqual(resolved.programs["app"].crate, "project")
        self.assertEqual(resolved.layout.flash, {
            "partition_table": Memory("flash", 0x13000, 0x1000, True),
            "boot": Memory("flash", 0x10000, 0x3000, True),
        })
        self.assertEqual(resolved.layout.types, {"boot": "boot"})
        self.assertEqual(resolved.layout.ram, {"boot": Memory("sram", 0x80800, 0x400)})

    def test_the_application_can_be_another_crate(self):
        programs = {"app": {**APP, "crate": "main"}, "boot": BOOT}
        for layer in ("app", "project"):
            self.assertEqual(target(programs, layer=layer).programs["app"].crate, "main")
        with self.assertRaisesRegex(Error, "program `app`: `crate` is not set"):
            target(layer="project")

    def test_there_can_be_only_the_application(self):
        resolved = target({"app": APP}, {"partition_table": {"offset": 0}}, {})
        self.assertEqual(list(resolved.programs), ["app"])

    def test_partitions_come_after_all_of_the_layout(self):
        flash = {"boot": FLASH, "partition_table": {"offset": 0x3000},
                 "radio": {"offset": 0x4000, "length": 0x2000, "type": "blob"}}
        resolved = placed(programs={"radio": {"crate": "radio"}}, ram={"radio": RAM}, flash=flash)
        self.assertEqual(resolved.layout.types, {"boot": "boot", "radio": "blob"})
        self.assertEqual(resolved.partitions[0].offset, 0x6000)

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

    def test_the_code_knows_the_threads(self):
        def config(core):
            thread = {"stack_size": 4096, "priority": 5, "core": core}
            evaluation = SimpleNamespace(crates={"x": {"options": {"x": {"thread": {"kind": "thread"}}}}},
                                         config={"x": {"thread": thread}})
            return generate.devkit_config(evaluation, ["x"], target(max_cores=2, cores=2))

        value = r"THREAD: crate::Thread = crate::Thread \{ stack_size: 4096, priority: 5, core: %s \};"
        self.assertRegex(config("any"), value % "None")
        self.assertRegex(config(1), value % r"Some\(1\)")
        with self.assertRaisesRegex(Error, "config `x.thread.core` is `2`; expected a core of the target, from 0 to 1"):
            config(2)


if __name__ == "__main__":
    unittest.main()
