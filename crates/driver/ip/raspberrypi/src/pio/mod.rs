/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PIO, of the version that the SoC chooses with the setting `pio`: programs
 * that `pio!` assembles at build time, and state machines that run them, which
 * a claim finds room for. The SoC gives its PIOs, pins and interrupts as a
 * `Chip`.
 */

mod asm;
mod program;
pub mod regs;
mod spi;
mod state;
#[cfg(test)]
mod tests;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::marker::PhantomData;

use devkit::hal::{self, Error};
use devkit::reg::{RW, Reg};
use devkit::sync::{Mutex, Signal};

pub use program::{Instr, Irq, Label, Loadable, Program, V0, V1, Version};
pub use spi::HalfDuplexSpi;
use program::{Body, Fifo, GROUPS, GroupId, MAX_LEN, NONE};
use regs::Bits;
use state::{BlockState, GroupNames, Line, MAX_PIOS, SMS};

use crate::AliasBits;
use crate::gpio::Pull;

#[doc(hidden)]
pub mod __asm {
    pub use driver_raspberrypi_macros::{pio, pio_instr};

    pub use super::asm::{Asm, IrqMode, Pull, State};
    pub use super::program::Fifo;
}

#[doc(hidden)]
#[macro_export]
macro_rules! __raspberrypi_pio {
    ($($tokens:tt)*) => { $crate::pio::__asm::pio!($crate; $($tokens)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __raspberrypi_pio_instr {
    ($($tokens:tt)*) => { $crate::pio::__asm::pio_instr!($crate; $($tokens)*) };
}

/// Assembles a program at build time, into a `Program` or a `Program<V1>`;
/// see the README for its syntax.
pub use crate::__raspberrypi_pio as pio;
/// Assembles one instruction, for `StateMachine::exec`.
pub use crate::__raspberrypi_pio_instr as pio_instr;

const FLAGS: usize = 8;
const SET_PINS: u16 = 0xe000;
const SET_PINDIRS: u16 = 0xe080;

/// What the SoC gives: its PIOs, the pins they use and their interrupts.
pub trait Chip: Sized + 'static {
    type Id: Copy + Eq + core::fmt::Debug;
    /// A pin that a state machine drives.
    type Pin;
    /// A pin that it only reads.
    type Reader;
    /// What a pin is connected to, to be driven by a PIO.
    type Function;

    /// The addresses of the PIOs.
    const PIOS: &'static [usize];
    /// The first GPIOs of the windows of 32 that a PIO can see.
    const WINDOWS: &'static [u8];
    /// The IRQ flags that can interrupt the system.
    const PUBLIC_FLAGS: u8;
    /// The clock of the state machines.
    const CLOCK_HZ: u32;
    const DEFAULT_PRIORITY: u32;

    fn id(index: usize) -> Self::Id;
    fn index(id: Self::Id) -> usize;
    fn function(index: usize) -> Self::Function;
    /// The calling core.
    fn core() -> u32;
    /// Resets the PIO, and waits until it is out of reset.
    fn reset(index: usize);
    fn take_pin(gpio: usize) -> hal::Result<Self::Pin>;
    fn set_pull(pin: &mut Self::Pin, pull: Pull) -> hal::Result<()>;
    fn connect(pin: &mut Self::Pin, index: usize);
    fn read_pin(gpio: usize, pull: Option<Pull>) -> hal::Result<Self::Reader>;

    /// Calls `handler` with `arg` on interrupt `line` of the PIO, on `core`.
    ///
    /// # Safety
    /// `handler` must be safe to call with `arg` in interrupt context until
    /// `unlisten`.
    unsafe fn listen(
        index: usize,
        line: usize,
        core: u32,
        priority: u32,
        handler: unsafe fn(*mut ()),
        arg: *mut (),
    ) -> hal::Result<()>;
    fn unlisten(index: usize, line: usize);
}

static STATE: Mutex<[BlockState; MAX_PIOS]> = Mutex::new([BlockState::NEW; MAX_PIOS]);

struct Wakes {
    rx: [Signal<()>; SMS],
    tx: [Signal<()>; SMS],
    irq: [Signal<()>; FLAGS],
}

static WAKES: [Wakes; MAX_PIOS] = [const {
    Wakes { rx: [const { Signal::new() }; SMS], tx: [const { Signal::new() }; SMS], irq: [const { Signal::new() }; FLAGS] }
}; MAX_PIOS];

/// Turns the sources that fired off, for the waiting futures to look.
unsafe fn handler<C: Chip>(arg: *mut ()) {
    let (index, line) = (arg as usize / 2, arg as usize % 2);
    let regs = pio::<C>(index);
    let fired = regs.ints(line).read().0;
    regs.inte(line).clear_bits(|w| w.0 = fired);
    let wakes = &WAKES[index];
    for bit in 0..16 {
        if fired & 1 << bit != 0 {
            match bit {
                0..4 => wakes.rx[bit].signal(()),
                4..8 => wakes.tx[bit - 4].signal(()),
                _ => wakes.irq[bit - 8].signal(()),
            }
        }
    }
}

fn pio<C: Chip>(index: usize) -> regs::Pio {
    unsafe { regs::Pio::new(C::PIOS[index]) }
}

#[derive(Clone, Copy)]
enum Clock {
    Divider(u32, u8),
    Hz(u32),
}

/// How a program is to run: the first pin of each of its groups, and more.
/// `claim` finds room for it.
pub struct Builder<'a, C: Chip> {
    body: &'a Body,
    pio: Option<usize>,
    pins: [Option<usize>; GROUPS],
    clock: Clock,
    start: u8,
    core: Option<u32>,
    priority: Option<u32>,
    _chip: PhantomData<C>,
}

impl<'a, C: Chip> Builder<'a, C> {
    pub fn new<V: Loadable>(program: &'a Program<V>) -> Self {
        Self {
            body: &program.body,
            pio: None,
            pins: [None; GROUPS],
            clock: Clock::Divider(1, 0),
            start: 0,
            core: None,
            priority: None,
            _chip: PhantomData,
        }
    }

    /// The PIO to use, instead of the first that it fits.
    pub fn pio(mut self, id: C::Id) -> Self {
        self.pio = Some(C::index(id));
        self
    }

    /// The first GPIO of the OUT pins.
    pub fn out_pin(mut self, gpio: usize) -> Self {
        self.pins[GroupId::Out as usize] = Some(gpio);
        self
    }

    /// The first GPIO of the SET pins.
    pub fn set_pin(mut self, gpio: usize) -> Self {
        self.pins[GroupId::Set as usize] = Some(gpio);
        self
    }

    /// The first GPIO of the side-set pins.
    pub fn side_set_pin(mut self, gpio: usize) -> Self {
        self.pins[GroupId::SideSet as usize] = Some(gpio);
        self
    }

    /// The first GPIO of the IN pins.
    pub fn in_pin(mut self, gpio: usize) -> Self {
        self.pins[GroupId::In as usize] = Some(gpio);
        self
    }

    /// The GPIO of `jmp pin`, and the first that `wait jmppin` counts from.
    pub fn jmp_pin(mut self, gpio: usize) -> Self {
        self.pins[GroupId::Jmp as usize] = Some(gpio);
        self
    }

    /// The clock of the state machine, which the divider comes nearest to.
    pub fn frequency_hz(mut self, hz: u32) -> Self {
        self.clock = Clock::Hz(hz);
        self
    }

    /// Divides the system clock by `int + frac / 256`, with `int` from 1 to
    /// 65536. 1 by default.
    pub fn divider(mut self, int: u32, frac: u8) -> Self {
        self.clock = Clock::Divider(int, frac);
        self
    }

    /// Where it starts, instead of the first instruction.
    pub fn start(mut self, label: Label) -> Self {
        self.start = label.offset;
        self
    }

    /// The core that handles the interrupt of its FIFOs and flags, or the
    /// calling one if `None`.
    pub fn core(mut self, core: Option<u32>) -> Self {
        self.core = core;
        self
    }

    /// The priority of that interrupt, the SoC's default otherwise.
    pub fn priority(mut self, priority: u32) -> Self {
        self.priority = Some(priority);
        self
    }

    /// A state machine that runs the program once `start`ed. See
    /// `claim_group`.
    pub fn claim(self) -> hal::Result<StateMachine<C>> {
        let [sm] = claim_group([self])?;
        Ok(sm)
    }
}

struct Plan<'a> {
    body: &'a Body,
    bases: [Option<usize>; GROUPS],
    divider: (u32, u8),
    start: u8,
    core: u32,
    priority: u32,
}

