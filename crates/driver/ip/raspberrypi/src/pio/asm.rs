/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The assembler that the code of `pio!` and `pio_instr!` runs in const
 * evaluation, with the encodings of PIO version 1, which include those of
 * version 0.
 */

use core::marker::PhantomData;

use super::program::{
    Body, Fifo, GROUPS, Group, GroupId, Instr, IrqName, MAX_LEN, NONE, Program, PublicLabel, Shift, Status, V0, V1,
};

const MAX_LABELS: usize = 128;
const MAX_SCOPES: usize = 32;
const MAX_IRQS: usize = 8;
const MAX_COUNTS: [u8; GROUPS] = [32, 5, 5, 32, 4];

const JMP: u16 = 0x0000;
const WAIT: u16 = 0x2000;
const IN: u16 = 0x4000;
const OUT: u16 = 0x6000;
const PUSH: u16 = 0x8000;
const PULL: u16 = 0x8080;
const MOV_RX: u16 = 0x8010;
const MOV: u16 = 0xa000;
const IRQ: u16 = 0xc000;
const SET: u16 = 0xe000;

const SOURCE_PINS: u16 = 0;
const DESTINATION_PINS: u16 = 0;
const DESTINATION_PINDIRS: u16 = 4;
const MOV_PINDIRS: u16 = 3;

/// Where a flag is, as the index field of `irq` and `wait irq` encodes it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IrqMode {
    This = 0,
    Prev = 1,
    Rel = 2,
    Next = 3,
}

/// The state of a pin at the start.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Only counted.
    None,
    Low,
    High,
    Float,
    Extern,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pull {
    None,
    Up,
    Down,
}

#[derive(Clone, Copy)]
struct Slot {
    word: u16,
    delay: u8,
    side: u8,
    raw: bool,
    target: Option<Target>,
    irq: u8,
    gpio: u8,
    ctx: &'static str,
}

const EMPTY_SLOT: Slot =
    Slot { word: 0, delay: 0, side: NONE, raw: false, target: None, irq: NONE, gpio: NONE, ctx: "" };

/// A label that an instruction refers to. One without an index is told apart
/// by the iteration of the loop that has it.
#[derive(Clone, Copy)]
pub struct Target {
    id: u16,
    key: u32,
    name: &'static str,
}

#[derive(Clone, Copy)]
struct LabelDef {
    id: u16,
    key: u32,
    address: u8,
}

/// Builds a program, one directive or instruction at a time. `ctx` is where
/// it is, for errors.
pub struct Asm {
    slots: [Slot; MAX_LEN],
    len: usize,
    origin: u8,
    wrap_target: u8,
    wrap: u8,
    side_opt: bool,
    side_pindirs: bool,
    groups: [Group; GROUPS],
    covered: [u32; GROUPS],
    single: [bool; GROUPS],
    uses: [bool; GROUPS],
    in_reads: u8,
    jmp_reads: u8,
    set_values: u32,
    gpio_pull_ups: u64,
    gpio_pull_downs: u64,
    osr: Shift,
    isr: Shift,
    fifo: Fifo,
    status: Status,
    labels: [LabelDef; MAX_LABELS],
    label_count: usize,
    instances: [u32; MAX_SCOPES],
    next_instance: u32,
    irqs: [IrqName; MAX_IRQS],
    irq_count: usize,
    fixed_irqs: u8,
    puts: bool,
    gets: bool,
    v1: bool,
}

#[allow(clippy::new_without_default)]
impl Asm {
    pub const fn new() -> Self {
        Self {
            slots: [EMPTY_SLOT; MAX_LEN],
            len: 0,
            origin: NONE,
            wrap_target: NONE,
            wrap: NONE,
            side_opt: false,
            side_pindirs: false,
            groups: [Group::EMPTY; GROUPS],
            covered: [0; GROUPS],
            single: [false; GROUPS],
            uses: [false; GROUPS],
            in_reads: 0,
            jmp_reads: 0,
            set_values: 0,
            gpio_pull_ups: 0,
            gpio_pull_downs: 0,
            osr: Shift::DEFAULT,
            isr: Shift::DEFAULT,
            fifo: Fifo::TxRx,
            status: Status { select: 0, n: 0, irq: NONE },
            labels: [LabelDef { id: 0, key: 0, address: 0 }; MAX_LABELS],
            label_count: 0,
            instances: [0; MAX_SCOPES],
            next_instance: 1,
            irqs: [IrqName { name: "", public: false, rel: false }; MAX_IRQS],
            irq_count: 0,
            fixed_irqs: 0,
            puts: false,
            gets: false,
            v1: false,
        }
    }

