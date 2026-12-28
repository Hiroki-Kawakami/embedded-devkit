# The files that `devkit build` makes for the flash, of small contents, and what
# runners do with them.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_images.py`.
import struct
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from devkit_cli import builder
from devkit_cli.builder import Builder, Outputs
from devkit_cli.error import Error
from devkit_cli.host import Content, Host, Image, Scope, espressif, rp2
from devkit_cli.host.loading import loaded, not_loaded
from devkit_cli.partitions import Partition
from devkit_cli.target import Layout, Memory


def write_release(build):
    (build.dir / "all").write_bytes(b"".join(c.data for c in build.contents))


def of_program(**fields):
    """An image of the name of its ELF, and of where it goes."""
    def function(scope, builder, partition):
        elf = builder.program(partition["program"])
        return Image(make=lambda place: f"{elf.read()}@{place.origin:x};".encode(), **fields)
    return function


def content(name, offset, data, programs=()):
    return Content(name, offset, data, 0x1000, programs)


class Build(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)
        (self.dir / "files.bin").write_bytes(b"files")
        patch = mock.patch.object(builder, "Elf", str)
        patch.start()
        self.addCleanup(patch.stop)

    def build(self, *partitions, profile="release", room=0x3000, resources=None):
        """With the bootloader and `partitions` besides the application."""
        example = Host([SimpleNamespace(bootloader_image=of_program(), app_image=of_program(kind=0),
                                        core_image=of_program(kind=0x80), write_release=write_release)])

        programs = {n: n for n in ("bootloader", "app", "radio")}
        outputs = Outputs(programs)

        def described(describe, entry):
            where = f"partition `{entry['name']}`"
            own = Builder(where, outputs)
            return describe(Scope(where, None, self.dir, self.dir / "project"), own, entry), own.programs

        boot = described(example.describe, {"name": "bootloader", "type": "bootloader", "program": "bootloader"})
        entries = [{"name": "app", "type": "app", "program": "app"}, *partitions]
        placed = [Partition(p["name"], p["type"], 0x4000 + 0x1000 * i, 0x1000,
                            *described(example.describe_partition, p)) for i, p in enumerate(entries)]
        outputs.elfs, outputs.resources = programs, resources
        resolved = SimpleNamespace(
            layout=Layout({"bootloader": Memory("flash", 0x1000, room),
                           "partition_table": Memory("flash", 0x4000, 0x1000)}, {}, {"bootloader": "bootloader"}),
            memory={"flash": Memory("flash", 0x1000, 0x10000)}, partitions=placed,
            images={"bootloader": boot}, app="app")
        self.example, self.resolved = example, resolved
        (self.dir / "work" / profile).mkdir(parents=True, exist_ok=True)
        return example.make_images(resolved, programs, self.dir / profile, self.dir / "work")

    def files(self, profile="release"):
        dir = self.dir / profile
        return {str(p.relative_to(dir)): p.read_bytes() for p in dir.rglob("*")
                if p.is_file() and p.name != "partitions.bin"}

    FILES = {"name": "files", "type": "data", "image": "files.bin"}

    def test_everything_in_the_flash_is_a_file(self):
        made = self.build(self.FILES, {"name": "empty", "type": "nvs"},
                          {"name": "radio", "type": "core", "program": "radio"})
        self.assertEqual([(c.name, c.offset, c.room, c.programs) for c in made.contents], [
            ("bootloader", 0, 0x3000, ("bootloader",)), ("partitions", 0x3000, 0x1000, ()),
            ("app", 0x4000, 0x1000, ("app",)), ("data/files", 0x5000, 0x1000, ()),
            ("radio", 0x7000, 0x1000, ("radio",))])
        table = (self.dir / "release" / "partitions.bin").read_bytes()
        self.assertEqual([table[16 + 32 * i + 24] for i in range(4)], [0, 1, 2, 0x80])
        self.assertEqual(self.files(), {
            "bootloader.bin": b"bootloader@1000;", "app.bin": b"app@5000;", "data/files.bin": b"files",
            "radio.bin": b"radio@8000;", "all": b"bootloader@1000;" + table + b"app@5000;filesradio@8000;"})

    def test_resources_go_to_the_partition_for_them(self):
        assets = {"name": "assets", "type": "resources"}
        self.build(assets, resources=b"made")
        self.assertEqual(self.files()["data/assets.bin"], b"made")
        self.build(assets)
        self.assertNotIn("data/assets.bin", self.files())
        with self.assertRaisesRegex(Error, "partition `assets`: the image is 0x1001 bytes; it has 0x1000"):
            self.build(assets, resources=bytes(0x1001))

    def test_files_of_former_partitions_go(self):
        self.build(self.FILES)
        self.build()
        self.assertNotIn("data/files.bin", self.files())

    def test_the_last_build_is_what_was_made(self):
        made = self.build(self.FILES)
        last = self.example.last_build(self.resolved, self.dir / "release", self.dir / "work")
        self.assertEqual(last.contents, made.contents)
        self.assertEqual(last.programs, {name: Path(path) for name, path in made.programs.items()})
        with self.assertRaisesRegex(Error, "there is no build of the target"):
            self.example.last_build(self.resolved, self.dir / "debug", self.dir / "work")

    def test_profiles_are_apart(self):
        self.build(self.FILES, profile="debug")
        self.build()
        self.assertIn("data/files.bin", self.files("debug"))

    def test_what_cannot_be_made(self):
        for partition, error in [
            ({"name": "bootloader", "type": "core", "program": "radio"}, "the image of something else has the name"),
            ({**self.FILES, "image": "none.bin"}, "partition `files`: .*No such file.*none.bin"),
            ({**self.FILES, "image": 1}, "partition `files`: `1` is not a path"),
            ({**self.FILES, "image": "$main/a.bin"}, "partition `files`: path `.main/a.bin`: only `.project/` can"),
            ({**self.FILES, "file": "x"}, "partition `files`: unknown key `file`"),
            ({"name": "a", "type": "resources", "image": "x"}, "partition `a`: unknown key `image`"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                self.build(partition)
        with self.assertRaisesRegex(Error, "program `bootloader`: the image is 0x10 bytes; it has 0x3"):
            self.build(room=3)


class Types(unittest.TestCase):
    """What the functions of host.py say about their images."""

    def describe(self, function, type="own"):
        """With the functions of the CLI only, if `function` is None."""
        example = Host([SimpleNamespace(**{f"{type}_image": function})] if function else [])
        own = Builder("partition `p`", Outputs(["app", "x"]))
        image = example.describe_partition(Scope("partition `p`", None, Path("/set"), Path("/project")), own,
                                           {"name": "p", "type": type})
        return image, own.programs

    def test_paths(self):
        scope = Scope("partition `p`", None, Path("/set"), Path("/project"))
        self.assertEqual([str(scope.path(p)) for p in ("a.bin", "$project/b.bin", "/c.bin")],
                         ["/set/a.bin", "/project/b.bin", "/c.bin"])

    def test_the_cli_has_some_that_others_replace(self):
        def other(scope, builder, partition):
            builder.program("x", offset=4)
            return Image(kind=0)

        self.assertEqual(self.describe(None, "app")[1], {"app": 0x100})
        self.assertEqual(self.describe(other, "app")[1], {"x": 4})

    def test_what_they_cannot_be(self):
        for function, type, error in [
            (lambda s, b, p: Image(kind=0x7f), "own", "`p`: type `own` has the kind `127`; expected one from 0x80"),
            (lambda s, b, p: Image(), "own", "has the kind `None`"),
            (lambda s, b, p: Image(kind=0x100), "own", "to 0xff"),
            (lambda s, b, p: b"", "own", "`own_image` did not return an Image"),
            (lambda s, b, p: b.program("y"), "own", "partition `p`: there is no program `y`"),
            (lambda s, b, p: b.program("x").read(), "own", "program `x` is not built yet"),
            (None, "Own", "type `Own`; expected lowercase words"),
            (None, "x", "type `x`: no host.py of the target or the project has `x_image`"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                self.describe(function, type)

    def test_the_resources_go_to_one_partition(self):
        outputs = Outputs([])
        self.assertFalse(outputs.resources_apart)
        make = Builder("partition `a`", outputs).resources()
        self.assertTrue(outputs.resources_apart)
        outputs.resources = b"made"
        self.assertEqual(make(None), b"made")
        with self.assertRaisesRegex(Error, "partition `b`: another partition has the resources already"):
            Builder("partition `b`", outputs).resources()


class Loading(unittest.TestCase):
    def build(self, load=("bootloader", "app"), xip=False, **boot):
        contents = [content("bootloader", 0, b"", ("bootloader",)), content("partitions", 0x1000, b""),
                    content("app", 0x2000, b"", ("app",)), content("radio", 0x3000, b"", ("radio",)),
                    content("both", 0x4000, b"", ("app", "radio"))]
        return SimpleNamespace(boot_mode="ram", boot={"load": list(load), **boot}, contents=contents,
                               programs=dict.fromkeys(("bootloader", "app", "radio")),
                               resolved=SimpleNamespace(app="app", code=Memory("m", 0, 1, xip)))

    def test_what_is_not_loaded_is_stored(self):
        for load, stored in [(("bootloader", "app"), ["partitions", "radio", "both"]),
                             (("bootloader", "app", "radio"), ["partitions"])]:
            build = self.build(load)
            self.assertEqual(loaded(build), list(load))
            self.assertEqual([c.name for c in not_loaded(build, loaded(build))], stored)

    def test_without_load_nothing_is(self):
        build = self.build()
        build.boot = {}
        self.assertEqual(loaded(build), [])

    def test_what_cannot_be_loaded(self):
        for arguments, error in [
            ({"load": ["bootloader"]}, "boot mode `ram`: load needs `app`"),
            ({"load": ["app"]}, "load needs `bootloader`"),
            ({"load": ["bootloader", "app", "x"]}, "there is no program `x`"),
            ({"xip": True}, "cannot have its code in `m`"),
            ({"other": 1}, "unknown key `other`"),
        ]:
            with self.subTest(error), self.assertRaisesRegex(Error, error):
                loaded(self.build(**arguments))


class Release(unittest.TestCase):
    def test_esp_fills_gaps_as_erased(self):
        with tempfile.TemporaryDirectory() as dir:
            contents = [content("app", 6, b"app"), content("bootloader", 2, b"bo")]
            espressif.write_release(SimpleNamespace(contents=contents, dir=Path(dir)))
            self.assertEqual((Path(dir) / "flash.bin").read_bytes(), b"\xff\xffbo\xff\xffapp")

    def test_uf2_has_whole_sectors_and_leaves_others(self):
        contents = [content("app", 0x4000, bytes(0x1001)), content("bootloader", 0, b"boot"),
                    content("partitions", 0x100, b"table")]
        file = rp2.uf2(contents, 0x10000000, 0x1234)
        blocks = [struct.unpack("<8I476sI", file[i:i + 512]) for i in range(0, len(file), 512)]
        self.assertEqual([b[3] for b in blocks],
                         [0x10000000 + s + p for s in (0, 0x4000, 0x5000) for p in range(0, 0x1000, 0x100)])
        for i, block in enumerate(blocks):
            self.assertEqual(block[:3] + block[4:8] + block[9:],
                             (0x0a324655, 0x9e5d5157, 0x2000, 256, i, 48, 0x1234, 0x0ab16f30))
        self.assertEqual(blocks[0][8], b"boot".ljust(256, b"\xff").ljust(476, b"\0"))
        self.assertEqual(blocks[1][8][:6], b"table\xff")
        self.assertEqual(blocks[32][8][:2], b"\0\xff")

    def test_swd_erases_only_the_sectors_it_writes(self):
        contents = [content("bootloader", 0, bytes(0x1001)), content("app", 0xa000, b"app"),
                    content("partitions", 0x3000, b"table")]
        with tempfile.TemporaryDirectory() as dir:
            build = SimpleNamespace(dir=Path(dir), resolved=SimpleNamespace(
                memory={"flash": SimpleNamespace(origin=0x10000000)}))
            commands = rp2.swd_write(build, contents)
            self.assertEqual([c for c in commands if "erase" in c],
                             [f"flash erase_address {0x10000000 + at:#x} {size:#x}"
                              for at, size in [(0, 0x2000), (0x3000, 0x1000), (0xa000, 0x1000)]])
            self.assertEqual({p.name: p.read_bytes() for p in (Path(dir) / "swd").iterdir()}, {
                "flash-0x0.bin": bytes(0x1001).ljust(0x2000, b"\xff"),
                "flash-0x3000.bin": b"table".ljust(0x1000, b"\xff"),
                "flash-0xa000.bin": b"app".ljust(0x1000, b"\xff"),
            })


if __name__ == "__main__":
    unittest.main()
