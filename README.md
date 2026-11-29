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
| `run [target] [cargo args]` | `cargo run`: build, load the image into RAM over the debug probe and start it |
| `load <target> <elf>` | load and start an ELF; the cargo runner of every target, so plain `cargo run` works after `switch` |

On the RP2040 the debug probe is a CMSIS-DAP adapter (a Pico running
Raspberry Pi's debugprobe firmware), driven by OpenOCD.

Code branches on the target with `devkit_arch`, `devkit_soc`, `devkit_board`
and `devkit_has` cfgs, e.g. `#[cfg(devkit_soc = "rp2040")]`.

`.devkit`, `.cargo/config.toml` and `target/` are generated; keep them out of
git.

## Rust nightly

`nix/rust-nightly.json` pins the nightly. To move it to another date:

```sh
python3 tools/rust_nightly/update.py 2026-11-26
```
