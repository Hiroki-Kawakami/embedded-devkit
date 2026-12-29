/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PIE loops of esp32p4.rs. They give the same pixels as those of simd.rs.
 */

    .section .rodata.devkit_gfx_mix565, "a"
    .balign 16
/* In the order that MIX565 reads them. */
devkit_gfx_mix565:
    .short 0x001f, 0x001f, 0x001f, 0x001f, 0x001f, 0x001f, 0x001f, 0x001f
    .short 16, 16, 16, 16, 16, 16, 16, 16
    .short -5, -5, -5, -5, -5, -5, -5, -5
    .short -5, -5, -5, -5, -5, -5, -5, -5
    .short 0x003f, 0x003f, 0x003f, 0x003f, 0x003f, 0x003f, 0x003f, 0x003f
    .short 16, 16, 16, 16, 16, 16, 16, 16
    .short 0x07e0, 0x07e0, 0x07e0, 0x07e0, 0x07e0, 0x07e0, 0x07e0, 0x07e0
    .short -11, -11, -11, -11, -11, -11, -11, -11
    .short 0x001f, 0x001f, 0x001f, 0x001f, 0x001f, 0x001f, 0x001f, 0x001f
    .short 16, 16, 16, 16, 16, 16, 16, 16
    .short 0xffe0, 0xffe0, 0xffe0, 0xffe0, 0xffe0, 0xffe0, 0xffe0, 0xffe0
    .short 6, 6, 6, 6, 6, 6, 6, 6

/* q3 = q1 over q0 by q7 = a5 and q6 = 32 - a5 in each field:
 * (front * a5 + back * (32 - a5) + 16) / 32, as mix565 does. SAR is 0, so that
 * the products are exact. VSLD.16 by a negative number shifts right and brings
 * the sign bit in, so every field is masked. t3 points to the constants, also
 * afterwards. */
.macro MIX565
    /* blue */
    esp.vld.128.ip q2, t3, 16
    esp.andq q4, q0, q2
    esp.andq q5, q1, q2
    esp.vmul.u16 q4, q4, q6
    esp.vmul.u16 q5, q5, q7
    esp.vadd.s16 q4, q4, q5
    esp.vld.128.ip q2, t3, 16
    esp.vadd.s16 q4, q4, q2
    esp.vld.128.ip q2, t3, 16
    esp.vsld.16 q3, q4, q2
    /* green */
    esp.vld.128.ip q2, t3, 16
    esp.vsld.16 q4, q0, q2
    esp.vsld.16 q5, q1, q2
    esp.vld.128.ip q2, t3, 16
    esp.andq q4, q4, q2
    esp.andq q5, q5, q2
    esp.vmul.u16 q4, q4, q6
    esp.vmul.u16 q5, q5, q7
    esp.vadd.s16 q4, q4, q5
    esp.vld.128.ip q2, t3, 16
    esp.vadd.s16 q4, q4, q2
    esp.vld.128.ip q2, t3, 16
    esp.andq q4, q4, q2
    esp.orq q3, q3, q4
    /* red */
    esp.vld.128.ip q2, t3, 16
    esp.vsld.16 q4, q0, q2
    esp.vsld.16 q5, q1, q2
    esp.vld.128.ip q2, t3, 16
    esp.andq q4, q4, q2
    esp.andq q5, q5, q2
    esp.vmul.u16 q4, q4, q6
    esp.vmul.u16 q5, q5, q7
    esp.vadd.s16 q4, q4, q5
    esp.vld.128.ip q2, t3, 16
    esp.vadd.s16 q4, q4, q2
    esp.vld.128.ip q2, t3, 16
    esp.andq q4, q4, q2
    esp.vld.128.ip q2, t3, -176
    esp.vsld.16 q4, q4, q2
    esp.orq q3, q3, q4
.endm

/* Lets PIE access memory that is not aligned, and loads q7, q6 and t3 for
 * MIX565. t4 is left at 4(sp), which is free. */
.macro SETUP_MIX565 a5
    addi sp, sp, -16
    esp.movx.r.cfg t6
    ori t6, t6, 3
    esp.movx.w.cfg t6
    li t6, 0
    esp.movx.w.sar t6
    li t6, 32
    sub t6, t6, \a5
    sh \a5, 0(sp)
    sh t6, 2(sp)
    mv t4, sp
    esp.vldbc.16.ip q7, t4, 2
    esp.vldbc.16.ip q6, t4, 2
    la t3, devkit_gfx_mix565
.endm

    .section .text.devkit_gfx_blend565, "ax"
    .global devkit_gfx_blend565
    .type devkit_gfx_blend565, @function
devkit_gfx_blend565:
    SETUP_MIX565 a4
1:
    esp.vld.128.ip q0, a1, 16
    esp.vld.128.ip q1, a2, 16
    MIX565
    esp.vst.128.ip q3, a0, 16
    addi a3, a3, -1
    bnez a3, 1b
    addi sp, sp, 16
    fence
    ret
    .size devkit_gfx_blend565, . - devkit_gfx_blend565

    .section .text.devkit_gfx_tint565, "ax"
    .global devkit_gfx_tint565
    .type devkit_gfx_tint565, @function
devkit_gfx_tint565:
    SETUP_MIX565 a3
    sh a2, 4(sp)
    esp.vldbc.16.ip q1, t4, 0
    mv a2, a0
1:
    esp.vld.128.ip q0, a2, 16
    MIX565
    esp.vst.128.ip q3, a0, 16
    addi a1, a1, -1
    bnez a1, 1b
    addi sp, sp, 16
    fence
    ret
    .size devkit_gfx_tint565, . - devkit_gfx_tint565

/* (pixel * (256 - a) + color * a) >> 8 in each byte. Both products of a byte
 * add in QACC and shift back by 8, rounded down: vxrm of CFG is 0 for that, and
 * SAR is 8. */
    .section .text.devkit_gfx_tint888, "ax"
    .global devkit_gfx_tint888
    .type devkit_gfx_tint888, @function
devkit_gfx_tint888:
    addi sp, sp, -16
    esp.movx.r.cfg t6
    andi t6, t6, ~0xf0
    ori t6, t6, 3
    esp.movx.w.cfg t6
    li t6, 8
    esp.movx.w.sar t6
    li t5, 256
    sub t5, t5, a3
    sb t5, 0(sp)
    sb a3, 1(sp)
    mv t4, sp
    esp.vldbc.8.ip q5, t4, 1
    esp.vldbc.8.ip q6, t4, 0
    esp.vld.128.ip q2, a2, 16
    esp.vld.128.ip q3, a2, 16
    esp.vld.128.ip q4, a2, 16
    mv a4, a0
1:
    .irp color, q2,q3,q4
    esp.vld.128.ip q0, a4, 16
    esp.zero.qacc
    esp.vmulas.u8.qacc q0, q5
    esp.vmulas.u8.qacc \color, q6
    esp.srcmb.u8.qacc q1, t6, 0
    esp.vst.128.ip q1, a0, 16
    .endr
    addi a1, a1, -1
    bnez a1, 1b
    addi sp, sp, 16
    fence
    ret
    .size devkit_gfx_tint888, . - devkit_gfx_tint888
