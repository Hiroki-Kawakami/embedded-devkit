# What each SoC and arch needs in a devShell: lib.nix takes the archs and host
# tools of the SoCs, and the toolchain and target of each arch.
{
  archs = {
    armv6m = {
      triple = "thumbv6m-devkit-none-eabi";
      toolchain = "nightly";
      target_spec = ../crates/arch/armv6m/thumbv6m-devkit-none-eabi.json;
    };
    armv8m = {
      triple = "thumbv8m.main-none-eabihf";
      toolchain = "nightly";
    };
    rv32imac = {
      triple = "riscv32imac-unknown-none-elf";
      toolchain = "nightly";
    };
    rv32imafc = {
      triple = "riscv32imafc-unknown-none-elf";
      toolchain = "nightly";
    };
  };

  socs = {
    esp32c6 = {
      archs = [ "rv32imac" ];
      tools = [ "esptool" ];
    };
    esp32p4 = {
      archs = [ "rv32imafc" ];
      tools = [ "esptool" ];
    };
    rp2040 = {
      archs = [ "armv6m" ];
      tools = [ "openocd-raspberrypi" "picotool" ];
    };
    rp2350 = {
      archs = [ "armv8m" "rv32imac" ];
      tools = [ "openocd-raspberrypi" "picotool" ];
    };
    sim = {
      archs = [ "rv32imac" "rv32imafc" ];
      tools = [ "devkit-simulator" ];
    };
  };
}
