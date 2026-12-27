# What the CLI reaches the program on a board with, and shows it: a process that
# shares its port, and a Python module. See docs/console.md.
{ pkgs }:

pkgs.rustPlatform.buildRustPackage {
  pname = "devkit-console";
  version = "0.1.0";
  src = pkgs.lib.fileset.toSource {
    root = ../.;
    fileset = pkgs.lib.fileset.unions [
      ../tools/devkit_console/Cargo.toml
      ../tools/devkit_console/Cargo.lock
      ../tools/devkit_console/protocol
      ../tools/devkit_console/python
      ../tools/devkit_console/serial
      ../crates/devkit/src/console/protocol.rs
    ];
  };
  cargoRoot = "tools/devkit_console";
  buildAndTestSubdir = "tools/devkit_console";
  cargoLock.lockFile = ../tools/devkit_console/Cargo.lock;
  cargoBuildFlags = [ "--workspace" ];
  cargoTestFlags = [ "--workspace" ];
  nativeBuildInputs = [ pkgs.python3 ];
}
