/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Timers and software interrupts of the harts (RISC-V ACLINT specification).
 */

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::Signals;
use super::signals::{SOFTWARE, TIMER};
use crate::bus::Device;
use crate::clock::Clock;
use crate::protocol::{ACLINT_MSIP, ACLINT_MTIME, ACLINT_MTIMECMP};

const MSIP: u32 = ACLINT_MSIP as u32;
const MTIMECMP: u32 = ACLINT_MTIMECMP as u32;
const MTIME: u32 = ACLINT_MTIME as u32;
const MTIMEH: u32 = MTIME + 4;

struct Timers {
    compare: Vec<u64>,
    /// When `run` looks next.
    wake: u64,
    stop: bool,
}

pub struct Aclint {
    clock: Arc<Clock>,
    harts: Vec<Arc<Signals>>,
    timers: Mutex<Timers>,
    changed: Condvar,
}

impl Aclint {
    pub fn new(clock: Arc<Clock>, harts: Vec<Arc<Signals>>) -> Self {
        let timers = Timers { compare: vec![u64::MAX; harts.len()], wake: u64::MAX, stop: false };
        Self { clock, harts, timers: Mutex::new(timers), changed: Condvar::new() }
    }

    /// Interrupts harts as their timers fall due, until `stop`.
    pub fn run(&self) {
        let mut timers = self.timers.lock().unwrap();
        while !timers.stop {
            let now = self.clock.now();
            for (hart, &compare) in self.harts.iter().zip(&timers.compare) {
                if compare <= now {
                    hart.set(TIMER, true);
                }
            }
            let wake = timers.compare.iter().copied().filter(|&c| c > now).min().unwrap_or(u64::MAX);
            timers.wake = wake;
            timers = if wake == u64::MAX {
                self.changed.wait(timers).unwrap()
            } else {
                self.changed.wait_timeout(timers, Duration::from_micros(wake - now)).unwrap().0
            };
        }
    }

    pub fn stop(&self) {
        self.timers.lock().unwrap().stop = true;
        self.changed.notify_all();
    }

    fn set_compare(&self, hart: usize, high: bool, value: u32) {
        let mut timers = self.timers.lock().unwrap();
        let compare = &mut timers.compare[hart];
        *compare = if high {
            *compare & 0xffff_ffff | u64::from(value) << 32
        } else {
            *compare & !0xffff_ffff | u64::from(value)
        };
        let compare = *compare;
        self.harts[hart].set(TIMER, compare <= self.clock.now());
        if compare < timers.wake {
            // Until `run` sets it again, so that it is not notified twice.
            timers.wake = compare;
            self.changed.notify_all();
        }
    }
}

impl Device for Aclint {
    fn read(&self, offset: u32) -> Option<u32> {
        match offset {
            MTIME => Some(self.clock.now() as u32),
            MTIMEH => Some((self.clock.now() >> 32) as u32),
            MTIMECMP.. => {
                let compare = *self.timers.lock().unwrap().compare.get((offset - MTIMECMP) as usize / 8)?;
                Some(if offset & 4 == 0 { compare as u32 } else { (compare >> 32) as u32 })
            }
            _ => Some(self.harts.get((offset - MSIP) as usize / 4)?.is_set(SOFTWARE).into()),
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        if offset >= MTIMECMP {
            let hart = (offset - MTIMECMP) as usize / 8;
            if hart >= self.harts.len() {
                return None;
            }
            self.set_compare(hart, offset & 4 != 0, value);
        } else {
            self.harts.get((offset - MSIP) as usize / 4)?.set(SOFTWARE, value & 1 != 0);
        }
        Some(())
    }
}
