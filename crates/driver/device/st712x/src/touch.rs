/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::Poll;

use devkit::device::display::Size;
use devkit::device::input::{Contact, Driver, Info, Kind, Mapping, Reports, Surface};
use devkit::executor::{sleep, sleep_aligned, sleep_until};
use devkit::hal::Result;
use devkit::hal::gpio::{Trigger, WaitPin};
use devkit::hal::i2c::{Address, Bus, Device};
use devkit::sync::Mutex;
use devkit::time::{Duration, Instant};
use devkit::{info, warn};

pub const ADDRESS: Address = Address::seven(0x55);
pub const MAX_FREQUENCY_HZ: u32 = 100_000;
/// Without INT.
pub const POLL_PERIOD: Duration = Duration::from_millis(10);

const MAX_CONTACTS: usize = 10;
const VERSION: u16 = 0x0000;
const RESOLUTION: u16 = 0x0005;
const MAX_TOUCHES: u16 = 0x0009;
const SENSING_COUNTER: u16 = 0x000a;
const ADVANCED_INFO: u16 = 0x0010;
const COORDINATES: u16 = 0x0014;
const WITH_COORDINATES: u8 = 1 << 3;
const VALID: u8 = 1 << 7;
const POINT_SIZE: usize = 7;
const COORDINATES_OFFSET: usize = (COORDINATES - SENSING_COUNTER) as usize;
const TRACK_REACH: i64 = 200;
const RETRY: Duration = Duration::from_millis(100);

/// Read every `POLL_PERIOD`.
pub struct NoInt;

/// Read when INT falls.
pub struct Int<P> {
    pin: Mutex<P>,
}

/// The touch panel of an ST7121 or ST7123.
pub struct St712xTouch<B, I = NoInt> {
    device: Device<B>,
    surface: Surface,
    fingers: usize,
    int: I,
}

impl<B: Bus> St712xTouch<B> {
    pub async fn new(device: Device<B>, display: Option<Mapping>) -> Result<Self> {
        let mut registers = [0; (MAX_TOUCHES - VERSION + 1) as usize];
        device.write_read(&VERSION.to_be_bytes(), &mut registers).await?;
        let at = |register: u16| usize::from(register - VERSION);
        let size = Size::new(
            u16::from_be_bytes([registers[at(RESOLUTION)], registers[at(RESOLUTION) + 1]]),
            u16::from_be_bytes([registers[at(RESOLUTION) + 2], registers[at(RESOLUTION) + 3]]),
        );
        let fingers = usize::from(registers[at(MAX_TOUCHES)]).clamp(1, MAX_CONTACTS);
        info!("ST712x touch: version {}, {}x{}, {fingers} fingers", registers[at(VERSION)], size.width, size.height);
        let surface = Surface { size, max_contacts: fingers as u8, display };
        Ok(Self { device, surface, fingers, int: NoInt })
    }

    pub fn with_interrupt<P: WaitPin>(self, pin: P) -> St712xTouch<B, Int<P>> {
        St712xTouch { device: self.device, surface: self.surface, fingers: self.fingers, int: Int { pin: Mutex::new(pin) } }
    }
}

impl<B: Bus, I> St712xTouch<B, I> {
    /// The fingers of a new sample, or `None` if there is none.
    async fn sample(&self, tracks: &mut Tracks, contacts: &mut [Contact; MAX_CONTACTS]) -> Result<Option<usize>> {
        let mut advanced = [0];
        self.read(ADVANCED_INFO, &mut advanced).await?;
        if advanced[0] & WITH_COORDINATES == 0 {
            return Ok(None);
        }
        // From the counter on, so that it is of the same report.
        let mut raw = [0; COORDINATES_OFFSET + MAX_CONTACTS * POINT_SIZE];
        self.read(SENSING_COUNTER, &mut raw[..COORDINATES_OFFSET + self.fingers * POINT_SIZE]).await?;
        let frame = u16::from_be_bytes([raw[0], raw[1]]);
        let mut count = 0;
        for raw in raw[COORDINATES_OFFSET..].as_chunks::<POINT_SIZE>().0.iter().take(self.fingers).filter(|r| r[0] & VALID != 0) {
            contacts[count] = Contact {
                x: u16::from(raw[0] & 0x3f) << 8 | u16::from(raw[1]),
                y: u16::from(raw[2]) << 8 | u16::from(raw[3]),
                id: 0,
            };
            count += 1;
        }
        tracks.assign(&mut contacts[..count], frame);
        Ok(Some(count))
    }

    async fn read(&self, register: u16, data: &mut [u8]) -> Result<()> {
        self.device.write_read(&register.to_be_bytes(), data).await
    }
}

impl<B: Bus> Driver for St712xTouch<B, NoInt> {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Touch, surface: Some(self.surface), grid: None, elements: &() }
    }

    async fn run(&self, reports: &Reports) {
        let mut reader = Reader::new(self.fingers);
        loop {
            let start = Instant::now();
            if reader.read(self, reports).await {
                sleep_until(start + POLL_PERIOD).await;
            } else {
                sleep_aligned(POLL_PERIOD).await;
            }
        }
    }
}