    pub const fn side_set(&mut self, opt: bool, pindirs: bool, ctx: &'static str) {
        if (opt && self.side_opt) || (pindirs && self.side_pindirs) {
            fail("it says that twice", ctx);
        }
        self.side_opt |= opt;
        self.side_pindirs |= pindirs;
    }

    /// Positions `start..end` of a group, or the only pin of a group of one
    /// if `single`.
    #[allow(clippy::too_many_arguments)]
    pub const fn pins(
        &mut self,
        group: u8,
        single: bool,
        start: u32,
        end: u32,
        state: State,
        pull: Pull,
        ctx: &'static str,
    ) {
        let g = group as usize;
        let (start, end) = if single { (0, 1) } else { (start, end) };
        if start >= end || end > MAX_COUNTS[g] as u32 {
            fail("the range is empty, or beyond what the group can have", ctx);
        }
        if (single && self.covered[g] != 0) || self.single[g] {
            fail("a group of one pin cannot have other lines", ctx);
        }
        let positions = (u32::MAX >> (32 - (end - start))) << start;
        if self.covered[g] & positions != 0 {
            fail("these pins are already declared", ctx);
        }
        let output = g == GroupId::Out as usize || g == GroupId::Set as usize || g == GroupId::SideSet as usize;
        match state {
            State::None if output => fail("an output group needs low, high, float or extern", ctx),
            State::Low | State::High | State::Float if !output => {
                fail("only output groups have low, high and float", ctx)
            }
            State::Extern if !matches!(pull, Pull::None) => fail("pins that are extern have no pull", ctx),
            _ => {}
        }
        self.covered[g] |= positions;
        self.single[g] = single;
        let group = &mut self.groups[g];
        if end as u8 > group.count {
            group.count = end as u8;
        }
        if !matches!(state, State::Extern) {
            group.managed |= positions;
        }
        if matches!(state, State::Low | State::High) {
            group.outputs |= positions;
        }
        if matches!(state, State::High) {
            group.highs |= positions;
        }
        match pull {
            Pull::Up => group.pull_ups |= positions,
            Pull::Down => group.pull_downs |= positions,
            Pull::None => {}
        }
    }

    pub const fn gpio(&mut self, gpio: u32, pull: Pull, ctx: &'static str) {
        if gpio >= 48 {
            fail("there is no such GPIO", ctx);
        }
        let bit = 1u64 << gpio;
        if (self.gpio_pull_ups | self.gpio_pull_downs) & bit != 0 {
            fail("the GPIO is already declared", ctx);
        }
        match pull {
            Pull::Up => self.gpio_pull_ups |= bit,
            Pull::Down => self.gpio_pull_downs |= bit,
            Pull::None => fail("a GPIO is only declared for its pull", ctx),
        }
    }

    pub const fn shift(&mut self, osr: bool, right: bool, auto: bool, threshold: u32, ctx: &'static str) {
        if threshold == 0 || threshold > 32 {
            fail("the threshold is 1 to 32", ctx);
        }
        let shift = Shift { right, auto, threshold: threshold as u8 };
        if osr {
            self.osr = shift;
        } else {
            self.isr = shift;
        }
    }

    pub const fn fifo(&mut self, fifo: Fifo) {
        if matches!(fifo, Fifo::TxPut | Fifo::TxGet | Fifo::PutGet) {
            self.v1 = true;
        }
        self.fifo = fifo;
    }

