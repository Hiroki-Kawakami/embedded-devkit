# devkit_harness

Commands of [the console](../../../docs/console.md#commands) for scripts that try a
program out on a board. An application that has the crate among its `dependencies`
adds them with one call:

```rust
devkit_harness::start();
```

| command | |
|---|---|
| `tap X Y [ID]` | `down`, and `up` after 80 ms |
| `down X Y [ID]` | a finger touches the panel here; `ID` tells it from others, and is 0 if left out |
| `move X Y [ID]` | the finger is here now; the same as `down` |
| `up [ID]` | it does not touch any more |
| `capture` | answers what the first display shows as a JPEG file, for [`capture > screen.jpg`](../../../docs/console.md#files), with its size |
| `reset` | silences the audio devices and starts the program again |

The panel is the first one on a display, and the coordinates are those of its
chip. The program gets such a finger as if the driver had reported it, and those
that really touch the panel as before, so nothing else should touch it meanwhile.
The commands wait for a panel that is not there yet for up to 5 seconds after the
start, and `capture` for a display that shows something.

The picture is as the display has it, before the program turns it, and in full color,
without subsampling, at a quality of 90. The CPU compresses it on a thread of its
own. The display keeps the buffer until that is done, so the program waits if it
shows another meanwhile. A program that draws in the buffer that is shown may
be half done in the picture. There is an error if more than one layer is shown, or
one that is not in RGB565, RGB888 or BGR888. The picture is in memory as a whole
before it is sent, outside the chip if there is such memory.

`devkit cmd reset` returns once the program takes commands again.

With `console.format = "text"` there are no commands, and the crate does not build.
In the [simulator](../../../docs/simulator.md#commands), its own commands of these
names come first.
