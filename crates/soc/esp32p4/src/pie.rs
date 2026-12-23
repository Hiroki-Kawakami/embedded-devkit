/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PIE, the vector unit of the cores: its instructions for `global_asm!`, and
 * its registers as the extra ones that the arch keeps for each thread.
 */

use arch::thread::EXTRA_AREA_SIZE;

/// The assembler does not know PIE. As the first string of a `global_asm!`,
/// this defines the instructions of it that are used here as macros, named and
/// written as in the manual. They take x registers by the names s0, s1, a0 to
/// a5, s8 to s11 and t3 to t6 only, and offsets are not checked.
#[macro_export]
macro_rules! pie_instructions {
    () => {
        r"
.ifndef PIE_INSTRUCTIONS
.equ PIE_INSTRUCTIONS, 1
.equ PIE_s0, 0
.equ PIE_s1, 1
.equ PIE_a0, 2
.equ PIE_a1, 3
.equ PIE_a2, 4
.equ PIE_a3, 5
.equ PIE_a4, 6
.equ PIE_a5, 7
.equ PIE_s8, 8
.equ PIE_s9, 9
.equ PIE_s10, 10
.equ PIE_s11, 11
.equ PIE_t3, 12
.equ PIE_t4, 13
.equ PIE_t5, 14
.equ PIE_t6, 15
.equ PIE_q0, 0
.equ PIE_q1, 1
.equ PIE_q2, 2
.equ PIE_q3, 3
.equ PIE_q4, 4
.equ PIE_q5, 5
.equ PIE_q6, 6
.equ PIE_q7, 7

.macro PIE_Q_X_OFFSET base, q, x, n
    .4byte \base | PIE_\q << 10 | PIE_\x << 15 | ((\n) & 1) << 9 | ((\n) >> 1 & 15) << 20 | ((\n) >> 5 & 7) << 28
.endm
.macro esp.vld.128.ip q, x, offset
    PIE_Q_X_OFFSET 0x0200203b, \q, \x, (\offset) >> 4
.endm
.macro esp.vst.128.ip q, x, offset
    PIE_Q_X_OFFSET 0x8200203b, \q, \x, (\offset) >> 4
.endm
.macro esp.vldbc.16.ip q, x, offset
    PIE_Q_X_OFFSET 0x8600203b, \q, \x, (\offset) >> 1
.endm
.macro esp.vldbc.8.ip q, x, offset
    PIE_Q_X_OFFSET 0x0600203b, \q, \x, \offset
.endm

.macro PIE_QACC_OFFSET base, x, n
    .4byte \base | PIE_\x << 15 | ((\n) & 15) << 9 | ((\n) >> 4 & 15) << 20
.endm
.macro esp.ld.qacc.l.l.128.ip x, offset
    PIE_QACC_OFFSET 0x2000403b, \x, (\offset) >> 4
.endm
.macro esp.ld.qacc.l.h.128.ip x, offset
    PIE_QACC_OFFSET 0x0000403b, \x, (\offset) >> 4
.endm
.macro esp.ld.qacc.h.l.128.ip x, offset
    PIE_QACC_OFFSET 0x6000403b, \x, (\offset) >> 4
.endm
.macro esp.ld.qacc.h.h.128.ip x, offset
    PIE_QACC_OFFSET 0x4000403b, \x, (\offset) >> 4
.endm
.macro esp.st.qacc.l.l.128.ip x, offset
    PIE_QACC_OFFSET 0xa000403b, \x, (\offset) >> 4
.endm
.macro esp.st.qacc.l.h.128.ip x, offset
    PIE_QACC_OFFSET 0x8000403b, \x, (\offset) >> 4
.endm
.macro esp.st.qacc.h.l.128.ip x, offset
    PIE_QACC_OFFSET 0xe000403b, \x, (\offset) >> 4
.endm
.macro esp.st.qacc.h.h.128.ip x, offset
    PIE_QACC_OFFSET 0xc000403b, \x, (\offset) >> 4
.endm

.macro PIE_STATE_OFFSET base, x, n
    .4byte \base | PIE_\x << 15 | ((\n) & 7) << 10 | ((\n) >> 3 & 15) << 20 | ((\n) >> 7 & 1) << 30
.endm
.macro esp.ld.ua.state.ip x, offset
    PIE_STATE_OFFSET 0x2000413b, \x, (\offset) >> 4
.endm
.macro esp.st.ua.state.ip x, offset
    PIE_STATE_OFFSET 0xa000413b, \x, (\offset) >> 4
.endm
.macro esp.st.u.xacc.ip x, offset
    PIE_STATE_OFFSET 0x200041bb, \x, (\offset) >> 3
.endm
.macro esp.ld.xacc.ip x, offset
    .4byte 0x2000433b | PIE_\x << 15 | ((\offset) >> 3 & 7) << 10 | ((\offset) >> 6 & 15) << 20 | ((\offset) >> 10 & 1) << 31
.endm

.macro PIE_Q_Q_Q base, d, a, b
    .4byte \base | PIE_\d << 7 | PIE_\b << 26 | PIE_\a << 29
.endm
.macro esp.andq d, a, b
    PIE_Q_Q_Q 0x0004205f, \d, \a, \b
.endm
.macro esp.orq d, a, b
    PIE_Q_Q_Q 0x0000205f, \d, \a, \b
.endm
.macro esp.vmul.u16 d, a, b
    PIE_Q_Q_Q 0x0004bc5f, \d, \a, \b
.endm
.macro esp.vadd.s16 d, a, b
    .4byte 0x0284065f | PIE_\d << 20 | PIE_\b << 26 | PIE_\a << 29
.endm
.macro esp.vsld.16 d, a, b
    .4byte 0x0020005f | PIE_\d << 10 | PIE_\a << 26 | (PIE_\b & 3) << 24 | (PIE_\b >> 2) << 19
.endm

.macro esp.zero.qacc
    .4byte 0x0000025b
.endm
.macro esp.vmulas.u8.qacc a, b
    .4byte 0x02c4005f | PIE_\b << 26 | PIE_\a << 29
.endm
.macro esp.srcmb.u8.qacc d, x, saturate
    .4byte 0x1800203b | PIE_\d << 10 | PIE_\x << 15 | \saturate << 29
.endm

.macro esp.movx.r.cfg x
    .4byte 0x80d0005f | PIE_\x << 7
.endm
.macro esp.movx.r.sar x
    .4byte 0x80b0005f | PIE_\x << 7
.endm
.macro esp.movx.r.sar.bytes x
    .4byte 0x88b0005f | PIE_\x << 7
.endm
.macro esp.movx.r.fft.bit.width x
    .4byte 0x84d0005f | PIE_\x << 7
.endm
.macro esp.movx.w.cfg x
    .4byte 0x90d0005f | PIE_\x << 15
.endm
.macro esp.movx.w.sar x
    .4byte 0x90b0005f | PIE_\x << 15
.endm
.macro esp.movx.w.sar.bytes x
    .4byte 0x98b0005f | PIE_\x << 15
.endm
.macro esp.movx.w.fft.bit.width x
    .4byte 0x94d0005f | PIE_\x << 15
.endm
.endif
"
    };
}

