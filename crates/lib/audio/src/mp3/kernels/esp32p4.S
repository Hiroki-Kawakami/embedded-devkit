/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PIE loops of esp32p4.rs. They give the same integers as scalar.rs.
 */

    .section .text.devkit_mp3, "ax"

/* Lets PIE access memory that is not aligned. The others need SAR at 0 for
 * that, and leave it so. */
    .balign 4
    .global devkit_mp3_prepare
    .type devkit_mp3_prepare, @function
devkit_mp3_prepare:
    esp.movx.r.cfg t6
    ori t6, t6, 3
    esp.movx.w.cfg t6
    li t6, 0
    esp.movx.w.sar t6
    ret
    .size devkit_mp3_prepare, .-devkit_mp3_prepare

/* t5 + t6 to out, out += 4 */
.macro DOT_STORE
    esp.srs.s.xacc t6, t3
    add t5, t5, t6
    sw t5, 0(a0)
    addi a0, a0, 4
.endm

    .balign 4
    .global devkit_mp3_dot16
    .type devkit_mp3_dot16, @function
devkit_mp3_dot16:
    esp.vld.128.ip q0, a1, 16
    esp.vld.128.ip q1, a1, 16
    esp.vld.128.ip q2, a2, 16
    esp.vld.128.ip q3, a2, 16
    li t3, 16
    li t4, 0
1:
    esp.zero.xacc
    esp.vld.128.ip q6, a3, 16
    esp.vmulas.s16.xacc.ld.ip q7, a3, 16, q0, q6
    esp.vmulas.s16.xacc.ld.ip q6, a3, 16, q1, q7
    esp.srs.s.xacc t5, t4
    esp.zero.xacc
    esp.vmulas.s16.xacc.ld.ip q7, a3, -48, q0, q6
    esp.vmulas.s16.xacc.ld.ip q6, a3, 16, q1, q7
    esp.vmulas.s16.xacc.ld.ip q7, a3, 48, q2, q6
    esp.vmulas.s16.xacc q3, q7
    DOT_STORE
    addi a4, a4, -1
    bnez a4, 1b
    ret
    .size devkit_mp3_dot16, .-devkit_mp3_dot16

    .balign 4
    .global devkit_mp3_dot24
    .type devkit_mp3_dot24, @function
devkit_mp3_dot24:
    esp.vld.128.ip q0, a1, 16
    esp.vld.128.ip q1, a1, 16
    esp.vld.128.ip q2, a1, 16
    esp.vld.128.ip q3, a2, 16
    esp.vld.128.ip q4, a2, 16
    esp.vld.128.ip q5, a2, 16
    li t3, 16
    li t4, 0
1:
    esp.zero.xacc
    esp.vld.128.ip q6, a3, 16
    esp.vmulas.s16.xacc.ld.ip q7, a3, 16, q0, q6
    esp.vmulas.s16.xacc.ld.ip q6, a3, 16, q1, q7
    esp.vmulas.s16.xacc.ld.ip q7, a3, 16, q2, q6
    esp.srs.s.xacc t5, t4
    esp.zero.xacc
    esp.vmulas.s16.xacc.ld.ip q6, a3, 16, q0, q7
    esp.vmulas.s16.xacc.ld.ip q7, a3, -80, q1, q6
    esp.vmulas.s16.xacc.ld.ip q6, a3, 16, q2, q7
    esp.vmulas.s16.xacc.ld.ip q7, a3, 16, q3, q6
    esp.vmulas.s16.xacc.ld.ip q6, a3, 64, q4, q7
    esp.vmulas.s16.xacc q5, q6
    DOT_STORE
    addi a4, a4, -1
    bnez a4, 1b
    ret
    .size devkit_mp3_dot24, .-devkit_mp3_dot24

/* q6/q7 += the 32-bit products of 8 x s16 at t3 + off and at a3; a3 += 16 */
.macro WROW off
    addi t5, t3, \off
    esp.vld.128.ip q0, t5, 0
    esp.vld.128.ip q1, a3, 16
    esp.vmul.s32.s16xs16 q2, q3, q0, q1
    esp.vadd.s32 q6, q6, q2
    esp.vadd.s32 q7, q7, q3
.endm

/* The rows of WINDOW_SPLIT in order, at WINDOW_OFF * 2 bytes. */
.macro WPASS
    WROW 0
    WROW 192
    WROW 256
    WROW 448
    WROW 512
    WROW 704
    WROW 768
    WROW 960
    WROW 1024
    WROW 1216
    WROW 1280
    WROW 1472
    WROW 1536
    WROW 1728
    WROW 1792
    WROW 1984
    WROW 768
    WROW 960
    WROW 1024
    WROW 1216
    WROW 960
    WROW 1024
.endm

/* Without the fence at the end, a scalar load right after the call can still see
 * the old contents (seen on revision 1). */
    .balign 4
    .global devkit_mp3_window
    .type devkit_mp3_window, @function
devkit_mp3_window:
    li t4, 4
    li t6, 16
1:
    esp.zero.q q6
    esp.zero.q q7
    li t5, 0
    esp.movx.w.sar t5
    mv t3, a1
    WPASS
    addi a3, a3, -352
    esp.movx.w.sar t6
    mv t3, a2
    WPASS
    esp.vst.128.ip q6, a0, 16
    esp.vst.128.ip q7, a0, 16
    addi a1, a1, 16
    addi a2, a2, 16
    addi t4, t4, -1
    bnez t4, 1b
    li t5, 0
    esp.movx.w.sar t5
    fence
    ret
    .size devkit_mp3_window, .-devkit_mp3_window
