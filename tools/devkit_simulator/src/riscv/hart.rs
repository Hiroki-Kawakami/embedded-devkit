/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Executes instructions.
 */

use std::collections::BTreeSet;
use std::ptr::with_exposed_provenance_mut;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU16, AtomicU32, Ordering, fence};

use super::csr::{Csrs, MSTATUS_FS, MSTATUS_MIE, MSTATUS_MPIE};
use super::decode::{Cache, DYNAMIC, Insn, Op, decode, is_compressed};
use super::float::{self, Rounding};
use super::pmp::Access;
use super::{Isa, Signals, signals};
use crate::bus::Bus;
use crate::clock::{Clock, FOREVER};
use crate::memory::{Memory, PAGE_BITS, PAGE_SIZE};

/// The bit of `mcause` that tells interrupts from exceptions.
pub const INTERRUPT: u32 = 1 << 31;

const FETCH_MISALIGNED: u32 = 0;
const FETCH_FAULT: u32 = 1;
const ILLEGAL: u32 = 2;
const BREAKPOINT: u32 = 3;
const LOAD_MISALIGNED: u32 = 4;
const LOAD_FAULT: u32 = 5;
const STORE_MISALIGNED: u32 = 6;
const STORE_FAULT: u32 = 7;
const ECALL: u32 = 11;

// Not exceptions, but as those they leave the instruction undone.
const HIT_BREAKPOINT: u32 = !0;
const HIT_WATCHPOINT: u32 = !1;

const SIGN: u32 = 1 << 31;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Trap {
    cause: u32,
    value: u32,
}

fn trap(cause: u32, value: u32) -> Trap {
    Trap { cause, value }
}

/// Accesses that a hart stops before.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Watchpoint {
    pub address: u32,
    pub len: u32,
    pub reads: bool,
    pub writes: bool,
}

/// Where a hart stops for a debugger.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Points {
    pub breakpoints: BTreeSet<u32>,
    pub watchpoints: BTreeSet<Watchpoint>,
    /// Goes up when the debugger has written to memory.
    pub writes: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Register {
    X(usize),
    Pc,
    F(usize),
    Csr(u32),
}

/// Why `Hart::run` or `Hart::step` returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stop {
    /// `Signals::stop` or `Signals::set_halting` was called.
    Requested,
    Stepped,
    /// The instruction at `pc` has not run, and will not as long as the
    /// breakpoint is there.
    Breakpoint,
    /// As for `Breakpoint`, for the instruction that would access this address.
    Watchpoint(u32),
    /// There is no code at the trap handler, so nothing can go on.
    NoHandler { cause: u32, pc: u32, value: u32 },
}

/// A type in memory, accessed as single-copy atomic like by a hart.
trait Value: Copy {
    const SIZE: u32;

    /// # Safety
    /// `at` must be valid and aligned.
    unsafe fn load(at: *mut u8) -> Self;

    /// # Safety
    /// As for `load`.
    unsafe fn store(self, at: *mut u8);
}

macro_rules! value {
    ($($ty:ty, $atomic:ty;)*) => {
        $(impl Value for $ty {
            const SIZE: u32 = size_of::<$ty>() as u32;

            #[inline(always)]
            unsafe fn load(at: *mut u8) -> Self {
                unsafe { <$atomic>::from_ptr(at.cast()) }.load(Ordering::Relaxed)
            }

            #[inline(always)]
            unsafe fn store(self, at: *mut u8) {
                unsafe { <$atomic>::from_ptr(at.cast()) }.store(self, Ordering::Relaxed);
            }
        })*
    };
}

value! {
    u8, AtomicU8;
    u16, AtomicU16;
    u32, AtomicU32;
}

pub struct Hart {
    /// The second half is where writes to x0 go.
    x: [u32; 64],
    f: [u32; 32],
    pc: u32,
    csrs: Csrs,
    /// The address and value of the last `lr.w`.
    reservation: Option<(u32, u32)>,
    isa: Isa,
    /// The bits that addresses of instructions do not have.
    misaligned: u32,
    cache: Cache,
    /// Not in place, which measurably slows down `execute`.
    points: Box<Points>,
    // Of `memory`, which keeps them.
    readable: *const usize,
    writable: *const usize,
    memory: Arc<Memory>,
    bus: Arc<Bus>,
    signals: Arc<Signals>,
    clock: Arc<Clock>,
}

impl Hart {
    pub fn new(
        id: u32,
        isa: Isa,
        entry: u32,
        memory: Arc<Memory>,
        bus: Arc<Bus>,
        signals: Arc<Signals>,
        clock: Arc<Clock>,
    ) -> Self {
        Self {
            x: [0; 64],
            f: [0; 32],
            pc: entry,
            csrs: Csrs::new(isa, id),
            reservation: None,
            isa,
            misaligned: if isa.c { 1 } else { 3 },
            cache: Cache::new(),
            points: Box::default(),
            readable: memory.readable(),
            writable: memory.writable(),
            memory,
            bus,
            signals,
            clock,
        }
    }