impl<'a> Plan<'a> {
    fn new<C: Chip>(builder: &Builder<'a, C>) -> hal::Result<Self> {
        let body = builder.body;
        for g in 0..GROUPS {
            let count = body.groups[g].count;
            if (count > 0) != builder.pins[g].is_some() {
                return Err(Error::InvalidArgument);
            }
        }
        if builder.start >= body.len {
            return Err(Error::InvalidArgument);
        }
        Ok(Plan {
            body,
            bases: builder.pins,
            divider: divider(builder.clock, C::CLOCK_HZ)?,
            start: builder.start,
            core: builder.core.unwrap_or_else(C::core),
            priority: builder.priority.unwrap_or(C::DEFAULT_PRIORITY),
        })
    }

    fn fits(&self, window: u8) -> bool {
        let inside = |gpio: usize| gpio >= window as usize && gpio < window as usize + 32;
        self.bases.iter().flatten().all(|&gpio| inside(gpio))
            && self.body.gpios[..self.body.len as usize].iter().all(|&gpio| gpio == NONE || inside(gpio as usize))
    }

    fn base(&self, group: GroupId, window: u8) -> u32 {
        self.bases[group as usize].map_or(0, |gpio| (gpio - window as usize) as u32)
    }

    fn gpio(&self, group: GroupId, position: u32, window: u8) -> usize {
        window as usize + ((self.base(group, window) + position) % 32) as usize
    }
}

