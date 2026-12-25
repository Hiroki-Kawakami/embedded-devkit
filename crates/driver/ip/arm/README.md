# driver_arm

Peripherals that Arm designs and SoC vendors license: their registers and how to
control them. The SoC's crate gives them addresses, clocks, pins and interrupts,
and owns them; see [the shared IPs](../../../../docs/architecture.md#shared-ips).

| | |
|---|---|
| `pl011` | the PrimeCell UART, by polling or with buffers |

## Layout

Each peripheral is a module with its registers in `regs.rs`, written by hand
from the SVD of the first SoC that uses it, and only those that the driver uses;
the header of the file names it. Nothing else here names a SoC.

## PL011

`Uart` sets up 8N1 with FIFOs of 32 bytes. `divider` gives the integer and
fractional divisors for a baud rate from the clock that the SoC gives it, and
`rescale` keeps the baud rate when that clock changes.

`buffered` splits it into halves with buffers, for different threads or futures.
The SoC registers the interrupt in the function that it passes, and returns what
the halves keep until both are dropped. Those are dropped first, so the
interrupt has stopped before the buffers go.

| `UartTx` | `UartRx` | |
|---|---|---|
| `try_write` | `try_read` | do what they can, and return how much |
| `write` | `read`, `read_timeout` | block the thread |
| `write_async` | `read_async` | for futures |
| `flush`, `flush_async` | | wait until everything is transmitted |
| `write_polled` | | from any context: moves the buffer to the FIFO itself while it is full |
| `try_write_all` | | takes all or nothing, as one piece |
| `write_after_stop` | | for reports after a panic or a fault |

`SerialPort` makes both halves a [serial device](../../../devkit/docs/device.md#serial)
driver, which can also write from any context and after a stop. `BufferConfig`
has the sizes of both buffers, 256 bytes each by default.

- **Reading** returns what there is, and waits for at least one byte or an error.
- **Writing** returns once all data is in the buffer, not once it is transmitted.
  If a `write_async` is dropped, some of it may have been written.
- **Sharing.** The methods of `UartTx` take `&self`, so that threads and
  interrupt handlers can share one, but only one may wait at a time: in
  `write`, `write_async`, `flush` or `flush_async`. What is written at once can
  be mixed.
- **After a panic or a fault**, `write_after_stop` first transmits what is in
  the buffer, by polling. If the lock of the buffer stays taken for 10 ms, by
  another core stuck in a critical section, or the caller was using the buffer
  itself, it takes the buffer without the lock. If the other cores have not
  halted, it first waits until the buffer stops changing, for up to 100 ms. A
  buffer that was left in the middle of a change is dropped.
- **Errors** have a place in the data. What was received before one is read
  first, then the error, then what came after. If others occur before it is
  read, they are reported together in its place.

| `Errors` | |
|---|---|
| `FRAMING`, `PARITY` | the byte is left out |
| `BREAK` | the line was held low |
| `OVERRUN` | bytes were lost, as the FIFO was full |

- **A full receive buffer** does not lose anything by itself. The rest stays in
  the FIFO, whose interrupts are off until something is read. Only once the FIFO
  is full as well, there is an overrun.
- **Dropping** one half does not stop the other. Once both are dropped, the UART
  stops, and what is still in the transmit buffer is lost: use `flush` before.
  The last half has to be dropped in a thread with interrupts on.

The interrupt handler, and what fills and empties the FIFOs, are placed by the
`uart_isr` region of the SoC.

### Design

The interrupt comes when a FIFO is half full or half empty, or when received
bytes have been waiting. One critical section moves up to 8 bytes to or from a
FIFO, or copies up to 32 between a buffer and the caller. While transmitting,
the handler looks for received bytes after each batch of 8. Otherwise, filling
the transmit FIFO could take longer than the receive FIFO has space for.

The transmit interrupt only comes when the FIFO becomes half empty, not while it
is. Writing therefore fills the FIFO itself until it is full, and only then
turns the interrupt on.

The hardware marks an overrun on the byte after it, which may never come. Once the
FIFO is empty, the handler therefore also checks the raw interrupt status, and
then ignores the mark on the next byte.

There is no interrupt for the end of a transmission. Once the buffer is empty,
`flush` checks for it every 8 characters' time.
