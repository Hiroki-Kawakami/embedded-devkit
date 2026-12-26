class Error(Exception):
    """`failed`, if given, is the end of the message, and names what failed."""

    def __init__(self, message, failed=""):
        super().__init__(message + failed)
        self.failed = failed


def check_keys(where, table, allowed, required=frozenset()):
    unknown = sorted(set(table) - set(allowed))
    if unknown:
        raise Error(f"{where}: unknown key `{unknown[0]}`")
    missing = sorted(set(required) - set(table))
    if missing:
        raise Error(f"{where}: missing key `{missing[0]}`")
