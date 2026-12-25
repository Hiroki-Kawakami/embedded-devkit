/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Halts all harts at once, and the time with them. Outlives the machine, as
 * what debugs it does.
 */

use std::collections::BTreeSet;
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use crate::clock::Clock;
use crate::control::Exit;
use crate::riscv::{Hart, Points, Signals, Watchpoint};

/// Why a hart halted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    /// By `stop`.
    Requested,
    Step,
    Breakpoint,
    /// Before the access to this address.
    Watchpoint(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Go {
    Run,
    /// For one instruction, without interrupts.
    Step,
}

/// The first hart that halted, and why, or how the program ended.
pub type Halt = Result<(usize, Cause), Exit>;

type Job = Box<dyn FnOnce(&mut Hart) + Send>;

#[derive(Default)]
struct HartState {
    is_halted: bool,
    job: Option<Job>,
    go: Option<Go>,
}

struct Machine {
    signals: Vec<Arc<Signals>>,
    clock: Arc<Clock>,
    harts: Vec<HartState>,
}

#[derive(Default)]
struct State {
    /// Also the next machine is to halt, at its start.
    is_stopping: bool,
    points: Points,
    /// `None` before the first one, and from one to the next.
    machine: Option<Machine>,
    /// Without a next one.
    ended: Option<Exit>,
    cause: Option<(usize, Cause)>,
    /// All harts are halted.
    is_settled: bool,
    listener: Option<Box<dyn Fn() + Send>>,
}

impl State {
    fn stop(&mut self) {
        self.is_stopping = true;
        if let Some(machine) = &self.machine {
            machine.signals.iter().for_each(|s| s.set_halting(true));
        }
    }

    fn settle(&mut self) {
        let Some(machine) = &self.machine else { return };
        let mut harts = machine.harts.iter().zip(&machine.signals);
        if self.is_settled || !harts.all(|(hart, signals)| hart.is_halted || !signals.is_started()) {
            return;
        }
        machine.clock.pause();
        self.is_settled = true;
        self.tell();
    }

    fn halt(&self) -> Option<Halt> {
        if let Some(exit) = &self.ended {
            return Some(Err(exit.clone()));
        }
        self.is_settled.then(|| Ok(self.cause.unwrap_or((0, Cause::Requested))))
    }

    fn tell(&self) {
        if let Some(listener) = &self.listener {
            listener();
        }
    }
}

#[derive(Default)]
pub struct Debugger {
    state: Mutex<State>,
    changed: Condvar,
}

/// For what debugs.
impl Debugger {
    /// `listener` is called when all harts have halted, and when the program
    /// has ended. It must not call the debugger.
    pub fn listen(&self, listener: impl Fn() + Send + 'static) {
        self.lock().listener = Some(Box::new(listener));
    }

    /// Runs the program without anything that would halt it.
    pub fn leave(&self) {
        let mut state = self.lock();
        state.listener = None;
        state.points.breakpoints.clear();
        state.points.watchpoints.clear();
        drop(state);
        self.resume(|_| Some(Go::Run));
    }

    /// Returns at once.
    pub fn stop(&self) {
        self.lock().stop();
    }

    /// `None` while the program runs.
    pub fn halt(&self) -> Option<Halt> {
        self.lock().halt()
    }

    /// After `stop`.
    pub fn wait_halt(&self) -> Halt {
        let mut state = self.lock();
        loop {
            if let Some(halt) = state.halt() {
                return halt;
            }
            state = self.changed.wait(state).unwrap();
        }
    }

    /// The harts for which `go` is `None` stay halted.
    pub fn resume(&self, go: impl Fn(usize) -> Option<Go>) {
        let state = &mut *self.lock();
        state.is_stopping = false;
        state.is_settled = false;
        state.cause = None;
        if let Some(machine) = &mut state.machine {
            machine.clock.resume();
            for (id, (hart, signals)) in machine.harts.iter_mut().zip(&machine.signals).enumerate() {
                let Some(go) = go(id) else { continue };
                signals.set_halting(false);
                if hart.is_halted {
                    hart.is_halted = false;
                    hart.go = Some(go);
                }
            }
        }
        if state.ended.is_some() {
            state.tell();
        }
        state.settle();
        self.changed.notify_all();
    }

    /// Those that were started and are halted.
    pub fn harts(&self) -> Vec<usize> {
        let state = self.lock();
        let harts = state.machine.iter().flat_map(|m| m.harts.iter().enumerate());
        harts.filter(|(_, h)| h.is_halted).map(|(id, _)| id).collect()
    }

    /// Calls `job` with a hart, after `stop`. `None` if the hart is not started,
    /// or the program has ended.
    pub fn with<T: Send + 'static>(&self, hart: usize, job: impl FnOnce(&mut Hart) -> T + Send + 'static) -> Option<T> {
        self.wait_halt().ok()?;
        let (sender, result) = channel();
        {
            let mut state = self.lock();
            let hart = state.machine.as_mut()?.harts.get_mut(hart).filter(|h| h.is_halted)?;
            hart.job = Some(Box::new(move |hart| drop(sender.send(job(hart)))));
        }
        self.changed.notify_all();
        result.recv().ok()
    }

    /// What was written may be code.
    pub fn write(&self, hart: usize, address: u32, data: Vec<u8>) -> Option<()> {
        self.with(hart, move |hart| hart.poke(address, &data))??;
        self.lock().points.writes += 1;
        Some(())
    }

    /// From the next `resume` on, as the others, and also in the next machines.
    pub fn set_breakpoint(&self, address: u32, on: bool) {
        set(&mut self.lock().points.breakpoints, address, on);
    }

    pub fn set_watchpoint(&self, watchpoint: Watchpoint, on: bool) {
        set(&mut self.lock().points.watchpoints, watchpoint, on);
    }

    /// The one that an access to `address` halted for.
    pub fn watchpoint(&self, address: u32) -> Option<Watchpoint> {
        self.lock().points.watchpoints.iter().find(|w| address.wrapping_sub(w.address) < w.len).copied()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }
}

