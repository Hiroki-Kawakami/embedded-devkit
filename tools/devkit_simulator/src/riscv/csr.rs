/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The control and status registers of a hart.
 */

use super::pmp::{ENTRIES, Pmp};
use super::{Isa, signals};

pub const MSTATUS_MIE: u32 = 1 << 3;
pub const MSTATUS_MPIE: u32 = 1 << 7;
const MSTATUS_MPP: u32 = 3 << 11;
pub const MSTATUS_FS: u32 = 3 << 13;
const MSTATUS_SD: u32 = 1 << 31;

const MTVEC_VECTORED: u32 = 1;

pub struct Csrs {
    isa: Isa,
    hart: u32,
    /// Without what follows from the rest: MPP and SD.
    pub status: u32,
    pub enabled: u32,
    pub vector: u32,
    scratch: u32,
    pub epc: u32,
    pub cause: u32,
    pub value: u32,
    pub float_flags: u32,
    pub rounding: u32,
    pub pmp: Pmp,
}

impl Csrs {
    pub fn new(isa: Isa, hart: u32) -> Self {
        Self {
            isa,
            hart,
            status: 0,
            enabled: 0,
            vector: 0,
            scratch: 0,
            epc: 0,
            cause: 0,
            value: 0,
            float_flags: 0,
            rounding: 0,
            pmp: Pmp::default(),
        }
    }

    pub fn has_float(&self) -> bool {
        self.status & MSTATUS_FS != 0
    }

    /// `None` if there is no such register. `pending` is `mip`, and `time` in
    /// nanoseconds, which count as cycles.
    pub fn read(&self, number: u32, pending: u32, time: impl FnOnce() -> u64) -> Option<u32> {
        Some(match number {
            0x001..=0x003 if self.isa.f && self.has_float() => match number {
                0x001 => self.float_flags,
                0x002 => self.rounding,
                _ => self.rounding << 5 | self.float_flags,
            },
            0x300 => {
                let dirty = self.status & MSTATUS_FS == MSTATUS_FS;
                self.status | MSTATUS_MPP | if dirty { MSTATUS_SD } else { 0 }
            }
            0x301 => self.isa.misa(),
            0x304 => self.enabled,
            0x305 => self.vector,
            0x340 => self.scratch,
            0x341 => self.epc,
            0x342 => self.cause,
            0x343 => self.value,
            0x344 => pending,
            0x3a0..=0x3a3 => self.pmp.config((number - 0x3a0) as usize),
            0x3b0..=0x3bf => self.pmp.address((number - 0x3b0) as usize),
            0x747 => self.pmp.security(),
            0xb00 | 0xc00 => time() as u32,
            0xb80 | 0xc80 => (time() >> 32) as u32,
            0xf14 => self.hart,
            // mstatush, mseccfgh, mvendorid, marchid, mimpid, mconfigptr.
            0x310 | 0x757 | 0xf11..=0xf13 | 0xf15 => 0,
            _ => return None,
        })
    }

    /// `None` if there is no such register, or it is read-only.
    pub fn write(&mut self, number: u32, value: u32) -> Option<()> {
        match number {
            0x001..=0x003 if self.isa.f && self.has_float() => {
                if number != 0x002 {
                    self.float_flags = value & 0x1f;
                }
                if number != 0x001 {
                    self.rounding = if number == 0x002 { value } else { value >> 5 } & 7;
                }
                self.status |= MSTATUS_FS;
            }
            0x300 => {
                let float = if self.isa.f { MSTATUS_FS } else { 0 };
                self.status = value & (MSTATUS_MIE | MSTATUS_MPIE | float);
            }
            0x304 => self.enabled = value & (signals::SOFTWARE | signals::TIMER | signals::EXTERNAL),
            // The other modes are reserved.
            0x305 => self.vector = value & !2,
            0x340 => self.scratch = value,
            0x341 => self.epc = value & if self.isa.c { !1 } else { !3 },
            0x342 => self.cause = value,
            0x343 => self.value = value,
            0x3a0..=0x3a3 => self.pmp.set_config((number - 0x3a0) as usize, value),
            0x3b0..=0x3bf => self.pmp.set_address((number - 0x3b0) as usize, value),
            0x747 => self.pmp.set_security(value),
            // What is written to these has no effect.
            0x301 | 0x310 | 0x344 | 0x757 | 0xb00 | 0xb80 => {}
            _ => return None,
        }
        Some(())
    }

    /// Where the handler of `cause` is.
    pub fn handler(&self, cause: u32) -> u32 {
        let base = self.vector & !3;
        if self.vector & MTVEC_VECTORED != 0 && cause & super::hart::INTERRUPT != 0 {
            base.wrapping_add((cause & !super::hart::INTERRUPT) * 4)
        } else {
            base
        }
    }
}

const _: () = assert!(ENTRIES == 16);
