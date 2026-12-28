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
      ../tools/devkit_simulator/src/view/protocol.rs
      ../crates/devkit/src/console/protocol.rs
    ];
  };
  cargoRoot = "tools/devkit_cockpit";
  buildAndTestSubdir = "tools/devkit_cockpit";
  cargoLock = {
    lockFile = ../tools/devkit_cockpit/Cargo.lock;
    # Of one source, which all crates of Lorius come from.
    outputHashes."lorius-0.1.0" = "sha256-ZA8V1W4+bBJMto31VrJtUEOYCWSaT93AynZF8ARM0Lw=";
  };
  buildInputs = [ pkgs.apple-sdk_27 ];
}