fn set<T: Ord>(points: &mut BTreeSet<T>, point: T, on: bool) {
    if on {
        points.insert(point);
    } else {
        points.remove(&point);
    }
}

/// For the machine.
impl Debugger {
    pub(crate) fn start(&self, signals: Vec<Arc<Signals>>, clock: Arc<Clock>) {
        let mut state = self.lock();
        let harts = signals.iter().map(|_| HartState::default()).collect();
        state.machine = Some(Machine { signals, clock, harts });
        state.ended = None;
        state.is_settled = false;
        state.cause = None;
        if state.is_stopping {
            state.stop();
        }
    }

    /// Lets go of harts that are halted, once their signals are to stop.
    pub(crate) fn finish(&self) {
        let mut state = self.lock();
        state.machine = None;
        state.is_settled = false;
        self.changed.notify_all();
    }

    /// No machine follows by itself.
    pub(crate) fn end(&self, exit: Exit) {
        let mut state = self.lock();
        state.ended = Some(exit);
        state.tell();
        self.changed.notify_all();
    }

    /// Before `hart` runs.
    pub(crate) fn enter(&self, hart: &mut Hart) {
        hart.set_points(&self.lock().points);
    }

    /// Keeps `hart`, which calls this, halted. Without a cause, others wanted it
    /// to halt. `None` if the machine ends.
    pub(crate) fn keep(&self, id: usize, hart: &mut Hart, cause: Option<Cause>) -> Option<Go> {
        let mut state = self.lock();
        if cause.is_none() && !hart.signals().is_halting() {
            return Some(Go::Run);
        }
        if let Some(cause) = cause {
            state.cause.get_or_insert((id, cause));
            state.stop();
        }
        state.machine.as_mut()?.harts[id].is_halted = true;
        state.settle();
        self.changed.notify_all();
        loop {
            if hart.signals().is_stopped() {
                return None;
            }
            let own = &mut state.machine.as_mut()?.harts[id];
            if let Some(job) = own.job.take() {
                drop(state);
                job(hart);
                state = self.lock();
            } else if let Some(go) = own.go.take() {
                hart.set_points(&state.points);
                return Some(go);
            } else {
                state = self.changed.wait(state).unwrap();
            }
        }
    }
}