fn divider(clock: Clock, clock_hz: u32) -> hal::Result<(u32, u8)> {
    let (int, frac) = match clock {
        Clock::Divider(int, frac) => (int, frac as u32),
        Clock::Hz(hz) => {
            if hz == 0 || hz > clock_hz {
                return Err(Error::InvalidArgument);
            }
            let frac = ((clock_hz % hz) as u64 * 256 + hz as u64 / 2) / hz as u64;
            (clock_hz / hz + (frac / 256) as u32, (frac % 256) as u32)
        }
    };
    if int == 0 || int > 65536 || (int == 65536 && frac > 0) {
        return Err(Error::InvalidArgument);
    }
    Ok((int, frac as u8))
}

struct Held<C: Chip> {
    pins: Vec<(usize, C::Pin)>,
    readers: Vec<C::Reader>,
}

impl<C: Chip> Held<C> {
    fn take(plan: &Plan, window: u8) -> hal::Result<Self> {
        let mut held = Self { pins: Vec::new(), readers: Vec::new() };
        let body = plan.body;
        for g in [GroupId::Out, GroupId::Set, GroupId::SideSet] {
            let group = body.group(g);
            for position in (0..group.count as u32).filter(|p| group.managed & 1 << p != 0) {
                let gpio = plan.gpio(g, position, window);
                if held.pins.iter().any(|(held, _)| *held == gpio) {
                    continue;
                }
                let mut pin = C::take_pin(gpio)?;
                if let Some(pull) = pull(group.pull_ups, group.pull_downs, position) {
                    C::set_pull(&mut pin, pull)?;
                }
                held.pins.push((gpio, pin));
            }
        }
        for g in [GroupId::In, GroupId::Jmp] {
            let group = body.group(g);
            for position in (0..group.count as u32).filter(|p| group.managed & 1 << p != 0) {
                let pull = pull(group.pull_ups, group.pull_downs, position);
                held.readers.push(C::read_pin(plan.gpio(g, position, window), pull)?);
            }
        }
        let mut waited = 0u64;
        for &gpio in body.gpios[..body.len as usize].iter().filter(|&&g| g != NONE) {
            if waited & 1 << gpio != 0 {
                continue;
            }
            waited |= 1 << gpio;
            let pull = if body.gpio_pull_ups & 1 << gpio != 0 {
                Some(Pull::Up)
            } else if body.gpio_pull_downs & 1 << gpio != 0 {
                Some(Pull::Down)
            } else {
                None
            };
            held.readers.push(C::read_pin(gpio as usize, pull)?);
        }
        Ok(held)
    }
}

fn pull(ups: u32, downs: u32, position: u32) -> Option<Pull> {
    if ups & 1 << position != 0 {
        Some(Pull::Up)
    } else if downs & 1 << position != 0 {
        Some(Pull::Down)
    } else {
        None
    }
}

