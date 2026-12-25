/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Instructions in the form that `Hart` executes, and the cache of them.
 */

use super::Isa;
use crate::memory::{PAGE_BITS, PAGE_SIZE};

/// Where writes to x0 go, so that it stays 0.
const DISCARD: u8 = 32;
/// The rounding mode that means the one in `frm`.
pub const DYNAMIC: u32 = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Op {
    /// Not decoded yet.
    Decode,
    /// What follows the last instruction of a page.
    PageEnd,
    /// In place of an instruction with a breakpoint.
    Halt,
    /// `imm` is the instruction.
    Illegal,
    Li,
    Jal,
    Jalr,
    Beq,
    Bne,
    Blt,
    Bge,
    Bltu,
    Bgeu,
    Lb,
    Lh,
    Lw,
    Lbu,
    Lhu,
    Sb,
    Sh,
    Sw,
    Addi,
    Slti,
    Sltiu,
    Xori,
    Ori,
    Andi,
    Slli,
    Srli,
    Srai,
    Add,
    Sub,
    Sll,
    Slt,
    Sltu,
    Xor,
    Srl,
    Sra,
    Or,
    And,
    Mul,
    Mulh,
    Mulhsu,
    Mulhu,
    Div,
    Divu,
    Rem,
    Remu,
    Fence,
    FenceI,
    Ecall,
    Ebreak,
    Mret,
    Wfi,
    /// `imm` is the instruction.
    Csr,
    Lr,
    Sc,
    AmoSwap,
    AmoAdd,
    AmoXor,
    AmoAnd,
    AmoOr,
    AmoMin,
    AmoMax,
    AmoMinu,
    AmoMaxu,
    Flw,
    Fsw,
    /// Of these, `imm` is the rounding mode, and the third operand << 8.
    Fmadd,
    Fmsub,
    Fnmsub,
    Fnmadd,
    Fadd,
    Fsub,
    Fmul,
    Fdiv,
    Fsqrt,
    FcvtWS,
    FcvtWuS,
    FcvtSW,
    FcvtSWu,
    Fsgnj,
    Fsgnjn,
    Fsgnjx,
    Fmin,
    Fmax,
    Feq,
    Flt,
    Fle,
    Fclass,
    FmvXW,
    FmvWX,
}

/// The target of jumps and branches is in `imm`, as an address.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Insn {
    pub op: Op,
    pub rd: u8,
    pub rs1: u8,
    /// And above its 5 bits, the length in halfwords.
    rs2: u8,
    pub imm: u32,
}

impl Insn {
    pub const fn new(op: Op) -> Self {
        Self { op, rd: DISCARD, rs1: 0, rs2: 0, imm: 0 }
    }

    #[inline(always)]
    pub fn rs2(self) -> usize {
        (self.rs2 & 31).into()
    }

    /// In halfwords.
    #[inline(always)]
    pub fn len(self) -> usize {
        (self.rs2 >> 5).into()
    }
}

const HALFWORDS: usize = PAGE_SIZE / 2;

/// An instruction at each halfword, and `PageEnd` where the last one can end.
pub struct Page(pub [Insn; HALFWORDS + 2]);

/// The instructions of a hart that were decoded since the last `clear`.
pub struct Cache {
    pages: Vec<Option<Box<Page>>>,
    used: Vec<u32>,
}

impl Cache {
    pub fn new() -> Self {
        Self { pages: (0..1 << (32 - PAGE_BITS)).map(|_| None).collect(), used: Vec::new() }
    }

    #[inline(always)]
    pub fn page(&mut self, address: u32) -> *mut Page {
        match &mut self.pages[(address >> PAGE_BITS) as usize] {
            Some(page) => &mut **page,
            None => self.add(address >> PAGE_BITS),
        }
    }

    #[cold]
    fn add(&mut self, number: u32) -> *mut Page {
        let mut page = Box::new(Page([Insn::new(Op::Decode); HALFWORDS + 2]));
        page.0[HALFWORDS..].fill(Insn::new(Op::PageEnd));
        self.used.push(number);
        &mut **self.pages[number as usize].insert(page)
    }

    pub fn clear(&mut self) {
        for number in self.used.drain(..) {
            self.pages[number as usize] = None;
        }
    }
}

fn bits(raw: u32, high: u32, low: u32) -> u32 {
    raw << (31 - high) >> (31 - high + low)
}

