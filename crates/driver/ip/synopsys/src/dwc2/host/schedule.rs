/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * When transactions are due, in the frames that the controller counts:
 * microframes at high speed. Those of split transactions are of USB 2.0, 11.18.
 */

use devkit::hal::Error;
use devkit::hal::usb::{PipeConfig, Speed};

use super::PipeState;

const FRAME_MASK: u16 = 0x3fff;
/// Half of what can be told apart, by `frames_until`.
const MAX_INTERVAL: u16 = 4096;
const MICROFRAMES: u16 = 8;
/// The microframes of a frame in which periodic split transactions start, so
/// that they are over in the same frame.
const SPLIT_SLOTS: u16 = 4;
/// The microframes after the start in which a hub has the result of a periodic
/// split transaction.
pub(super) const FIRST_COMPLETE: u16 = 2;
const LAST_COMPLETE: i32 = 4;

/// When what waits goes to a channel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Step {
    /// For this frame.
    Now(u16),
    Later,
}

pub(super) const fn add(frame: u16, frames: u16) -> u16 {
    frame.wrapping_add(frames) & FRAME_MASK
}

/// Negative if `frame` is over.
pub(super) const fn frames_until(frame: u16, now: u16) -> i32 {
    ((frame.wrapping_sub(now) << 2) as i16 >> 2) as i32
}

pub(super) fn interval(config: &PipeConfig) -> u16 {
    let interval = u16::from(config.interval.max(1));
    if config.speed == Speed::High {
        (1 << (interval.min(16) - 1)).min(MAX_INTERVAL)
    } else if config.split.is_some() {
        interval * MICROFRAMES
    } else {
        interval
    }
}

impl PipeState {
    pub(super) fn is_waiting(&self) -> bool {
        self.segment.as_ref().is_some_and(|segment| segment.channel.is_none() && segment.result.is_none())
    }
}

/// Keeps the interval since the last transaction.
pub(super) fn set_due(pipe: &mut PipeState, now: u16) {
    if (1..=i32::from(pipe.interval)).contains(&frames_until(pipe.next_frame, now)) {
        return;
    }
    pipe.next_frame = add(now, 1);
    if pipe.config.split.is_some() {
        let slot = u16::from(pipe.config.address.wrapping_add(pipe.config.endpoint)) % SPLIT_SLOTS;
        pipe.next_frame = add(pipe.next_frame, slot.wrapping_sub(pipe.next_frame) % MICROFRAMES);
    }
}

/// Gives a periodic split transaction up whose result the hub no longer has.
pub(super) fn drop_if_late(pipe: &mut PipeState, now: u16) {
    let Some(segment) = &mut pipe.segment else { return };
    if segment.is_complete_split && frames_until(add(now, 1), segment.split_frame) > LAST_COMPLETE {
        segment.is_complete_split = false;
        if segment.is_cancelled {
            segment.result = Some(Err(Error::Closed));
        }
    }
}

/// Periodic transactions go to a channel in the frame before their own.
pub(super) fn when(pipe: &mut PipeState, now: u16) -> Step {
    let next = add(now, 1);
    if !pipe.is_periodic() {
        let not_before = pipe.segment.as_ref().and_then(|segment| segment.not_before);
        let is_due = not_before.is_none_or(|frame| frames_until(frame, now) <= 0);
        return if is_due { Step::Now(now) } else { Step::Later };
    }
    drop_if_late(pipe, now);
    let Some(segment) = pipe.segment.as_ref().filter(|segment| segment.result.is_none()) else { return Step::Later };
    if segment.is_complete_split {
        let is_due = segment.not_before.is_none_or(|frame| frames_until(frame, next) <= 0);
        return if is_due { Step::Now(next) } else { Step::Later };
    }
    let ahead = frames_until(pipe.next_frame, next);
    if ahead < 0 {
        if pipe.config.split.is_none() {
            pipe.next_frame = next;
            return Step::Now(next);
        }
        set_due(pipe, now);
        return when(pipe, now);
    }
    if ahead == 0 { Step::Now(next) } else { Step::Later }
}

#[cfg(test)]
mod tests;
