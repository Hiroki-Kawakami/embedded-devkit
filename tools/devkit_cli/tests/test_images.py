# The files that `devkit build` makes for the flash, of small contents.
# Run with `PYTHONPATH=tools python3 tools/devkit_cli/tests/test_images.py`.
import struct
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from devkit_cli import host
from devkit_cli.error import Error
from devkit_cli.host import Content, Host, espressif, rp2
from devkit_cli.target import Layout, Memory, Program


def write_release(build):
    (build.dir / "all").write_bytes(b"".join(c.data for c in build.contents))


EXAMPLE = Host([SimpleNamespace(bootloader_image=lambda resolved, elf: b"boot", write_release=write_release)])


class Build(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dir = Path(temporary.name)
        self.data = [Content("partitions", 0x3000, b"table"), Content("data/files", 0x8000, b"files")]
        for name, value in {"Elf": str, "app_image": lambda elf, resolved: b"app",
                            "data_contents": lambda resolved: tuple(self.data)}.items():
            patch = mock.patch.object(host, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def build(self, profile="release", room=0x3000, name="bootloader"):
        programs = {n: Program(n, n) for n in (name, "app")}
        layout = Layout({name: Memory("flash", 0x1000, room), "app": Memory("flash", 0x5000, 0x1000)}, {})
        resolved = SimpleNamespace(programs=programs, layout=layout,
                                   memory={"flash": Memory("flash", 0x1000, 0x10000)})
        with mock.patch("builtins.print"):
            return EXAMPLE.make_images(resolved, {n: f"{n}.elf" for n in programs}, self.dir / profile, self.dir)

    def files(self, profile="release"):
        dir = self.dir / profile
        return {str(p.relative_to(dir)): p.read_bytes() for p in dir.rglob("*") if p.is_file()}

    def test_everything_in_the_flash_is_a_file(self):
        made = self.build()
        self.assertEqual([c.offset for c in made.contents], [0, 0x4000, 0x3000, 0x8000])
        self.assertEqual(made.data, tuple(self.data))
        self.assertEqual(self.files(), {"bootloader.bin": b"boot", "app.bin": b"app", "partitions.bin": b"table",
                                        "data/files.bin": b"files", "all": b"bootapptablefiles"})

    def test_files_of_former_partitions_go(self):
        self.build()
        self.data.pop()
        self.build()
        self.assertNotIn("data/files.bin", self.files())

    def test_profiles_are_apart(self):
        self.build("debug")
        self.data.pop()
        self.build()
        self.assertIn("data/files.bin", self.files("debug"))

    def test_the_bootloader_has_to_fit(self):
        with self.assertRaisesRegex(Error, "the bootloader image is 0x4 bytes; it has 0x3"):
            self.build(room=3)

    def test_each_program_needs_a_function_for_its_image(self):
        with self.assertRaisesRegex(Error, "program `radio`: no host.py of the target has `radio_image`"):
            self.build(name="radio")


class Release(unittest.TestCase):
    def test_esp_fills_gaps_as_erased(self):
        with tempfile.TemporaryDirectory() as dir:
            contents = [Content("app", 6, b"app"), Content("bootloader", 2, b"bo")]
            espressif.write_release(SimpleNamespace(contents=contents, dir=Path(dir)))
            self.assertEqual((Path(dir) / "flash.bin").read_bytes(), b"\xff\xffbo\xff\xffapp")

    def test_uf2_has_whole_sectors_and_leaves_others(self):
        contents = [Content("app", 0x4000, bytes(0x1001)), Content("bootloader", 0, b"boot"),
                    Content("partitions", 0x100, b"table")]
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
        contents = [Content("bootloader", 0, bytes(0x1001)), Content("app", 0xa000, b"app"),
                    Content("partitions", 0x3000, b"table")]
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
