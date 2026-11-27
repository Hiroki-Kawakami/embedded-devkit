# Upstream Rust nightly from static.rust-lang.org, pinned by nix/rust-nightly.json
# (tools/rust_nightly/update.py), with rust-std for the given target triples.
{ pkgs, targets }:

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
in
pkgs.stdenv.mkDerivation {
  pname = "rust-nightly";
  version = pins.date;

  srcs = map (c: fetch c host) hostComponents
    ++ map (t: fetch "rust-std" t) targets
    ++ [ (fetch "rust-src" "*") ];
  sourceRoot = ".";

  nativeBuildInputs = lib.optionals pkgs.stdenv.isLinux [ pkgs.autoPatchelfHook ];
  buildInputs = lib.optionals pkgs.stdenv.isLinux [ pkgs.stdenv.cc.cc.lib pkgs.zlib ];

  dontConfigure = true;
  dontBuild = true;
  dontStrip = true;

  installPhase = ''
    runHook preInstall
    for component in */; do
      patchShebangs $component/install.sh
      $component/install.sh --prefix=$out --disable-ldconfig
    done
    runHook postInstall
  '';
}
