# Devices

`device` has the devices of a board, whatever drives them. Boards make the
drivers and register them; applications find devices by what they can do, not
by which driver or how many there are.

| module | |
|---|---|
| `led` | LEDs that are on and off, have levels or colors, alone, in a row or in a grid |
| `input` | keys and buttons, and the gestures made with them |

## Devices

Each kind of device has a module, with what its drivers implement, its `Info`,
and a handle type such as `Led`, which is a `Device` of the kind. These are the
same for all kinds:

| | |
|---|---|
| `register(driver)` | adds a device; boards call it |
| `find(cond)` | the devices whose `Info` `cond` is true for, in the order of registration |
| `first()` | the first one registered |
| `id()` | a `DeviceId`, not given to another device after |

Handles are clones of one entry, which holds the driver itself. Registered
devices stay for good. Errors are `InvalidArgument`, `Unsupported`, and
`Hardware` with the HAL's error.

The board starts a thread for the drivers with `start(Config)` before it
registers them, priority 5 and 4 KB of stack by default; on the host, too. A
driver's `run`, if it has one, runs there for as long as the device is
registered: the device owns what the driver does in the background. `spawn`
runs other futures there.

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

A key has a HID usage (`Usage`, a page and an ID), a `Position` in a grid, or
both. Buttons without a meaning are the button page's `Usage::button(n)`.

```rust
let subscription = Input::subscribe(
    |info, key| match key.button() {
        Some(1) => gestures![Click, DoubleClick(None)],
        Some(2) => gestures![LongPress(None)],
        _ => None,
    },
    |event| { /* on the drivers' thread */ },
);
```

`subscribe` asks for each key of each device, also of those registered later,
which `Gesture`s it wants. `input::gestures!` makes them at compile time, and a
gesture twice fails the build; `Gestures::from` makes them at run time, a later one
replacing an earlier one of a kind. A duration of `None` is the driver's.

The callback runs on the drivers' thread, so it has to be short and must not
wait, subscribe or drop a subscription. A queue for a task or a thread is the
subscriber's: the callback sends to it. Dropping the `Subscription` ends it,
once a callback that runs has returned.

Each subscription gets the gestures it wants: a click comes on release, or once
the double click's interval has passed for one that wants double clicks too. A
long press is not a click.

`is_pressed(usage)` and `is_pressed_at(position)` tell whether a key is held.

### Drivers

A driver has `info`, and may have `run` and `configure`. Its `Info::report`
says what it emits through the `Events` that `run` gets:

- **`Levels(timing)`**: `Down` and `Up`, after debouncing, with the time the
  change began. A `Recognizer` for each subscription and key tells the gestures
  apart, with `timing` for what the subscription leaves open, and the device
  thread gives those that fall due. Drivers need nothing more.
- **`Gestures`**: what a chip told apart. `configure` gets what each
  subscription wants of each key whenever that changes, to set up the chip.

`Recognizer` is a part of its own, which drivers may also use.

## Tests

Devices registered by one unit test stay for the others, so each test uses keys
of its own.
