/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Block Ack agreements: the order of what comes in under one, and the state
 * of ours.
 */

use alloc::vec::Vec;

use devkit::time::{Duration, Instant};

/// The buffer size that we ask for as originator.
pub const WINDOW: u16 = 64;
/// The buffer size that we take as recipient.
pub const RX_WINDOW: u16 = 6;
/// Before a gap is given up.
pub const RX_AGE: Duration = Duration::from_millis(300);
const HALF: u16 = 2048;
const FIRST_REQUESTS: u8 = 3;
const RESPONSE_WAIT: Duration = Duration::from_secs(1);
const RESPONSE_WAIT_LATER: Duration = Duration::from_secs(10);

/// From sequence number `from` to `to`, forward.
pub fn distance(from: u16, to: u16) -> u16 {
    to.wrapping_sub(from) & 0xfff
}

fn next(seq: u16) -> u16 {
    seq.wrapping_add(1) & 0xfff
}

/// Whether a Block Ack from `start` acknowledges `seq`.
pub fn acknowledges(start: u16, bitmap: u64, seq: u16) -> bool {
    let d = distance(start, seq);
    d < 64 && bitmap >> d & 1 != 0
}

/// What comes in under an agreement as recipient, passed on in the order of
/// the sequence numbers.
pub struct Reorder<T> {
    start: u16,
    size: u16,
    held: Vec<(u16, Instant, T)>,
    /// A frame of an A-MPDU came; before that, an older frame starts the
    /// window again rather than being dropped.
    aggregated: bool,
}

impl<T> Reorder<T> {
    pub fn new(start: u16, size: u16) -> Self {
        Self { start: start & 0xfff, size: size.max(1), held: Vec::new(), aggregated: false }
    }

    /// Returns what can be passed on now, in order.
    pub fn receive(&mut self, seq: u16, at: Instant, item: T, aggregated: bool) -> Vec<T> {
        let mut out = Vec::new();
        if distance(self.start, seq) >= HALF {
            if self.aggregated {
                return out;
            }
            out.extend(self.take_all());
            self.start = seq;
        }
        self.aggregated |= aggregated;
        if distance(self.start, seq) >= self.size {
            let start = seq.wrapping_sub(self.size - 1) & 0xfff;
            out.extend(self.take_before(start));
            self.start = start;
        }
        if self.held.iter().any(|&(s, ..)| s == seq) {
            return out;
        }
        if seq == self.start {
            out.push(item);
            self.start = next(seq);
        } else {
            self.held.push((seq, at, item));
        }
        out.extend(self.take_in_order());
        out
    }

    /// For a Block Ack Request: moves the window to `start`.
    pub fn move_to(&mut self, start: u16) -> Vec<T> {
        let d = distance(self.start, start);
        if d == 0 || d >= HALF {
            return Vec::new();
        }
        let mut out = self.take_before(start);
        self.start = start;
        out.extend(self.take_in_order());
        out
    }

    /// Gives up the gaps before what was held for `age`.
    pub fn expire(&mut self, now: Instant, age: Duration) -> Vec<T> {
        let start = self.start;
        let Some(last) = self.held.iter().filter(|&&(_, at, _)| at + age <= now).map(|&(s, ..)| s).max_by_key(|&s| distance(start, s))
        else {
            return Vec::new();
        };
        let mut out = self.take_before(next(last));
        self.start = next(last);
        out.extend(self.take_in_order());
        out
    }

    /// When `expire` next has something to do.
    pub fn deadline(&self, age: Duration) -> Option<Instant> {
        self.held.iter().map(|&(_, at, _)| at + age).min()
    }

    fn take_before(&mut self, end: u16) -> Vec<T> {
        let start = self.start;
        let limit = distance(start, end);
        let mut taken: Vec<(u16, Instant, T)> = Vec::new();
        let mut i = 0;
        while i < self.held.len() {
            if distance(start, self.held[i].0) < limit {
                taken.push(self.held.swap_remove(i));
            } else {
                i += 1;
            }
        }
        taken.sort_by_key(|&(s, ..)| distance(start, s));
        taken.into_iter().map(|(.., item)| item).collect()
    }

    fn take_all(&mut self) -> Vec<T> {
        let start = self.start;
        self.held.sort_by_key(|&(s, ..)| distance(start, s));
        self.held.drain(..).map(|(.., item)| item).collect()
    }

    fn take_in_order(&mut self) -> Vec<T> {
        let mut out = Vec::new();
        while let Some(i) = self.held.iter().position(|&(s, ..)| s == self.start) {
            out.push(self.held.swap_remove(i).2);
            self.start = next(self.start);
        }
        out
    }
}

/// Our agreement as originator, for one TID.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TxBlockAck {
    Idle,
    Requested { token: u8, at: Instant, tries: u8 },
    /// With the recipient's buffer size.
    Running { window: u16 },
    /// Declined: not asked again on this link.
    Refused,
}

impl TxBlockAck {
    /// Whether to send an ADDBA Request before the next frame.
    pub fn due(&self, now: Instant) -> bool {
        match *self {
            Self::Idle => true,
            Self::Requested { at, tries, .. } => {
                now >= at + if tries < FIRST_REQUESTS { RESPONSE_WAIT } else { RESPONSE_WAIT_LATER }
            }
            _ => false,
        }
    }
}
