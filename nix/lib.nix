# mkShell for projects using embedded-devkit: the toolchains and host tools of the
# given SoCs, the devkit CLI, and the environment it reads (DEVKIT_SRC,
# DEVKIT_TOOLCHAINS, DEVKIT_HOST_TOOLS).
{ nixpkgs, src }:

let
  readToml = path: builtins.fromTOML (builtins.readFile path);
  socInfo = name: readToml "${src}/crates/soc/${name}/soc.toml";
  archInfo = name: readToml "${src}/crates/arch/${name}/arch.toml";
in
rec {
  allSocs = builtins.filter (name: builtins.pathExists "${src}/crates/soc/${name}/soc.toml")
    (builtins.attrNames (builtins.readDir "${src}/crates/soc"));

  # Runs the CLI from $DEVKIT_SRC, so it always matches the crates it links.
  devkitCli = pkgs:
    let
      script = pkgs.writeShellScript "devkit" ''
        : "''${DEVKIT_SRC:?is not set; run inside the devShell}"
        PYTHONPATH="$DEVKIT_SRC/tools" exec ${pkgs.python3}/bin/python3 -P -s -m devkit_cli "$@"
      '';
    in
    pkgs.runCommandLocal "devkit-cli" { } ''
      mkdir -p $out/bin
      ln -s ${script} $out/bin/devkit
      ln -s ${script} $out/bin/cargo-devkit
    '';

  mkShell = { system, socs, packages ? [ ], shellHook ? "" }:
    let
      pkgs = import nixpkgs { inherit system; };
      lib = pkgs.lib;

      archs = lib.unique (lib.concatMap (s: (socInfo s).config.arch.values) socs);
      nightlyArchs = builtins.filter (a: (archInfo a).toolchain == "nightly") archs;
      isCustom = a: (archInfo a) ? target-spec;

      nightly = import ./rust.nix {
        inherit pkgs;
        targets = lib.unique (map (a: (archInfo a).triple) (builtins.filter (a: !isCustom a) nightlyArchs));
        customTargets = lib.listToAttrs (map (a: lib.nameValuePair (archInfo a).triple
          # On its own in the store, so that other changes do not rebuild the toolchain.
          (builtins.path { path = src + "/crates/arch/${a}/${(archInfo a).target-spec}"; name = "target.json"; }))
          (builtins.filter isCustom nightlyArchs));
      };
      toolchains = (pkgs.formats.toml { }).generate "devkit-toolchains.toml" {
        nightly = { rustc = "${nightly}/bin/rustc"; rustdoc = "${nightly}/bin/rustdoc"; };
      };

      # By path rather than on PATH, as some have the same name: several OpenOCDs.
      hostTools = {
        "esptool" = "${pkgs.esptool}/bin/esptool";
        "openocd-raspberrypi" = "${import ./openocd-raspberrypi.nix { inherit pkgs; }}/libexec/openocd/openocd";
        "picotool" = "${pkgs.picotool}/bin/picotool";
      };
      toolNames = lib.unique (lib.concatMap (s: (socInfo s).host-tools or [ ]) socs);
      tools = (pkgs.formats.toml { }).generate "devkit-host-tools.toml"
        (lib.genAttrs toolNames (t: hostTools.${t} or (throw "host tool `${t}` is not known")));
    in
    pkgs.mkShell {
      packages = [ nightly (devkitCli pkgs) ] ++ packages;
      DEVKIT_SRC = "${src}";
      DEVKIT_TOOLCHAINS = "${toolchains}";
      DEVKIT_HOST_TOOLS = "${tools}";
      inherit shellHook;
    };
}