    pub const fn mov_status_fifo(&mut self, rx: bool, n: u32, ctx: &'static str) {
        if n > 15 {
            fail("the level is 0 to 15", ctx);
        }
        self.status = Status { select: rx as u8, n: n as u8, irq: NONE };
    }

    pub const fn mov_status_irq(&mut self, mode: IrqMode, flag: u32, ctx: &'static str) {
        if flag > 7 || matches!(mode, IrqMode::Rel) {
            fail("the flag is 0 to 7, without rel", ctx);
        }
        self.v1 = true;
        let n = match mode {
            IrqMode::Prev => 8,
            IrqMode::Next => 16,
            _ => 0,
        };
        if matches!(mode, IrqMode::This) {
            self.fixed_irqs |= 1 << flag;
        }
        self.status = Status { select: 2, n: n + flag as u8, irq: NONE };
    }

    pub const fn mov_status_irq_name(&mut self, irq: u8) {
        self.v1 = true;
        self.status = Status { select: 2, n: 0, irq };
    }

    pub const fn origin(&mut self, origin: u32, ctx: &'static str) {
        if origin >= MAX_LEN as u32 || self.origin != NONE {
            fail("the origin is 0 to 31, and given once", ctx);
        }
        self.origin = origin as u8;
    }

    pub const fn wrap_target(&mut self, ctx: &'static str) {
        if self.wrap_target != NONE {
            fail("a program has one wrap target", ctx);
        }
        self.wrap_target = self.len as u8;
    }

    pub const fn wrap(&mut self, ctx: &'static str) {
        if self.wrap != NONE || self.len == 0 {
            fail("a program wraps once, after an instruction", ctx);
        }
        self.wrap = self.len as u8 - 1;
    }

    /// `.irq`, in the order that `pio!` numbers them.
    pub const fn irq_name(&mut self, name: &'static str, public: bool) {
        self.irqs[self.irq_count] = IrqName { name, public, rel: false };
        self.irq_count += 1;
    }

    /// Starts an iteration of the loop `scope`, of whose labels it has its own.
    pub const fn enter(&mut self, scope: usize) {
        self.instances[scope] = self.next_instance;
        self.next_instance += 1;
    }

    pub const fn target(&self, id: u16, scope: usize, name: &'static str) -> Target {
        Target { id, key: self.instances[scope], name }
    }

    pub const fn indexed_target(&self, id: u16, index: u32, name: &'static str) -> Target {
        Target { id, key: index, name }
    }

    pub const fn label(&mut self, target: Target) {
        let mut i = 0;
        while i < self.label_count {
            if self.labels[i].id == target.id && self.labels[i].key == target.key {
                fail("the label is defined twice", target.name);
            }
            i += 1;
        }
        if self.label_count == MAX_LABELS {
            fail("there are too many labels", target.name);
        }
        self.labels[self.label_count] = LabelDef { id: target.id, key: target.key, address: self.len as u8 };
        self.label_count += 1;
    }

    pub const fn jmp(&mut self, condition: u32, target: Target, ctx: &'static str) {
        if condition == 6 {
            self.uses_jmp(1);
        }
        let slot = self.push(JMP | (condition as u16) << 5, ctx);
        slot.target = Some(target);
    }

    /// A jump to an offset in the program, or to an address for `pio_instr!`.
    pub const fn jmp_to(&mut self, condition: u32, address: u32, ctx: &'static str) {
        if address >= MAX_LEN as u32 {
            fail("the address is 0 to 31", ctx);
        }
        if condition == 6 {
            self.uses_jmp(1);
        }
        let slot = self.push(JMP | (condition as u16) << 5, ctx);
        slot.target = Some(Target { id: u16::MAX, key: address, name: "" });
    }

