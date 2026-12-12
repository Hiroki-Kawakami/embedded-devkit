# A project: the nearest devkit.ncl of an app, and which of its targets to use.
from pathlib import Path

from .error import Error
from .index import FILE, Index


class Project:
    def __init__(self, root, index, app):
        self.root = root
        self.index = index
        self.app = app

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
            index = Index.load(candidate / "target" / "devkit", [path])
            app = next(c for c in index.crates.values() if c.file == path)
            if app.layer == "app":
                return Project(candidate, index, app)
        raise Error(f"no {FILE} of an app at or above {dir}")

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
        targets = self.app.targets
        name = name or self.switched() or self.app.default_target
        if name is None:
            if len(targets) != 1:
                raise Error(f"{self.app.file} has several targets and no default_target; name one")
            name = targets[0]
        if name not in targets:
            raise Error(f"no target `{name}` in {self.app.file}; it has {', '.join(targets)}")
        return name
