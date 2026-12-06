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

The text goes into a buffer of 1 KB, which the UART's interrupt empties on the
core that set up the board. A line of about 70 characters took 94 µs to log, where
transmitting it takes about 6 ms. Threads wait while the buffer is full, and one
at a time, so that their lines are not mixed.

Interrupt handlers and code with interrupts off log, too, but do not wait: while
the buffer is full, they move it to the UART themselves. Their text can come in
the middle of a thread's line.

On a panic or a fault, what is in the buffer comes out first, then the report. If
another core keeps the lock of the buffer, as one stuck in a critical section
does, the buffer is taken without it, once it stops changing. Then a few bytes
can be wrong.

The console keeps the UART. Applications get `InUse` for `Uart0`, GP0 and GP1.

## Devices

`init` starts the [device](../../core/docs/device.md) thread and registers the LED
on GP25 as a `led` device. Applications get `InUse` for GP25. Other pins are
used through the SoC's crate.
