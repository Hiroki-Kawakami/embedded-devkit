# devkit

The facade: the only crate that applications depend on.

| | |
|---|---|
| `devkit::*` | [`devkit-core`](../core/README.md) |
| `devkit::log`, `error!` to `trace!` | [`devkit-log`](../log/README.md) |
| `devkit::arch`, `devkit::soc`, `devkit::board` | the crates of the target |
| `entry!` | the entry point of an application |

`entry!(main)` takes a `fn() -> !`. It
[takes over the bootloader's console and starts](../../docs/architecture.md#start-of-an-application)
the SoC, the kernel and the board before `main`, which runs as the first thread,
with priority 5. Programs without the kernel use `raw_entry!`.

The feature `sched-stats` enables
[`thread::stats()`](../core/README.md#threads).

The cfgs that the CLI sets choose the crates of the target, so a build only
contains those. Each arch, SoC and board has an entry in `Cargo.toml` and one in
`lib.rs`.
