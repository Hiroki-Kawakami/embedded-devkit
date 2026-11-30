# board-pico

Raspberry Pi Pico, with an [RP2040](../../soc/rp2040/README.md), 2 MB of W25Q flash
and a 12 MHz crystal. It sets `flash-type` and `xosc-hz` for these, and the rest
has the defaults of the SoC.

## Console

Logs and panics are sent to UART0 at 115200 baud, 8N1:

| | Pico | Pico as a debugprobe |
|---|---|---|
| target to host | GP0 (TX) | GP5 (RX) |
| host to target | GP1 (RX) | GP4 (TX) |

The grounds have to be connected as well. The UART of a debugprobe is a USB serial
port on the host. Nothing is received on the console yet.

Logging waits until the text has been transmitted, about 87 µs per character. This
also works in interrupt handlers and on panics. If several threads or cores log
at once, their output can be mixed.

The console keeps the UART. Applications get `InUse` for `Uart0`, GP0 and GP1.

## Support

Only the console is set up. Other pins, the LED included, are used through the
SoC's crate, which does not support GPIO outputs yet.