    /// Runs on the calling thread, which the waiter of its signals is attached to.
    pub fn run(&mut self) -> Stop {
        // For interrupts that `step` left.
        self.signals.attention().store(true, Ordering::Relaxed);
        loop {
            let Err(trap) = self.execute::<false>() else { return Stop::Requested };
            if let Some(stop) = self.take(trap) {
                return stop;
            }
        }
    }

    /// Runs one instruction, as `run` does, but does not take interrupts.
    pub fn step(&mut self) -> Stop {
        match self.execute::<true>() {
            Ok(()) => Stop::Stepped,
            Err(trap) => self.take(trap).unwrap_or(Stop::Stepped),
        }
    }

    fn take(&mut self, Trap { cause, value }: Trap) -> Option<Stop> {
        match cause {
            HIT_BREAKPOINT => Some(Stop::Breakpoint),
            HIT_WATCHPOINT => Some(Stop::Watchpoint(value)),
            FETCH_FAULT if self.pc == self.csrs.handler(cause) => {
                Some(Stop::NoHandler { cause: self.csrs.cause, pc: self.csrs.epc, value: self.csrs.value })
            }
            _ => {
                self.enter(cause, value);
                None
            }
        }
    }

    pub(crate) fn signals(&self) -> &Signals {
        &self.signals
    }

