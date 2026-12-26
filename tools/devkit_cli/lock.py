# Keeps processes from writing the same files at once.
import contextlib
import fcntl

from . import terminal


@contextlib.contextmanager
def held(path, what=None):
    """Holds the lock file `path`, once nobody else does. Says that it waits for
    `what`, if given. Not even the same process can hold it twice."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w") as file:
        try:
            fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            if what:
                terminal.say("Waiting", f"for {what}", "yellow")
            fcntl.flock(file, fcntl.LOCK_EX)
        yield
