# A project: the nearest devkit.ncl that has targets, and which of them to use.
from pathlib import Path

from .error import Error
from .index import FILE, PROJECT, Index, describe, is_project


class NoProject(Error):
    pass


class Project:
    def __init__(self, root, index, definition):
        self.root = root
        self.index = index
        # What its devkit.ncl describes.
        self.definition = definition

    @property
    def work(self):
        """The CLI's own files: builds, generated files and caches."""
        return self.root / "target" / "devkit"

    @staticmethod
    def find(dir):
        dir = Path(dir).resolve()
        for candidate in [dir, *dir.parents]:
            path = candidate / FILE
            if not path.is_file():
                continue
            work = candidate / "target" / "devkit"
            data = describe([path], work / "project.json")[str(path)]
            if is_project(data):
                index = Index.load(work, path, data["external_crates"])
                return Project(candidate, index, index.get(data["name"] or PROJECT))
        raise NoProject(f"no {FILE} of a project, which has `targets`, at or above {dir}")

    def switched(self):
        try:
            return (self.work / "switched").read_text().strip() or None
        except OSError:
            return None

    def switch(self, name):
        self.work.mkdir(parents=True, exist_ok=True)
        (self.work / "switched").write_text(name + "\n")

    def target(self, name=None):
        """`name`, else the switched target, else the default one, else the
        only one."""
        targets, file = self.definition.targets, self.definition.file
        if not targets:
            raise Error(f"{file} has no targets")
        name = name or self.switched() or self.definition.default_target
        if name is None:
            if len(targets) != 1:
                raise Error(f"{file} has several targets and no default_target; name one")
            name = targets[0]
        if name not in targets:
            raise Error(f"no target `{name}` in {file}; it has {', '.join(targets)}")
        return name
