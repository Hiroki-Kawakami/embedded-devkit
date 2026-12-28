# Raspberry Pi's OpenOCD, as built for pico-sdk-tools, which has the RP2350.
# The binary finds its scripts next to itself, so they stay together in libexec.
{ pkgs }:

let
  lib = pkgs.lib;
  version = "0.12.0+dev";
  release = "v2.3.1-0";
  archives = {
    "aarch64-darwin" = { name = "mac.zip"; sha256 = "0p830n713vmc7vqhi85w0pzrbal4zaiizz15shzksqd412mswb21"; };
    "x86_64-linux" = { name = "x86_64-lin.tar.gz"; sha256 = "039vby1ng5whj4hhlqd0lig7c0zqyw9sil0p1kjwfmh366xx8akv"; };
    "aarch64-linux" = { name = "aarch64-lin.tar.gz"; sha256 = "1xfz38lwjp27336dvaq93sj7fj38qsddabx7qnzqax529kbmcbbv"; };
  };
  system = pkgs.stdenv.hostPlatform.system;
  archive = archives.${system} or (throw "openocd-raspberrypi: unsupported system ${system}");
in
pkgs.stdenv.mkDerivation {
  pname = "openocd-raspberrypi";
  inherit version;

  src = pkgs.fetchurl {
    url = "https://github.com/raspberrypi/pico-sdk-tools/releases/download/${release}/openocd-${version}-${archive.name}";
    inherit (archive) sha256;
  };
  sourceRoot = ".";

  nativeBuildInputs = [ pkgs.unzip ] ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.autoPatchelfHook ];
  buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isLinux [ pkgs.libusb1 pkgs.hidapi pkgs.libftdi1 ];

  dontConfigure = true;
  dontBuild = true;
  dontStrip = true;

  installPhase = ''
    runHook preInstall
    mkdir -p $out/libexec/openocd
    cp -R openocd scripts $out/libexec/openocd/
    ${lib.optionalString pkgs.stdenv.hostPlatform.isDarwin "cp *.dylib $out/libexec/openocd/"}
    runHook postInstall
  '';
}
