# The window of a program: see docs/cockpit.md. Only for macOS.
{ pkgs }:

pkgs.rustPlatform.buildRustPackage {
  pname = "devkit-cockpit";
  version = "0.1.0";
  src = pkgs.lib.fileset.toSource {
    root = ../.;
    fileset = pkgs.lib.fileset.unions [
      ../tools/devkit_cockpit/Cargo.toml
      ../tools/devkit_cockpit/Cargo.lock
      ../tools/devkit_cockpit/src
      ../tools/devkit_console/protocol
      ../crates/devkit/src/console/protocol.rs
    ];
  };
  cargoRoot = "tools/devkit_cockpit";
  buildAndTestSubdir = "tools/devkit_cockpit";
  cargoLock = {
    lockFile = ../tools/devkit_cockpit/Cargo.lock;
    # Of one source, which all crates of Lorius come from.
    outputHashes."lorius-0.1.0" = "sha256-ndwSRE6lhoBzd227+9ae0c+kIi4tHw3oqEZ4L0Sv1OU=";
  };
  buildInputs = [ pkgs.apple-sdk_26 ];
}
