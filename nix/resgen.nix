# The tool that makes resources: see docs/resources.md.
{ pkgs }:

pkgs.rustPlatform.buildRustPackage {
  pname = "devkit-resgen";
  version = "0.1.0";
  src = pkgs.lib.fileset.toSource {
    root = ../.;
    fileset = pkgs.lib.fileset.unions [
      ../tools/devkit_resgen/Cargo.toml
      ../tools/devkit_resgen/Cargo.lock
      ../tools/devkit_resgen/src
      ../crates/lib/gfx/src/format.rs
    ];
  };
  cargoRoot = "tools/devkit_resgen";
  buildAndTestSubdir = "tools/devkit_resgen";
  cargoLock.lockFile = ../tools/devkit_resgen/Cargo.lock;
  nativeBuildInputs = [ pkgs.pkg-config ];
  buildInputs = [ pkgs.freetype ];
}
