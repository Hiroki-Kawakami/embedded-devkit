# Whether what was made from files is still what they would make: a fingerprint
# of all that went into it, to keep next to it.
import hashlib
import json
import os
import threading
from pathlib import Path


class Hashes:
    """Hashes of files, by their size and time of change. Kept in the file
    `path`, if given."""

    def __init__(self, path=None):
        self.path = path
        try:
            self.known = json.loads(path.read_text()) if path else {}
        except (OSError, ValueError):
            self.known = {}
        self.lock = threading.Lock()

    def get(self, path):
        """None if the file cannot be read."""
        try:
            st = os.stat(path)
            key = f"{st.st_mtime_ns}:{st.st_size}"
            with self.lock:
                entry = self.known.get(str(path))
            if entry and entry[0] == key:
                return entry[1]
            digest = hashlib.sha256(Path(path).read_bytes()).hexdigest()
        except OSError:
            return None
        with self.lock:
            self.known[str(path)] = [key, digest]
        return digest

    def save(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self.path.write_text(json.dumps(self.known))


def fingerprint(words, files, variables, hashes):
    """Of `words`, the contents of `files` and the values of the environment
    `variables`. None if a file is missing."""
    h = hashlib.sha256("\0".join(words).encode())
    for name in variables:
        h.update(f"\n{name}\0{os.environ.get(name)!r}".encode())
    for path in files:
        digest = hashes.get(path)
        if digest is None:
            return None
        h.update(f"\n{path}\0{digest}".encode())
    return h.hexdigest()


def changed_since(files, start):
    """Whether one of `files` may have changed since `start`, a time in ns."""
    def changed(path):
        try:
            # Unlike the time of modification, it is also that of a file that
            # was moved or copied here.
            return os.stat(path).st_ctime_ns >= start
        except OSError:
            return True
    return any(changed(path) for path in files)
