from . import process, usb
from .error import Error

# What the names of the USB devices contain that an interface can be.
USB_NAMES = {"cmsis-dap": "CMSIS-DAP"}


def find_debugger(interface, serial):
    """The serial number of the debugger with `serial`, or of the only one that
    is connected. None if it has none, or this cannot tell which there are."""
    if interface not in USB_NAMES:
        return serial
    device = usb.choose(serial, lambda d: any(USB_NAMES[interface] in name for name in d.names),
                        f"{interface} debugger", "--debugger")
    if device is None:
        raise Error(f"there is no debugger with the serial number {serial}")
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
        args = [process.tool(self.tool)]
        for name, value in self.variables.items():
            args += ["-c", f"set {name} {value}"]
        args += ["-f", f"interface/{debugger.interface}.cfg"]
        if debugger.serial:
            args += ["-c", f"adapter serial {debugger.serial}"]
        args += ["-f", self.config, "-c", f"adapter speed {debugger.speed}"]
        for command in ["init", *commands, "shutdown"]:
            args += ["-c", command]
        process.run(args)
