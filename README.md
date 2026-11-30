# embedded-devkit
Common development environment for embedded devices

## Usage

A project's `flake.nix` builds its devShell from the SoCs it targets; the shell
holds their Rust toolchains and host tools and the `devkit` CLI (also run as
`cargo devkit`).

```nix
inputs.embedded-devkit.url = "github:<owner>/embedded-devkit";

devShells.default = embedded-devkit.lib.mkShell {
  inherit system;
  socs = [ "rp2040" ];
  packages = [ ];   # extra packages
};
```

The project's `devkit.toml` names its targets:

```toml
default = "pico"

[targets.pico]
board = "pico"
```

`Cargo.toml` takes the crates through `.devkit`, a link to embedded-devkit's
`crates` that `devkit` creates:

```toml
[dependencies]
devkit = { path = ".devkit/devkit" }
```

| command | does |
|---|---|
| `targets` | list the targets |
| `switch [target]` | write `.cargo/config.toml` for the target, so plain `cargo` and rust-analyzer build it |
| `build [target] [cargo args]` | `cargo build` for the target (default: the switched one, else `default`), leaving the switched target as it is |
| `run [target] [--runner R] [cargo args]` | `cargo run`: build, then start it with a runner |
| `flash [target] [--runner R] [cargo args]` | build, then write it to flash without starting it |

A runner is a way to run an application on the SoC. `runner = "<name>"` in a
target of `devkit.toml` changes its default, also for plain `cargo run` after
`switch`. The RP2040 has:

| runner | does |
|---|---|
| `usb` (default) | writes to flash with picotool and reboots; the board has to be in BOOTSEL mode |
| `swd` | `xip`: writes to flash with OpenOCD and resets; `lrun`: loads into SRAM, leaving the flash as it is |

`swd` needs a CMSIS-DAP adapter (a Pico running Raspberry Pi's debugprobe
firmware).

A target's `config` sets the items that the SoC defines in its `soc.toml`:

```toml
[targets.pico]
board = "pico"
config = { boot-mode = "lrun" }
```

| item | values |
|---|---|
| `boot-mode` | `xip` (default): code executes in place from flash; `lrun`: the bootloader loads the application into SRAM and runs it there |
| `cores` | how many cores run threads: 1 or 2 (default) |
| `main-stack-size` | stack of `main`, in bytes (default: 8192) |
| `interrupt-stack-size` | stack for interrupt handlers of each core, in bytes (default: 2048) |
| `flash-type` (RP2040) | set by the board. `w25q`: quad reads of Winbond W25Q; `generic`: slow reads that work with any flash |
| `sys-clock-hz` (RP2040) | clk_sys, 48 to 133 MHz (default: 125 MHz). The build fails if the PLL cannot make it from the crystal |
| `xosc-hz` (RP2040) | set by the board: the frequency of its crystal |

Code branches on the target with `devkit_arch`, `devkit_soc`, `devkit_board`
and `devkit_has` cfgs, e.g. `#[cfg(devkit_soc = "rp2040")]`, and on the config
items likewise: `#[cfg(devkit_boot_mode = "xip")]`. Integer items are constants:
`devkit::soc::config::SYS_CLOCK_HZ`. Those that are a choice of integers are
both: `#[cfg(devkit_cores = "2")]` and `devkit::soc::config::CORES`.

With `xip`, code that is not in the cache has to be read from flash first. A
target's `code` sets where groups of functions are: `normal` (in flash) or
`ram` (copied to RAM at startup). With `lrun`, everything is in RAM.

```toml
[targets.pico]
board = "pico"
code = { uart-isr = "ram", my-isr = "ram" }
```

| group | default (RP2040) | functions |
|---|---|---|
| `kernel` | `ram` | scheduling, switching, waiting, notifying, locks, atomics, the entry of interrupts, and what wakes threads and futures |
| `uart-isr` | `normal` | the interrupt handler of `Uart::buffered` |

Applications add functions to these or to their own groups with
`#[devkit::code(my_isr)]`, which is `my-isr` in `devkit.toml`. A misspelled
group in `devkit.toml` has no effect. Only the functions themselves are moved,
along with what is inlined into them: not other functions that they call, nor
constants. Without optimization, that is little. This is for speed. It does not
let them run while the flash cannot be read.

`main` is the first thread of a preemptive kernel. `devkit::thread` has threads
as `std::thread` does, with priorities from 0 to 31 (default: 5), optional
pinning to a core, and stacks of 4096 bytes by default. `devkit::sync` has
`Mutex` and `RwLock`, with priority inheritance (not from readers), and
`Semaphore`, `channel`, `oneshot`, `Signal`, `OnceLock` and `LazyLock`.
Interrupt handlers may unpark threads, give semaphores, signal and `try_send`
to channels.

`send` to a channel returns the value as an error once there is no receiver,
and `recv` returns `None` once there is no sender and nothing left. A `Signal`
holds the latest value, for one that waits.

`devkit::executor` runs futures. `block_on` runs one on the calling thread,
and `Builder::spawn_local_executor` starts a thread for futures that need not
be `Send`. To spread futures over several threads, call `run` of one shared
`Executor` in each of them. There are `sleep`, `sleep_until` and `timeout`, and
threads and futures share semaphores, channels and signals: futures use
`take_async`, `send_async`, `recv_async` and `wait_async`. A future must not
call what blocks, as that stops the others on its thread.

`Uart::buffered` of the RP2040 splits a UART into halves with buffers, for
threads (`read`, `write`, `flush`) and futures (`read_async`, `write_async`,
`flush_async`). Errors are reported at their place in what was received.
Flush before dropping both halves, which discards what was not sent.
`loopback` in its `Config` connects TX to RX inside the chip.
`Errors::OVERRUN` tells of bytes that were lost, as they were not read in time.

`alloc` uses the heap, which takes the RAM that is left. Memory with certain
properties comes from `devkit::heap::Caps`, as in `Vec::new_in(Caps::DMA)`.
Allocate only in threads, with interrupts on; memory may be freed anywhere. The
board may add memory with `heap::add_region`.

A stack that overflows stops the program with a message. A function whose frame
is so large that it skips the 32 bytes that are guarded can overwrite other
memory first.

The `sched-stats` feature of `devkit` adds `thread::stats()`, which tells how
often and for how long each thread ran, among others.

`devkit::error!`, `warn!`, `info!`, `debug!` and `trace!` log to the board's
console, as do panics. `debug!` and `trace!` are dropped until
`devkit::log::set_max_level` says otherwise. The Pico's console is UART0 at
115200 baud, with TX on GP0 and RX on GP1.

`.devkit`, `.cargo/config.toml` and `target/` are generated; keep them out of
git.

## Rust nightly

`nix/rust-nightly.json` pins the nightly. To move it to another date:

```sh
python3 tools/rust_nightly/update.py 2026-11-26
```

An arch may have its own target, with `target-spec` in its `arch.toml`. The
toolchain then includes `core` and `alloc` built for it. Its name has to start
like that of the upstream target, by which `compiler_builtins` knows the CPU.

`thumbv6m-devkit-none-eabi` is `thumbv6m-none-eabi` with all atomics, loads and
stores included, as calls to the `__atomic_*` functions of `arch-armv6m`. After
changing the nightly, compare it to the upstream spec (`rustc -Zunstable-options
--print target-spec-json --target thumbv6m-none-eabi`), and check that an atomic
store still compiles to a call. Inline, it can be lost to the other core.