/// Claims state machines in one PIO for all of `builders`, which share the
/// IRQ flags of the same names, or none; the README tells when it fails. Must
/// be called in a thread.
pub fn claim_group<C: Chip, const N: usize>(builders: [Builder<'_, C>; N]) -> hal::Result<[StateMachine<C>; N]> {
    let mut plans = Vec::with_capacity(N);
    for builder in &builders {
        plans.push(Plan::new(builder)?);
    }
    let chosen = builders.iter().find_map(|b| b.pio);
    if builders.iter().any(|b| b.pio.is_some_and(|p| Some(p) != chosen)) || chosen.is_some_and(|p| p >= C::PIOS.len())
    {
        return Err(Error::InvalidArgument);
    }
    if !C::WINDOWS.iter().any(|&w| plans.iter().all(|p| p.fits(w))) {
        return Err(Error::InvalidArgument);
    }

    let mut states = STATE.lock();
    let candidates = chosen.map_or(0..C::PIOS.len(), |p| p..p + 1);
    let mut found = None;
    'search: for index in candidates {
        let state = &states[index];
        for &window in C::WINDOWS {
            if (state.sms != 0 && window != state.gpiobase) || !plans.iter().all(|p| p.fits(window)) {
                continue;
            }
            if let Some(reservation) = reserve::<C, N>(state, &plans) {
                found = Some((index, window, reservation));
                break 'search;
            }
        }
    }
    let Some((index, window, (mut trial, entries, sms, lines))) = found else {
        return Err(Error::InUse);
    };

    let mut held = Vec::with_capacity(N);
    for plan in &plans {
        held.push(Held::<C>::take(plan, window)?);
    }
    let mut listening = [false; 2];
    for line in 0..2 {
        if states[index].lines[line].users == 0 && trial.lines[line].users > 0 {
            let Line { core, priority, .. } = trial.lines[line];
            let arg = (index * 2 + line) as *mut ();
            let listened = unsafe { C::listen(index, line, core, priority, handler::<C>, arg) };
            if let Err(e) = listened {
                for (l, _) in listening.iter().enumerate().filter(|(_, on)| **on) {
                    C::unlisten(index, l);
                }
                return Err(e);
            }
            listening[line] = true;
        }
    }

    let regs = pio::<C>(index);
    let state = &mut states[index];
    if !state.ready {
        C::reset(index);
        trial.ready = true;
    }
    if state.sms == 0 {
        trial.gpiobase = window;
        #[cfg(raspberrypi_pio = "v1")]
        regs.gpiobase().write_value(window as u32);
    }
    let was_loaded: [bool; MAX_LEN] = core::array::from_fn(|e| state.loaded[e].users > 0);
    *state = *trial;

    let mut written = [false; MAX_LEN];
    let mut machines = Vec::with_capacity(N);
    for ((k, plan), held) in plans.iter().enumerate().zip(held) {
        let entry = entries[k];
        let loaded = trial.loaded[entry];
        if !was_loaded[entry] && !written[entry] {
            written[entry] = true;
            for i in 0..plan.body.len as usize {
                let word = relocate(plan.body, i, loaded.offset, &loaded.map, window);
                regs.instr_mem(loaded.offset as usize + i).write_value(word as u32);
            }
        }
        machines.push(StateMachine::start_up(regs, index, sms[k], lines[k], entry, plan, &loaded, window, held));
    }
    drop(states);
    match machines.try_into() {
        Ok(machines) => Ok(machines),
        Err(_) => unreachable!(),
    }
}

/// On the heap, as it is large for a stack.
type Reservation<const N: usize> = (Box<BlockState>, [usize; N], [u8; N], [u8; N]);

fn reserve<C: Chip, const N: usize>(state: &BlockState, plans: &[Plan]) -> Option<Reservation<N>> {
    let mut trial = Box::new(*state);
    if trial.free_sms() < N {
        return None;
    }
    let mut group = GroupNames::new();
    let (mut entries, mut sms, mut lines) = ([0; N], [0; N], [0; N]);
    for (k, plan) in plans.iter().enumerate() {
        entries[k] = trial.load(plan.body, &mut group, C::PUBLIC_FLAGS)?;
        sms[k] = trial.take_sm()?;
        lines[k] = trial.take_line(plan.core, plan.priority)?;
    }
    Some((trial, entries, sms, lines))
}

fn relocate(body: &Body, i: usize, offset: u8, map: &[u8; FLAGS], window: u8) -> u16 {
    let mut word = body.code[i];
    if body.jumps & 1 << i != 0 {
        word = (word & !0x1f) | ((word & 0x1f) + offset as u16) & 0x1f;
    }
    if body.irq_names[i] != NONE {
        word |= map[body.irq_names[i] as usize] as u16;
    }
    if body.gpios[i] != NONE {
        word |= (body.gpios[i] - window) as u16 & 0x1f;
    }
    word
}

/// Starts state machines of the same PIO at once, with their clock dividers
/// in step. `InvalidArgument` if they are of different PIOs.
pub fn start_in_sync<C: Chip, const N: usize>(machines: [&mut StateMachine<C>; N]) -> hal::Result<()> {
    let Some(first) = machines.first() else { return Ok(()) };
    if machines.iter().any(|m| m.index != first.index) {
        return Err(Error::InvalidArgument);
    }
    let mask = machines.iter().fold(0, |m, sm| m | 1 << sm.sm);
    first.regs.ctrl().set_bits(|w| {
        w.set_sm_enable(mask);
        w.set_clkdiv_restart(mask);
    });
    Ok(())
}

/// A word did not fit the TX FIFO.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Full;

/// A state machine with its program, stopped until `start`. Dropping it, which
/// must be done in a thread, stops it, lets its pins go and frees what it took.
pub struct StateMachine<C: Chip> {
    regs: regs::Pio,
    index: usize,
    sm: u8,
    line: u8,
    entry: usize,
    offset: u8,
    window: u8,
    side_bits: u8,
    side_opt: bool,
    #[cfg(raspberrypi_pio = "v1")]
    fifo: Fifo,
    map: [u8; FLAGS],
    names: u8,
    bypassed: u32,
    held: Held<C>,
}

