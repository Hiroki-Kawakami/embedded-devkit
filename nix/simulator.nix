# The simulator: see docs/simulator.md. With `riscvTests`, its tests also run
# riscv-tests.
{ pkgs, riscvTests ? false }:

pkgs.rustPlatform.buildRustPackage ({
  pname = "devkit-simulator";
  version = "0.1.0";
  src = pkgs.lib.fileset.toSource {
    root = ../.;
    fileset = pkgs.lib.fileset.unions [
      ../tools/devkit_simulator/Cargo.toml
      ../tools/devkit_simulator/Cargo.lock
      ../tools/devkit_simulator/src
      ../tools/devkit_simulator/tests
      ../tools/devkit_console/protocol
      ../crates/lib/image/src/jpeg_code.rs
      (pkgs.lib.fileset.fileFilter (file: file.name == "protocol.rs") ../crates)
    ];
  };
  cargoRoot = "tools/devkit_simulator";
  buildAndTestSubdir = "tools/devkit_simulator";
  cargoLock = {
    lockFile = ../tools/devkit_simulator/Cargo.lock;
    outputHashes."lorius-media-interposer-0.1.0" = "sha256-ZA8V1W4+bBJMto31VrJtUEOYCWSaT93AynZF8ARM0Lw=";
  };
} // pkgs.lib.optionalAttrs riscvTests {
  DEVKIT_RISCV_TESTS = "${import ./riscv-tests.nix { inherit pkgs; }}";
})