fn sign_extend(value: u32, width: u32) -> u32 {
    ((value << (32 - width)) as i32 >> (32 - width)) as u32
}

pub fn is_compressed(raw: u32) -> bool {
    raw & 3 != 3
}

/// The instruction at `pc`, whose upper half is ignored if it is compressed.
pub fn decode(raw: u32, pc: u32, isa: Isa) -> Insn {
    let (full, len) = if is_compressed(raw) {
        (if isa.c { expand(raw & 0xffff, isa) } else { None }, 1)
    } else {
        (Some(raw), 2)
    };
    let raw = if len == 1 { raw & 0xffff } else { raw };
    let mut insn = full
        .and_then(|full| decode_full(full, pc, isa))
        .unwrap_or(Insn { imm: raw, ..Insn::new(Op::Illegal) });
    insn.rs2 |= len << 5;
    insn
}

fn decode_full(raw: u32, pc: u32, isa: Isa) -> Option<Insn> {
    let (rd, funct3, rs1, rs2, funct7) =
        (bits(raw, 11, 7), bits(raw, 14, 12), bits(raw, 19, 15), bits(raw, 24, 20), bits(raw, 31, 25));
    let imm_i = sign_extend(raw >> 20, 12);
    let imm_s = sign_extend(funct7 << 5 | rd, 12);
    let to_x = if rd == 0 { DISCARD } else { rd as u8 };
    let (rs1, rs2) = (rs1 as u8, rs2 as u8);
    let insn = |op, imm| Some(Insn { op, rd: to_x, rs1, rs2, imm });
    let to_f = |op, imm| Some(Insn { op, rd: rd as u8, rs1, rs2, imm });

    match raw & 0x7f {
        0x37 => insn(Op::Li, raw & 0xffff_f000),
        0x17 => insn(Op::Li, pc.wrapping_add(raw & 0xffff_f000)),
        0x6f => {
            let offset = bits(raw, 31, 31) << 20 | bits(raw, 19, 12) << 12 | bits(raw, 20, 20) << 11 | bits(raw, 30, 21) << 1;
            insn(Op::Jal, pc.wrapping_add(sign_extend(offset, 21)))
        }
        0x67 if funct3 == 0 => insn(Op::Jalr, imm_i),
        0x63 => {
            let op = match funct3 {
                0 => Op::Beq,
                1 => Op::Bne,
                4 => Op::Blt,
                5 => Op::Bge,
                6 => Op::Bltu,
                7 => Op::Bgeu,
                _ => return None,
            };
            let offset = bits(raw, 31, 31) << 12 | bits(raw, 7, 7) << 11 | bits(raw, 30, 25) << 5 | bits(raw, 11, 8) << 1;
            insn(op, pc.wrapping_add(sign_extend(offset, 13)))
        }
        0x03 => {
            let op = match funct3 {
                0 => Op::Lb,
                1 => Op::Lh,
                2 => Op::Lw,
                4 => Op::Lbu,
                5 => Op::Lhu,
                _ => return None,
            };
            insn(op, imm_i)
        }
        0x23 => {
            let op = match funct3 {
                0 => Op::Sb,
                1 => Op::Sh,
                2 => Op::Sw,
                _ => return None,
            };
            insn(op, imm_s)
        }
        0x13 => match (funct3, funct7) {
            (0, _) => insn(Op::Addi, imm_i),
            (2, _) => insn(Op::Slti, imm_i),
            (3, _) => insn(Op::Sltiu, imm_i),
            (4, _) => insn(Op::Xori, imm_i),
            (6, _) => insn(Op::Ori, imm_i),
            (7, _) => insn(Op::Andi, imm_i),
            (1, 0) => insn(Op::Slli, rs2.into()),
            (5, 0) => insn(Op::Srli, rs2.into()),
            (5, 0x20) => insn(Op::Srai, rs2.into()),
            _ => None,
        },
        0x33 => {
            let op = match (funct7, funct3) {
                (0, 0) => Op::Add,
                (0x20, 0) => Op::Sub,
                (0, 1) => Op::Sll,
                (0, 2) => Op::Slt,
                (0, 3) => Op::Sltu,
                (0, 4) => Op::Xor,
                (0, 5) => Op::Srl,
                (0x20, 5) => Op::Sra,
                (0, 6) => Op::Or,
                (0, 7) => Op::And,
                (1, _) if isa.m => {
                    [Op::Mul, Op::Mulh, Op::Mulhsu, Op::Mulhu, Op::Div, Op::Divu, Op::Rem, Op::Remu][funct3 as usize]
                }
                _ => return None,
            };
            insn(op, 0)
        }
        0x0f => match funct3 {
            0 => insn(Op::Fence, 0),
            1 => insn(Op::FenceI, 0),
            _ => None,
        },
        0x73 => match raw {
            0x0000_0073 => insn(Op::Ecall, 0),
            0x0010_0073 => insn(Op::Ebreak, 0),
            0x3020_0073 => insn(Op::Mret, 0),
            0x1050_0073 => insn(Op::Wfi, 0),
            _ if funct3 & 3 != 0 => insn(Op::Csr, raw),
            _ => None,
        },
        0x2f if isa.a && funct3 == 2 => {
            let op = match funct7 >> 2 {
                0x02 if rs2 == 0 => Op::Lr,
                0x03 => Op::Sc,
                0x01 => Op::AmoSwap,
                0x00 => Op::AmoAdd,
                0x04 => Op::AmoXor,
                0x0c => Op::AmoAnd,
                0x08 => Op::AmoOr,
                0x10 => Op::AmoMin,
                0x14 => Op::AmoMax,
                0x18 => Op::AmoMinu,
                0x1c => Op::AmoMaxu,
                _ => return None,
            };
            insn(op, 0)
        }
        0x07 if isa.f && funct3 == 2 => to_f(Op::Flw, imm_i),
        0x27 if isa.f && funct3 == 2 => to_f(Op::Fsw, imm_s),
        opcode @ (0x43 | 0x47 | 0x4b | 0x4f) if isa.f && funct7 & 3 == 0 && is_rounding(funct3) => {
            let op = [Op::Fmadd, Op::Fmsub, Op::Fnmsub, Op::Fnmadd][(opcode >> 2 & 3) as usize];
            to_f(op, funct3 | raw >> 27 << 8)
        }
        0x53 if isa.f => match (funct7, funct3, rs2) {
            (0x00, mode, _) if is_rounding(mode) => to_f(Op::Fadd, mode),
            (0x04, mode, _) if is_rounding(mode) => to_f(Op::Fsub, mode),
            (0x08, mode, _) if is_rounding(mode) => to_f(Op::Fmul, mode),
            (0x0c, mode, _) if is_rounding(mode) => to_f(Op::Fdiv, mode),
            (0x2c, mode, 0) if is_rounding(mode) => to_f(Op::Fsqrt, mode),
            (0x60, mode, 0) if is_rounding(mode) => insn(Op::FcvtWS, mode),
            (0x60, mode, 1) if is_rounding(mode) => insn(Op::FcvtWuS, mode),
            (0x68, mode, 0) if is_rounding(mode) => to_f(Op::FcvtSW, mode),
            (0x68, mode, 1) if is_rounding(mode) => to_f(Op::FcvtSWu, mode),
            (0x10, 0, _) => to_f(Op::Fsgnj, 0),
            (0x10, 1, _) => to_f(Op::Fsgnjn, 0),
            (0x10, 2, _) => to_f(Op::Fsgnjx, 0),
            (0x14, 0, _) => to_f(Op::Fmin, 0),
            (0x14, 1, _) => to_f(Op::Fmax, 0),
            (0x50, 2, _) => insn(Op::Feq, 0),
            (0x50, 1, _) => insn(Op::Flt, 0),
            (0x50, 0, _) => insn(Op::Fle, 0),
            (0x70, 1, 0) => insn(Op::Fclass, 0),
            (0x70, 0, 0) => insn(Op::FmvXW, 0),
            (0x78, 0, 0) => to_f(Op::FmvWX, 0),
            _ => None,
        },
        _ => None,
    }
}

