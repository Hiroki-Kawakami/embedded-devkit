# Upstream Rust nightly from static.rust-lang.org, pinned by nix/rust-nightly.json
# (tools/rust_nightly/update.py), with core and alloc for the given targets:
# prebuilt ones for `targets`, and built here for `customTargets`, which maps
# triples to target specs.
{ pkgs, targets, customTargets }:

let
  lib = pkgs.lib;
  pins = builtins.fromJSON (builtins.readFile ./rust-nightly.json);

  hosts = {
    "aarch64-darwin" = "aarch64-apple-darwin";
    "x86_64-linux" = "x86_64-unknown-linux-gnu";
    "aarch64-linux" = "aarch64-unknown-linux-gnu";
  };
  system = pkgs.stdenv.hostPlatform.system;
  host = hosts.${system} or (throw "rust nightly: unsupported system ${system}");

  fetch = component: target:
    let pin = pins.pkg.${component}.${target} or (throw "rust nightly: ${component} for ${target} is not pinned; run tools/rust_nightly/update.py");
    in pkgs.fetchurl { inherit (pin) url; sha256 = pin.hash; };

  hostComponents = [ "rustc" "cargo" "rust-std" "rustfmt-preview" "clippy-preview" "rust-analyzer-preview" ];

  # rustc finds a spec in this place by the name of its target. LTO needs
  # embed-bitcode.
  buildTarget = triple: spec: ''
    target_dir=$out/lib/rustlib/${triple}
    mkdir -p $target_dir/lib
    cp ${spec} $target_dir/target.json
    RUSTFLAGS="-Zunstable-options -Cembed-bitcode=yes" CARGO_HOME=$PWD/cargo-home \
      $out/bin/cargo build --offline --release --manifest-path sysroot/Cargo.toml \
      --config 'source.crates-io.replace-with="vendor"' \
      --config "source.vendor.directory=\"$out/lib/rustlib/src/rust/library/vendor\"" \
      -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
      --target ${triple} --target-dir sysroot-target
    for crate in core alloc compiler_builtins; do
      find sysroot-target/${triple}/release -name "lib$crate-*.r*" -exec cp {} $target_dir/lib/ \;
    done
  '';
in
pkgs.stdenv.mkDerivation {
  pname = "rust-nightly";
  version = pins.date;

  srcs = map (c: fetch c host) hostComponents
    ++ map (t: fetch "rust-std" t) targets
    ++ [ (fetch "rust-src" "*") ];
  sourceRoot = ".";

  nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
  buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.stdenv.cc.cc.lib pkgs.zlib ];

  dontConfigure = true;
  dontBuild = true;
  dontStrip = true;

  installPhase = ''
    runHook preInstall
    for component in */; do
      patchShebangs $component/install.sh
      $component/install.sh --prefix=$out --disable-ldconfig
    done
    ${lib.optionalString pkgs.stdenv.hostPlatform.isLinux "autoPatchelf $out"}

    export PATH=$out/bin:$PATH
    mkdir -p sysroot/src
    echo '#![no_std]' > sysroot/src/lib.rs
    printf '[package]\nname = "sysroot"\nversion = "0.0.0"\nedition = "2024"\n' > sysroot/Cargo.toml
    ${lib.concatStrings (lib.mapAttrsToList buildTarget customTargets)}
    runHook postInstall
  '';
}
