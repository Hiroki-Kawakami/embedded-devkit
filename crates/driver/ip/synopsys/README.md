# driver_synopsys

Peripherals of Synopsys' DesignWare that SoC vendors license: their registers and
how to control them. The SoC's crate gives them addresses, clocks, resets, pins
and interrupts, and owns them; see [the shared IPs](../../../../docs/architecture.md#shared-ips).

| | |
|---|---|
| `dw_apb_i2c` | the I2C controller as a master |
| `dw_apb_ssi` | the SSI, as an SPI master by polling |
| `dw_axi_dmac` | the AXI DMA controller: one block from memory to a peripheral |
| `dw_mipi_dsi` | the MIPI DSI host and its PHY: commands and video |
| `dw_mshc` | the mobile storage host: SD commands and their data by its internal DMA |
| `dwc2` | the USB 2.0 OTG controller (DWC_otg) as a `device` or a `host`, up to high speed, by its internal DMA |

## Layout

Each peripheral is a module with its registers in `regs.rs`, written by hand
from the SVD or the headers of the first SoC that uses it, and only those that
the driver uses; the header of the file names it. Nothing else here names a SoC.

## I2C

`Controller` has the registers and a `Signal` for the interrupt, whose handler is
`handler` with a pointer to it. `Timing` computes the counts of SCL from the
controller's clock, up to 1 MHz. Freeing a held bus, and resetting the
controller, are the SoC's: `settle` tells it when a dropped transaction did not
end in time, and `transaction` fails with `Timeout` when the bus makes no
progress.

The task that awaits a transaction copies between its buffers and the FIFOs. The
interrupt only wakes it, so nothing touches the buffers outside of its polls.
Reads in progress are limited to the depth of the receive FIFO. If the task
runs late, SCL is held low meanwhile, which slows the transfer but loses nothing.
Dropping a transaction aborts it, and the next one waits until the controller is
done, which is at the end of the byte on the bus.

## SSI

`Ssi` sets up standard SPI with frames of 8 bits, and `transfer` sends bytes
that fit into the FIFOs and returns the last one received, by polling.

## DMAC

`Dmac` copies one block from memory to a peripheral, with the peripheral's
handshake, through a linked list item that the SoC places where the DMAC can read
it and the CPU can write it without the caches. `start` rewrites the item for the
next block, `take_done` tells whether a block ended, from the channel's
interrupt, and `abort` stops it. Channels are numbered from 1.

## Mobile storage host

`Controller` has the registers, a `Signal` for commands and one for the SDIO
interrupt of each slot, which its handler, `handler`, wakes. The SoC resets and
clocks it, sets the divider of each slot's card clock with `set_clock` after the
clock it gives the controller, and its width with `set_width`. Slot `n` uses
divider `n`, and its clock stops between commands. `set_data_timeout` is for all
slots, in cycles of the card's clock, so the SoC sets it before each command.

`command` runs one command, with data in memory that does not share cache lines,
which it writes back or invalidates. The data goes through descriptors of up to
4 KB that the SoC places where the controller reads them and the CPU writes them
without the caches. The DMA stays on between commands, and tells that it is
done by handing the last descriptor back; IDSTS does not tell it while its
interrupts are off. `command` polls for the end unless the data asks for the
interrupt, and reads the time only once every 4096 polls. After an error of a
command with data, or when the future of one is dropped, it stops the DMA,
resets the controller, the FIFO and the DMA, and wakes those that wait for the
SDIO interrupt, which may have come meanwhile.

`wait_card_interrupt` waits for the edge of an SDIO interrupt after
`clear_card_interrupt`; a card that already holds DAT1 low makes no edge, which
the SoC checks on the pin.

## DWC2

`dwc2` has what the modes of the controller share, `dwc2::device` the device and
`dwc2::host` the host. Both are told the `Phy`, the dedicated one for full and low
speed or one with UTMI+ of 16 bits for all.

`device::Controller` has the registers, the state of the endpoints and the
signals that its handler, `handler`, wakes. The SoC resets and clocks it, and
gives `init` memory that the DMA reaches and the CPU accesses without its caches.
Data is copied through that memory, so the buffers of the callers can be
anywhere. The FIFO memory and the DMA memory are divided as endpoints open, anew
after each bus reset; `open` fails with `Unsupported` when either runs out, and
for isochronous endpoints. VBUS is taken to be there: without the host, the bus
is only suspended.

The SoC resets and clocks a `host::Controller`, routes its interrupt to
`host::handler`, and pulls the data lines down if the core does not. The DMA takes
the buffers of the callers, which have to start at a multiple of 4 bytes; only the
packets that do not fit, or whose size is no multiple of 4, are copied. Each of
the 32 pipes has one transfer at a time, and the others wait. A transfer has a
channel of the core while it runs, and an interrupt transfer only for each of its
transactions, so there can be more pipes than channels; bulk transfers leave the
last four to the others.

Devices of full and low speed behind a high-speed hub are reached by split
transactions, for control, bulk and interrupt endpoints. Isochronous endpoints
are `Unsupported`. Once a device is gone, the core is reset before
`HostEvent::Connected` can come again.

## MIPI DSI

`Host` powers up the host and its D-PHY for 1 or 2 lanes, and sets the PHY's PLL
to the closest lane rate it makes from the reference clock. `start` waits for
the PLL and for the lanes' stop state. Commands go at low power, as DCS writes
and reads, and wait until they are sent; a read is not possible while video
streams. `configure_video` sets up burst mode with sync pulses, converting the
horizontal timing from pixels to byte clocks of the lanes, and `set_video`
switches between video and commands. What feeds the host pixels is the SoC's.
