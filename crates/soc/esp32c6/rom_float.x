/*
 * What the compiler calls for arithmetic of `f32` and `f64`, as far as the boot
 * ROM has a faster version than compiler_builtins and arch_riscv. The addresses
 * are those of esp32c6.rom.rvfp.ld of ESP-IDF.
 */

__addsf3 = 0x400009f8;
__subsf3 = 0x40000a78;
__mulsf3 = 0x40000a68;

__adddf3 = 0x400009f4;
__subdf3 = 0x40000a74;
__muldf3 = 0x40000a64;
__eqdf2 = 0x400009fc;
__nedf2 = 0x40000a6c;
__ltdf2 = 0x40000a5c;
__ledf2 = 0x40000a54;
__gtdf2 = 0x40000a4c;
__gedf2 = 0x40000a44;
