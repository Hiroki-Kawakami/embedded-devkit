/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Interrupts from devices (RISC-V PLIC specification). Lines are
 * level-triggered, and each hart has one context, for machine mode.
 */

use std::sync::{Arc, Mutex};

use super::Signals;
use super::signals::EXTERNAL;
use crate::bus::{Device, Line};
use crate::protocol::{
    PLIC_CLAIM, PLIC_CONTEXT_STRIDE, PLIC_ENABLE, PLIC_ENABLE_STRIDE, PLIC_PENDING, PLIC_PRIORITY, PLIC_THRESHOLD,
};

/// Source 0 does not exist.
const SOURCES: usize = 32;
const MAX_PRIORITY: u32 = 7;

const PRIORITY: usize = PLIC_PRIORITY;
const PRIORITY_END: usize = PRIORITY + SOURCES * 4 - 4;
const THRESHOLD: usize = 0;
const CLAIM: usize = PLIC_CLAIM - PLIC_THRESHOLD;

#[derive(Clone, Copy, Default)]
struct Context {
    enabled: u32,
    threshold: u32,
}

struct State {
    priority: [u32; SOURCES],
    lines: u32,
    pending: u32,
    /// From a claim to its completion, during which the line is not looked at.
    claimed: u32,
    contexts: Vec<Context>,
}

pub struct Plic {
    harts: Vec<Arc<Signals>>,
    state: Mutex<State>,
}

impl State {
    /// The source that `context` handles next, or 0.
    fn best(&self, context: usize) -> usize {
        let Context { enabled, threshold } = self.contexts[context];
        let mut best = 0;
        let mut left = self.pending & enabled;
        while left != 0 {
            let source = left.trailing_zeros() as usize;
            left &= left - 1;
            if self.priority[source] > threshold.max(if best == 0 { 0 } else { self.priority[best] }) {
                best = source;
            }
        }
        best
    }
}

impl Plic {
    pub fn new(harts: Vec<Arc<Signals>>) -> Self {
        let contexts = vec![Context::default(); harts.len()];
        let state = State { priority: [0; SOURCES], lines: 0, pending: 0, claimed: 0, contexts };
        Self { harts, state: Mutex::new(state) }
    }

    fn change<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        let mut state = self.state.lock().unwrap();
        let out = f(&mut state);
        state.pending |= state.lines & !state.claimed;
        for (context, hart) in self.harts.iter().enumerate() {
            hart.set(EXTERNAL, state.best(context) != 0);
        }
        out
    }

    fn set_line(&self, source: usize, on: bool) {
        self.change(|state| if on { state.lines |= 1 << source } else { state.lines &= !(1 << source) });
    }

    fn context(&self, offset: usize) -> Option<(usize, usize)> {
        let offset = offset.checked_sub(PLIC_THRESHOLD)?;
        let context = offset / PLIC_CONTEXT_STRIDE;
        (context < self.harts.len()).then_some((context, offset % PLIC_CONTEXT_STRIDE))
    }

    fn enable_of(&self, offset: usize) -> Option<(usize, usize)> {
        let offset = offset.checked_sub(PLIC_ENABLE)?;
        let context = offset / PLIC_ENABLE_STRIDE;
        (context < self.harts.len()).then_some((context, offset % PLIC_ENABLE_STRIDE))
    }
}

impl Device for Plic {
    fn read(&self, offset: u32) -> Option<u32> {
        let offset = offset as usize;
        if let Some((context, register)) = self.context(offset) {
            return match register {
                THRESHOLD => Some(self.state.lock().unwrap().contexts[context].threshold),
                CLAIM => Some(self.change(|state| {
                    let source = state.best(context);
                    if source != 0 {
                        state.pending &= !(1 << source);
                        state.claimed |= 1 << source;
                    }
                    source as u32
                })),
                _ => None,
            };
        }
        let state = self.state.lock().unwrap();
        match (offset, self.enable_of(offset)) {
            (PRIORITY..=PRIORITY_END, _) => Some(state.priority[(offset - PRIORITY) / 4]),
            (PLIC_PENDING, _) => Some(state.pending),
            (_, Some((context, 0))) => Some(state.contexts[context].enabled),
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let offset = offset as usize;
        if let Some((context, register)) = self.context(offset) {
            match register {
                THRESHOLD => self.change(|state| state.contexts[context].threshold = value.min(MAX_PRIORITY)),
                CLAIM => self.change(|state| {
                    if (value as usize) < SOURCES && state.contexts[context].enabled & 1 << value != 0 {
                        state.claimed &= !(1 << value);
                    }
                }),
                _ => return None,
            }
            return Some(());
        }
        match (offset, self.enable_of(offset)) {
            (PRIORITY..=PRIORITY_END, _) => {
                self.change(|state| state.priority[(offset - PRIORITY) / 4] = value.min(MAX_PRIORITY));
            }
            (_, Some((context, 0))) => self.change(|state| state.contexts[context].enabled = value & !1),
            _ => return None,
        }
        Some(())
    }
}

/// The line of one source of a PLIC.
pub struct Source {
    plic: Arc<Plic>,
    source: usize,
}

impl Source {
    pub fn new(plic: Arc<Plic>, source: usize) -> Self {
        assert!((1..SOURCES).contains(&source), "the PLIC has no source {source}");
        Self { plic, source }
    }
}

impl Line for Source {
    fn set(&self, on: bool) {
        self.plic.set_line(self.source, on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLAIM_1: u32 = (PLIC_CLAIM + PLIC_CONTEXT_STRIDE) as u32;

    fn plic() -> (Arc<Plic>, Vec<Arc<Signals>>) {
        let harts = vec![Arc::new(Signals::default()), Arc::new(Signals::default())];
        let plic = Arc::new(Plic::new(harts.clone()));
        (plic, harts)
    }

    fn enable(plic: &Plic, context: usize, sources: u32) {
        plic.write((PLIC_ENABLE + context * PLIC_ENABLE_STRIDE) as u32, sources).unwrap();
    }

    #[test]
    fn a_line_interrupts_until_it_is_off() {
        let (plic, harts) = plic();
        let line = Source::new(plic.clone(), 3);
        plic.write(12, 1).unwrap();
        enable(&plic, 1, 1 << 3);
        line.set(true);
        assert!(!harts[0].is_set(EXTERNAL) && harts[1].is_set(EXTERNAL));
        assert_eq!(plic.read(CLAIM_1), Some(3));
        assert!(!harts[1].is_set(EXTERNAL));
        assert_eq!(plic.read(CLAIM_1), Some(0));
        plic.write(CLAIM_1, 3).unwrap();
        assert!(harts[1].is_set(EXTERNAL));
        plic.read(CLAIM_1).unwrap();
        line.set(false);
        plic.write(CLAIM_1, 3).unwrap();
        assert!(!harts[1].is_set(EXTERNAL));
    }

    #[test]
    fn the_highest_priority_comes_first() {
        let (plic, _) = plic();
        for (source, priority) in [(1, 1), (2, 2), (4, 2), (5, 0)] {
            plic.write(source * 4, priority).unwrap();
            Source::new(plic.clone(), source as usize).set(true);
        }
        enable(&plic, 1, !0);
        assert_eq!([(); 4].map(|()| plic.read(CLAIM_1).unwrap()), [2, 4, 1, 0]);
    }
}