impl<B: Bus, P: WaitPin> Driver for St712xTouch<B, Int<P>> {
    fn info(&self) -> Info<'_> {
        Info { kind: Kind::Touch, surface: Some(self.surface), grid: None, elements: &() }
    }

    async fn run(&self, reports: &Reports) {
        let mut pin = self.int.pin.lock_async().await;
        let mut reader = Reader::new(self.fingers);
        loop {
            // Waiting from before the read, so that INT during it counts.
            let mut wait = pin!(pin.wait(Trigger::Falling));
            let early = poll_fn(|cx| Poll::Ready(wait.as_mut().poll(cx))).await;
            reader.read(self, reports).await;
            let waited = match early {
                Poll::Ready(result) => result,
                Poll::Pending => wait.await,
            };
            if let Err(error) = waited {
                if !reader.failing {
                    warn!("ST712x touch: waiting for INT: {error:?}");
                }
                reader.failing = true;
                sleep(RETRY).await;
            }
        }
    }
}

struct Reader {
    contacts: [Contact; MAX_CONTACTS],
    tracks: Tracks,
    touched: bool,
    failing: bool,
}

impl Reader {
    fn new(ids: usize) -> Self {
        Self { contacts: [Contact::default(); MAX_CONTACTS], tracks: Tracks::new(ids as u8), touched: false, failing: false }
    }

    /// Reports a new sample. Returns whether a finger touches.
    async fn read<B: Bus, I>(&mut self, chip: &St712xTouch<B, I>, reports: &Reports) -> bool {
        let time = Instant::now();
        match chip.sample(&mut self.tracks, &mut self.contacts).await {
            Ok(Some(count)) => {
                reports.contacts(&self.contacts[..count], time);
                self.touched = count > 0;
                self.failing = false;
            }
            Ok(None) => self.failing = false,
            Err(error) => {
                if !self.failing {
                    warn!("ST712x touch: {error:?}");
                }
                self.failing = true;
            }
        }
        self.touched
    }
}

#[derive(Clone, Copy, Default)]
struct Track {
    at: (i32, i32),
    per_frame: (i32, i32),
    id: u8,
}

/// Gives the points of a report the IDs that the chip does not: each continues
/// the finger of the last report that it is nearest to, where that finger was
/// or would be by now, within reach, or takes a new ID. New IDs go round from
/// 0 to below `ids`, past those in use, and start from 0 again once no finger
/// touches.
struct Tracks {
    last: [Track; MAX_CONTACTS],
    count: usize,
    frame: u16,
    ids: u8,
    next_id: u8,
}

impl Tracks {
    /// `ids` is at least the number of points of a report.
    const fn new(ids: u8) -> Self {
        Self { last: [Track { at: (0, 0), per_frame: (0, 0), id: 0 }; MAX_CONTACTS], count: 0, frame: 0, ids, next_id: 0 }
    }

    /// `frame` is the chip's counter of scans at the report.
    fn assign(&mut self, contacts: &mut [Contact], frame: u16) {
        if self.count == 0 {
            self.next_id = 0;
        }
        let frames = i32::from(frame.wrapping_sub(self.frame));
        self.frame = frame;
        let last = &self.last[..self.count];
        let distance = |a: (i64, i64), b: (i64, i64)| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
        let mut pairs = [(0i64, 0u8, 0u8); MAX_CONTACTS * MAX_CONTACTS];
        let mut n = 0;
        for (c, contact) in contacts.iter().enumerate() {
            let at = (i64::from(contact.x), i64::from(contact.y));
            for (t, track) in last.iter().enumerate() {
                let from = (i64::from(track.at.0), i64::from(track.at.1));
                let step = (i64::from(track.per_frame.0) * i64::from(frames), i64::from(track.per_frame.1) * i64::from(frames));
                let ahead = (from.0 + step.0, from.1 + step.1);
                // Where it was counts too: a prediction overshoots a finger
                // that stopped.
                let cost = distance(at, ahead).min(distance(at, from));
                // A flick that still speeds up outruns its prediction by about
                // the step itself.
                let reach = TRACK_REACH + (distance(step, (0, 0)) as u64).isqrt() as i64;
                if cost <= reach * reach {
                    pairs[n] = (cost, c as u8, t as u8);
                    n += 1;
                }
            }
        }
        pairs[..n].sort_unstable_by_key(|pair| pair.0);
        let mut next = [Track::default(); MAX_CONTACTS];
        let mut matched = [false; MAX_CONTACTS];
        let mut taken = [false; MAX_CONTACTS];
        for &(_, c, t) in &pairs[..n] {
            let (c, t) = (usize::from(c), usize::from(t));
            if matched[c] || taken[t] {
                continue;
            }
            (matched[c], taken[t]) = (true, true);
            let at = (i32::from(contacts[c].x), i32::from(contacts[c].y));
            let from = last[t].at;
            let per_frame = if frames > 0 { ((at.0 - from.0) / frames, (at.1 - from.1) / frames) } else { last[t].per_frame };
            next[c] = Track { at, per_frame, id: last[t].id };
        }
        let mut used = (0..contacts.len()).filter(|&c| matched[c]).fold(0u32, |used, c| used | 1 << next[c].id);
        for c in 0..contacts.len() {
            if !matched[c] {
                while used & 1 << self.next_id != 0 {
                    self.next_id = (self.next_id + 1) % self.ids;
                }
                used |= 1 << self.next_id;
                next[c] = Track { at: (i32::from(contacts[c].x), i32::from(contacts[c].y)), per_frame: (0, 0), id: self.next_id };
                self.next_id = (self.next_id + 1) % self.ids;
            }
            contacts[c].id = next[c].id;
        }
        self.last = next;
        self.count = contacts.len();
    }
}

#[cfg(test)]
mod tests;
