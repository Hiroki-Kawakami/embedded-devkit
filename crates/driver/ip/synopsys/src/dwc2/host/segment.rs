/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A part of a transfer that needs no more memory than one buffer, and what
 * becomes of it when its channel halts.
 */

use devkit::hal::{Error, Result};

use super::super::regs::{Hcint, Hctsiz};
use super::PipeState;
use super::schedule::{self, FIRST_COMPLETE, add};

pub(super) const DATA1: u32 = 2;
const DATA0: u32 = 0;
const SETUP: u32 = 3;

const MAX_ERRORS: u8 = 3;
/// NAKs to a split transaction before the next one waits for `NAK_PAUSE`.
const MAX_NAKS: u8 = 3;
/// In microframes.
pub(super) const NAK_PAUSE: u16 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Pid {
    Setup,
    Data0,
    Data1,
    /// Goes on with the toggle of the pipe.
    Next,
}

impl Pid {
    pub fn after(self, packets: usize) -> Self {
        match self {
            Self::Data0 if packets % 2 != 0 => Self::Data1,
            Self::Data1 if packets % 2 != 0 => Self::Data0,
            pid => pid,
        }
    }

    pub fn bits(self, packets_done: usize, is_data1: bool) -> u32 {
        match self.after(packets_done) {
            Self::Setup => SETUP,
            Self::Data0 => DATA0,
            Self::Data1 => DATA1,
            Self::Next => if is_data1 { DATA1 } else { DATA0 },
        }
    }
}

pub(super) struct Segment {
    pub pid: Pid,
    pub is_in: bool,
    pub address: u32,
    /// Whole packets if it is in.
    pub length: usize,
    pub moved: usize,
    pub packets_done: usize,
    /// What the channel was given.
    pub programmed: usize,
    pub packets: usize,
    pub channel: Option<usize>,
    pub result: Option<Result<usize>>,
    pub errors: u8,
    pub naks: u8,
    pub is_cancelled: bool,
    /// The hub has the split transaction, and is to be asked for its result.
    pub is_complete_split: bool,
    /// Of the start of the split transaction.
    pub split_frame: u16,
    pub not_before: Option<u16>,
}

impl Segment {
    pub fn new(pid: Pid, is_in: bool, address: u32, length: usize) -> Self {
        Self {
            pid,
            is_in,
            address,
            length,
            moved: 0,
            packets_done: 0,
            programmed: 0,
            packets: 0,
            channel: None,
            result: None,
            errors: 0,
            naks: 0,
            is_cancelled: false,
            is_complete_split: false,
            split_frame: 0,
            not_before: None,
        }
    }

    pub fn program(&mut self, max_packet: usize, max_packets: usize) {
        let left = self.length - self.moved;
        self.packets = left.div_ceil(max_packet).clamp(1, max_packets);
        self.programmed = left.min(self.packets * max_packet);
    }

    fn end(&mut self, result: Result<()>) {
        self.result = Some(result.map(|_| self.moved));
    }

    fn count_error(&mut self) {
        self.errors += 1;
        if self.errors >= MAX_ERRORS {
            self.end(Err(Error::Bus));
        }
    }

    /// Whether the device or the hub refused it, which nothing else can change.
    fn end_if_refused(&mut self, status: Hcint) -> bool {
        let error = if status.stall() {
            Error::Stall
        } else if status.babble() {
            Error::Overflow
        } else if status.ahb_error() {
            devkit::error!("USB: the DMA does not reach {:#010x}", self.address);
            Error::Bus
        } else {
            return false;
        };
        self.end(Err(error));
        true
    }

    fn received(&self, status: Hcint, left: Hctsiz, max_packet: usize) -> usize {
        if !status.complete() {
            self.programmed.min((self.packets - left.packets() as usize) * max_packet)
        } else if self.is_in {
            self.programmed - left.bytes() as usize
        } else {
            self.programmed
        }
    }
}

/// `left` is what the channel has not done of what it was given.
pub(super) fn halted(pipe: &mut PipeState, status: Hcint, left: Hctsiz, now: u16) {
    let Some(segment) = &mut pipe.segment else { return };
    let packets = segment.packets.saturating_sub(left.packets() as usize);
    let received = segment.received(status, left, pipe.max_packet);
    segment.moved += received;
    segment.packets_done += packets;
    if status.complete() {
        segment.errors = 0;
        if received < segment.programmed || segment.moved >= segment.length {
            segment.end(Ok(()));
        }
    } else if !segment.end_if_refused(status) {
        let is_answered = status.nak() || status.ack() || status.nyet() || status.frame_overrun();
        if is_answered || packets != 0 {
            segment.errors = 0;
        } else if !segment.is_cancelled {
            segment.count_error();
        }
        if status.frame_overrun() {
            pipe.next_frame = add(now, 1);
        }
    }
    if segment.is_cancelled && segment.result.is_none() {
        segment.end(Err(Error::Closed));
    }
}

/// As `halted`, of a split transaction, which moves one packet.
pub(super) fn split_halted(pipe: &mut PipeState, status: Hcint, left: Hctsiz, now: u16) {
    let is_periodic = pipe.is_periodic();
    let Some(segment) = &mut pipe.segment else { return };
    let was_complete_split = segment.is_complete_split;
    if status.complete() {
        let received = segment.received(status, left, pipe.max_packet);
        segment.moved += received;
        segment.packets_done += 1;
        segment.errors = 0;
        segment.naks = 0;
        segment.is_complete_split = false;
        segment.not_before = None;
        pipe.is_data1 = !pipe.is_data1;
        if received < segment.programmed || segment.moved >= segment.length {
            segment.end(Ok(()));
        }
    } else if segment.end_if_refused(status) {
    } else if status.transaction_error() || status.toggle_error() {
        segment.is_complete_split = false;
        segment.not_before = Some(add(now, 1));
        segment.count_error();
    } else if status.nyet() && was_complete_split {
        segment.not_before = Some(add(now, 1));
    } else if status.ack() && !was_complete_split {
        segment.errors = 0;
        segment.is_complete_split = true;
        segment.not_before = Some(if is_periodic { add(segment.split_frame, FIRST_COMPLETE) } else { add(now, 1) });
    } else {
        segment.is_complete_split = false;
        segment.naks += 1;
        let pause = if segment.naks < MAX_NAKS { 1 } else { NAK_PAUSE };
        segment.naks %= MAX_NAKS;
        segment.not_before = Some(add(now, pause));
    }
    if segment.is_cancelled && !segment.is_complete_split && segment.result.is_none() {
        segment.end(Err(Error::Closed));
    }
    if is_periodic {
        schedule::drop_if_late(pipe, now);
    }
}
