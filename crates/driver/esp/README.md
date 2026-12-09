# driver-esp

Peripherals that Espressif's SoCs share: their registers and how to control
them. The SoC's crate gives them addresses, clocks, pins and interrupts, and
owns them; see [the shared IPs](../../../docs/architecture.md#shared-ips).

| | |
|---|---|
| `gpio` | the GPIO matrix and the IO MUX |
| `uart` | UARTs, by polling or with buffers |
| `usb_serial_jtag` | the serial port of the USB Serial/JTAG controller, for transmitting |
| `i2c` | the I2C controller as a master |
| `ledc` | the LED PWM controller: timers and channels of its low-speed group |
| `systimer` | the SYSTIMER: time, and alarms from its comparators |
| `host.py` | the base of the `soc.py` of these SoCs: their image format and runners |

## Layout

Each peripheral is a module with its registers in `regs.rs`, generated from the
headers of ESP-IDF of the first SoC that uses it; the header of the file names
it. Nothing here names a SoC. What differs between SoCs that share the registers,
such as an address or a signal number, comes from the SoC's crate.

When a SoC comes whose peripheral has other registers, or behaves otherwise, the
module gets a directory for each version, which SoCs choose with a cargo feature,
as `gpio` and `ledc` have.

## GPIO

`Gpio::new(Instance)` takes the addresses of the GPIO matrix and the IO MUX, the
output signal through which software drives a pin, and the IO MUX function that
connects a pin to the matrix. It covers pins 0 to 63: connecting them to the
matrix or to a function of the IO MUX, routing peripheral signals, pulls,
open-drain outputs, levels and interrupts. Pins from 32 are in the second bank
of the registers that have a bit for each pin.

| feature | version | |
|---|---|---|
| `gpio-v1` | `v1` | up to 35 pins and 125 input signals, from the headers of the ESP32-C6 |
| `gpio-v2` | `v2` | up to 57 pins and 256 input signals, whose registers start 4 bytes later, from those of the ESP32-P4 |

The SoC enables exactly one.

## UART

`Uart` sets up 8N1 at a baud rate, from the clock that the SoC gives it, and
moves bytes to and from its FIFOs of 128 bytes by polling. `clock_divider` tells
the SoC how much to divide its source clock by, for the UART's 12-bit divider.

`buffered` splits it into halves with buffers, for different threads or futures.
The SoC registers the interrupt in the function that it passes, and returns what
the halves keep until both are dropped: its interrupt, its pins, its claim.
Those are dropped first, so the interrupt has stopped before the buffers go.

| `UartTx` | `UartRx` | |
|---|---|---|
| `try_write` | `try_read` | do what they can, and return how much |
| `write` | `read`, `read_timeout` | block the thread |
| `write_async` | `read_async` | for futures |
| `flush`, `flush_async` | | wait until everything is transmitted |
| `write_polled` | | from any context: moves the buffer to the FIFO itself while it is full |
| `write_after_stop` | | for reports after a panic or a fault |

`UartTx` is a [serial device](../../core/docs/device.md#serial) driver, which can
also write from any context and after a stop.

`BufferConfig` has the sizes of both buffers, 256 bytes each by default. Reading,
writing, sharing, reports after a stop, a full receive buffer and dropping work
as for [the RP2040](../../soc/rp2040/README.md#buffered). Errors differ:

| `Errors` | |
|---|---|
| `FRAMING`, `PARITY` | in a byte that was received |
| `BREAK` | the line was held low |
| `OVERRUN` | bytes were lost, as the FIFO was full |

The UART reports errors for no byte in particular. They come after what was in
the FIFO when the interrupt found them, and the bytes stay in the data.

The interrupt comes when the receive FIFO has 64 bytes, when nothing more was
received for 2 bytes' time, when the transmit FIFO has less than 64, and for
errors. One critical section moves up to 8 bytes to or from a FIFO, or copies up
to 32 between a buffer and the caller. The transmit interrupt is on only while
the buffer has data. There is no interrupt for the end of a transmission, so
`flush` checks for it every 8 characters' time.

## USB Serial/JTAG

`SerialPort` writes to the controller's FIFO of 64 bytes, which the host reads as
packets once it is sent. While it is full, writing waits up to 50 ms. Then it
drops output, until the FIFO has room again, so that nothing waits for good
without a terminal.

`BufferedTx` adds a buffer that the interrupt moves to the FIFO whenever the host
has read it. Once all is sent, the interrupt sends a packet of 0 bytes, which
ends the transfer: the host keeps a last packet that filled the endpoint from
the program that reads the port until then, as ESP-IDF's driver notes. `write`
waits while the buffer is full, up to 50 ms, and then drops the rest in the same
way. `write_polled` and `write_after_stop` are as for UARTs, and it is a serial
device driver as `UartTx` is.

After power-on, the FIFO was seen to stay full while the host asked for it,
without the interrupt, until it was flushed again; why is not known. Each write
that finds the FIFO full flushes it again.

## I2C

`Controller` has the registers and a `Signal` for the interrupt, whose handler is
`handler` with a pointer to it. `Timing` computes the bus timing of ESP-IDF from
the source clock, and the divider that the SoC applies to it.

A transaction is cut into batches. Each has at most 8 commands and 32 bytes in
each FIFO. The operations become:

- a START, and a WRITE of the address with the direction, for each group of
  operations of the same direction. A 10-bit address for reading takes a WRITE of
  both bytes for writing, then a START and a WRITE of the first for reading.
- WRITEs of the bytes of writes, which expect an ACK;
- READs of the bytes of reads, with an ACK, and a READ of the last byte of a
  group with a NACK;
- a STOP, or END if the transaction goes on in the next batch. Then the bus is
  held until it does.

The task that awaits the transaction fills the FIFO and the commands, and copies
what was read to the buffers after each batch. The interrupt only wakes it. A
NACK is for the address if the last command that the controller marked done is
a WRITE of an address: that is the command of the byte that was not
acknowledged, on the ESP32-C6 and the ESP32-P4 alike. What has left the FIFO
does not tell, as the latter takes the next byte from it before the
acknowledgement.

## LEDC

`Ledc::new(base)` has the timers and channels of the low-speed group, which the
SoC clocks. `take_timer` gives a timer of a frequency and a resolution of up to
20 bits from the SoC's clock: one that runs so already, shared by reference
count, or a free one of the 4. The clock's divider has 8 fractional bits, so it
can be 1 to just under 1024. `start`, `set_duty` and `stop` drive a channel,
whose output the SoC routes to a pin. A duty takes effect from the next period,
as a fade of one step; the other steps of the channel are cleared when it starts.

| feature | version | |
|---|---|---|
| `ledc-v1` | `v1` | 6 channels, which take their steps through registers of their own, from the headers of the ESP32-C6 |
| `ledc-v2` | `v2` | 8 channels, whose steps are in a RAM 0x400 after the registers, from those of the ESP32-P4 |

## SYSTIMER

`Systimer` counts with unit 0, which the SoC clocks at 16 MHz, in microseconds
since it started. Each of the three comparators can be an alarm, which interrupts
once at a time in microseconds, or as soon as it can if that has passed.

## Runners

`host.py` is the base class of the `soc.py` of these SoCs, which set the name of
the chip for esptool, its ID in the image, and the revisions the image runs on.
It makes the image of the boot ROM's format from the segments of an ELF file,
writes the flash with esptool, and runs programs:

- with `xip`, it writes the flash and resets the chip;
- with `lrun`, it writes the partition table and the images of data partitions,
  then has the boot ROM's download mode load the bootloader and the application
  into RAM, as one image whose entry point is the bootloader's, with the
  application's in `PRELOADED_ENTRY` ([booting](../../../docs/boot.md#boot-modes)).
  A SoC can reject segments that the boot ROM cannot load there.