    /// `wait gpio`, `wait pin` and `wait jmppin`: sources 0, 1 and 3.
    pub const fn wait(&mut self, polarity: u32, source: u32, index: u32, ctx: &'static str) {
        let polarity = bit(polarity, ctx);
        match source {
            0 => {
                if index >= 48 {
                    fail("there is no such GPIO", ctx);
                }
                let slot = self.push(WAIT | polarity << 7, ctx);
                slot.gpio = index as u8;
            }
            1 => {
                if index > 31 {
                    fail("the pin is 0 to 31", ctx);
                }
                self.uses_in(index + 1);
                self.push(WAIT | polarity << 7 | 1 << 5 | index as u16, ctx);
            }
            _ => {
                if index > 3 {
                    fail("the offset is 0 to 3", ctx);
                }
                self.v1 = true;
                self.uses_jmp(index + 1);
                self.push(WAIT | polarity << 7 | 3 << 5 | index as u16, ctx);
            }
        }
    }

    pub const fn wait_irq(&mut self, polarity: u32, mode: IrqMode, flag: u32, ctx: &'static str) {
        let index = self.irq_index(mode, flag, ctx);
        self.push(WAIT | bit(polarity, ctx) << 7 | 2 << 5 | index, ctx);
    }

    pub const fn wait_irq_name(&mut self, polarity: u32, irq: u8, rel: bool, ctx: &'static str) {
        let index = self.named_irq(irq, rel);
        let slot = self.push(WAIT | bit(polarity, ctx) << 7 | 2 << 5 | index, ctx);
        slot.irq = irq;
    }

