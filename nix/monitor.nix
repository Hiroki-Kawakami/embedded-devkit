# What shows and controls the program on a board: see docs/console.md.
{ pkgs }:

pkgs.rustPlatform.buildRustPackage {
  pname = "devkit-monitor";
  version = "0.1.0";
  src = pkgs.lib.fileset.toSource {
    root = ../.;
    fileset = pkgs.lib.fileset.unions [
      ../tools/devkit_monitor/Cargo.toml
      ../tools/devkit_monitor/Cargo.lock
      ../tools/devkit_monitor/src
      ../tools/devkit_console/Cargo.toml
      ../tools/devkit_console/src
      ../crates/devkit/src/console/protocol.rs
    ];
  };
  cargoRoot = "tools/devkit_monitor";
  buildAndTestSubdir = "tools/devkit_monitor";
  cargoLock.lockFile = ../tools/devkit_monitor/Cargo.lock;
}
