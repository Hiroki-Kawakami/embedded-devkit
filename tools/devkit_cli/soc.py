# Base of the classes in crates/soc/<soc>/soc.py: how to flash and run an
# application on that soc.
import importlib.util

from . import process
from .error import Error
from .image import Elf, app_image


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
        """Builds crates/soc/<soc>/boot and returns its ELF."""
        dir = self.settings.platform.crates() / "soc" / self.resolved.soc_name / "boot"
        # In the crate's directory, so that the project's .cargo/config.toml does not apply.
        process.run(["cargo", "build", "--release", "--locked"], cwd=dir, env=self.settings.bootloader_env())
        name = f"soc-{self.resolved.soc_name}-boot"
        return self.settings.bootloader_dir / self.settings.triple / "release" / name

    def write_files(self, elf):
        """What has to be in flash to boot `elf`, as (address, file)."""
        files = [
            ("bootloader", self.resolved.bootloader_flash, self.bootloader_image(Elf(self.build_bootloader()))),
            ("app", self.resolved.app_flash, app_image(Elf(elf), self.resolved)),
        ]
        dir = self.settings.image_dir
        dir.mkdir(parents=True, exist_ok=True)
        written = []
        for name, flash, data in files:
            if len(data) > flash.length:
                raise Error(f"the {name} image is {len(data):#x} bytes; it has {flash.length:#x}")
            path = dir / f"{name}.bin"
            path.write_bytes(data)
            written.append((flash.origin, path))
        return written

    def bootloader_image(self, elf):
        """The contents of the bootloader's part of the flash."""
        raise NotImplementedError


def load(settings):
    """The soc class of the target, for `settings`."""
    name = settings.resolved.soc_name
    path = settings.platform.crates() / "soc" / name / "soc.py"
    if not path.is_file():
        raise Error(f"soc `{name}` has no runners ({path} not found)")
    spec = importlib.util.spec_from_file_location(f"devkit_soc_{name}", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.SOC(settings)
