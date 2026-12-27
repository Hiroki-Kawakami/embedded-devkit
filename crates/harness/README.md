# devkit_harness

Commands of [the console](../../docs/console.md#commands) for scripts that try a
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
| `reset` | starts the program again |

The panel is the first one on a display, and the coordinates are those of its
chip. The program gets such a finger as if the driver had reported it, and those
that really touch the panel as before, so nothing else should touch it meanwhile.
The commands wait for a panel that is not there yet for up to 5 seconds after the
start.

`devkit cmd reset` returns once the program takes commands again.

With `console.format = "text"` there are no commands, and the crate does not build.
In the [simulator](../../docs/simulator.md#commands), its own commands of these
names come first.