struct PinStates {
    mask: u64,
    outputs: u64,
    highs: u64,
}

impl<C: Chip> StateMachine<C> {
    #[allow(clippy::too_many_arguments)]
    fn start_up(
        regs: regs::Pio,
        index: usize,
        sm: u8,
        line: u8,
        entry: usize,
        plan: &Plan,
        loaded: &state::Loaded,
        window: u8,
        mut held: Held<C>,
    ) -> Self {
        let body = plan.body;
        let s = sm as usize;
        let offset = loaded.offset;
        regs.ctrl().clear_bits(|w| w.set_sm_enable(1 << sm));
        regs.inte(line as usize).clear_bits(|w| w.0 = 0x11 << sm);
        let (int, frac) = plan.divider;
        regs.clkdiv(s).write(|w| {
            w.set_int(int & 0xffff);
            w.set_frac(frac as u32);
        });
        let status = body.status;
        regs.execctrl(s).write(|w| {
            w.set_wrap_bottom((offset + body.wrap_target) as u32);
            w.set_wrap_top((offset + body.wrap) as u32);
            w.set_side_en(body.side_opt);
            w.set_side_pindir(body.side_pindirs);
            w.set_jmp_pin(plan.base(GroupId::Jmp, window));
            #[cfg(raspberrypi_pio = "v0")]
            w.set_status_sel(status.select != 0);
            #[cfg(raspberrypi_pio = "v1")]
            w.set_status_sel(status.select as u32);
            let n = if status.irq == NONE { status.n } else { loaded.map[status.irq as usize] };
            w.set_status_n(n as u32);
        });
        let shift = |w: &mut regs::Shiftctrl| {
            w.set_autopush(body.isr.auto);
            w.set_autopull(body.osr.auto);
            w.set_in_shiftdir(body.isr.right);
            w.set_out_shiftdir(body.osr.right);
            w.set_push_thresh(body.isr.threshold as u32 & 31);
            w.set_pull_thresh(body.osr.threshold as u32 & 31);
            w.set_fjoin_tx(body.fifo == Fifo::Tx);
            w.set_fjoin_rx(body.fifo == Fifo::Rx);
            #[cfg(raspberrypi_pio = "v1")]
            {
                w.set_fjoin_rx_put(matches!(body.fifo, Fifo::TxPut | Fifo::PutGet));
                w.set_fjoin_rx_get(matches!(body.fifo, Fifo::TxGet | Fifo::PutGet));
                w.set_in_count(body.group(GroupId::In).count as u32 & 31);
            }
        };
        // Joining the FIFOs and back empties them.
        regs.shiftctrl(s).write(|w| {
            shift(w);
            w.set_fjoin_rx(true);
        });
        regs.shiftctrl(s).write(shift);
        regs.ctrl().set_bits(|w| {
            w.set_sm_restart(1 << sm);
            w.set_clkdiv_restart(1 << sm);
        });

        let mut machine = Self {
            regs,
            index,
            sm,
            line,
            entry,
            offset,
            window,
            side_bits: body.side_bits,
            side_opt: body.side_opt,
            #[cfg(raspberrypi_pio = "v1")]
            fifo: body.fifo,
            map: loaded.map,
            names: body.irqs.len() as u8,
            bypassed: 0,
            held: Held { pins: Vec::new(), readers: Vec::new() },
        };
        let mut states = PinStates { mask: 0, outputs: 0, highs: 0 };
        for g in [GroupId::Out, GroupId::Set, GroupId::SideSet] {
            let group = body.group(g);
            for position in (0..group.count as u32).filter(|p| group.managed & 1 << p != 0) {
                let bit = 1u64 << plan.gpio(g, position, window);
                if states.mask & bit == 0 {
                    states.mask |= bit;
                    if group.outputs & 1 << position != 0 {
                        states.outputs |= bit;
                    }
                    if group.highs & 1 << position != 0 {
                        states.highs |= bit;
                    }
                }
            }
        }
        machine.with_set_pins(|m| {
            m.apply(&states);
            m.exec_word(offset as u16 + plan.start as u16);
        });
        regs.pinctrl(s).write(|w| {
            w.set_out_base(plan.base(GroupId::Out, window));
            w.set_out_count(body.group(GroupId::Out).count as u32);
            w.set_set_base(plan.base(GroupId::Set, window));
            w.set_set_count(body.group(GroupId::Set).count as u32);
            w.set_sideset_base(plan.base(GroupId::SideSet, window));
            w.set_sideset_count((body.side_bits + body.side_opt as u8) as u32);
            w.set_in_base(plan.base(GroupId::In, window));
        });
        for (_, pin) in &mut held.pins {
            C::connect(pin, index);
        }
        machine.held = held;
        machine
    }