    pub const fn r#in(&mut self, source: u32, count: u32, ctx: &'static str) {
        if source == SOURCE_PINS as u32 {
            self.uses_in(count);
        }
        self.push(IN | (source as u16) << 5 | bits(count, ctx), ctx);
    }

    pub const fn out(&mut self, destination: u32, count: u32, ctx: &'static str) {
        if destination == DESTINATION_PINS as u32 || destination == DESTINATION_PINDIRS as u32 {
            self.uses[GroupId::Out as usize] = true;
        }
        self.push(OUT | (destination as u16) << 5 | bits(count, ctx), ctx);
    }

    pub const fn push_isr(&mut self, if_full: bool, block: bool, ctx: &'static str) {
        self.push(PUSH | (if_full as u16) << 6 | (block as u16) << 5, ctx);
    }

    pub const fn pull_osr(&mut self, if_empty: bool, block: bool, ctx: &'static str) {
        self.push(PULL | (if_empty as u16) << 6 | (block as u16) << 5, ctx);
    }

    pub const fn mov(&mut self, destination: u32, op: u32, source: u32, ctx: &'static str) {
        if destination == DESTINATION_PINS as u32 || destination == MOV_PINDIRS as u32 {
            self.uses[GroupId::Out as usize] = true;
        }
        if destination == MOV_PINDIRS as u32 {
            self.v1 = true;
        }
        if source == SOURCE_PINS as u32 {
            self.uses[GroupId::In as usize] = true;
        }
        self.push(MOV | (destination as u16) << 5 | (op as u16) << 3 | source as u16, ctx);
    }

    /// `mov rxfifo[i], isr`, or by `y` if `index` is `None`.
    pub const fn mov_to_rx(&mut self, index: Option<u32>, ctx: &'static str) {
        self.v1 = true;
        self.puts = true;
        let word = self.rx_index(index, ctx);
        self.push(MOV_RX | word, ctx);
    }

    /// `mov osr, rxfifo[i]`, or by `y` if `index` is `None`.
    pub const fn mov_from_rx(&mut self, index: Option<u32>, ctx: &'static str) {
        self.v1 = true;
        self.gets = true;
        let word = self.rx_index(index, ctx);
        self.push(MOV_RX | 0x80 | word, ctx);
    }

    pub const fn irq(&mut self, clear: bool, wait: bool, mode: IrqMode, flag: u32, ctx: &'static str) {
        let index = self.irq_index(mode, flag, ctx);
        self.push(IRQ | (clear as u16) << 6 | (wait as u16) << 5 | index, ctx);
    }

    pub const fn irq_named(&mut self, clear: bool, wait: bool, irq: u8, rel: bool, ctx: &'static str) {
        let index = self.named_irq(irq, rel);
        let slot = self.push(IRQ | (clear as u16) << 6 | (wait as u16) << 5 | index, ctx);
        slot.irq = irq;
    }

    pub const fn set(&mut self, destination: u32, value: u32, ctx: &'static str) {
        if value > 31 {
            fail("the value is 0 to 31", ctx);
        }
        if destination == DESTINATION_PINS as u32 || destination == DESTINATION_PINDIRS as u32 {
            self.uses[GroupId::Set as usize] = true;
            self.set_values |= value;
        }
        self.push(SET | (destination as u16) << 5 | value as u16, ctx);
    }

    pub const fn nop(&mut self, ctx: &'static str) {
        self.mov(2, 0, 2, ctx);
    }

    pub const fn word(&mut self, value: u32, ctx: &'static str) {
        if value > 0xffff {
            fail("a word has 16 bits", ctx);
        }
        let slot = self.push(value as u16, ctx);
        slot.raw = true;
    }

    /// Of the last instruction.
    pub const fn side(&mut self, value: u32) {
        let slot = &mut self.slots[self.len - 1];
        if value > 31 || slot.side != NONE || slot.raw {
            fail("the side-set is given twice, too large, or on a word", slot.ctx);
        }
        slot.side = value as u8;
        self.uses[GroupId::SideSet as usize] = true;
    }

    /// Of the last instruction.
    pub const fn delay(&mut self, cycles: u32) {
        let slot = &mut self.slots[self.len - 1];
        if cycles > 31 || slot.delay != 0 || slot.raw {
            fail("the delay is given twice, too large, or on a word", slot.ctx);
        }
        slot.delay = cycles as u8;
    }

    pub const fn finish_v0(self, irqs: &'static [IrqName], labels: &'static [PublicLabel]) -> Program<V0> {
        if self.v1 {
            fail("it uses instructions of PIO version 1", "the program");
        }
        Program { body: self.body(irqs, labels), _version: PhantomData }
    }

    pub const fn finish_v1(self, irqs: &'static [IrqName], labels: &'static [PublicLabel]) -> Program<V1> {
        Program { body: self.body(irqs, labels), _version: PhantomData }
    }

    /// The names of `.irq`, once all instructions are in.
    pub const fn irq_names<const N: usize>(&self) -> [IrqName; N] {
        let mut names = [IrqName { name: "", public: false, rel: false }; N];
        let mut i = 0;
        while i < N {
            names[i] = self.irqs[i];
            i += 1;
        }
        names
    }

    /// The offsets of `public` labels, which are not in loops.
    pub const fn public_labels<const N: usize>(&self, ids: [u16; N], names: [&'static str; N]) -> [PublicLabel; N] {
        let mut labels = [PublicLabel { name: "", offset: NONE }; N];
        let mut i = 0;
        while i < N {
            labels[i].name = names[i];
            let mut j = 0;
            while j < self.label_count {
                if self.labels[j].id == ids[i] && self.labels[j].key == 0 {
                    labels[i].offset = self.labels[j].address;
                }
                j += 1;
            }
            i += 1;
        }
        labels
    }

    pub const fn instr_v0(self) -> Instr<V0> {
        if self.v1 {
            fail("it uses instructions of PIO version 1", "the instruction");
        }
        let (word, delay, side, gpio) = self.single();
        Instr { word, delay, side, gpio, _version: PhantomData }
    }

    pub const fn instr_v1(self) -> Instr<V1> {
        let (word, delay, side, gpio) = self.single();
        Instr { word, delay, side, gpio, _version: PhantomData }
    }

    const fn single(&self) -> (u16, u8, u8, u8) {
        let slot = &self.slots[0];
        if self.len != 1 || slot.irq != NONE {
            fail("it is one instruction, without labels or named flags", slot.ctx);
        }
        let mut word = slot.word;
        if let Some(target) = slot.target {
            if target.id != u16::MAX {
                fail("it jumps to an address, not a label", slot.ctx);
            }
            word |= target.key as u16;
        }
        let word = if slot.raw { slot.word } else { word };
        (word, slot.delay, slot.side, slot.gpio)
    }

    const fn push(&mut self, word: u16, ctx: &'static str) -> &mut Slot {
        if self.len == MAX_LEN {
            fail("the program has more than 32 instructions", ctx);
        }
        self.slots[self.len] = Slot { word, ctx, ..EMPTY_SLOT };
        self.len += 1;
        &mut self.slots[self.len - 1]
    }

    const fn uses_in(&mut self, reads: u32) {
        self.uses[GroupId::In as usize] = true;
        if reads > self.in_reads as u32 {
            self.in_reads = reads as u8;
        }
    }

    const fn uses_jmp(&mut self, reads: u32) {
        self.uses[GroupId::Jmp as usize] = true;
        if reads > self.jmp_reads as u32 {
            self.jmp_reads = reads as u8;
        }
    }

    const fn irq_index(&mut self, mode: IrqMode, flag: u32, ctx: &'static str) -> u16 {
        if flag > 7 {
            fail("the flag is 0 to 7", ctx);
        }
        match mode {
            IrqMode::Prev | IrqMode::Next => self.v1 = true,
            IrqMode::Rel => self.fixed_irqs |= 0xf << (flag & 4),
            IrqMode::This => self.fixed_irqs |= 1 << flag,
        }
        (mode as u16) << 3 | flag as u16
    }

    const fn named_irq(&mut self, irq: u8, rel: bool) -> u16 {
        if rel {
            self.irqs[irq as usize].rel = true;
            (IrqMode::Rel as u16) << 3
        } else {
            0
        }
    }

    const fn rx_index(&self, index: Option<u32>, ctx: &'static str) -> u16 {
        match index {
            None => 0,
            Some(i) if i < 4 => 0x8 | i as u16,
            Some(_) => fail("the entry is 0 to 3", ctx),
        }
    }

    const fn body(self, irqs: &'static [IrqName], labels: &'static [PublicLabel]) -> Body {
        self.check_groups();
        let side_bits = self.groups[GroupId::SideSet as usize].count;
        if side_bits + self.side_opt as u8 > 5 {
            fail("side-set has at most 5 bits, of which one is the enable of `opt`", "`.side_set`");
        }
        let delay_bits = 5 - side_bits - self.side_opt as u8;
        let mut code = [0u16; MAX_LEN];
        let mut jumps = 0;
        let mut irq_names = [NONE; MAX_LEN];
        let mut gpios = [NONE; MAX_LEN];
        let mut i = 0;
        while i < self.len {
            let slot = &self.slots[i];
            irq_names[i] = slot.irq;
            gpios[i] = slot.gpio;
            if slot.raw {
                code[i] = slot.word;
                i += 1;
                continue;
            }
            let mut word = slot.word;
            if let Some(target) = slot.target {
                word |= self.resolve(target, slot.ctx) as u16;
                jumps |= 1 << i;
            }
            if slot.delay as u32 >= 1 << delay_bits {
                fail("the delay does not fit the bits that side-set leaves", slot.ctx);
            }
            let mut field = slot.delay as u16;
            if slot.side != NONE {
                if side_bits == 0 {
                    fail("it has side-set, but the program declares no side-set pins", slot.ctx);
                }
                if slot.side as u32 >= 1 << side_bits {
                    fail("the side-set value does not fit its pins", slot.ctx);
                }
                let side = (self.side_opt as u16) << side_bits | slot.side as u16;
                field |= side << delay_bits;
            } else if side_bits > 0 && !self.side_opt {
                fail("it has no side-set, which is not `opt`", slot.ctx);
            }
            code[i] = word | field << 8;
            i += 1;
        }
        let uses_jmp = self.uses[GroupId::Jmp as usize];
        let mut groups = self.groups;
        if uses_jmp && groups[GroupId::Jmp as usize].count == 0 {
            groups[GroupId::Jmp as usize].count = self.jmp_reads;
        }
        Body {
            code,
            len: self.len as u8,
            origin: self.origin,
            wrap_target: if self.wrap_target == NONE { 0 } else { self.wrap_target },
            wrap: if self.wrap == NONE { self.len.saturating_sub(1) as u8 } else { self.wrap },
            jumps,
            irq_names,
            gpios,
            side_bits,
            side_opt: self.side_opt,
            side_pindirs: self.side_pindirs,
            groups,
            gpio_pull_ups: self.gpio_pull_ups,
            gpio_pull_downs: self.gpio_pull_downs,
            osr: self.osr,
            isr: self.isr,
            fifo: self.fifo,
            status: self.status,
            fixed_irqs: self.fixed_irqs,
            irqs,
            labels,
        }
    }

    const fn declared(&self, group: GroupId) -> bool {
        self.groups[group as usize].count > 0
    }

    const fn check_groups(&self) {
        if self.len == 0 {
            fail("there are no instructions", "the program");
        }
        if self.uses[GroupId::Out as usize] && !self.declared(GroupId::Out) {
            fail("it writes OUT pins, but has no `.out`", "the program");
        }
        if self.uses[GroupId::Set as usize] && !self.declared(GroupId::Set) {
            fail("it writes SET pins, but has no `.set`", "the program");
        }
        if self.uses[GroupId::In as usize] && !self.declared(GroupId::In) {
            fail("it reads IN pins, but has no `.in`", "the program");
        }
        if self.in_reads > self.groups[GroupId::In as usize].count {
            fail("it reads beyond the pins of `.in`", "the program");
        }
        let set_count = self.groups[GroupId::Set as usize].count;
        if self.uses[GroupId::Set as usize] && self.set_values >= 1 << set_count {
            fail("`set pins` or `set pindirs` has a value beyond the pins of `.set`", "the program");
        }
        if self.declared(GroupId::Jmp) && self.jmp_reads > self.groups[GroupId::Jmp as usize].count {
            fail("it reads beyond the pins of `.jmp`", "the program");
        }
        if self.uses[GroupId::SideSet as usize] && !self.declared(GroupId::SideSet) {
            fail("it has side-set, but no `.side_set` pins", "the program");
        }
        if (self.side_opt || self.side_pindirs) && !self.declared(GroupId::SideSet) {
            fail("`.side_set` has attributes, but no pins", "the program");
        }
        if self.puts && !matches!(self.fifo, Fifo::TxPut | Fifo::PutGet) {
            fail("`mov rxfifo[..], isr` needs `.fifo txput` or `.fifo putget`", "the program");
        }
        if self.gets && !matches!(self.fifo, Fifo::TxGet | Fifo::PutGet) {
            fail("`mov osr, rxfifo[..]` needs `.fifo txget` or `.fifo putget`", "the program");
        }
    }

    const fn resolve(&self, target: Target, ctx: &'static str) -> u8 {
        if target.id == u16::MAX {
            if target.key >= self.len as u32 {
                fail("it jumps beyond the program", ctx);
            }
            return target.key as u8;
        }
        let mut i = 0;
        while i < self.label_count {
            let label = &self.labels[i];
            if label.id == target.id && label.key == target.key {
                if label.address as usize >= self.len {
                    fail("the label is after the last instruction", target.name);
                }
                return label.address;
            }
            i += 1;
        }
        fail("the label is not defined here", target.name)
    }
}

const fn bit(value: u32, ctx: &'static str) -> u16 {
    if value > 1 {
        fail("the polarity is 0 or 1", ctx);
    }
    value as u16
}

/// A bit count of 1 to 32, which encodes 32 as 0.
const fn bits(count: u32, ctx: &'static str) -> u16 {
    if count == 0 || count > 32 {
        fail("the bit count is 1 to 32", ctx);
    }
    (count & 31) as u16
}

const MESSAGE: usize = 256;

const fn fail(what: &str, ctx: &str) -> ! {
    let mut buffer = [0u8; MESSAGE];
    let mut len = 0;
    let parts = [what.as_bytes(), b": ", ctx.as_bytes()];
    let mut p = 0;
    while p < parts.len() {
        let part = parts[p];
        let mut i = 0;
        while i < part.len() && len < MESSAGE {
            buffer[len] = part[i];
            len += 1;
            i += 1;
        }
        p += 1;
    }
    let (message, _) = buffer.split_at(len);
    match core::str::from_utf8(message) {
        Ok(message) => panic!("{}", message),
        Err(_) => panic!("{}", what),
    }
}
