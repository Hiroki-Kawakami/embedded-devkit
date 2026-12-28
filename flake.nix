{
  description = "Embedded development environment";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    let
      devkitLib = import ./nix/lib.nix { inherit nixpkgs; src = ./.; };
    in
    {
      lib = { inherit (devkitLib) mkShell; };
    } // flake-utils.lib.eachSystem [ "aarch64-darwin" "x86_64-linux" "aarch64-linux" ] (system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        packages.devkit = devkitLib.devkitCli pkgs;

        checks.simulator = import ./nix/simulator.nix { inherit pkgs; riscvTests = true; };

        devShells.default = devkitLib.mkShell {
          inherit system;
          socs = devkitLib.allSocs;
          resources = true;
          packages = [ pkgs.python3 pkgs.git ];
          # Inside this repository, crates come from the working tree rather than the flake's store copy.
          shellHook = ''
            root="$(git rev-parse --show-toplevel 2>/dev/null)"
            if [ -f "$root/crates/devkit/devkit.ncl" ]; then export DEVKIT_SRC="$root"; fi
          '';
        };
      });
}