    /// The PIO it is in.
    pub fn pio(&self) -> C::Id {
        C::id(self.index)
    }

    /// What its pins are connected to, for pins that the program leaves
    /// `extern`.
    pub fn function(&self) -> C::Function {
        C::function(self.index)
    }

    pub fn start(&mut self) {
        self.regs.ctrl().set_bits(|w| w.set_sm_enable(1 << self.sm));
    }

    pub fn stop(&mut self) {
        self.regs.ctrl().clear_bits(|w| w.set_sm_enable(1 << self.sm));
    }

    /// Clears its shift registers' counts, the ISR, delays and waits; not the
    /// OSR, X or Y.
    pub fn restart(&mut self) {
        self.regs.ctrl().set_bits(|w| w.set_sm_restart(1 << self.sm));
    }

    /// See `Builder::divider`.
    pub fn set_divider(&mut self, int: u32, frac: u8) -> hal::Result<()> {
        self.write_divider(divider(Clock::Divider(int, frac), C::CLOCK_HZ)?);
        Ok(())
    }

    /// See `Builder::frequency_hz`.
    pub fn set_frequency_hz(&mut self, hz: u32) -> hal::Result<()> {
        self.write_divider(divider(Clock::Hz(hz), C::CLOCK_HZ)?);
        Ok(())
    }

    fn write_divider(&self, (int, frac): (u32, u8)) {
        self.regs.clkdiv(self.sm as usize).write(|w| {
            w.set_int(int & 0xffff);
            w.set_frac(frac as u32);
        });
    }

    /// Where a label of its program is in the instruction memory, for jumps
    /// that the program takes from data.
    pub fn address(&self, label: Label) -> u8 {
        self.offset + label.offset
    }

    /// Jumps to a label. Use it while stopped: it changes the pin mapping
    /// meanwhile, so that side-set does not come with the jump.
    pub fn jump(&mut self, label: Label) {
        let address = self.address(label) as u16;
        self.with_set_pins(|m| m.exec_word(address));
    }

    /// Runs an instruction, with its side-set and delay for this program.
    /// `InvalidArgument` if they do not fit, if it has no side-set where it is
    /// not `opt`, or if its GPIO is outside the PIO's window.
    pub fn exec<V: Loadable>(&mut self, instr: Instr<V>) -> hal::Result<()> {
        let delay_bits = 5 - self.side_bits - self.side_opt as u8;
        if instr.delay as u32 >= 1 << delay_bits {
            return Err(Error::InvalidArgument);
        }
        let mut field = instr.delay as u16;
        if instr.side != NONE {
            if self.side_bits == 0 || instr.side as u32 >= 1 << self.side_bits {
                return Err(Error::InvalidArgument);
            }
            field |= ((self.side_opt as u16) << self.side_bits | instr.side as u16) << delay_bits;
        } else if self.side_bits > 0 && !self.side_opt {
            return Err(Error::InvalidArgument);
        }
        let mut word = instr.word | field << 8;
        if instr.gpio != NONE {
            let gpio = instr.gpio.wrapping_sub(self.window);
            if gpio >= 32 {
                return Err(Error::InvalidArgument);
            }
            word |= gpio as u16;
        }
        self.exec_word(word);
        Ok(())
    }

    /// Sets the levels of the GPIOs of `mask`, bits of `values`, whatever the
    /// program's pins are. `InvalidArgument` for GPIOs outside the PIO's
    /// window. Use it while stopped, as `jump`.
    pub fn set_pins(&mut self, mask: u64, values: u64) -> hal::Result<()> {
        self.check_window(mask)?;
        let states = PinStates { mask, outputs: 0, highs: values };
        self.with_set_pins(|m| m.apply_levels(&states));
        Ok(())
    }

    /// Sets the directions of the GPIOs of `mask`, outputs where `outputs` has
    /// bits, as `set_pins`.
    pub fn set_pindirs(&mut self, mask: u64, outputs: u64) -> hal::Result<()> {
        self.check_window(mask)?;
        let states = PinStates { mask, outputs, highs: 0 };
        self.with_set_pins(|m| m.apply_directions(&states));
        Ok(())
    }

    fn check_window(&self, mask: u64) -> hal::Result<()> {
        let window = ((1u64 << 32) - 1) << self.window;
        if mask & !window != 0 {
            return Err(Error::InvalidArgument);
        }
        Ok(())
    }

