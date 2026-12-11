from . import process


class OpenOcd:
    def __init__(self, tool, *configs, speed=None):
        """`tool` is the name of the host tool."""
        self.tool = tool
        self.configs = configs
        self.speed = speed

    def run(self, *commands):
        """Runs `commands` on the connected target, then exits."""
        args = [process.tool(self.tool)]
        for config in self.configs:
            args += ["-f", config]
        if self.speed is not None:
            args += ["-c", f"adapter speed {self.speed}"]
        for command in ["init", *commands, "shutdown"]:
            args += ["-c", command]
        process.run(args)
