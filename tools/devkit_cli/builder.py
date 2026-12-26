# What the `<type>_image` functions of host.py files ask of the build of a target,
# and get from it. See docs/partitions.md.
from .error import Error
from .image import Elf


class Outputs:
    """What the builders of a target share: what was asked for, and once it is
    built, what was made."""

    def __init__(self, programs):
        # For which partition each was asked for, or None.
        self.asked = dict.fromkeys(programs)
        # Whether the resources of the crates go to a partition. They are in the
        # programs otherwise.
        self.resources_apart = False
        self.elfs = {}
        self.resources = None


class ProgramOutput:
    def __init__(self, outputs, name):
        self.outputs = outputs
        self.name = name

    def read(self):
        """The `Elf`, which only `make` can read."""
        if self.name not in self.outputs.elfs:
            raise Error(f"program `{self.name}` is not built yet; read it in `make` of the Image")
        return Elf(self.outputs.elfs[self.name])


class Builder:
    """For one partition, or one program of layout.flash."""

    def __init__(self, where, outputs):
        self.where = where
        self.outputs = outputs
        # The programs in it, and the offset of each.
        self.programs = {}

    def program(self, name, offset=0):
        """Has the program `name` stored here. What of it runs in place is linked
        to `offset` and after."""
        asked = self.outputs.asked
        if name not in asked:
            raise Error(f"{self.where}: there is no program `{name}`")
        if asked[name] is not None:
            raise Error(f"{self.where}: program `{name}` is already in {asked[name]}")
        asked[name] = self.where
        self.programs[name] = offset
        return ProgramOutput(self.outputs, name)

    def resources(self):
        """Has the resources of the crates made for a partition. Returns a `make`,
        which returns them, or None if there are none."""
        if self.outputs.resources_apart:
            raise Error(f"{self.where}: another partition has the resources already")
        self.outputs.resources_apart = True
        return lambda place: self.outputs.resources