/// q0 to q7, QACC, UA_STATE, XACC with the short registers after it, and CFG.
const AREA_SIZE: usize = 8 * 16 + 4 * 16 + 16 + 8 + 4;
const _: () = assert!(AREA_SIZE <= EXTRA_AREA_SIZE);

// The state of the unit is a CSR of 2 bits, with the values of mstatus.FS. Any
// instruction of PIE makes it Dirty, also those that only read.
core::arch::global_asm!(
    crate::pie_instructions!(),
    ".equ PIE_STATE, 0x7f2",
    ".section .code.kernel.__devkit_extra, \"ax\"",
    ".global __devkit_extra_off",
    "__devkit_extra_off:",
    "csrrwi a0, PIE_STATE, 0",
    "andi a0, a0, 3",
    "ret",
    ".global __devkit_extra_on",
    "__devkit_extra_on:",
    "csrw PIE_STATE, a0",
    "ret",
    ".global __devkit_extra_save",
    "__devkit_extra_save:",
    "csrwi PIE_STATE, 1",
    ".irp q, q0,q1,q2,q3,q4,q5,q6,q7",
    "esp.vst.128.ip \\q, a0, 16",
    ".endr",
    "esp.st.qacc.l.l.128.ip a0, 16",
    "esp.st.qacc.l.h.128.ip a0, 16",
    "esp.st.qacc.h.l.128.ip a0, 16",
    "esp.st.qacc.h.h.128.ip a0, 16",
    "esp.st.ua.state.ip a0, 16",
    // XACC has 5 bytes, and this writes 8.
    "esp.st.u.xacc.ip a0, 0",
    "esp.movx.r.sar a1",
    "sb a1, 5(a0)",
    "esp.movx.r.sar.bytes a1",
    "sb a1, 6(a0)",
    "esp.movx.r.fft.bit.width a1",
    "sb a1, 7(a0)",
    "esp.movx.r.cfg a1",
    "sw a1, 8(a0)",
    "csrwi PIE_STATE, 0",
    "ret",
    ".global __devkit_extra_restore",
    "__devkit_extra_restore:",
    "csrwi PIE_STATE, 1",
    ".irp q, q0,q1,q2,q3,q4,q5,q6,q7",
    "esp.vld.128.ip \\q, a0, 16",
    ".endr",
    "esp.ld.qacc.l.l.128.ip a0, 16",
    "esp.ld.qacc.l.h.128.ip a0, 16",
    "esp.ld.qacc.h.l.128.ip a0, 16",
    "esp.ld.qacc.h.h.128.ip a0, 16",
    "esp.ld.ua.state.ip a0, 16",
    "esp.ld.xacc.ip a0, 0",
    "lbu a1, 5(a0)",
    "esp.movx.w.sar a1",
    "lbu a1, 6(a0)",
    "esp.movx.w.sar.bytes a1",
    "lbu a1, 7(a0)",
    "esp.movx.w.fft.bit.width a1",
    "lw a1, 8(a0)",
    "esp.movx.w.cfg a1",
    "csrwi PIE_STATE, 0",
    "ret",
);
