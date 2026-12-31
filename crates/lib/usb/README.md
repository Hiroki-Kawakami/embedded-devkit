# devkit_usb

USB on the [ports](../../devkit/docs/device.md#usb-ports) of a board. `device`
runs a port as a device, whose functions are composed into one configuration, and
which a thread of its own answers the host for. `host` runs a port as a host, and
gives applications the devices that are plugged in. A class, such as `cdc`, `hid` or
`msc`, has a module for each role that it is there for, next to what they share.
`descriptor` and `request` have the standard descriptors and requests, for both.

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
for transfers: one at a time, with `write` and `read` of the HAL. `max_packet` is its
length at the speed of the bus. A transfer that a dropped future began goes on, and
what it receives is lost, until `restart` ends it.

Everything else runs on the device's thread: `run` returns a task that runs from
`start` to `stop`, and `configured`, `unconfigured`, `suspended`, `resumed` and
`set_alternate` follow the host. `halt_cleared` tells that the host had an endpoint go
on after `set_stall`. `control` gets class and vendor requests to the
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

MS OS 2.0 descriptors, and functions for audio and vendor interfaces, are not here
yet.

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

Hubs, isochronous endpoints, other configurations than the first, and classes but HID
and mass storage are not here yet.

## HID

`hid::report::Reports` parses a report descriptor: the lengths of the reports, and the
`Field`s with the usages in them, whose `values` and `selected` give what a report has.
Reports start with their ID, if they have any, wherever they are passed.

### As a device

```rust
use devkit_usb::hid::device::{Keyboard, Mouse};

let keyboard = device.add(Keyboard::new())?;
let mouse = device.add(Mouse::new())?;
let running = device.start()?;
keyboard.press(Usage::new(page::KEYBOARD, 0x04)).await?;
keyboard.release(Usage::new(page::KEYBOARD, 0x04)).await?;
mouse.move_by(10, -5).await?;
```

`Keyboard` has 6 keys at a time and the modifiers, in the report of the boot protocol,
so firmware that knows no other takes it, too. `Mouse` has 5 buttons, two axes and two
wheels. Each call returns once the host has the report, and fails with `Closed` while
it has not configured the device. What was held then is not any more. Several of them
in one device are an interface each.

For other keys, such as all at a time, those for media, or more buttons, give them a
report descriptor. The calls stay the same: each key and axis is looked up in it, and
the report that has it is sent. They fail with `InvalidArgument` for what it does not
have.

```rust
let keyboard = Keyboard::with_descriptor(DESCRIPTOR).unwrap().boot_protocol(true);
keyboard.press(Usage::new(page::CONSUMER, 0xe9)).await?;
```

Keys are fields of one bit, or arrays. Movements are relative fields, and one that is
too far for a report takes several. With `boot_protocol`, a host that selects it gets
the reports of that instead, with the keys, buttons and axes that these have.

`Hid` is any other device, from its report descriptor of up to 1024 bytes. `send` sends
an input report. `on_receive` gets the output and feature reports from the host, and
`on_feature` answers for the feature reports. There is an endpoint for output reports
if the descriptor has any. With `boot_protocol`, `is_boot` tells whether the host
selected it, and `send` then takes the reports of that.

The host asks for input reports every millisecond, or as often as `interval` says, which
all three have.

The LEDs of keyboards are not here yet, nor is waking the host.

### As a host

```rust
use devkit_usb::hid;

let Event::Arrived(device) = watch.next().await else { continue };
hid::host::register(&device).await;
```

`register` claims the HID interfaces that have keys or axes, and registers them as
[`Input`s](../../devkit/docs/device.md#input), which are removed as the device is
unplugged. Nothing is registered unless the application calls it. An interface that is
several devices at once, as that of a receiver for a keyboard and a mouse, is an `Input`
for each. Fields of vendors are left out, and an interface with nothing else is not
claimed. While a keyboard reports that too many keys are held, they stay as they were.
A device that only gives errors is given up after 10 in a row.

`Hid::claim` takes one interface instead, for an application that knows its reports:
`read` waits for an input report, `write` sends an output report, by the endpoint for
them or by a request without one, and `get_report` and `set_report` are the requests.

## Mass storage

Drives and card readers, by the bulk-only transport with SCSI commands. USB attached
SCSI is not here.

### As a device

```rust
use devkit_usb::msc::device::{BlockDisk, Msc};

let slot = BlockDevice::find(|info| info.kind == Kind::SdCard).next().unwrap();
let drive = device.add(Msc::new(BlockDisk::new(slot))?.names("Maker", "Reader"))?;
let running = device.start()?;
```

`Msc` shows a `Disk` to the host as a drive with a medium that can be removed. A `Disk`
is whatever has blocks: `media` tells what is there, `read` and `write` move blocks, and
`flush` is called when the host wants all to be safe. It may as well make up its blocks
as they are read, or act on what is written.
[`examples/usb_msc`](../../../examples/usb_msc/src/main.rs) has one in RAM.

`BlockDisk` is the medium of a [block device](../../devkit/docs/device.md#block-devices).
The host has it open from when it first asks for it, and nothing else can open it then.
While another has it open, the host sees a drive without a medium.

| | |
|---|---|
| `is_in_use` | whether the host has the medium |
| `eject` | takes it from the host, and returns once it is free. The host loses what it has not written yet |
| `insert` | shows it again, after `eject` or after the host ejected it. Plugging in again does the latter, too |
| `read_only` | has the host not write |
| `with_buffers` | the length of the two buffers, 16 KiB by default, so that the disk and the host are served at the same time |

After `eject`, the application can open the medium itself. Two that write to the same
file system at once would destroy it, so there is no way to share it.

The disk runs on the device's thread, with what its driver needs of the stack: one that
needs more takes a larger `usb.device_thread`.

### As a host

```rust
use devkit_usb::msc;

let Event::Arrived(device) = watch.next().await else { continue };
for drive in msc::host::register(&device).await {
    let filesystem = devkit_fs::block::open_async(drive.open()?).await?;
    let mount = devkit_fs::mount("/usb", filesystem)?;
}
```

`register` claims the mass storage interfaces and registers a
[block device](../../devkit/docs/device.md#block-devices) of the kind `UsbStorage` for each
unit that is a disk: a reader with several slots has one for each. It returns once it is
known what is in them, or after 5 s, for a disk that takes longer to start. They are
removed as the device is unplugged. Nothing is registered unless the application calls it.

A unit whose medium can be removed is asked for it every second. If the device says that it
caches writes, it is told to flush them after each `write`, so that the data is safe when
that returns: write much at once. A command takes up to 64 KiB, and fails after 30 s. A
transfer that is dropped has the device reset before the next one.

All of a transfer runs on the thread that calls, which needs some 5 KiB of stack for a file
system on a drive, besides its own: give `main` more with `programs.app.main_stack_size`.
