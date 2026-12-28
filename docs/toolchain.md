# Toolchain

Nix provides everything. `lib.mkShell` of the flake (`nix/lib.nix`) makes a
devShell for a list of SoCs, and optionally of the archs to build for:

```
socs -> nix/platforms.nix: the archs and host tools of each SoC -> the triple, target spec and toolchain of each arch
```

It only has the toolchains and host tools that these need: a project that only
builds the RP2350 for its Cortex-M33 can leave out the RISC-V target with
`archs = [ "armv8m" ]`. `resources = true` adds the tool that makes
[resources](resources.md). On macOS, the devShell has the [window of a
program](cockpit.md), unless it has `cockpit = false`, such as for CI.
`nix/platforms.nix` is for the devShell and the pinning of the nightly; the
[`devkit.ncl` files](configuration.md) say the same for builds. The devShell of
embedded-devkit itself is that of all SoCs. It has Nickel, and sets:

| variable | |
|---|---|
| `DEVKIT_SRC` | embedded-devkit: the flake in the Nix store, or the working tree inside this repository |
| `DEVKIT_TOOLCHAINS` | a TOML file with the `rustc` and `rustdoc` of each toolchain |
| `DEVKIT_HOST_TOOLS` | a TOML file with the path of each host tool |

The CLI takes the rustc of the target's toolchain from that file, and that of
`nightly` for procedural macros and tests on the host. Host tools are not on
`PATH`, as tools of the same name can be different ones, such as the OpenOCDs of
different vendors; the runners take them from their file by the name that
`nix/lib.nix` gives them. `nightly` is the only one so far. An arch that upstream Rust does not
support can have a toolchain of its own beside it, in the same devShell.

The flake supports `aarch64-darwin`, `x86_64-linux` and `aarch64-linux`. Only
the first has been tested.

## Rust nightly

The nightly comes directly from `static.rust-lang.org`. `nix/rust-nightly.json`
pins its date, and the URL and hash of each file: the host tools, including
rustfmt, clippy and rust-analyzer, the standard library of the host and of the
upstream targets in use, and the source of the standard library. `nix/rust.nix`
installs them.

The crates use these unstable features:

| | |
|---|---|
| `allocator_ext` | memory with certain properties: `Vec::new_in(Caps::DMA)` |
| `core_float_math` | the FPU's instructions for square roots, rounding and `mul_add` in [`devkit::math`](math.md) |
| `linkage` | weak symbols, for functions of [`devkit::math`](math.md) and of the compiler that arch and SoC crates can replace |
| `-Zunstable-options` | custom targets. The CLI passes it |

## Custom targets

An arch can have its own target, whose definition `target_spec` in
`nix/platforms.nix` names; the arch's crate sets `custom_target = true`. When
Nix builds the toolchain, it also builds `core`, `alloc` and
`compiler_builtins` for it, without network access, and puts them and the
definition (`target.json`) into the toolchain. rustc then only needs the name of
the target. `-Zbuild-std` and `-Zjson-target-spec` are not needed. The bitcode is
included, which LTO needs.

The name has to start like that of the upstream target, by which
`compiler_builtins` knows the CPU.

### `thumbv6m-devkit-none-eabi`

ARMv6-M has no instructions for atomic read-modify-write operations, so Rust has
no `fetch_add`, `compare_exchange` or `Arc` for its upstream target. This target
is `thumbv6m-none-eabi`, but with all atomics up to 32 bits as calls to the
`__atomic_*` functions, which [`arch_armv6m`](../crates/arch/armv6m/README.md)
defines. Compared to the upstream definition:

- `atomic-cas` is `true`, and `max-atomic-width` is 32.
- `features` does not have `+atomics-32`. With it, loads and stores would be
  plain instructions. A store of one core could then fall between the load and
  the store of an operation of another, and be lost. This does happen on the
  hardware.

There are no 64-bit atomics.

## Updating the nightly

1. Pin another date:

   ```sh
   python3 tools/rust_nightly/update.py 2026-11-26
   ```

   This reads that day's manifest. It fails if a file is missing, so choose
   another day then. Also run it, with the same date, after adding an arch with
   an upstream target.
2. Enter the devShell again, which builds `core` and `alloc` for the custom
   targets.
3. Compare each custom target to its upstream definition, and take over what has
   changed, other than what is different on purpose:

   ```sh
   rustc -Zunstable-options --print target-spec-json --target thumbv6m-none-eabi
   ```

4. For `thumbv6m-devkit-none-eabi`, disassemble an atomic store, and check that it
   is still a call to an `__atomic_store_*` function. As a plain instruction, it
   works in most tests, and values are only lost now and then.
5. Check the unstable features above, which may have changed or been renamed.
6. Run the [unit tests](../README.md#unit-tests) and clippy, and the application
   on the hardware, with each boot mode.
7. [Check the calls out of RAM](code-placement.md#checking), as inlining may have
   changed, and the size of the bootloader.