    /// Runs `f` with a pin mapping of no side-set and no sticky output, for
    /// `set` on single pins.
    fn with_set_pins(&mut self, f: impl FnOnce(&mut Self)) {
        let s = self.sm as usize;
        let pinctrl = self.regs.pinctrl(s).read();
        let execctrl = self.regs.execctrl(s).read();
        self.regs.execctrl(s).modify(|w| w.set_out_sticky(false));
        self.regs.pinctrl(s).write(|_| {});
        f(self);
        self.regs.pinctrl(s).write_value(pinctrl);
        self.regs.execctrl(s).write_value(execctrl);
    }

    fn apply(&self, states: &PinStates) {
        self.apply_levels(states);
        self.apply_directions(states);
    }

    fn apply_levels(&self, states: &PinStates) {
        self.each_pin(states.mask, |m, bit| m.exec_word(SET_PINS | (states.highs & bit != 0) as u16));
    }

    fn apply_directions(&self, states: &PinStates) {
        self.each_pin(states.mask, |m, bit| m.exec_word(SET_PINDIRS | (states.outputs & bit != 0) as u16));
    }

    fn each_pin(&self, mask: u64, f: impl Fn(&Self, u64)) {
        for gpio in (0..64).filter(|g| mask & 1 << g != 0) {
            self.regs.pinctrl(self.sm as usize).write(|w| {
                w.set_set_base(gpio - self.window as u32);
                w.set_set_count(1);
            });
            f(self, 1 << gpio);
        }
    }

    fn exec_word(&self, word: u16) {
        self.regs.instr(self.sm as usize).write_value(word as u32);
    }

    /// Reads a GPIO of the window without the two cycles of its input
    /// synchronizer, for inputs that are stable when sampled. Undone when
    /// dropped.
    fn bypass_input_sync(&mut self, gpio: usize) {
        let bit = 1 << (gpio - self.window as usize);
        self.bypassed |= bit;
        self.regs.input_sync_bypass().set_bits(|w| w.0 = bit);
    }

    /// Empties both FIFOs, as joining them and back does.
    fn clear_fifos(&self) {
        let shiftctrl = self.regs.shiftctrl(self.sm as usize);
        let value = shiftctrl.read();
        shiftctrl.modify(|w| w.set_fjoin_rx(!w.fjoin_rx()));
        shiftctrl.write_value(value);
    }

    /// Its FIFOs, to be used at the same time.
    pub fn fifos(&mut self) -> (Tx<'_, C>, Rx<'_, C>) {
        let port = Port { regs: self.regs, index: self.index, sm: self.sm, line: self.line };
        (Tx { port, _machine: PhantomData }, Rx { port, _machine: PhantomData })
    }

    /// See `Tx::try_put`.
    pub fn try_put(&mut self, word: u32) -> Result<(), Full> {
        self.fifos().0.try_put(word)
    }

    /// See `Tx::put`.
    pub async fn put(&mut self, word: u32) {
        self.fifos().0.put(word).await
    }

    /// See `Tx::write`.
    pub async fn write(&mut self, words: &[u32]) {
        self.fifos().0.write(words).await
    }

    /// See `Rx::try_get`.
    pub fn try_get(&mut self) -> Option<u32> {
        self.fifos().1.try_get()
    }

    /// See `Rx::get`.
    pub async fn get(&mut self) -> u32 {
        self.fifos().1.get().await
    }

    /// See `Rx::read`.
    pub async fn read(&mut self, words: &mut [u32]) {
        self.fifos().1.read(words).await
    }

    fn flag(&self, irq: Irq) -> u8 {
        assert!(irq.index < self.names, "the Irq is not of this program");
        self.map[irq.index as usize]
    }

    /// Waits until the flag is raised, and leaves it so.
    pub async fn wait_irq(&self, irq: Irq) {
        let flag = self.flag(irq);
        let bit = 1 << (8 + flag);
        let wake = &WAKES[self.index].irq[flag as usize];
        loop {
            if self.regs.irq().read().0 & 1 << flag != 0 {
                return;
            }
            wake.try_take();
            let _armed = Armed::new(self.regs.inte(self.line as usize), bit);
            if self.regs.irq().read().0 & 1 << flag != 0 {
                return;
            }
            wake.wait_async().await;
        }
    }

    /// Waits until the flag is raised, and clears it.
    pub async fn take_irq(&self, irq: Irq) {
        self.wait_irq(irq).await;
        self.clear_irq(irq);
    }

    /// A state machine that waits for it to be cleared, after `irq wait`,
    /// goes on.
    pub fn clear_irq(&self, irq: Irq) {
        let flag = self.flag(irq);
        self.regs.irq().write(|w| w.0 = 1 << flag);
    }

    pub fn force_irq(&self, irq: Irq) {
        let flag = self.flag(irq);
        self.regs.irq_force().write(|w| w.0 = 1 << flag);
    }

