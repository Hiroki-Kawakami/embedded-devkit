from . import process


class OpenOcd:
    def __init__(self, tool, *configs, speed=None, variables=None):
        """`tool` is the name of the host tool. `variables` are set before the
        configuration files read them."""
        self.tool = tool
        self.configs = configs
        self.speed = speed
        self.variables = variables or {}

    def run(self, *commands):
        """Runs `commands` on the connected target, then exits."""
        args = [process.tool(self.tool)]
        for name, value in self.variables.items():
            args += ["-c", f"set {name} {value}"]
        for config in self.configs:
            args += ["-f", config]
        if self.speed is not None:
            args += ["-c", f"adapter speed {self.speed}"]
        for command in ["init", *commands, "shutdown"]:
            args += ["-c", command]
        process.run(args)
