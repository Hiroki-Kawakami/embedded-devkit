from . import process


class OpenOcd:
    def __init__(self, *configs, speed=None):
        self.configs = configs
        self.speed = speed

    def run(self, *commands):
        """Runs `commands` on the connected target, then exits."""
        args = ["openocd"]
        for config in self.configs:
            args += ["-f", config]
        if self.speed is not None:
            args += ["-c", f"adapter speed {self.speed}"]
        for command in ["init", *commands, "shutdown"]:
            args += ["-c", command]
        process.run(args)
