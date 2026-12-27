# mkShell for projects using embedded-devkit: the toolchains and host tools of the
# given SoCs, the devkit CLI, and the environment it reads (DEVKIT_SRC,
# DEVKIT_TOOLCHAINS, DEVKIT_HOST_TOOLS). What each SoC and arch needs is in
# platforms.nix.
{ nixpkgs, src }:

let
  platforms = import ./platforms.nix;
in
rec {
  allSocs = builtins.attrNames platforms.socs;

  # Runs the CLI from $DEVKIT_SRC, so it always matches the crates it builds.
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
    '';

  # `archs`, if given, limits the toolchains to those of the SoCs' archs that
  # the project builds for. `resources` adds the tool that makes the resources
  # of crates. `cockpit` adds the window of a program where there is one, on macOS.
  mkShell = { system, socs, archs ? null, resources ? false, cockpit ? true, packages ? [ ], shellHook ? "" }:
    let
      pkgs = import nixpkgs { inherit system; };
      lib = pkgs.lib;

      socInfo = s: platforms.socs.${s} or (throw "soc `${s}` is not in nix/platforms.nix");
      archInfo = a: platforms.archs.${a} or (throw "arch `${a}` is not in nix/platforms.nix");
      socArchs = lib.unique (lib.concatMap (s: (socInfo s).archs) socs);
      chosen = if archs == null then socArchs
        else map (a: if builtins.elem a socArchs then a else throw "arch `${a}` is not one of the socs'") archs;
      nightlyArchs = builtins.filter (a: (archInfo a).toolchain == "nightly") chosen;
      isCustom = a: (archInfo a) ? target_spec;

      nightly = import ./rust.nix {
        inherit pkgs;
        targets = lib.unique (map (a: (archInfo a).triple) (builtins.filter (a: !isCustom a) nightlyArchs));
        customTargets = lib.listToAttrs (map (a: lib.nameValuePair (archInfo a).triple
          # On its own in the store, so that other changes do not rebuild the toolchain.
          (builtins.path { path = (archInfo a).target_spec; name = "target.json"; }))
          (builtins.filter isCustom nightlyArchs));
      };
      toolchains = (pkgs.formats.toml { }).generate "devkit-toolchains.toml" {
        nightly = {
          rustc = "${nightly}/bin/rustc";
          rustdoc = "${nightly}/bin/rustdoc";
          clippy-driver = "${nightly}/bin/clippy-driver";
        };
      };

      console = import ./console.nix { inherit pkgs; };
      # By path rather than on PATH, as some have the same name: several OpenOCDs.
      hostTools = {
        "devkit-cockpit" = "${import ./cockpit.nix { inherit pkgs; }}/bin/devkit-cockpit";
        "devkit-console-python" = "${console}/lib/libdevkit_console${pkgs.stdenv.hostPlatform.extensions.sharedLibrary}";
        "devkit-console-serial" = "${console}/bin/devkit-console-serial";
        "devkit-resgen" ="${import ./resgen.nix { inherit pkgs; }}/bin/devkit-resgen";
        "devkit-simulator" = "${import ./simulator.nix { inherit pkgs; }}/bin/devkit-simulator";
        "esptool" = "${pkgs.esptool}/bin/esptool";
        "llvm-symbolizer" = "${pkgs.llvm}/bin/llvm-symbolizer";
        "openocd-raspberrypi" = "${import ./openocd-raspberrypi.nix { inherit pkgs; }}/libexec/openocd/openocd";
        "picotool" = "${pkgs.picotool}/bin/picotool";
      };
      toolNames = lib.unique ([ "devkit-console-python" "devkit-console-serial" "llvm-symbolizer" ]
        ++ lib.concatMap (s: (socInfo s).tools) socs ++ lib.optional resources "devkit-resgen"
        ++ lib.optional (cockpit && pkgs.stdenv.hostPlatform.isDarwin) "devkit-cockpit");
      tools = (pkgs.formats.toml { }).generate "devkit-host-tools.toml"
        (lib.genAttrs toolNames (t: hostTools.${t} or (throw "host tool `${t}` is not known")));
    in
    pkgs.mkShell {
      packages = [ nightly (devkitCli pkgs) pkgs.nickel ] ++ packages;
      DEVKIT_SRC = "${src}";
      DEVKIT_TOOLCHAINS = "${toolchains}";
      DEVKIT_HOST_TOOLS = "${tools}";
      inherit shellHook;
    };
}
