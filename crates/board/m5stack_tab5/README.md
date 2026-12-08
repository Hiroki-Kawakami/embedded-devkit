# board-m5stack-tab5

M5Stack Tab5, with an [ESP32-P4](../../soc/esp32p4/README.md) of revision 1.x,
16 MB of flash, 32 MB of PSRAM in the SoC's package and a 40 MHz crystal. It sets
`psram-type` to `ap-hex` for the PSRAM. Its USB-C port is the SoC's USB
Serial/JTAG controller.

## Settings

| `config` | values | default | |
|---|---|---|---|
| `console` | `usb` | `usb` | where logs and panics go |

## Console

The serial port of the USB Serial/JTAG controller. While the host does not read,
output is dropped after 50 ms, and until it reads again.

The text goes into a buffer of 1 KB, which the interrupt empties. Threads wait
while it is full, one at a time, so that their lines are not mixed. Interrupt
handlers and code with interrupts off do not wait: while the buffer is full, they
move it to the FIFO themselves. On a panic or a fault, what is in the buffer comes
out first, then the report.

The console keeps the port. Applications get `InUse` for its interrupt.

## Pins

| | |
|---|---|
| GPIO31, GPIO32 | SDA and SCL of the I2C bus of the IO expanders (0x43 and 0x44), the touch controller and other devices |
| GPIO23 | the interrupt of the touch controller |
| GPIO24, GPIO25 | USB |

## Devices

`init` registers no devices.