    pub fn set_points(&mut self, points: &Points) {
        if *self.points == *points {
            return;
        }
        *self.points = points.clone();
        self.cache.clear();
        let watched = |w: &Watchpoint| (u64::from(w.address) & !3, u64::from(w.address) + u64::from(w.len));
        let ranges = self.points.watchpoints.iter().map(watched);
        self.csrs.pmp.watch(ranges.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))));
    }

    /// `None` if there is no such register, or it cannot be read now.
    pub fn register(&self, register: Register) -> Option<u32> {
        match register {
            Register::X(n) => self.x[..32].get(n).copied(),
            Register::Pc => Some(self.pc),
            Register::F(n) => self.f.get(n).copied(),
            Register::Csr(n) => self.csrs.read(n, self.signals.pending(), || self.clock.nanoseconds()),
        }
    }

    pub fn set_register(&mut self, register: Register, value: u32) -> Option<()> {
        match register {
            Register::X(0) => {}
            Register::X(n) => *self.x[..32].get_mut(n)? = value,
            Register::Pc => self.pc = value & !self.misaligned,
            Register::F(n) => *self.f.get_mut(n)? = value,
            Register::Csr(n) => self.csrs.write(n, value)?,
        }
        Some(())
    }

    /// Reads without regard to memory protection. Devices only have whole words,
    /// and reading them may have effects.
    pub fn peek(&self, address: u32, out: &mut [u8]) -> Option<()> {
        if self.memory.read(address, out).is_some() {
            return Some(());
        }
        let (words, rest) = out.as_chunks_mut::<4>();
        if !address.is_multiple_of(4) || !rest.is_empty() {
            return None;
        }
        for (i, word) in words.iter_mut().enumerate() {
            *word = self.bus.read(address.checked_add(i as u32 * 4)?)?.to_le_bytes();
        }
        Some(())
    }

    /// As `peek`, also to memory that harts cannot write to.
    pub fn poke(&self, address: u32, data: &[u8]) -> Option<()> {
        if self.memory.write(address, data).is_some() {
            return Some(());
        }
        let (words, rest) = data.as_chunks::<4>();
        if !address.is_multiple_of(4) || !rest.is_empty() {
            return None;
        }
        for (i, word) in words.iter().enumerate() {
            self.bus.write(address.checked_add(i as u32 * 4)?, u32::from_le_bytes(*word))?;
        }
        Some(())
    }

    /// Before an access that is allowed.
    fn check_watchpoints(&self, address: u32, len: u32, access: Access) -> Result<(), Trap> {
        let (start, end) = (u64::from(address), u64::from(address) + u64::from(len));
        let hit = self.points.watchpoints.iter().find(|w| {
            let first = u64::from(w.address);
            (if access == Access::Write { w.writes } else { w.reads }) && start < first + u64::from(w.len) && first < end
        });
        // An address that is in what is watched.
        hit.map_or(Ok(()), |w| Err(trap(HIT_WATCHPOINT, address.max(w.address))))
    }

    fn enter(&mut self, cause: u32, value: u32) {
        let status = self.csrs.status;
        let previous = if status & MSTATUS_MIE != 0 { MSTATUS_MPIE } else { 0 };
        self.csrs.status = status & !(MSTATUS_MIE | MSTATUS_MPIE) | previous;
        self.csrs.epc = self.pc;
        self.csrs.cause = cause;
        self.csrs.value = value;
        self.pc = self.csrs.handler(cause);
    }

    /// Goes to the handler of an interrupt if there is one to take.
    #[inline(always)]
    fn interrupt(&mut self) -> bool {
        let pending = self.signals.pending() & self.csrs.enabled;
        if pending == 0 || self.csrs.status & MSTATUS_MIE == 0 {
            return false;
        }
        let next = [signals::EXTERNAL, signals::SOFTWARE, signals::TIMER].into_iter().find(|i| pending & i != 0);
        self.enter(INTERRUPT | next.unwrap().trailing_zeros(), 0);
        true
    }

    fn wait(&self) {
        let signals = &self.signals;
        let ready = || signals.pending() & self.csrs.enabled != 0 || signals.is_stopped() || signals.is_halting();
        while !ready() {
            self.signals.waiter().wait_unless(ready, FOREVER);
        }
    }

    /// The host's address of `address`, or null if no memory is there.
    #[inline(always)]
    fn host(table: *const usize, address: u32) -> *mut u8 {
        // Each table has an entry for all pages of the address space.
        let bias = unsafe { *table.add((address >> PAGE_BITS) as usize) };
        if bias == 0 { std::ptr::null_mut() } else { with_exposed_provenance_mut(bias.wrapping_add(address as usize)) }
    }

    #[inline(always)]
    fn load<T: Value + TryFrom<u32>>(&self, address: u32) -> Result<T, Trap> {
        let at = Self::host(self.readable, address);
        if at.is_null() || address & (T::SIZE - 1) != 0 || self.csrs.pmp.applies(address) {
            return self.load_checked(address);
        }
        Ok(unsafe { T::load(at) })
    }

    #[cold]
    fn load_checked<T: Value + TryFrom<u32>>(&self, address: u32) -> Result<T, Trap> {
        if address & (T::SIZE - 1) != 0 {
            return Err(trap(LOAD_MISALIGNED, address));
        }
        let fault = trap(LOAD_FAULT, address);
        if !self.csrs.pmp.allows(address, Access::Read) {
            return Err(fault);
        }
        self.check_watchpoints(address, T::SIZE, Access::Read)?;
        let at = Self::host(self.readable, address);
        if !at.is_null() {
            return Ok(unsafe { T::load(at) });
        }
        if T::SIZE != 4 {
            return Err(fault);
        }
        fence(Ordering::SeqCst);
        let value = self.bus.read(address).ok_or(fault)?;
        fence(Ordering::SeqCst);
        T::try_from(value).map_err(|_| fault)
    }

    #[inline(always)]
    fn store<T: Value + Into<u32>>(&self, address: u32, value: T) -> Result<(), Trap> {
        let at = Self::host(self.writable, address);
        if at.is_null() || address & (T::SIZE - 1) != 0 || self.csrs.pmp.applies(address) {
            return self.store_checked(address, value);
        }
        unsafe { value.store(at) };
        Ok(())
    }

    #[cold]
    fn store_checked<T: Value + Into<u32>>(&self, address: u32, value: T) -> Result<(), Trap> {
        if address & (T::SIZE - 1) != 0 {
            return Err(trap(STORE_MISALIGNED, address));
        }
        let fault = trap(STORE_FAULT, address);
        if !self.csrs.pmp.allows(address, Access::Write) {
            return Err(fault);
        }
        self.check_watchpoints(address, T::SIZE, Access::Write)?;
        let at = Self::host(self.writable, address);
        if !at.is_null() {
            unsafe { value.store(at) };
            return Ok(());
        }
        if T::SIZE != 4 {
            return Err(fault);
        }
        fence(Ordering::SeqCst);
        self.bus.write(address, value.into()).ok_or(fault)?;
        fence(Ordering::SeqCst);
        Ok(())
    }

    /// The word at `address` for an atomic instruction, which devices have none for.
    fn atomic(&self, address: u32, access: Access) -> Result<&AtomicU32, Trap> {
        let (table, misaligned, fault) = match access {
            Access::Write => (self.writable, STORE_MISALIGNED, STORE_FAULT),
            _ => (self.readable, LOAD_MISALIGNED, LOAD_FAULT),
        };
        if address & 3 != 0 {
            return Err(trap(misaligned, address));
        }
        let at = Self::host(table, address);
        if at.is_null() || !self.csrs.pmp.allows(address, access) {
            return Err(trap(fault, address));
        }
        self.check_watchpoints(address, 4, access)?;
        Ok(unsafe { AtomicU32::from_ptr(at.cast()) })
    }

    /// Permission to execute is only checked here, not each time the decoded
    /// instruction runs.
    #[cold]
    fn fetch(&self, pc: u32) -> Result<Insn, Trap> {
        let half = |address: u32| {
            let at = Self::host(self.readable, address);
            if at.is_null() || !self.csrs.pmp.allows(address, Access::Execute) {
                return Err(trap(FETCH_FAULT, address));
            }
            Ok(u32::from(unsafe { u16::load(at) }))
        };
        let low = half(pc)?;
        let raw = if is_compressed(low) { low } else { low | half(pc.wrapping_add(2))? << 16 };
        if self.points.breakpoints.contains(&pc) {
            return Ok(Insn::new(Op::Halt));
        }
        Ok(decode(raw, pc, self.isa))
    }

    fn csr(&mut self, raw: u32) -> Option<()> {
        let (number, operand, rd) = (raw >> 20, raw >> 15 & 31, raw >> 7 & 31);
        let value = if raw & 1 << 14 != 0 { operand } else { self.x[operand as usize] };
        let writes = raw >> 12 & 3;
        let read = || self.csrs.read(number, self.signals.pending(), || self.clock.nanoseconds());
        let old = read()?;
        let new = match writes {
            1 => Some(value),
            2 => Some(old | value),
            _ => Some(old & !value),
        };
        if writes == 1 || operand != 0 {
            self.csrs.write(number, new?)?;
        }
        if rd != 0 {
            self.x[rd as usize] = old;
        }
        Some(())
    }

    #[inline(always)]
    fn rounding(&self, imm: u32) -> Option<Rounding> {
        let mode = imm & 7;
        if !self.csrs.has_float() {
            return None;
        }
        Rounding::new(if mode == DYNAMIC { self.csrs.rounding } else { mode })
    }

    #[inline(always)]
    fn set_f(&mut self, insn: Insn, value: u32) {
        self.f[usize::from(insn.rd & 31)] = value;
        self.csrs.status |= MSTATUS_FS;
    }

    /// Until an exception, with `pc` at its instruction, or a request to stop.
    /// With `STEP`, for one instruction, and without interrupts.
    fn execute<const STEP: bool>(&mut self) -> Result<(), Trap> {
        let signals = self.signals.clone();
        let attention = signals.attention();
        let mut is_done = false;
        'page: loop {
            if STEP {
                if is_done {
                    return Ok(());
                }
            } else if attention.load(Ordering::Relaxed) {
                attention.swap(false, Ordering::AcqRel);
                if signals.is_stopped() || signals.is_halting() {
                    // For the next `run`, if there is one.
                    attention.store(true, Ordering::Relaxed);
                    return Ok(());
                }
                self.interrupt();
            }
            if self.pc & self.misaligned != 0 {
                return Err(trap(FETCH_MISALIGNED, self.pc));
            }
            let base = self.pc & !(PAGE_SIZE as u32 - 1);
            let page = self.cache.page(self.pc);
            let mut at = (self.pc - base) as usize / 2;

            loop {
                macro_rules! pc {
                    () => {
                        base.wrapping_add(at as u32 * 2)
                    };
                }

                if STEP {
                    if is_done {
                        self.pc = pc!();
                        return Ok(());
                    }
                    is_done = true;
                }
                // `at` is at most the first `PageEnd`s, which leave this loop.
                let insn = unsafe { *(*page).0.get_unchecked(at) };

                macro_rules! rs1 {
                    () => {
                        self.x[usize::from(insn.rs1 & 31)]
                    };
                }
                macro_rules! rs2 {
                    () => {
                        self.x[insn.rs2()]
                    };
                }
                macro_rules! set {
                    ($value:expr) => {{
                        let value = $value;
                        self.x[usize::from(insn.rd & 63)] = value;
                    }};
                }
                macro_rules! fail {
                    ($cause:expr, $value:expr) => {{
                        self.pc = pc!();
                        return Err(trap($cause, $value));
                    }};
                }
                macro_rules! check {
                    ($result:expr) => {
                        match $result {
                            Ok(value) => value,
                            Err(trap) => {
                                self.pc = pc!();
                                return Err(trap);
                            }
                        }
                    };
                }
                macro_rules! jump {
                    ($target:expr) => {{
                        let target: u32 = $target;
                        let offset = target.wrapping_sub(base);
                        if (offset as usize) < PAGE_SIZE && !attention.load(Ordering::Relaxed) {
                            at = offset as usize / 2;
                            continue;
                        }
                        self.pc = target;
                        continue 'page;
                    }};
                }
                macro_rules! branch {
                    ($taken:expr) => {
                        if $taken {
                            if insn.imm & self.misaligned != 0 {
                                fail!(FETCH_MISALIGNED, insn.imm);
                            }
                            jump!(insn.imm);
                        }
                    };
                }
                macro_rules! amo {
                    ($method:ident $(as $ty:ty)?) => {{
                        let word = check!(self.atomic(rs1!(), Access::Write));
                        set!(amo!(@call word, $method $(as $ty)?));
                    }};
                    (@call $word:ident, $method:ident) => {
                        $word.$method(rs2!(), Ordering::SeqCst)
                    };
                    (@call $word:ident, $method:ident as $ty:ty) => {
                        $word.update(Ordering::SeqCst, Ordering::SeqCst, |v| (v as $ty).$method(rs2!() as $ty) as u32)
                    };
                }
                macro_rules! f {
                    ($n:expr) => {
                        self.f[($n & 31) as usize]
                    };
                }
                macro_rules! rounded {
                    (|$mode:ident, $flags:ident| $value:expr) => {{
                        let Some($mode) = self.rounding(insn.imm) else { fail!(ILLEGAL, 0) };
                        let mut flags = self.csrs.float_flags;
                        let $flags = &mut flags;
                        let value = $value;
                        self.csrs.float_flags = flags;
                        value
                    }};
                }
                macro_rules! needs_float {
                    () => {
                        if !self.csrs.has_float() {
                            fail!(ILLEGAL, 0);
                        }
                    };
                }

                match insn.op {
                    Op::Decode => {
                        let insn = check!(self.fetch(pc!()));
                        unsafe { (*page).0[at] = insn };
                        is_done = false;
                        continue;
                    }
                    Op::Halt => fail!(HIT_BREAKPOINT, 0),
                    Op::PageEnd => {
                        self.pc = pc!();
                        continue 'page;
                    }
                    Op::Illegal => fail!(ILLEGAL, insn.imm),

                    Op::Li => set!(insn.imm),
                    Op::Jal => {
                        if insn.imm & self.misaligned != 0 {
                            fail!(FETCH_MISALIGNED, insn.imm);
                        }
                        set!(pc!().wrapping_add(insn.len() as u32 * 2));
                        jump!(insn.imm);
                    }
                    Op::Jalr => {
                        let target = rs1!().wrapping_add(insn.imm) & !1;
                        if target & self.misaligned != 0 {
                            fail!(FETCH_MISALIGNED, target);
                        }
                        set!(pc!().wrapping_add(insn.len() as u32 * 2));
                        jump!(target);
                    }
                    Op::Beq => branch!(rs1!() == rs2!()),
                    Op::Bne => branch!(rs1!() != rs2!()),
                    Op::Blt => branch!((rs1!() as i32) < rs2!() as i32),
                    Op::Bge => branch!(rs1!() as i32 >= rs2!() as i32),
                    Op::Bltu => branch!(rs1!() < rs2!()),
                    Op::Bgeu => branch!(rs1!() >= rs2!()),

                    Op::Lb => set!(check!(self.load::<u8>(rs1!().wrapping_add(insn.imm))) as i8 as u32),
                    Op::Lh => set!(check!(self.load::<u16>(rs1!().wrapping_add(insn.imm))) as i16 as u32),
                    Op::Lw => set!(check!(self.load::<u32>(rs1!().wrapping_add(insn.imm)))),
                    Op::Lbu => set!(check!(self.load::<u8>(rs1!().wrapping_add(insn.imm))).into()),
                    Op::Lhu => set!(check!(self.load::<u16>(rs1!().wrapping_add(insn.imm))).into()),
                    Op::Sb => check!(self.store(rs1!().wrapping_add(insn.imm), rs2!() as u8)),
                    Op::Sh => check!(self.store(rs1!().wrapping_add(insn.imm), rs2!() as u16)),
                    Op::Sw => check!(self.store(rs1!().wrapping_add(insn.imm), rs2!())),

                    Op::Addi => set!(rs1!().wrapping_add(insn.imm)),
                    Op::Slti => set!(((rs1!() as i32) < insn.imm as i32).into()),
                    Op::Sltiu => set!((rs1!() < insn.imm).into()),
                    Op::Xori => set!(rs1!() ^ insn.imm),
                    Op::Ori => set!(rs1!() | insn.imm),
                    Op::Andi => set!(rs1!() & insn.imm),
                    Op::Slli => set!(rs1!().wrapping_shl(insn.imm)),
                    Op::Srli => set!(rs1!().wrapping_shr(insn.imm)),
                    Op::Srai => set!((rs1!() as i32).wrapping_shr(insn.imm) as u32),
                    Op::Add => set!(rs1!().wrapping_add(rs2!())),
                    Op::Sub => set!(rs1!().wrapping_sub(rs2!())),
                    Op::Sll => set!(rs1!().wrapping_shl(rs2!())),
                    Op::Slt => set!(((rs1!() as i32) < rs2!() as i32).into()),
                    Op::Sltu => set!((rs1!() < rs2!()).into()),
                    Op::Xor => set!(rs1!() ^ rs2!()),
                    Op::Srl => set!(rs1!().wrapping_shr(rs2!())),
                    Op::Sra => set!((rs1!() as i32).wrapping_shr(rs2!()) as u32),
                    Op::Or => set!(rs1!() | rs2!()),
                    Op::And => set!(rs1!() & rs2!()),

                    Op::Mul => set!(rs1!().wrapping_mul(rs2!())),
                    Op::Mulh => set!(((i64::from(rs1!() as i32) * i64::from(rs2!() as i32)) >> 32) as u32),
                    Op::Mulhsu => set!((i64::from(rs1!() as i32).wrapping_mul(rs2!().into()) >> 32) as u32),
                    Op::Mulhu => set!(((u64::from(rs1!()) * u64::from(rs2!())) >> 32) as u32),
                    Op::Div => set!(match rs2!() {
                        0 => !0,
                        by => (rs1!() as i32).wrapping_div(by as i32) as u32,
                    }),
                    Op::Divu => set!(rs1!().checked_div(rs2!()).unwrap_or(!0)),
                    Op::Rem => set!(match rs2!() {
                        0 => rs1!(),
                        by => (rs1!() as i32).wrapping_rem(by as i32) as u32,
                    }),
                    Op::Remu => set!(rs1!().checked_rem(rs2!()).unwrap_or(rs1!())),

                    Op::Fence => fence(Ordering::SeqCst),
                    Op::FenceI => {
                        self.pc = pc!().wrapping_add(insn.len() as u32 * 2);
                        fence(Ordering::SeqCst);
                        self.cache.clear();
                        continue 'page;
                    }
                    Op::Ecall => fail!(ECALL, 0),
                    Op::Ebreak => fail!(BREAKPOINT, pc!()),
                    Op::Mret => {
                        let status = self.csrs.status;
                        let on = if status & MSTATUS_MPIE != 0 { MSTATUS_MIE } else { 0 };
                        self.csrs.status = status & !MSTATUS_MIE | MSTATUS_MPIE | on;
                        self.pc = self.csrs.epc;
                        if !STEP {
                            self.interrupt();
                        }
                        continue 'page;
                    }
                    Op::Wfi => {
                        self.pc = pc!().wrapping_add(4);
                        if !STEP {
                            self.wait();
                            self.interrupt();
                        }
                        continue 'page;
                    }
                    Op::Csr => {
                        if self.csr(insn.imm).is_none() {
                            fail!(ILLEGAL, insn.imm);
                        }
                        self.pc = pc!().wrapping_add(4);
                        if !STEP && self.interrupt() {
                            continue 'page;
                        }
                    }

                    Op::Lr => {
                        let address = rs1!();
                        let value = check!(self.atomic(address, Access::Read)).load(Ordering::SeqCst);
                        self.reservation = Some((address, value));
                        set!(value);
                    }
                    Op::Sc => {
                        let (address, new) = (rs1!(), rs2!());
                        let word = check!(self.atomic(address, Access::Write));
                        let done = self.reservation.is_some_and(|(reserved, old)| {
                            reserved == address
                                && word.compare_exchange(old, new, Ordering::SeqCst, Ordering::Relaxed).is_ok()
                        });
                        self.reservation = None;
                        set!((!done).into());
                    }
                    Op::AmoSwap => amo!(swap),
                    Op::AmoAdd => amo!(fetch_add),
                    Op::AmoXor => amo!(fetch_xor),
                    Op::AmoAnd => amo!(fetch_and),
                    Op::AmoOr => amo!(fetch_or),
                    Op::AmoMin => amo!(min as i32),
                    Op::AmoMax => amo!(max as i32),
                    Op::AmoMinu => amo!(fetch_min),
                    Op::AmoMaxu => amo!(fetch_max),

                    Op::Flw => {
                        needs_float!();
                        let value = check!(self.load::<u32>(rs1!().wrapping_add(insn.imm)));
                        self.set_f(insn, value);
                    }
                    Op::Fsw => {
                        needs_float!();
                        check!(self.store(rs1!().wrapping_add(insn.imm), f!(insn.rs2())));
                    }
                    Op::Fmadd | Op::Fmsub | Op::Fnmsub | Op::Fnmadd => {
                        let (negate_product, negate_c) = match insn.op {
                            Op::Fmadd => (0, 0),
                            Op::Fmsub => (0, SIGN),
                            Op::Fnmsub => (SIGN, 0),
                            _ => (SIGN, SIGN),
                        };
                        let (a, b, c) = (f!(insn.rs1) ^ negate_product, f!(insn.rs2()), f!(insn.imm >> 8) ^ negate_c);
                        let value = rounded!(|mode, flags| float::mul_add(a, b, c, mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::Fadd => {
                        let value = rounded!(|mode, flags| float::add(f!(insn.rs1), f!(insn.rs2()), mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::Fsub => {
                        let value = rounded!(|mode, flags| float::add(f!(insn.rs1), f!(insn.rs2()) ^ SIGN, mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::Fmul => {
                        let value = rounded!(|mode, flags| float::mul(f!(insn.rs1), f!(insn.rs2()), mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::Fdiv => {
                        let value = rounded!(|mode, flags| float::div(f!(insn.rs1), f!(insn.rs2()), mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::Fsqrt => {
                        let value = rounded!(|mode, flags| float::sqrt(f!(insn.rs1), mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::FcvtWS => {
                        set!(rounded!(|mode, flags| float::to_i32(f!(insn.rs1), mode, flags)));
                        self.csrs.status |= MSTATUS_FS;
                    }
                    Op::FcvtWuS => {
                        set!(rounded!(|mode, flags| float::to_u32(f!(insn.rs1), mode, flags)));
                        self.csrs.status |= MSTATUS_FS;
                    }
                    Op::FcvtSW => {
                        let value = rounded!(|mode, flags| float::from_i32(rs1!(), mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::FcvtSWu => {
                        let value = rounded!(|mode, flags| float::from_u32(rs1!(), mode, flags));
                        self.set_f(insn, value);
                    }
                    Op::Fsgnj | Op::Fsgnjn | Op::Fsgnjx => {
                        needs_float!();
                        let (a, b) = (f!(insn.rs1), f!(insn.rs2()));
                        let sign = match insn.op {
                            Op::Fsgnj => b,
                            Op::Fsgnjn => !b,
                            _ => a ^ b,
                        };
                        self.set_f(insn, a & !SIGN | sign & SIGN);
                    }
                    Op::Fmin | Op::Fmax => {
                        needs_float!();
                        let pick = if insn.op == Op::Fmin { float::min } else { float::max };
                        let value = pick(f!(insn.rs1), f!(insn.rs2()), &mut self.csrs.float_flags);
                        self.set_f(insn, value);
                    }
                    Op::Feq | Op::Flt | Op::Fle => {
                        needs_float!();
                        let compare = match insn.op {
                            Op::Feq => float::eq,
                            Op::Flt => float::lt,
                            _ => float::le,
                        };
                        set!(compare(f!(insn.rs1), f!(insn.rs2()), &mut self.csrs.float_flags).into());
                        self.csrs.status |= MSTATUS_FS;
                    }
                    Op::Fclass => {
                        needs_float!();
                        set!(float::classify(f!(insn.rs1)));
                    }
                    Op::FmvXW => {
                        needs_float!();
                        set!(f!(insn.rs1));
                    }
                    Op::FmvWX => {
                        needs_float!();
                        self.set_f(insn, rs1!());
                    }
                }
                at += insn.len();
            }
        }
    }
}

// The pointers are to tables of `memory`, which is `Sync`.
unsafe impl Send for Hart {}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: u32 = 0x8000_0000;
    const DATA: u32 = 0x8000_1000;
    const ALL: Isa = Isa { m: true, a: true, f: true, c: true };
    const EBREAK: u32 = 0x0010_0073;

    fn hart(code: &[u32]) -> Hart {
        let mut memory = Memory::new();
        memory.add(CODE, 0x2000, true).unwrap();
        let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
        memory.write(CODE, &bytes).unwrap();
        let (bus, signals, clock) = (Arc::default(), Arc::default(), Arc::default());
        Hart::new(0, ALL, CODE, Arc::new(memory), bus, signals, clock)
    }

    /// Runs `code` up to the `ebreak` it is given, with x1 to x3 set.
    fn run(code: &[u32], x: [u32; 3]) -> Hart {
        let mut hart = hart(&[code, &[EBREAK]].concat());
        hart.x[1..4].copy_from_slice(&x);
        hart.csrs.status |= MSTATUS_FS;
        assert_eq!(hart.execute::<false>(), Err(trap(BREAKPOINT, hart.pc)));
        hart
    }

    fn r(funct7: u32, funct3: u32) -> u32 {
        funct7 << 25 | 2 << 20 | 1 << 15 | funct3 << 12 | 4 << 7 | 0x33
    }

    #[test]
    fn divides_as_specified() {
        let result = |funct3, a: i32, b: i32| run(&[r(1, funct3)], [a as u32, b as u32, 0]).x[4] as i32;
        assert_eq!([4, 5, 6, 7].map(|op| result(op, 7, 0)), [-1, -1, 7, 7]);
        assert_eq!([4, 6].map(|op| result(op, i32::MIN, -1)), [i32::MIN, 0]);
        assert_eq!([4, 6].map(|op| result(op, -7, 2)), [-3, -1]);
    }

    #[test]
    fn multiplies_the_upper_half() {
        let result = |funct3, a: u32, b: u32| run(&[r(1, funct3)], [a, b, 0]).x[4];
        assert_eq!([1, 2, 3].map(|op| result(op, !0, !0)), [0, !0, !0 - 1]);
    }

    #[test]
    fn x0_stays_0() {
        // addi x0, x1, 5; addi x4, x0, 1
        assert_eq!(run(&[0x0050_8013, 0x0010_0213], [9, 0, 0]).x[4], 1);
    }

    #[test]
    fn sc_fails_after_a_change() {
        // lr.w x4, (x1); sw x2, 0(x1); sc.w x5, x3, (x1)
        let hart = run(&[0x1000_a22f, 0x0020_a023, 0x1830_a2af], [DATA, 7, 8]);
        assert_eq!((hart.x[4], hart.x[5]), (0, 1));
        let hart = run(&[0x1000_a22f, 0x1830_a2af], [DATA, 7, 8]);
        assert_eq!((hart.x[5], hart.load::<u32>(DATA)), (0, Ok(8)));
    }

    #[test]
    fn bad_accesses_are_exceptions() {
        // lw x4, 0(x1); sw x2, 0(x1)
        for (code, address, cause) in [
            (0x0000_a203, DATA + 2, LOAD_MISALIGNED),
            (0x0000_a203, 0x1000, LOAD_FAULT),
            (0x0020_a023, DATA + 1, STORE_MISALIGNED),
            (0x0020_a023, 0x1000, STORE_FAULT),
        ] {
            let mut hart = hart(&[code]);
            hart.x[1] = address;
            assert_eq!(hart.execute::<false>(), Err(trap(cause, address)));
            assert_eq!(hart.pc, CODE);
        }
    }

    #[test]
    fn float_instructions_need_the_fpu_on() {
        // fadd.s f0, f1, f2
        let mut hart = hart(&[0x0020_f053]);
        assert_eq!(hart.execute::<false>(), Err(trap(ILLEGAL, 0)));
    }

    #[test]
    fn steps_over_every_kind_of_instruction() {
        // c.addi x4, 1; jal x0, 4; csrwi mstatus, 8; csrwi mie, 8; wfi; ecall
        let code = [0x006f_0205, 0x5073_0040, 0x5073_3004, 0x0073_3044, 0x0073_1050, 0];
        let mut hart = hart(&code);
        hart.csrs.vector = DATA;
        hart.signals.set(signals::SOFTWARE, true);
        let stops: Vec<_> = (0..6).map(|_| (hart.step(), hart.pc)).collect();
        let pcs = [CODE + 2, CODE + 6, CODE + 10, CODE + 14, CODE + 18, DATA];
        assert_eq!(stops, pcs.map(|pc| (Stop::Stepped, pc)));
        assert_eq!((hart.x[4], hart.csrs.cause), (1, ECALL));
    }

    #[test]
    fn steps_into_the_next_page() {
        let mut hart = hart(&[]);
        // c.nop, and an instruction that is in both pages.
        hart.memory.write(DATA - 4, &[0x01, 0, 0x13, 0x02, 0x12, 0]).unwrap();
        hart.pc = DATA - 4;
        assert_eq!([hart.step(), hart.step()], [Stop::Stepped; 2]);
        assert_eq!((hart.pc, hart.x[4]), (DATA + 2, 1));
    }

    #[test]
    fn an_interrupt_waits_for_the_next_run() {
        // nop; j .
        let mut hart = hart(&[0x13, 0x6f]);
        hart.csrs.status |= MSTATUS_MIE;
        hart.csrs.enabled = signals::SOFTWARE;
        hart.csrs.vector = DATA;
        hart.signals.set(signals::SOFTWARE, true);
        assert_eq!((hart.step(), hart.pc), (Stop::Stepped, CODE + 4));
        let points = Points { breakpoints: [DATA].into(), ..Default::default() };
        hart.set_points(&points);
        assert_eq!((hart.run(), hart.pc, hart.csrs.epc), (Stop::Breakpoint, DATA, CODE + 4));
    }

    #[test]
    fn stops_before_what_a_point_is_for() {
        // addi x4, x4, 1; sb x2, 1(x1); lw x5, 0(x1); amoadd.w x6, x2, (x1); j .
        let code = [0x0012_0213, 0x0020_80a3, 0x0000_a283, 0x0020_a32f, 0x6f];
        let mut hart = hart(&code);
        hart.x[1] = DATA;
        hart.x[2] = 7;
        assert_eq!((hart.step(), hart.x[4]), (Stop::Stepped, 1));
        hart.pc = CODE;
        hart.set_points(&Points { breakpoints: [CODE].into(), ..Default::default() });
        assert_eq!([hart.run(), hart.step()], [Stop::Breakpoint; 2]);
        assert_eq!((hart.pc, hart.x[4]), (CODE, 1));

        let watch = |address, len, reads, writes| Points {
            watchpoints: [Watchpoint { address, len, reads, writes }].into(),
            ..Default::default()
        };
        for (points, pc) in [
            (watch(DATA + 1, 1, false, true), 4),
            (watch(DATA, 1, false, true), 12),
            (watch(DATA + 3, 1, true, false), 8),
            (watch(DATA + 1, 3, true, true), 4),
        ] {
            hart.pc = CODE;
            hart.set_points(&points);
            let address = points.watchpoints.first().unwrap().address;
            assert_eq!((hart.run(), hart.pc), (Stop::Watchpoint(address), CODE + pc));
        }
        // Only the `sb` was done.
        hart.set_points(&Points::default());
        assert_eq!(hart.load::<u32>(DATA), Ok(0x700));
    }

    #[test]
    fn runs_new_code_after_fence_i() {
        // sw x2, 12(x1); addi x4, x0, 1; fence.i; then what x2 is.
        let code = [0x0020_a623, 0x0010_0213, 0x0000_100f, 0x0000_0013];
        assert_eq!(run(&code, [CODE, 0x0020_0213, 0]).x[4], 2);
    }

    #[test]
    fn an_exception_without_a_handler_stops() {
        assert_eq!(hart(&[EBREAK]).run(), Stop::NoHandler { cause: BREAKPOINT, pc: CODE, value: CODE });
    }

    #[test]
    fn wfi_waits_for_an_interrupt() {
        // csrwi mie, 8; wfi; ebreak
        let mut hart = hart(&[0x3044_5073, 0x1050_0073, EBREAK]);
        let signals = hart.signals.clone();
        let thread = std::thread::spawn(move || {
            hart.signals.waiter().attach();
            hart.execute::<false>()
        });
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(!thread.is_finished());
        signals.set(signals::SOFTWARE, true);
        assert_eq!(thread.join().unwrap(), Err(trap(BREAKPOINT, CODE + 8)));
    }
}