fn is_rounding(mode: u32) -> bool {
    mode <= 4 || mode == DYNAMIC
}

/// The instruction that a compressed one stands for.
fn expand(raw: u32, isa: Isa) -> Option<u32> {
    const LOAD: u32 = 0x03;
    const LOAD_FP: u32 = 0x07;
    const STORE: u32 = 0x23;
    const STORE_FP: u32 = 0x27;
    const OP_IMM: u32 = 0x13;
    const OP: u32 = 0x33;

    let i = |imm: u32, rs1: u32, funct3: u32, rd: u32, opcode: u32| {
        (imm & 0xfff) << 20 | rs1 << 15 | funct3 << 12 | rd << 7 | opcode
    };
    let s = |imm: u32, rs2: u32, rs1: u32, opcode: u32| {
        bits(imm, 11, 5) << 25 | rs2 << 20 | rs1 << 15 | 2 << 12 | bits(imm, 4, 0) << 7 | opcode
    };
    let r = |funct7: u32, rs2: u32, rs1: u32, funct3: u32, rd: u32| {
        funct7 << 25 | rs2 << 20 | rs1 << 15 | funct3 << 12 | rd << 7 | OP
    };
    let jal = |imm: u32, rd: u32| {
        bits(imm, 20, 20) << 31 | bits(imm, 10, 1) << 21 | bits(imm, 11, 11) << 20 | bits(imm, 19, 12) << 12 | rd << 7 | 0x6f
    };
    let branch = |imm: u32, rs1: u32, funct3: u32| {
        bits(imm, 12, 12) << 31
            | bits(imm, 10, 5) << 25
            | rs1 << 15
            | funct3 << 12
            | bits(imm, 4, 1) << 8
            | bits(imm, 11, 11) << 7
            | 0x63
    };
    let bit = |from: u32, to: u32| bits(raw, from, from) << to;

    // Registers of 3 bits are x8 to x15.
    let (short_rd, short_rs1) = (bits(raw, 4, 2) + 8, bits(raw, 9, 7) + 8);
    let (rd, rs2) = (bits(raw, 11, 7), bits(raw, 6, 2));
    let imm6 = sign_extend(bit(12, 5) | rs2, 6);
    let word_offset = bits(raw, 12, 10) << 3 | bit(6, 2) | bit(5, 6);

    let expanded = match (raw & 3, raw >> 13) {
        (0, 0) => {
            let imm = bits(raw, 12, 11) << 4 | bits(raw, 10, 7) << 6 | bit(6, 2) | bit(5, 3);
            if imm == 0 {
                return None;
            }
            i(imm, 2, 0, short_rd, OP_IMM)
        }
        (0, 2) => i(word_offset, short_rs1, 2, short_rd, LOAD),
        (0, 3) if isa.f => i(word_offset, short_rs1, 2, short_rd, LOAD_FP),
        (0, 6) => s(word_offset, short_rd, short_rs1, STORE),
        (0, 7) if isa.f => s(word_offset, short_rd, short_rs1, STORE_FP),
        (1, 0) => i(imm6, rd, 0, rd, OP_IMM),
        (1, 2) => i(imm6, 0, 0, rd, OP_IMM),
        (1, 1 | 5) => {
            let offset = bit(12, 11)
                | bit(11, 4)
                | bits(raw, 10, 9) << 8
                | bit(8, 10)
                | bit(7, 6)
                | bit(6, 7)
                | bits(raw, 5, 3) << 1
                | bit(2, 5);
            jal(sign_extend(offset, 12), u32::from(raw >> 13 == 1))
        }
        (1, 3) if imm6 == 0 => return None,
        (1, 3) if rd == 2 => {
            let imm = bit(12, 9) | bit(6, 4) | bit(5, 6) | bits(raw, 4, 3) << 7 | bit(2, 5);
            i(sign_extend(imm, 10), 2, 0, 2, OP_IMM)
        }
        (1, 3) => imm6 << 12 | rd << 7 | 0x37,
        (1, 4) => match (bits(raw, 11, 10), bits(raw, 12, 12), bits(raw, 6, 5)) {
            (0, 0, _) => i(rs2, short_rs1, 5, short_rs1, OP_IMM),
            (1, 0, _) => i(0x400 | rs2, short_rs1, 5, short_rs1, OP_IMM),
            (2, _, _) => i(imm6, short_rs1, 7, short_rs1, OP_IMM),
            (3, 0, 0) => r(0x20, short_rd, short_rs1, 0, short_rs1),
            (3, 0, 1) => r(0, short_rd, short_rs1, 4, short_rs1),
            (3, 0, 2) => r(0, short_rd, short_rs1, 6, short_rs1),
            (3, 0, 3) => r(0, short_rd, short_rs1, 7, short_rs1),
            _ => return None,
        },
        (1, funct3 @ (6 | 7)) => {
            let offset =
                bit(12, 8) | bits(raw, 11, 10) << 3 | bits(raw, 6, 5) << 6 | bits(raw, 4, 3) << 1 | bit(2, 5);
            branch(sign_extend(offset, 9), short_rs1, funct3 - 6)
        }
        (2, 0) if bits(raw, 12, 12) == 0 => i(rs2, rd, 1, rd, OP_IMM),
        (2, funct3 @ (2 | 3)) if if funct3 == 2 { rd != 0 } else { isa.f } => {
            let offset = bit(12, 5) | bits(raw, 6, 4) << 2 | bits(raw, 3, 2) << 6;
            i(offset, 2, 2, rd, if funct3 == 2 { LOAD } else { LOAD_FP })
        }
        (2, 4) => match (bits(raw, 12, 12), rd, rs2) {
            (0, 0, 0) => return None,
            (0, _, 0) => i(0, rd, 0, 0, 0x67),
            (0, ..) => r(0, rs2, 0, 0, rd),
            (_, 0, 0) => 0x0010_0073,
            (_, _, 0) => i(0, rd, 0, 1, 0x67),
            _ => r(0, rs2, rd, 0, rd),
        },
        (2, funct3 @ (6 | 7)) if funct3 == 6 || isa.f => {
            let offset = bits(raw, 12, 9) << 2 | bits(raw, 8, 7) << 6;
            s(offset, rs2, 2, if funct3 == 6 { STORE } else { STORE_FP })
        }
        _ => return None,
    };
    Some(expanded)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Isa = Isa { m: true, a: true, f: true, c: true };

    fn at_0x1000(raw: u32) -> (Op, u8, u8, usize, u32, usize) {
        let insn = decode(raw, 0x1000, ALL);
        (insn.op, insn.rd, insn.rs1, insn.rs2(), insn.imm, insn.len())
    }

    #[test]
    fn decodes_full_instructions() {
        // addi x1, x2, -1
        assert_eq!(at_0x1000(0xfff1_0093), (Op::Addi, 1, 2, 31, !0, 2));
        // sw x5, -4(x6)
        assert_eq!(at_0x1000(0xfe53_2e23).0, Op::Sw);
        assert_eq!(at_0x1000(0xfe53_2e23).4, -4i32 as u32);
        // beq x0, x0, -4
        assert_eq!(at_0x1000(0xfe00_0ee3).4, 0xffc);
        // jal x0, 8
        assert_eq!(at_0x1000(0x0080_006f), (Op::Jal, DISCARD, 0, 8, 0x1008, 2));
        // auipc x3, 0x2
        assert_eq!(at_0x1000(0x0000_2197).4, 0x3000);
    }

    #[test]
    fn decodes_compressed_instructions() {
        // c.addi a0, -1
        assert_eq!(at_0x1000(0x157d), (Op::Addi, 10, 10, 31, !0, 1));
        // c.li a0, 5
        assert_eq!(at_0x1000(0x4515), (Op::Addi, 10, 0, 5, 5, 1));
        // c.mv a0, a1
        assert_eq!(at_0x1000(0x852e), (Op::Add, 10, 0, 11, 0, 1));
        // c.lwsp ra, 12(sp)
        assert_eq!(at_0x1000(0x40b2), (Op::Lw, 1, 2, 12, 12, 1));
        // c.swsp ra, 12(sp)
        assert_eq!(at_0x1000(0xc606), (Op::Sw, 12, 2, 1, 12, 1));
        // c.addi16sp sp, -64
        assert_eq!(at_0x1000(0x7139).4, -64i32 as u32);
        // c.j -2
        assert_eq!(at_0x1000(0xbffd).4, 0xffe);
        // c.ebreak, ret
        assert_eq!(at_0x1000(0x9002).0, Op::Ebreak);
        assert_eq!(at_0x1000(0x8082), (Op::Jalr, DISCARD, 1, 0, 0, 1));
    }

    #[test]
    fn extensions_can_be_off() {
        let isa = Isa::default();
        // c.nop, mul, lr.w, fadd.s
        for raw in [0x0001, 0x0220_8033, 0x1000_a02f, 0x0020_f053] {
            assert_ne!(decode(raw, 0, ALL).op, Op::Illegal, "{raw:#x}");
            assert_eq!(decode(raw, 0, isa).op, Op::Illegal, "{raw:#x}");
        }
        assert_eq!(decode(0xffff_0000, 0, ALL), decode(0, 0, ALL));
    }
}
