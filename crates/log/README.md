# devkit-log

Logging. It depends on no other crate, so that any of them can log.

```rust
devkit::info!("count {count}");
```

```
INFO my_app: count 1
```

| | |
|---|---|
| `error!`, `warn!`, `info!`, `debug!`, `trace!` | log with the name of the module |
| `set_max_level` | drops what is less severe; `Info` by default |
| `set_output` | where logs go; boards call it, and until then they are dropped |
| `write` | outputs text as it is, whatever the level |

The level is for the whole program, and is checked when something is logged. The
code and text of all levels are in the program.

The output is called with the formatted arguments, and has to take all of them
before it returns. It may send them later. Panics and faults are reported through
it as well, when nothing else is meant to run any more, and what it took before
has to come out first then. It can be called in any context, also while another
core or an interrupted thread is using it. Only threads may wait for a lock, and
after a panic, nothing may wait for one that another core keeps.

`cargo test` runs the unit test on the host.
