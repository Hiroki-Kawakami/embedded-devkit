from . import process, usb
from .error import Error

# What the names of the USB devices contain that an interface can be.
USB_NAMES = {"cmsis-dap": "CMSIS-DAP"}

PAUSED = "devkit: paused"
# Waits for a line, and leaves the target as it is if there is none.
PAUSE = (f"echo {{{PAUSED}}}", "if {[stdin gets line] < 0} {shutdown error}")


def is_debugger(device, interfaces=tuple(USB_NAMES)):
    return any(USB_NAMES[interface] in name for interface in interfaces for name in device.names)


def find_debugger(interface, name):
    """The serial number of the debugger that `name`, that number or the path of
    a port it has, stands for, or of the only one that is connected. None if it
    has none, or this cannot tell which there are."""
    if interface not in USB_NAMES:
        return name
    device = usb.choose(name, lambda d: is_debugger(d, [interface]), f"{interface} debugger", "--debugger")
    if device is None:
        raise Error(f"there is no debugger with the serial number {name}")
    return device.serial or None


class OpenOcd:
    def __init__(self, tool, config, variables=None):
        """`tool` is the name of the host tool, and `config` OpenOCD's file for
        the chip. `variables` are set before the configuration files read
        them."""
        self.tool = tool
        self.config = config
        self.variables = variables or {}

    def run(self, debugger, *commands):
        """Runs `commands` on the target that `debugger` is connected to, then
        exits."""
        process.run(self.command(debugger, *commands))

    def paused(self, debugger, first, then):
        """For `with`: runs the commands `first` before it, and `then` after it,
        unless there was an error."""
        return process.paused(self.command(debugger, *first, *PAUSE, *then), PAUSED)

    def command(self, debugger, *commands):
        args = [process.tool(self.tool)]
        for name, value in self.variables.items():
            args += ["-c", f"set {name} {value}"]
        args += ["-f", f"interface/{debugger.interface}.cfg"]
        if debugger.serial:
            args += ["-c", f"adapter serial {debugger.serial}"]
        args += ["-f", self.config, "-c", f"adapter speed {debugger.speed}"]
        for command in ["init", *commands, "shutdown"]:
            args += ["-c", command]
        return args
