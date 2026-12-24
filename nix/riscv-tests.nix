# The ELFs of riscv-tests for what tools/devkit_simulator executes: RV32IMAFC in
# machine mode. clang, as a cross GCC is not in the binary cache for all hosts.
#
# Left out are the tests of what the simulator does not have: misaligned
# accesses, debug triggers and minstret.
{ pkgs }:

pkgs.stdenvNoCC.mkDerivation {
  pname = "riscv-tests";
  version = "0-unstable-2026-12-18";
  src = pkgs.fetchFromGitHub {
    owner = "riscv-software-src";
    repo = "riscv-tests";
    rev = "d11abcf43810c3f3abcb3e033d4b7de165cd07e7";
    fetchSubmodules = true;
    hash = "sha256-4zkh1nckqSvSpSMjiFB63fPvFwgpIF3ncxddANxETqg=";
  };
  nativeBuildInputs = [ pkgs.llvmPackages.clang-unwrapped pkgs.llvmPackages.lld ];
  dontConfigure = true;
  buildPhase = ''
    runHook preBuild
    mkdir elfs
    for set in rv32ui rv32um rv32ua rv32uf rv32uc rv32mi; do
      for source in isa/$set/*.S; do
        clang --target=riscv32-unknown-elf -march=rv32g -mabi=ilp32 -mno-relax -static -nostdlib -nostartfiles \
          -fuse-ld=lld -Ienv/p -Iisa/macros/scalar -Tenv/p/link.ld "$source" -o "elfs/$set-$(basename "$source" .S)"
      done
    done
    rm elfs/{rv32ui-ma_data,rv32mi-breakpoint,rv32mi-instret_overflow,rv32mi-zicntr}
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    cp -r elfs $out
    runHook postInstall
  '';
  dontFixup = true;
}
