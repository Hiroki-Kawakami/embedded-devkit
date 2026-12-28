/*
 * What the compiler calls for arithmetic of `f64`, as far as the boot ROM has a
 * faster version than compiler_builtins. The addresses are those of
 * esp32p4.rom.eco0_4.rvfp.ld of ESP-IDF, for revisions before 3.
 */

__adddf3 = 0x4fc00868;
__subdf3 = 0x4fc008ac;
__muldf3 = 0x4fc008a4;