    /// Entry `i`, 0 to 3, of the RX FIFO, which the program writes with
    /// `.fifo txput`. `InvalidArgument` with another `.fifo`.
    #[cfg(raspberrypi_pio = "v1")]
    pub fn rx_register(&self, i: usize) -> hal::Result<u32> {
        if self.fifo != Fifo::TxPut || i >= 4 {
            return Err(Error::InvalidArgument);
        }
        Ok(self.regs.rxf_putget(self.sm as usize * 4 + i).read())
    }

    /// Writes entry `i`, 0 to 3, of the RX FIFO, which the program reads with
    /// `.fifo txget`. `InvalidArgument` with another `.fifo`.
    #[cfg(raspberrypi_pio = "v1")]
    pub fn set_rx_register(&self, i: usize, value: u32) -> hal::Result<()> {
        if self.fifo != Fifo::TxGet || i >= 4 {
            return Err(Error::InvalidArgument);
        }
        self.regs.rxf_putget(self.sm as usize * 4 + i).write_value(value);
        Ok(())
    }
}

impl<C: Chip> Drop for StateMachine<C> {
    fn drop(&mut self) {
        self.stop();
        self.regs.inte(self.line as usize).clear_bits(|w| w.0 = 0x11 << self.sm);
        if self.bypassed != 0 {
            self.regs.input_sync_bypass().clear_bits(|w| w.0 = self.bypassed);
        }
        let outputs = self.held.pins.iter().fold(0, |m, (gpio, _)| m | 1u64 << gpio);
        let states = PinStates { mask: outputs, outputs: 0, highs: 0 };
        self.with_set_pins(|m| m.apply_directions(&states));
        let mut states = STATE.lock();
        let state = &mut states[self.index];
        state.unload(self.entry);
        state.free_sm(self.sm);
        if state.free_line(self.line) {
            C::unlisten(self.index, self.line as usize);
        }
    }
}

#[derive(Clone, Copy)]
struct Port {
    regs: regs::Pio,
    index: usize,
    sm: u8,
    line: u8,
}

/// The TX FIFO of a state machine.
pub struct Tx<'a, C: Chip> {
    port: Port,
    _machine: PhantomData<&'a mut StateMachine<C>>,
}

/// The RX FIFO of a state machine.
pub struct Rx<'a, C: Chip> {
    port: Port,
    _machine: PhantomData<&'a mut StateMachine<C>>,
}

impl<C: Chip> Tx<'_, C> {
    pub fn try_put(&mut self, word: u32) -> Result<(), Full> {
        let f = self.port;
        if f.regs.fstat().read().txfull() & 1 << f.sm != 0 {
            return Err(Full);
        }
        f.regs.txf(f.sm as usize).write_value(word);
        Ok(())
    }

    /// Waits for room in the FIFO.
    pub async fn put(&mut self, word: u32) {
        let f = self.port;
        loop {
            if self.try_put(word).is_ok() {
                return;
            }
            let wake = &WAKES[f.index].tx[f.sm as usize];
            wake.try_take();
            let _armed = Armed::new(f.regs.inte(f.line as usize), 1 << (4 + f.sm));
            if f.regs.fstat().read().txfull() & 1 << f.sm == 0 {
                continue;
            }
            wake.wait_async().await;
        }
    }

    pub async fn write(&mut self, words: &[u32]) {
        for &word in words {
            self.put(word).await;
        }
    }
}

impl<C: Chip> Rx<'_, C> {
    pub fn try_get(&mut self) -> Option<u32> {
        let f = self.port;
        if f.regs.fstat().read().rxempty() & 1 << f.sm != 0 {
            return None;
        }
        Some(f.regs.rxf(f.sm as usize).read())
    }

    /// Waits for a word.
    pub async fn get(&mut self) -> u32 {
        let f = self.port;
        loop {
            if let Some(word) = self.try_get() {
                return word;
            }
            let wake = &WAKES[f.index].rx[f.sm as usize];
            wake.try_take();
            let _armed = Armed::new(f.regs.inte(f.line as usize), 1 << f.sm);
            if f.regs.fstat().read().rxempty() & 1 << f.sm == 0 {
                continue;
            }
            wake.wait_async().await;
        }
    }

    pub async fn read(&mut self, words: &mut [u32]) {
        for word in words {
            *word = self.get().await;
        }
    }
}

/// An interrupt source that is on while a future waits, and off when it is
/// dropped, if the handler did not turn it off.
struct Armed {
    inte: Reg<Bits, RW>,
    bit: u32,
}

impl Armed {
    fn new(inte: Reg<Bits, RW>, bit: u32) -> Self {
        inte.set_bits(|w| w.0 = bit);
        Self { inte, bit }
    }
}

impl Drop for Armed {
    fn drop(&mut self) {
        self.inte.clear_bits(|w| w.0 = self.bit);
    }
}
