# board-generic-rp2040

An [RP2040](../../soc/rp2040/README.md) with 2 MB of W25Q flash and a 12 MHz
crystal, as on the Raspberry Pi Pico, and nothing else. It sets `flash-type` and
`xosc-hz` for these, and the rest has the defaults of the SoC. Boards with an
RP2040 [extend](../../../docs/configuration.md#boardtoml) it and use its crate.

| | |
|---|---|
| `init_bootloader` | for the bootloader: starts the console |
| `init_early` | for `entry!`, before the SoC: logs to the bootloader's console |
| `init` | for `entry!`, once the [device](../../core/docs/device.md) thread runs: moves the console to a serial device |

## Console

Logs and panics are sent to UART0 at 115200 baud, 8N1, TX on GP0 and RX on GP1.
The grounds have to be connected as well. Nothing is received on the console yet.

The bootloader starts the UART without owning it, and writes to it by polling, as
the application does until `init`. That takes the UART, once what is in
its FIFO is transmitted, and registers it as a serial device with a buffer of
1 KB, which the UART's interrupt empties on the core that set up the board. A line
of about 70 characters took 94 µs to log, where transmitting it takes about 6 ms.
Threads wait while the buffer is full, and one at a time, so that their lines are
not mixed.

Interrupt handlers and code with interrupts off log, too, but do not wait: while
the buffer is full, they move it to the UART themselves. Their text can come in
the middle of a thread's line.

On a panic or a fault, what is in the buffer comes out first, then the report. If
another core keeps the lock of the buffer, as one stuck in a critical section
does, the buffer is taken without it, once it stops changing. Then a few bytes
can be wrong.

Once the devices start, the console keeps the UART. Applications get `InUse` for
`Uart0`, GP0 and GP1.
