from . import process
from .error import Error


class OpenOcd:
    def __init__(self, tool, config, variables=None):
        """`tool` is the name of the host tool, and `config` OpenOCD's file for
        the chip. `variables` are set before the configuration files read
        them."""
        self.tool = tool
        self.config = config
        self.variables = variables or {}

    def run(self, debugger, *commands):
        """Runs `commands` on the target that `debugger` of the target's `host`
        is connected to, then exits."""
        if debugger is None:
            raise Error("the target has no `host.debugger`")
        args = [process.tool(self.tool)]
        for name, value in self.variables.items():
            args += ["-c", f"set {name} {value}"]
        args += ["-f", f"interface/{debugger.interface}.cfg", "-f", self.config,
                 "-c", f"adapter speed {debugger.speed}"]
        for command in ["init", *commands, "shutdown"]:
            args += ["-c", command]
        process.run(args)
