/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Programs that `pio!` assembles at build time, and what is loaded with them.
 */

use core::marker::PhantomData;

/// Programs that only use instructions of PIO version 0, which all SoCs have.
pub struct V0;
/// Programs that use instructions that PIO version 1 added.
pub struct V1;

mod sealed {
    pub trait Version {}
    impl Version for super::V0 {}
    impl Version for super::V1 {}
}

pub trait Version: sealed::Version {}
impl Version for V0 {}
impl Version for V1 {}

/// The versions whose programs this SoC's PIO runs.
#[diagnostic::on_unimplemented(
    message = "this program uses instructions of PIO version 1, which this SoC's PIO does not have",
    label = "a program of PIO version 1"
)]
pub trait Loadable: Version {}
impl Loadable for V0 {}
#[cfg(raspberrypi_pio = "v1")]
impl Loadable for V1 {}

pub(crate) const NONE: u8 = 0xff;
pub(crate) const MAX_LEN: usize = 32;

/// The groups of pins, in the order of `Body::groups`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum GroupId {
    Out = 0,
    Set = 1,
    SideSet = 2,
    In = 3,
    Jmp = 4,
}

pub(crate) const GROUPS: usize = 5;

/// What a program declares for a group of pins. Positions are bits, from the
/// group's first pin.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Group {
    pub(crate) count: u8,
    /// Those that the driver claims and sets up.
    pub(crate) managed: u32,
    pub(crate) outputs: u32,
    pub(crate) highs: u32,
    pub(crate) pull_ups: u32,
    pub(crate) pull_downs: u32,
}

impl Group {
    pub(crate) const EMPTY: Self = Self { count: 0, managed: 0, outputs: 0, highs: 0, pull_ups: 0, pull_downs: 0 };
}

#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shift {
    pub(crate) right: bool,
    pub(crate) auto: bool,
    /// 1 to 32.
    pub(crate) threshold: u8,
}

impl Shift {
    pub(crate) const DEFAULT: Self = Self { right: true, auto: false, threshold: 32 };
}

/// How a state machine's FIFOs are joined, as `.fifo` says.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fifo {
    TxRx,
    Tx,
    Rx,
    TxPut,
    TxGet,
    PutGet,
}

/// What `mov x, status` reads, as `.mov_status` says.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Status {
    /// `STATUS_SEL`: 0 the TX level, 1 the RX level, 2 an IRQ flag.
    pub(crate) select: u8,
    pub(crate) n: u8,
    /// The name of the flag, whose number is added to `n` when it is loaded.
    pub(crate) irq: u8,
}

/// The name of an IRQ flag that `.irq` declares.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct IrqName {
    pub(crate) name: &'static str,
    pub(crate) public: bool,
    /// Used with `rel`, so it takes the four flags of a half.
    pub(crate) rel: bool,
}

#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PublicLabel {
    pub(crate) name: &'static str,
    pub(crate) offset: u8,
}

/// A program that `pio!` assembled, for `V0` or `V1`. It is relocated when it
/// is loaded, and the flags that it names are assigned then.
#[derive(Clone, Copy)]
pub struct Program<V = V0> {
    pub(crate) body: Body,
    pub(crate) _version: PhantomData<V>,
}

#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct Body {
    pub(crate) code: [u16; MAX_LEN],
    pub(crate) len: u8,
    pub(crate) origin: u8,
    pub(crate) wrap_target: u8,
    pub(crate) wrap: u8,
    /// Instructions whose low 5 bits are an address in the program.
    pub(crate) jumps: u32,
    /// For each instruction, the name of the flag that it uses, or `NONE`.
    pub(crate) irq_names: [u8; MAX_LEN],
    /// For each `wait gpio`, the GPIO, or `NONE`.
    pub(crate) gpios: [u8; MAX_LEN],
    pub(crate) side_bits: u8,
    pub(crate) side_opt: bool,
    pub(crate) side_pindirs: bool,
    pub(crate) groups: [Group; GROUPS],
    pub(crate) gpio_pull_ups: u64,
    pub(crate) gpio_pull_downs: u64,
    pub(crate) osr: Shift,
    pub(crate) isr: Shift,
    pub(crate) fifo: Fifo,
    pub(crate) status: Status,
    /// The flags that it uses by number, in this PIO.
    pub(crate) fixed_irqs: u8,
    pub(crate) irqs: &'static [IrqName],
    pub(crate) labels: &'static [PublicLabel],
}

/// Where a state machine starts, or jumps to: a `public` label.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Label {
    pub(crate) offset: u8,
}

/// An IRQ flag that a program declares `public`, which the system may wait
/// for, raise and clear.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Irq {
    pub(crate) index: u8,
}

impl<V> Program<V> {
    /// Panics if there is no `public` label of that name, which is a build
    /// error in a `const`.
    pub const fn label(&self, name: &str) -> Label {
        let labels = self.body.labels;
        let mut i = 0;
        while i < labels.len() {
            if str_eq(labels[i].name, name) {
                if labels[i].offset == NONE {
                    panic!("pio: the public label is in a branch that was left out");
                }
                return Label { offset: labels[i].offset };
            }
            i += 1;
        }
        panic!("pio: the program has no public label of that name")
    }

    /// Panics if there is no `public` IRQ flag of that name, which is a build
    /// error in a `const`.
    pub const fn irq(&self, name: &str) -> Irq {
        let irqs = self.body.irqs;
        let mut i = 0;
        while i < irqs.len() {
            if irqs[i].public && str_eq(irqs[i].name, name) {
                return Irq { index: i as u8 };
            }
            i += 1;
        }
        panic!("pio: the program has no public IRQ flag of that name")
    }

    pub const fn len(&self) -> usize {
        self.body.len as usize
    }

    pub const fn is_empty(&self) -> bool {
        self.body.len == 0
    }

    /// The instructions as assembled, before they are relocated.
    pub fn words(&self) -> &[u16] {
        self.body.words()
    }
}

impl Body {
    pub(crate) fn words(&self) -> &[u16] {
        &self.code[..self.len as usize]
    }

    pub(crate) fn group(&self, id: GroupId) -> &Group {
        &self.groups[id as usize]
    }
}

/// One instruction, for `exec`, that `pio_instr!` assembled. Its side-set and
/// delay are encoded for the state machine that runs it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Instr<V = V0> {
    pub(crate) word: u16,
    pub(crate) delay: u8,
    pub(crate) side: u8,
    pub(crate) gpio: u8,
    pub(crate) _version: PhantomData<V>,
}

impl<V> Instr<V> {
    /// The instruction without side-set and delay.
    pub const fn word(&self) -> u16 {
        self.word
    }
}

pub(crate) const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
