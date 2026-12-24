# Base of the classes in crates/soc/<soc>/soc.py: how to make the images of an
# application for that soc, and to flash and run it.
import importlib.util
import shutil
from dataclasses import dataclass

from . import partitions
from .error import Error
from .image import Elf, app_image


@dataclass(frozen=True)
class Content:
    """Data to store at `offset` in the flash."""
    name: str
    offset: int
    data: bytes


def runner(name, default=False, takes_args=False):
    """Marks the method that runs an application ELF as `devkit run --runner <name>`.
    With `takes_args`, it finds what followed `--` in `self.args`."""
    def mark(method):
        method.runner = name
        method.default = default
        method.takes_args = takes_args
        return method
    return mark


def flasher(name):
    """Marks the method that writes an application ELF to flash, without
    starting it, as `devkit flash --runner <name>`."""
    def mark(method):
        method.flasher = name
        return method
    return mark


class Soc:
    """`build` sets `contents`, everything to store in the flash, and
    `bootloader`, the path of its ELF."""

    def __init__(self, target, profile):
        self.target = target
        self.resolved = target.resolved
        self.image_dir = target.image_dir / profile
        self.contents = []
        self.bootloader = None
        self.args = []

    @property
    def boot_mode(self):
        return self.resolved.boot_mode

    @classmethod
    def methods(cls, kind):
        """The methods marked with `kind` ("runner" or "flasher"), by name."""
        marked = (getattr(cls, attr) for attr in dir(cls))
        return {getattr(m, kind): m for m in marked if hasattr(m, kind)}

    @classmethod
    def runner_name(cls, name):
        """`name`, checked, or the default runner."""
        runners = cls.methods("runner")
        if name is None:
            name = next((n for n, m in runners.items() if m.default), None)
        if name not in runners:
            raise Error(f"no runner `{name}`; expected one of {', '.join(sorted(runners))}")
        return name

    def execute(self, kind, name, elf, args):
        methods = self.methods(kind)
        if name not in methods:
            raise Error(f"runner `{name}` cannot write to flash")
        if args and not getattr(methods[name], "takes_args", False):
            raise Error(f"runner `{name}` takes no arguments")
        self.args = args
        methods[name](self, elf)

    def build(self, elf):
        """Makes what `devkit build` leaves besides the application ELF:
        builds the bootloader, and writes `contents` to `image_dir`."""
        r = self.resolved
        self.bootloader = self.target.build_bootloader()
        bootloader = self.bootloader_image(Elf(self.bootloader))
        room = r.partition_table.origin - r.bootloader_flash.origin
        if len(bootloader) > room:
            raise Error(f"the bootloader image is {len(bootloader):#x} bytes; it has {room:#x}")
        flash = r.memory["flash"]
        self.contents = [
            Content("bootloader", r.bootloader_flash.origin - flash.origin, bootloader),
            Content("app", r.app_flash.origin - flash.origin, app_image(Elf(elf), r)),
            *self.data_contents(),
        ]
        # Without files of partitions that the target no longer has.
        if self.image_dir.exists():
            shutil.rmtree(self.image_dir)
        for content in self.contents:
            path = self.file(content)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.data)
        self.write_release(self.image_dir)
        print(f"    images in {self.image_dir}", flush=True)

    def data_contents(self):
        """What the application may read from the flash: the partition table and
        the images of data partitions."""
        r = self.resolved
        return [
            Content("partitions", r.partition_table.origin - r.memory["flash"].origin, partitions.table(r.partitions)),
            *(Content(f"data/{p.name}", p.offset, partitions.image(p)) for p in r.partitions if p.image),
        ]

    def file(self, content):
        """The file that `build` writes `content` to."""
        return self.image_dir / f"{content.name}.bin"

    def write_release(self, dir):
        """Writes to `dir` all of `contents` as one file, in a format that the
        tools for the soc write to a flash."""
        raise NotImplementedError

    def bootloader_image(self, elf):
        """The contents of the bootloader's part of the flash."""
        raise NotImplementedError


def load_file(path, name):
    """The Python module at `path`, for host code that SoCs share."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load(target, profile):
    """The soc class of `target`, from soc.py in the directory of its soc's
    crate."""
    name = target.resolved.soc_name
    path = target.project.index.get(f"soc_{name}").dir / "soc.py"
    if not path.is_file():
        raise Error(f"soc `{name}` has no images or runners ({path} not found)")
    return load_file(path, f"devkit_soc_{name}").SOC(target, profile)
