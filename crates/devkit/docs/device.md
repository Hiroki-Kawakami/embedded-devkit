# Devices

`device` has the devices of a board, whatever drives them. Boards make the
drivers and register them; applications find devices by what they can do, not
by which driver or how many there are.

| module | |
|---|---|
| `led` | LEDs that are on and off, have levels or colors, alone, in a row or in a grid |
| `input` | keys, buttons, mice, touch panels and the like, as they report, and the gestures of keys |
| `serial` | ports that send bytes, such as UARTs and USB serial ports |
| `display` | screens that show layers of pixels from buffers in memory |
| `sensor` | sensors, which report what they measure, such as acceleration and temperature |
| `block` | storage that is read and written in blocks, such as slots for memory cards |
| `netif` | network interfaces, which send and receive frames |
| `wireless` | radio modules and chips, with the wireless protocols that each has |
| `audio` | outputs that play PCM, with the speakers and jacks behind them, and inputs that record it from microphones |
| `usb` | USB ports, with the roles that each can have |

## Devices

Each kind of device has a module, with what its drivers implement, its `Info`,
and a handle type such as `Led`, which is a `Device` of the kind. These are the
same for all kinds:

| | |
|---|---|
| `register(driver)` | adds a device; boards call it |
| `find(cond)` | the devices whose `Info` `cond` is true for, in the order of registration |
| `first()` | the first one registered |
| `watch(callback)` | the [events](#events) of the devices, until the `Watch` is dropped |
| `remove()` | takes the device out, for drivers of devices that go away |
| `id()` | a `DeviceId`, not given to another device after |
| `info()` | the `Info` |
| `downcast_ref::<T>()` | the driver, if it is a `T`: for what only that driver has |

An `Info` tells what the device is, apart from what it does: all that stays the
same while it is registered. What changes is asked of the handle. `find` calls
`info`, so it answers from memory, but whether a driver keeps the `Info` or makes it
when asked is up to the kind.

Handles are clones of one entry, which holds the driver itself. Errors are
`InvalidArgument`, `Unsupported`, `NoMemory`, `InUse`, `Removed`, `NoMedia`, and
`Hardware` with the HAL's error.

A removed device leaves the list and its driver's `run` stops; its handles stay,
and their calls that return errors return `Removed`.

`start()` starts a thread for the drivers, on the host, too. The setting
`device.thread` is its [stack, priority and core](../../../docs/configuration.md#threads),
by default 4096 bytes and priority 5. `devkit::entry!` calls it before the board
registers devices, and panics if it fails. A
driver's `run`, if it has one, runs there for as long as the device is
registered: the device owns what the driver does in the background. `spawn`
runs other futures there.

## Events

An `Event` tells that a device, or what is connected to it, came or went. All
kinds of devices share the type:

| event | of | what to do then |
|---|---|---|
| `DeviceAdded`, `DeviceRemoved` | all | take the device, or let go of it |
| `MediaInserted`, `MediaRemoved` | block devices | open the medium, or drop its session |
| `LinkUp`, `LinkDown` | network interfaces | start to communicate, or stop |
| `HeadphoneInserted`, `HeadphoneRemoved` | audio devices | adapt the sound to them; the device switches its outputs itself |

```rust
static CHANGED: Signal<()> = Signal::new();

let _watch = BlockDevice::watch(|_slot, event| match event {
    Event::MediaInserted | Event::MediaRemoved => CHANGED.signal(()),
    _ => {}
});
```

An event has no data: the device tells what there is now, by `media` or `is_up`
here. Before `watch` returns, the callback hears `DeviceAdded` of each device
there is, and of what is connected to it. After that it hears each change once
and in order, and that what was connected went before `DeviceRemoved`.

The callback runs on the thread that the event comes from, one at a time, so it
has to be short: what takes longer is for a thread or a task that it signals. It
can find devices, but must not register, remove or watch them, nor drop a
`Watch`. Once the `Watch` is dropped, it is not called any more.

What comes often, such as keys and samples, is no event; the kinds of devices
that have it have a `subscribe`.

A kind lists its events in `DeviceClass::CONNECTIONS`, and calls
`registry::report` as they change.

## Mounts

How a device is on the body of the board is a `Mount` in its `Info`: where its X,
Y and Z point, each a `Direction` of the body, as seen by who looks at the front
of the board held the way that it normally is. Which way that is, the board's
README tells. Displays and sensors have one, `None` if it is not known, as of
what is plugged in; that of a touch panel on a display is the display's.

```rust
const MOUNT: Mount = Mount::new(Direction::Left, Direction::Up, Direction::Back);
```

The axes have to be at right angles, and may be left-handed. Devices report in
their own axes; `to_body` and `to_device` turn a vector, so that a vector goes
from one device to another by way of the body.

## LEDs

A device is the LEDs of one driver that show the same kind of thing (`Color`):
`OnOff`, `Level` or `Rgb`. Their indices start at 0 for each device; with a
`grid`, they go row by row, and `Grid::index` turns a row and a column into one.

`write_levels` and `write_rgb` write LEDs from an index in one go, `set_on` one
LED, and `clear` all. On is the brightest, white for colors. Levels on a device
with colors are white; colors on one without are `Unsupported`. Drivers
implement `write` alone, which only gets what the device has.

How bright the LEDs are overall is up to the board, which sets it on the driver.

## Input

An input device reports keys, axes and where fingers are, as it is told by the
hardware. `Info::kind` says what it is, such as `Keyboard`, `Mouse` or `Touch`.

```rust
let subscription = Input::subscribe(
    |info| info.kind == Kind::Mouse,
    |report| match report.change {
        Change::Key { key, pressed } => { /* on the drivers' thread */ }
        Change::Axes(values) => { /* those that one report of the device has */ }
        Change::Contacts(contacts) => { /* all fingers on the device */ }
    },
);
```

`subscribe` takes the devices whose `Info` its first argument is true for, also
those registered later. The callback runs on the drivers' thread, so it has to be
short and must not wait, subscribe or drop a subscription. A queue for a task or a
thread is the subscriber's: the callback sends to it. Dropping the `Subscription`
ends it, once a callback that runs has returned.

A key has a HID usage (`Usage`, a page and an ID), a `Position` in a grid, or
both. Buttons without a meaning are the button page's `Usage::button(n)`. An axis
has a usage, and a value that is how far it went or where it is, by its `Range`. A
value outside of an absolute range is none, as that of a direction pad at rest.
What is made of them, such as a pointer or characters, is up to who uses them.

As a device is removed, what is held is released first.

What an application can ask is in three places:

| | |
|---|---|
| `info()` | what the device is, which stays the same while it is registered. It never asks the hardware |
| `info().elements(visit)`, `source(usage)`, `has_key(usage)` | the keys and axes that reports have. The driver tells them when asked, so nothing is kept for those that do not. `Element::Keys` is a range, of which the device may not have each |
| `is_pressed(usage)`, `is_pressed_at(position)`, `contacts(out)` | how it is now, from the latest reports |

### Gestures

A `Recognizer` gives clicks, double clicks and long presses of keys, besides
presses and releases:

```rust
let recognizer = Recognizer::subscribe(
    |info, key| match key.button() {
        Some(1) => gestures![Click, DoubleClick(None)],
        Some(2) => gestures![LongPress(None)],
        _ => None,
    },
    |event| { /* on the drivers' thread */ },
);
```

It asks which `Gesture`s are wanted of a key as the key is pressed, and has a state
only for the keys that are in use, so a keyboard costs no more than a button.
`input::gestures!` makes them at compile time, and a gesture twice fails the build;
`Gestures::from` makes them at run time, a later one replacing an earlier one of a
kind. A duration of `None` is the device's.

Each `Recognizer` gets the gestures that it wants: a click comes on release, or once
the double click's interval has passed for one that wants double clicks too. A
long press is not a click, and neither is a release because the device is removed.

This is the same for keys whose gestures the device tells apart itself. What a key
has is its `Source`: with `Raw`, it reports presses and releases, and any gesture can
be told apart. With `Gestures(actions)`, the device only tells these gestures, and
only to a `Recognizer`; one that asks for others is warned of in the log.

### Surfaces

Touch panels and pads have a `Surface` in their `Info`, and report contacts: the
fingers on it at a time, each a `Contact` with where the chip saw it and an `id`
that stays the same while it touches. None tells that they all left; none again
after none is not reported. `input::on_display()` selects those on a display.

Points are where the chip saw them, not turned or scaled for a display. `Surface`
has what it takes to place them, for what draws on the display to use:

- **`size`**: the chip reports `0..width` and `0..height`, which may reach past
  the display.
- **`max_contacts`**: how many fingers it tells apart.
- **`display`**: for a panel on a display, a `Mapping` with the display's ID and
  where each of its axes is on the chip. A `MappingAxis` takes the chip's X or Y
  (`from`), and has the chip's coordinates of the display's edge at 0 and of its
  far edge (`edges`): greater first if the axis is mirrored, and as far apart as
  the display's length if it is not scaled. The display's length is in its own
  `Info`. Its picture is that before it is turned.

`register` returns `InvalidArgument` for a mapping that takes both axes from one
of the chip, or has edges that are the same or past the chip's size, for no
contacts, and for a key without a usage and a position.

### Drivers

A driver has `info` and `run`, which reports what the device tells through the
`Reports` that it gets, with the time it was read or, for a key, the time the change
began: `key` after debouncing, `axes` for those of one report, and `contacts` for
all fingers. When it reads is up to the driver, as its chip tells of news.
`Info::elements` is an `Elements`, which goes through the keys and axes from whatever
the driver keeps.

`recognition` says who tells gestures apart:

- **`Standard(timing)`**: the `Recognizer`s, with `timing` for what they leave open.
  This is the default, with `Timing::DEFAULT`.
- **`Driver(recognizer)`**: the device, for the keys that it can. The
  `KeyRecognizer`'s `configure` gets what is `Wanted` whenever a `Recognizer` comes or
  goes, sets up the chip and `take`s the keys whose gestures the device then tells,
  which the driver reports with `Reports::recognized`. The gestures of others are told
  apart from their presses and releases as ever.

A device with modes that give keys in different ways, such as by position or as
characters, is left in the one that tells the most, and the driver gives keys their
usage as well.

`pretend` reports a change in place of the driver, for tests.

## Serial

A serial port sends and receives bytes as they are, with no change of line
endings.

`write(bytes)` works anywhere, does what the context allows, and returns false if
the bytes are dropped:

| context | |
|---|---|
| a thread with interrupts on | waits for room; the bytes of one thread are not mixed with those of others |
| an interrupt handler, or interrupts off | written if there is room for all of them, else dropped |
| after a panic or a fault (`thread::is_stopped`) | written if the driver can report then, else dropped |

`try_write` is for futures, which should not keep their thread. `read` waits for
bytes, for one future at a time.

A driver implements `info` and `write`, which threads call one at a time. What
it can do beyond that, it tells with `at_once`, `after_stop` and `reader`, which
return itself as a `WriteAtOnce`, a `WriteAfterStop` or a `Read`, or `None` by
default.

Boards register the port of their console as a serial device, and give it to
`devkit::console::start`. Calling it again moves the console to another port:
what is sent and received goes over that one from then on.

## Display

A display shows layers, from the bottom one up, each of a buffer in memory that
the display reads past the CPU's caches. `Info` has the size of the screen, its
pixels per inch, and of each layer the formats it shows (`Formats`), whether it
may be smaller than the screen and placed anywhere on it (`placement`), and
whether it may let those below show through (`alpha`). The screen is not turned
here; what turns the picture is above the device. Its [`mount`](#mounts) has X to
the right of the picture as it is, Y to its bottom and Z into the screen.

```rust
let display = Display::first().unwrap();
let layout = display.layout(0, Format::Rgb565, display.info().size)?;
let mut front = layout.allocate(Caps::empty())?;
let mut back = layout.allocate(Caps::empty())?;
draw(&mut front);
front.writeback_all();
display.configure(&LayerConfig::default(), front).await?;
display.start().await?;
loop {
    draw(&mut back);
    back.writeback_all();
    back = display.present(back).await?;
}
```

- **Formats.** Those of bytes are named in memory order, as `Bgr888`; those of
  words by the bits of a native word, as `Rgb565`. There are YUV formats, which
  are laid out as the others.
- **Buffers.** `layout(layer, format, size)` tells what a buffer has to be: its
  pitch, length, alignment and `Caps`. The application allocates buffers from it,
  with more `Caps` if it wants, as `INTERNAL`, and decides how many. A `Buffer`
  shares no cache line with other memory. What the CPU drew is written back with
  `writeback(rect)` or `writeback_all`, and what hardware drew is read after
  `invalidate(rect)`. `submit` does neither, since only what drew knows what
  changed.
- **Ownership.** `configure` and `submit` hand a buffer to the display. Once a
  frame has started without the one it replaced, `reclaim` returns that; after
  `configure`, `configure` itself does, with all that were not reclaimed yet. So
  a `Buffer` that the application has is not on the screen. `stop` returns all
  that the display has; to start again, layer 0 needs a buffer.
- **Frames.** `submit(buffer)` replaces the buffer with one of the same layout
  from the next frame on. It returns at once, unless the one submitted before is
  not shown yet, which it waits for. `present` is `submit`, then `reclaim`. With
  three buffers, drawing does not wait for the screen:

  ```rust
  let mut back = match free.pop() {
      Some(buffer) => buffer,
      None => display.reclaim().await?,
  };
  draw(&mut back);
  back.writeback_all();
  display.submit(back).await?;
  ```

  If a call is dropped or fails while it waits, the display keeps what it may
  still read, for `reclaim` or `stop` to return.
- **Views.** `buffer.view()` is a pointer to the pixels that can be cloned, for
  several to draw in a buffer at a time, and `shown()` is one of the buffer given
  last, to draw in what is on the screen. The memory stays allocated as long as
  there is a view. Drawing through one is `unsafe`: those who draw have to stay
  out of each other's cache lines. What is drawn on the screen may show in part.
- **Holding.** `hold()` is to read what is on the screen: until the `Hold` is
  dropped, `submit` and the others that would change the buffers wait. Its
  `shown()` has a view for each layer that shows something, none while the display
  is stopped. What is drawn in a buffer that is shown does not wait.
- **Layers.** `layer(i).configure(config, buffer)` shows a buffer placed and
  blended by `LayerConfig`, of any format the layer shows. The operations of
  `Display` are those of layer 0. A display that cannot change formats as it runs
  sets itself up again in `configure`.
- **Other formats.** `buffer.relayout(layout)` uses the memory of a buffer for
  another layout that fits in it, so that formats change without new memory:

  ```rust
  for old in display.configure(&LayerConfig::default(), next).await? {
      free.push(old.relayout(layout)?);
  }
  ```

  If `configure` is dropped or fails while it waits, `reclaim` returns the
  buffers of the old layout, which `submit` refuses.
- **Brightness.** `set_brightness` takes 0, off, to 100, the brightest, by how
  bright it looks; the driver passes it to a `Brightness`, which maps it to what
  its hardware takes.

`wait_frame` returns once a frame has started, at once while stopped.

### Drivers

A driver has `info`, `layout` and the operations above, which handles call one
at a time once they checked them against `info` and `layout`. It gets buffers as
`Scanout`s, with an address, a format, a size and a pitch, and does not own
them. `scanning` gives the address of the buffer that a layer reads: the handle
returns a buffer once it is another. `wait_frame` has to return only once the
display reads what `configure` and `present` gave before, and no longer what they
replaced. Both are also called while others wait or run. `set_brightness`
is `Unsupported` unless the driver has a way.

## Sensors

A sensor measures one or more `Kind`s of quantity, which its `Info` lists, and
reports `Sample`s of all of them at a time. Kinds with axes are one for each, as
`AccelerationX`, by the axes of the chip.

```rust
let subscription = Sensor::subscribe(
    sensor::has([Kind::AccelerationX, Kind::AccelerationY, Kind::AccelerationZ]),
    Request { period: Duration::from_millis(100), ranges: &[(Kind::AccelerationX, 4.0)] },
    |sample| { /* sample.get(Kind::AccelerationX), on the drivers' thread */ },
);
```

`subscribe` takes the devices whose `Info` its first argument is true for, also
those registered later, and calls the callback as `Input::subscribe` does. What
sensors measure is corrected as the chip needs, but not filtered, combined or
turned: that is up to who uses it.

- **Values** are integers, which `get` gives, `None` if the kind is not measured
  or not valid. The unit is the kind's, and the `Channel` of a kind has the
  `scale` to multiply a value by, which `measure` does, and the `range` of
  values. Both may change with the settings, so they come with each sample.
- **Requests.** A `Request` has the longest period between samples and how far
  kinds have to reach. A sensor takes the shortest period and the widest ranges of its
  subscriptions, or the nearest it can, so samples may come more often than asked
  for. `settings()` tells what it took.
- **Rest.** A sensor without subscriptions rests, and `settings()` is `None`.
- **`mount`**, in `Info`, tells where the axes of the chip [point](#mounts).

`register` returns `InvalidArgument` for no kinds, or one twice.

### Drivers

A driver has `info` and `run`, which gets `Samples`: `wanted` waits until there
are subscriptions and returns their `Demand`, and `changed` waits until it is
another. The driver tells what it took, or that it rests, with `set`, and reports
each sample with `emit`, with the time it was measured. A chip with a queue of
samples is one `emit` for each. What it measures at different times is a device
of its own.

## Block devices

A block device holds a medium that is read and written in blocks. The device
stays registered while there is no medium in it, as a slot without a card. The
`kind` in its `Info` is what the device is, with a medium or without: `SdCard` for
a slot, `UsbStorage` for a drive on a USB host.

```rust
let slot = BlockDevice::find(|info| info.kind == Kind::SdCard).next().unwrap();
let session = slot.open()?;
let mut buffer = IoBuffer::new(4096)?;
session.read(0, &mut buffer).await?;
session.write(8, buffer.slice(..512)).await?;
```

`media` is the `MediaInfo` of the medium, or `None`, and `MediaInserted` and
`MediaRemoved` tell of its changes, also if one medium replaces another. `open`
returns `NoMedia` without one, and `InUse` while another has it open: only one
at a time, usually a file system. The `Session` is of the medium that is there.
Once that is taken out, its operations return `Removed`, also after the same one
is back, since it may have been changed elsewhere, and `is_removed` is true;
`open` opens the next one, even if the old session is still there.

`info` of the session has the size of the blocks, how many there are and whether
the medium is read-only, when `write` is `Unsupported`. `read` and `write` take
whole blocks, from a block on, of any number, in an
[`IoBuffer`](../README.md#buffers-for-devices). Those of one device run one at a
time. When `write` returns, the medium keeps the data without power; if it fails
or is dropped, some of the blocks may have been written.

### Drivers

A driver has `info`, `run`, `read` and `write`. `run` looks for the medium, and
tells the `Medium` it gets when one is `inserted`, with its `MediaInfo`, and
`removed`, which waits for the operation that runs. `read` and `write` are
called one at a time, with what the medium has, and only between the two. If one
finds the medium gone, it returns `Removed`, which ends the session at once, and
`run` tells the `Medium`, from which the event comes.

## Network interfaces

A network interface sends and receives frames, whose `Medium` is Ethernet or
IP, of payloads up to the `mtu` of its `Info`. `mac` is the address of an
Ethernet interface, once the driver knows it.

A handle tells what the interface is, whether its link is up, and whether it is
open. Only one `Receiver` at a time, usually a network stack, has it open:
`open` returns `InUse` while another has it, and the `Session` it returns sends
frames and closes the interface when dropped. Once that returns, the receiver
is not called any more, so it is not dropped from a call of the receiver.
Others can open the interface while it is closed, and what it receives
meanwhile is dropped.

The receiver hears whether the link is up as it opens the interface, and of
each change after; `reconnected` while the link stays up but may have reached
another network; and `removed` last, when the device is removed. It gets each frame as a `Frame`, in
memory of the driver until the frame is dropped. It is called on the driver's
threads, which it must not hold up; calls from two of them may come out of
order, and `is_up` tells how the link is. `transmit` copies a frame and does
not wait: it fails with `Busy` while the driver has no room, until the
receiver hears `transmit_ready`, with `Down` while the link is down, and with
`Removed` once the device is.

### Drivers

A driver has `info`, `mac`, `transmit`, and `attach`, which is called once as
the device is registered with the `Frames` it reports to: `deliver`, `set_up`,
`reconnected` and `transmit_ready`, from any thread. The device forwards them
to the receiver, so that drivers do not depend on who uses them. `set_up` is
also what `LinkUp` and `LinkDown` come from, so a driver calls it without its
locks.

## Wireless

A wireless device is a radio module or chip, with the protocols it has: its
`Info` has Wi-Fi if it has it. What is not about a protocol, such as the
firmware of a module, is the driver's, and reached through its type.

### Wi-Fi

```rust
let wifi = Wifi::first().unwrap();
wifi.start().await?;
let networks = wifi.scan().await?;
wifi.connect(&StationConfig::new("ssid", "password")).await?;
let station = wifi.station().unwrap();
```

`wifi::Info` has the network interface of the station, as a `DeviceId`, and the
`Modes`, `Bands` and `Securities` the radio has. The radio is `Stopped` until
`start`. `connect` returns once it joined the network, or with how it failed,
leaving the network it is in first; `disconnect` leaves it. The station's
network interface is up while it is `Connected`. `Wifi::subscribe` calls back
with each change of `State`, as `Input::subscribe` does, on the drivers' thread.
Handles carry out one operation of a device at a time.

A driver of a device with Wi-Fi returns a `wifi::Driver` from `wifi`. Handles
call its operations one at a time, and only `start`, `set_power_save`,
`set_country` and `set_bandwidth` while it is stopped. `set_country` takes the rules of a
`Country`, by its ISO 3166 code, from the next scan or connection, or with
`Country::AUTO`, the default, those of the access point that the radio joins;
a driver that cannot returns `Unsupported`. `set_bandwidth` sets the widest
channel it joins with from the next connection, 20 MHz by default; it joins
narrower where the network or the rules do not allow it, and a driver that
cannot set it returns `Unsupported`. `set_roaming` may be called at any time
and is kept while the radio is stopped; with `None`, the default, the radio
stays with the access point it joined, and a driver that cannot move returns
`Unsupported`. `connect` only asks: the driver reports joining and leaving
through the `Events` that `attach` gets, from a thread, and the device ignores
them while the radio is stopped.

## Audio

An audio device plays PCM. This is what the hardware does; the volume in
software, fades and corrections are those of
[`devkit_audio`](../../lib/audio/README.md#outputs), which applications usually
play through.

```rust
let device = AudioDevice::first().unwrap();
let format = Format { rate: 48_000, sample: Sample::S16, channels: 2 };
let stream = Stream::new(&device, format)?;
stream.set_gain(-6.0).await?;
stream.start().await?;
stream.write_async(&bytes).await?;
stream.drain().await?;
stream.stop().await?;
```

- **Formats.** `formats` in the `Info` has those that the device plays. Others
  are `Unsupported`: nothing is converted.
- **Streams.** One at a time; `new` returns `InUse` while there is another, and
  leaves the hardware alone. That is on from `start`, which returns once writes are
  heard, to `stop`, which drops what was not played yet, as does dropping the
  stream; `drain` waits for the end. A stream may start again. While it is stopped,
  writing is an `InvalidArgument`.
- **Writing.** `write` and `write_async` return once the device took the frames,
  and wait while it is full. It plays silence when it has none. `queued` is how many
  frames were not played yet.
- **Settings.** Those of a stopped stream apply as it starts, and stay when it
  stops. `set_format` on one that runs changes the format with the outputs on.
  `gain` and `mute` in the `Info` tell whether the hardware has them, and whether they
  fade; a stream is at 0 dB and not muted until told otherwise. `set_gain` returns
  without waiting for a fade, and `set_mute(true)` once the device is silent.
- **Outputs.** What the sound comes out of is a set of `Outputs`. `Info` has those
  there are, those that the device knows whether they are connected
  (`detectable`), and those that cannot be turned off on their own (`always_on`).
  `select` takes `Auto`, the default, which plays on what is connected and else on
  what is not detectable, or `Fixed` ones. `connected` and `active` tell what is
  connected and what is heard. The latter may be more than was selected, if some
  cannot be turned off. They are only on while a stream runs, and once it is
  known what is connected: after a second without a report, nothing is.

`register` returns `InvalidArgument` if the `Info` would contradict itself.

`quiesce` mutes a device and turns its outputs off, whoever has it open, until
`resume`. `device::restart` does that with all of them before it resets the chip,
so that the reset makes no noise; `platform::reset` does not.

### Inputs

An `AudioInput` records PCM. It is a device of its own, next to the one that plays.
Applications usually record through
[`devkit_audio`](../../lib/audio/README.md#inputs), too.

```rust
let input = AudioInput::first().unwrap();
let sources = &[Source::MICROPHONE_LEFT, Source::MICROPHONE_RIGHT, Source::REFERENCE];
let stream = InputStream::new(&input, &InputConfig { rate: 48_000, sample: Sample::S16, sources })?;
stream.set_gain(Source::MICROPHONE_LEFT, 30.0).await?;
stream.start().await?;
stream.read_async(&mut bytes).await?;
stream.stop().await?;
```

- **Sources.** A `Source` is one channel: a `SourceType` and a number among those of
  that type. Of two microphones, 0 is the left one, and `MICROPHONE` the only one or
  the left one. `HEADSET` is that at a jack, whether something is plugged in or not.
  `REFERENCE` is what the device plays, in step with the others, for an echo
  canceller, which has to be the application's. The channels of a frame are in the
  order of `sources`.
- **Modes.** `modes` in the `InputInfo` has the sets of sources that can be recorded
  at once. A stream takes any of one set. Others are `Unsupported`, as are formats
  that the device does not have, and the same source twice is an `InvalidArgument`.
- **Streams.** `new`, `start` and `stop` are as for outputs. `start` returns once the
  input is free of noise from starting. `read` and `read_async` return once `data` is
  full. Frames that are not read in time are dropped, the oldest first, and `lost`
  counts them.
- **Gain.** Each source has its own, and starts with that of the board. `gain` of the
  `InputInfo` has the range, `None` for one that is fixed, as that of the reference is.
  `set_gain` applies at once while the stream runs, else as it starts.

### Clocks

An output and an input may share their clocks, and then have to run at the same
rate: `start` of the later one returns `InUse` at another one. `clock_rate`, which
both devices have, tells the rate in use, so that an application can start at that.

### Drivers

`register` takes a `Driver`, which plays PCM, and an `OutputRouting`, which is what
the board has behind it. The driver does not know of the outputs, nor the routing of
the formats.

A driver has `formats`, `open`, `close`, `poll_write`, `drain` and `queued`, and
`gain` with `set_gain` and `mute` with `set_mute` if it has them. A routing has the
`outputs`, `detectable` and `always_on` ones in its `INFO`, `set`, which turns outputs
on and off, and `run` if it has something to detect. The device does what is the same
for all: it opens the driver, which starts muted, then turns the outputs on, then
unmutes the driver, and closes in the opposite order. An output that fails to switch
is tried again.

`run` reports what is connected through the `Jack` it gets. `PinDetect` does that for
a pin: `new` waits for it to change, and `polled` reads it every so often.

```rust
impl OutputRouting for Routing {
    const INFO: OutputRoutingInfo = OutputRoutingInfo {
        outputs: Outputs::SPEAKER.union(Outputs::HEADPHONE),
        detectable: Outputs::HEADPHONE,
        always_on: Outputs::empty(),
    };

    async fn set(&self, on: Outputs) -> Result<()> {
        self.switch(on).await
    }

    async fn run(&self, jack: &Jack) {
        self.pin_detect.run(jack).await;
    }
}
```

An input is an `InputDriver` with an `InputRouting` in the same way. The driver has
inputs by number, `open`, `close`, `poll_read` and `lost`, and `gain` with `set_gain`.
The routing has the `modes` in its `INFO`, and its `open` adds an input for each source
of a config, in order, with the gain that it has unless the stream sets another. A
driver takes them in its `open`, and `set_gain` by the channel. Drivers whose clocks
may be shared have `clock_rate`.

```rust
impl InputRouting for Microphones {
    const INFO: InputRoutingInfo = InputRoutingInfo { modes: &[&[Source::MICROPHONE, Source::REFERENCE]] };

    async fn open(&self, config: &InputConfig<'_>, inputs: &mut Inputs) -> Result<()> {
        for &source in config.sources {
            match source {
                Source::MICROPHONE => inputs.add(MICROPHONE, 24.0),
                Source::REFERENCE => inputs.add(LOOPBACK, 0.0),
                _ => return Err(Error::Unsupported),
            }
        }
        Ok(())
    }
}
```

## USB ports

A USB port is a connector of the board, not the controller behind it. Its `Info`
has what the port is in each role that it can have: `device`, with the fastest
speed that it runs at, is `None` if it cannot be a device to a host. Its
`detects_attach` tells whether the port finds out that a host is attached or
gone. If not, a host that is gone looks as one that suspended the device. `host`,
with the fastest speed, too, is `None` if it cannot be a host to devices.

```rust
let port = UsbPort::find(|info| info.device.is_some()).next().unwrap().device()?;
let mut device = devkit_usb::device::Device::new(port);

let port = UsbPort::find(|info| info.host.is_some()).next().unwrap().host()?;
let host = devkit_usb::host::Host::start(port)?;
```

`device` takes the port in that role, and returns a `DevicePort`: the
`Controller`, which is any `DeviceController` of [the HAL](../README.md#hal), and
the `DeviceInfo` of the board, which an application may change.
`host` takes it in the other one, and returns a `HostPort` with an
`AnyHostController`, which is any `HostController`.
[`devkit_usb`](../../lib/usb/README.md) runs a device or a host on it. The port is
taken until the last clone of the controller is dropped; until then, both return
`InUse`. The hardware is not touched before a port is taken, so what else
uses the connector keeps working.

### Drivers

A driver has `info`, and `device` and `host` as far as the port can be one: they
make the controller, not connected or started yet, and return `InUse` while there
is one, of either role. If the port powers the devices at it, the driver turns that
on as the host controller starts, and off as it stops.

## Tests

Devices registered by one unit test stay for the others, so each test uses keys
or sizes of its own.
