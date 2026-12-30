# devkit_usb

USB on the [ports](../../devkit/docs/device.md#usb-ports) of a board. `device`
runs a port as a device, whose functions are composed into one configuration, and
which a thread of its own answers the host for. `host` runs a port as a host, and
gives applications the devices that are plugged in. A class, such as `cdc`, has a
module for each role that it is there for, next to what they share. `descriptor` and
`request` have the standard descriptors and requests, for both.

```rust
use devkit_usb::cdc::device::{Buffers, Cdc};
use devkit_usb::device::Device;

let port = UsbPort::first().unwrap();
let mut device = Device::new(port.device()?);
device.info_mut().product = String::from("Thing");
let cdc = device.add(Cdc::new(Buffers { tx: 1024, rx: 256 }).unwrap())?;
device.add(MyFunction::new())?;
let running = device.start()?;
cdc.write(b"hello\n");
```

## Devices

A device starts with the board's `DeviceInfo`: the IDs, the strings and the
power it takes. `info_mut` changes it, before the first function is added.
`Device::add` has the function describe itself, and returns it as an `Arc`
shared with the device. `start` spawns the thread and connects. The setting
`usb.device_thread` is its
[stack, priority and core](../../../docs/configuration.md#threads), by default
4096 bytes and priority 6, for the threads of all devices. `Running` tells
whether the host configured or suspended the device, and whether there is one, if
the port [can tell](../../devkit/docs/device.md#usb-ports). `stop` disconnects,
ends the thread and the functions' tasks, and returns 100 ms later, so that the
host has seen the device gone.

The thread answers the standard requests: descriptors, the address, the
configuration and alternates, and the halt of endpoints. When the host selects
the configuration or an alternate, the endpoints of the active alternates are
opened and the functions are told. A reset, a host that is gone, or another
configuration closes them, and transfers on them end with `Closed`. A controller
that runs at high speed gets both configurations, for the device qualifier and
the other-speed configuration.

## Functions

A `Function` declares its interfaces and endpoints in `describe`, with a
`ConfigBuilder`, once for each speed the controller runs at: the same ones, in
the same order, each time. The builder numbers interfaces, endpoints and
strings, fills in lengths and counts, and puts an interface association in front
of a function with more than one interface, with the class of its first
interface or that of `association`. `append` adds class-specific descriptors
where they are called. `endpoint` returns an `Endpoint`, which the function keeps
for transfers: one at a time, with `write` and `read` of the HAL.

Everything else runs on the device's thread: `run` returns a task that runs from
`start` to `stop`, and `configured`, `unconfigured`, `suspended`, `resumed` and
`set_alternate` follow the host. `control` gets class and vendor requests to the
function's interfaces and endpoints, those to the device that an earlier
function did not take, and standard GET_DESCRIPTOR to its interfaces. For a
request with data from the host, it gets the data, which is received first; for
one to the host, it fills the buffer and returns the length. `None` stalls.

## CDC ACM

`cdc::device::Cdc` is a serial port of the host: a communication interface with an
interrupt endpoint, and a data interface with bulk endpoints of 64 bytes, or 512
at high speed. The line coding and the control lines that the host sets are
kept, as `line_coding`, `dtr` and `rts`, and not acted on.

- **To the host**, `write` puts data in the `tx` buffer, which a task sends in
  transfers of what is there, up to 512 bytes, with a zero-length packet after a
  full one that empties it. Output
  is dropped while the host has not configured the device, and after waiting
  50 ms for room while it does not read, until it reads again. `try_write` takes
  what fits.
- **From the host**, a task receives packets into the `rx` buffer while it has
  room for one. `read` and `read_async` wait for data, `try_read` does not.
  Without an `rx` buffer, nothing is received.

`serial_port` makes it a serial device driver, for `devkit::device::serial`.
`cdc::device::add_console` adds one to a device and makes it
[the console](../../../docs/console.md), in place of the one there is.

MS OS 2.0 descriptors, and functions for HID, audio and vendor interfaces, are
not here yet.

## Hosts

```rust
use devkit_usb::host::{Event, Host};

let port = UsbPort::find(|info| info.host.is_some()).next().unwrap();
let host = Host::start(port.host()?)?;
let mut watch = host.watch();
loop {
    let Event::Arrived(device) = watch.next().await else { continue };
    let interface = device.claim(0)?;
    let input = interface.endpoint(0x81).unwrap();
    let mut buffer = IoBuffer::new(512)?;
    let len = input.read(&mut buffer).await?;
}
```

`Host::start` spawns a thread for the port, with the setting `usb.host_thread`, by
default 6144 bytes and priority 6. It enumerates a device that is plugged in, up to
three times if that fails, and selects its first configuration. `devices` are those
that are there, and `watch` tells of them and then of what comes and goes, in order.
`stop` lets go of them; the port is free once the last `Device` is dropped.

- **A `Device`** has its descriptors and strings, and takes requests to its
  endpoint 0: `control_in`, `control_out` and `control_none`. Plugged in again, it is
  another `Device`. `gone` waits until it is unplugged, after which everything on it
  ends with `NoDevice`.
- **An `Interface`** is what `claim` returns, for one owner at a time.
  `set_alternate` selects an alternate, while there is no `Endpoint` of the last one.
  Dropping it leaves the alternate as it is, for the next one that claims it.
- **An `Endpoint`** has `read` and `write`, and `write_to_end`, after which the device
  sees that a transfer is over even if its last packet is full. They wait for as long
  as the device does: `executor::timeout`, or anything else that drops the future,
  cancels the transfer, and what it moved is lost. After `Stall`, the endpoint needs
  `clear_halt`.

Hubs, isochronous endpoints, other configurations than the first, and classes are not
here yet.
