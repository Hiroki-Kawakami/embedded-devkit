# Base of the classes in crates/soc/<soc>/soc.py: how to flash and run an
# application on that soc.
import importlib.util
from dataclasses import dataclass

from . import partitions, process
from .error import Error
from .image import Elf, app_image


@dataclass(frozen=True)
class Content:
    """Data to store at `offset` in the flash."""
    name: str
    offset: int
    data: bytes


def runner(name, default=False):
    """Marks the method that runs an application ELF as `devkit run --runner <name>`."""
    def mark(method):
        method.runner = name
        method.default = default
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
    # The directory in crates/soc whose boot/ has the bootloader, if not the SoC's own.
    BOOTLOADER = None

    def __init__(self, settings):
        self.settings = settings
        self.resolved = settings.resolved

    @property
    def boot_mode(self):
        return self.resolved.config["boot-mode"]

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

    def execute(self, kind, name, elf):
        methods = self.methods(kind)
        if name not in methods:
            raise Error(f"runner `{name}` cannot write to flash")
        methods[name](self, elf)

    def build_bootloader(self):
        """Builds crates/soc/<BOOTLOADER or soc>/boot and returns its ELF."""
        crate = self.BOOTLOADER or self.resolved.soc_name
        dir = self.settings.platform.crates() / "soc" / crate / "boot"
        # In the crate's directory, so that the project's .cargo/config.toml does not apply.
        process.run(["cargo", "build", "--release", "--locked"], cwd=dir, env=self.settings.bootloader_env())
        name = f"soc-{crate}-boot"
        return self.settings.bootloader_dir / self.settings.triple / "release" / name

    def contents(self, elf):
        """Everything to store in the flash to boot `elf`."""
        r = self.resolved
        bootloader = self.bootloader_image(Elf(self.build_bootloader()))
        room = r.partition_table.origin - r.bootloader_flash.origin
        if len(bootloader) > room:
            raise Error(f"the bootloader image is {len(bootloader):#x} bytes; it has {room:#x}")
        flash = r.memory["flash"]
        return [
            Content("bootloader", r.bootloader_flash.origin - flash.origin, bootloader),
            Content("app", r.app_flash.origin - flash.origin, app_image(Elf(elf), r)),
            *self.data_contents(),
        ]

    def data_contents(self):
        """What the application may read from the flash: the partition table and
        the images of data partitions."""
        r = self.resolved
        return [
            Content("partitions", r.partition_table.origin - r.memory["flash"].origin, partitions.table(r.partitions)),
            *(Content(f"data/{p.name}", p.offset, partitions.image(p)) for p in r.partitions if p.image),
        ]

    def write_files(self, contents):
        """Writes `contents` to files, and returns the offset in the flash and
        the file of each."""
        dir = self.settings.image_dir
        written = []
        for content in contents:
            path = dir / f"{content.name}.bin"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.data)
            written.append((content.offset, path))
        return written

    def bootloader_image(self, elf):
        """The contents of the bootloader's part of the flash."""
        raise NotImplementedError


def load_file(path, name):
    """The Python module at `path`, for host code that SoCs share."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load(settings):
    """The soc class of the target, for `settings`."""
    name = settings.resolved.soc_name
    path = settings.platform.crates() / "soc" / name / "soc.py"
    if not path.is_file():
        raise Error(f"soc `{name}` has no runners ({path} not found)")
    return load_file(path, f"devkit_soc_{name}").SOC(settings)
