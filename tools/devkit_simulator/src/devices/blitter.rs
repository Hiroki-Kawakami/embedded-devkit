/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Transforms, blends and fills pictures, on a thread of its own.
 */

use std::collections::VecDeque;
use std::mem::{offset_of, size_of};
use std::sync::{Arc, Mutex};

use crate::bus::{Device, Line};
use crate::clock::{FOREVER, Waiter};
use crate::memory::Memory;
use crate::part::{Board, Part};
use crate::pixels::Format;
use crate::protocol::{
    BLIT_A8, BLIT_ALPHA_FIXED, BLIT_ALPHA_INVERT, BLIT_ALPHA_KEEP, BLIT_ALPHA_SCALE, BLIT_ARGB8888, BLIT_BGR888,
    BLIT_BLEND, BLIT_FAILED, BLIT_FILL, BLIT_OK, BLIT_RGB565, BLIT_RGB888, BLIT_SCALE_ONE, BLIT_TRANSFORM, BLITTER_DONE,
    BLITTER_SUBMIT, Blit, BlitPicture,
};

const SUBMIT: u32 = BLITTER_SUBMIT as u32;
const DONE: u32 = BLITTER_DONE as u32;

const WORDS: usize = size_of::<Blit>() / 4;
const STATUS: u32 = offset_of!(Blit, status) as u32;
/// Of each side of a picture.
const MAX_SIZE: u32 = 1 << 15;

#[derive(Default)]
struct State {
    queue: VecDeque<u32>,
    done: VecDeque<u32>,
    stop: bool,
}

pub struct Blitter;

impl Part for Blitter {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        Ok(Arc::new(Engine::new(board)))
    }
}

struct Engine {
    memory: Arc<Memory>,
    line: Box<dyn Line>,
    state: Mutex<State>,
    waiter: Waiter,
}

impl Engine {
    fn new(board: Board) -> Self {
        let Board { memory, clock, line } = board;
        Self { memory, line, state: Mutex::default(), waiter: Waiter::new(clock) }
    }

    fn execute(&self, address: u32) -> Option<()> {
        let blit = read_blit(&self.memory, address)?;
        match blit.operation {
            BLIT_TRANSFORM => self.transform(&blit),
            BLIT_BLEND => self.blend(&blit),
            BLIT_FILL => {
                let row = vec![blit.color; blit.target.width as usize];
                let target = Picture::new(&blit.target)?;
                (0..blit.target.height).try_for_each(|y| target.write(&self.memory, y, &row))
            }
            _ => None,
        }
    }

    fn transform(&self, blit: &Blit) -> Option<()> {
        let source = Picture::new(&blit.sources[0])?;
        let target = Picture::new(&blit.target)?;
        let (width, height) = (source.raw.width, source.raw.height);
        let across = steps(width, blit.scale_x)?;
        let down = steps(height, blit.scale_y)?;
        let (scaled_width, scaled_height) = (across.len(), down.len());
        let turns = blit.turns % 4;
        let turned = if turns.is_multiple_of(2) { (scaled_width, scaled_height) } else { (scaled_height, scaled_width) };
        if turned != (blit.target.width as usize, blit.target.height as usize) {
            return None;
        }

        let mut pixels = Vec::with_capacity(width as usize * height as usize);
        for y in 0..height {
            source.read(&self.memory, y, blit.color, &mut pixels)?;
        }
        let at = |x: usize, y: usize| pixels[y * width as usize + x];
        let whole = blit.scale_x == BLIT_SCALE_ONE && blit.scale_y == BLIT_SCALE_ONE;
        let mut row = vec![0; turned.0];
        for y in 0..turned.1 {
            let y_turned = if blit.mirror_y != 0 { turned.1 - 1 - y } else { y };
            for (x, out) in row.iter_mut().enumerate() {
                let x = if blit.mirror_x != 0 { turned.0 - 1 - x } else { x };
                let (x, y) = match turns {
                    0 => (x, y_turned),
                    1 => (scaled_width - 1 - y_turned, x),
                    2 => (scaled_width - 1 - x, scaled_height - 1 - y_turned),
                    _ => (y_turned, scaled_height - 1 - x),
                };
                *out = if whole {
                    at(x, y)
                } else {
                    let (h, v) = (across[x], down[y]);
                    let top = mix(at(h.first, v.first), at(h.second, v.first), h.part);
                    let bottom = mix(at(h.first, v.second), at(h.second, v.second), h.part);
                    mix(top, bottom, v.part)
                };
            }
            target.write(&self.memory, y as u32, &row)?;
        }
        Some(())
    }

    fn blend(&self, blit: &Blit) -> Option<()> {
        let [background, foreground] = [Picture::new(&blit.sources[0])?, Picture::new(&blit.sources[1])?];
        let target = Picture::new(&blit.target)?;
        let size = |picture: &Picture| (picture.raw.width, picture.raw.height);
        if size(&background) != size(&target) || size(&foreground) != size(&target) {
            return None;
        }
        let (mut back, mut front) = (Vec::new(), Vec::new());
        for y in 0..target.raw.height {
            back.clear();
            front.clear();
            background.read(&self.memory, y, blit.color, &mut back)?;
            foreground.read(&self.memory, y, blit.color, &mut front)?;
            back.iter_mut().zip(&front).for_each(|(back, &front)| *back = over(front, *back));
            target.write(&self.memory, y, &back)?;
        }
        Some(())
    }
}

impl Device for Engine {
    fn read(&self, offset: u32) -> Option<u32> {
        if offset != DONE {
            return None;
        }
        let mut state = self.state.lock().unwrap();
        let address = state.done.pop_front();
        if state.done.is_empty() {
            self.line.set(false);
        }
        Some(address.unwrap_or(0))
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        if offset != SUBMIT {
            return None;
        }
        self.memory.find(value, size_of::<Blit>())?;
        self.state.lock().unwrap().queue.push_back(value);
        self.waiter.wake();
        Some(())
    }

    /// Carries out what is queued.
    fn run(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            if state.stop {
                return;
            }
            let Some(address) = state.queue.pop_front() else {
                self.waiter.wait(state, FOREVER);
                continue;
            };
            drop(state);
            let status = if self.execute(address).is_some() { BLIT_OK } else { BLIT_FAILED };
            // `write` has checked that it is in memory.
            let _ = self.memory.write(address + STATUS, &status.to_le_bytes());
            state = self.state.lock().unwrap();
            state.done.push_back(address);
            self.line.set(true);
        }
    }

    fn stop(&self) {
        self.state.lock().unwrap().stop = true;
        self.waiter.wake();
    }
}

fn read_blit(memory: &Memory, address: u32) -> Option<Blit> {
    let mut bytes = [0; WORDS * 4];
    memory.read(address, &mut bytes)?;
    let mut blit = Blit::default();
    // It is made of words, and nothing else.
    let words = unsafe { &mut *(&raw mut blit).cast::<[u32; WORDS]>() };
    for (word, bytes) in words.iter_mut().zip(bytes.as_chunks().0) {
        *word = u32::from_le_bytes(*bytes);
    }
    Some(blit)
}

struct Picture {
    raw: BlitPicture,
    format: Format,
}

impl Picture {
    fn new(raw: &BlitPicture) -> Option<Self> {
        let format = match raw.format {
            BLIT_ARGB8888 => Format::Argb8888,
            BLIT_RGB888 => Format::Rgb888,
            BLIT_BGR888 => Format::Bgr888,
            BLIT_RGB565 => Format::Rgb565,
            BLIT_A8 => Format::A8,
            _ => return None,
        };
        let sizes = 1..=MAX_SIZE;
        (sizes.contains(&raw.width) && sizes.contains(&raw.height)).then_some(Self { raw: *raw, format })
    }

    fn row(&self, y: u32) -> Option<(u32, usize)> {
        let start = y.checked_mul(self.raw.pitch)?.checked_add(self.raw.pixels)?;
        Some((start, self.raw.width as usize * self.format.bytes()))
    }

    /// Appends row `y` to `out`, with the color of `color` if it has only alpha.
    fn read(&self, memory: &Memory, y: u32, color: u32, out: &mut Vec<u32>) -> Option<()> {
        let (start, len) = self.row(y)?;
        let mut bytes = vec![0; len];
        memory.read(start, &mut bytes)?;
        let first = out.len();
        self.format.decode(&bytes, self.raw.byte_swap != 0, out);
        let pixels = &mut out[first..];
        if self.format == Format::A8 {
            pixels.iter_mut().for_each(|p| *p |= color & 0xff_ffff);
        }
        if self.raw.rgb_swap != 0 {
            pixels.iter_mut().for_each(|p| *p = *p & 0xff00_ff00 | (*p & 0xff) << 16 | *p >> 16 & 0xff);
        }
        let alpha = self.raw.alpha & 0xff;
        let mut change = |f: &dyn Fn(u32) -> u32| pixels.iter_mut().for_each(|p| *p = *p & 0xff_ffff | f(*p >> 24) << 24);
        match self.raw.alpha_mode {
            BLIT_ALPHA_KEEP => {}
            BLIT_ALPHA_FIXED => change(&|_| alpha),
            BLIT_ALPHA_SCALE => change(&|a| (a * alpha) >> 8),
            BLIT_ALPHA_INVERT => change(&|a| 0xff - a),
            _ => return None,
        }
        Some(())
    }

    fn write(&self, memory: &Memory, y: u32, pixels: &[u32]) -> Option<()> {
        let (start, len) = self.row(y)?;
        let mut bytes = vec![0; len];
        self.format.encode(pixels, &mut bytes);
        memory.write(start, &bytes)
    }
}

/// The two pixels of the source that one of the scaled picture is between, and
/// how far it is on the way to the second, of 256.
#[derive(Clone, Copy)]
struct Step {
    first: usize,
    second: usize,
    part: u32,
}

/// For each pixel of a side of `size` once it is scaled. `None` if none is
/// left, or too many are.
fn steps(size: u32, scale: u32) -> Option<Vec<Step>> {
    let scaled = u64::from(size) * u64::from(scale) / u64::from(BLIT_SCALE_ONE);
    if scaled == 0 || scaled > u64::from(MAX_SIZE) {
        return None;
    }
    let last = size as usize - 1;
    let step = |i: u64| {
        // The middle of the pixel, from the middle of the first one.
        let at = ((2 * i + 1) * 128 * u64::from(BLIT_SCALE_ONE) / u64::from(scale)).saturating_sub(128);
        let first = ((at >> 8) as usize).min(last);
        Step { first, second: (first + 1).min(last), part: at as u32 & 0xff }
    };
    Some((0..scaled).map(step).collect())
}

fn mix(first: u32, second: u32, part: u32) -> u32 {
    let (first, second) = (first.to_le_bytes(), second.to_le_bytes());
    let channel = |i: usize| (u32::from(first[i]) * (256 - part) + u32::from(second[i]) * part + 128) >> 8;
    u32::from_le_bytes([0, 1, 2, 3].map(|i| channel(i) as u8))
}

/// Neither is premultiplied, nor is the result.
fn over(front: u32, back: u32) -> u32 {
    let (front_alpha, back_alpha) = (front >> 24, back >> 24);
    if front_alpha == 0xff || back_alpha == 0 {
        return front;
    }
    if front_alpha == 0 {
        return back;
    }
    // In units of 1 / 255².
    let front_part = front_alpha * 0xff;
    let back_part = back_alpha * (0xff - front_alpha);
    let sum = front_part + back_part;
    let (front, back) = (front.to_le_bytes(), back.to_le_bytes());
    let channel = |i: usize| (u32::from(front[i]) * front_part + u32::from(back[i]) * back_part + sum / 2) / sum;
    u32::from_le_bytes([channel(0) as u8, channel(1) as u8, channel(2) as u8, ((sum + 127) / 0xff) as u8])
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    const RAM: u32 = 0x8000_0000;
    const BLIT: u32 = RAM;
    const SOURCE: u32 = RAM + 0x1000;
    const TARGET: u32 = RAM + 0x2000;

    struct TestLine(Arc<AtomicBool>);

    impl Line for TestLine {
        fn set(&self, on: bool) {
            self.0.store(on, Ordering::Relaxed);
        }
    }

    fn picture(pixels: u32, width: u32, height: u32) -> BlitPicture {
        BlitPicture { pixels, pitch: width * 4, width, height, format: BLIT_ARGB8888, ..Default::default() }
    }

    fn write_words(memory: &Memory, address: u32, words: &[u32]) {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        memory.write(address, &bytes).unwrap();
    }

    fn read_words(memory: &Memory, address: u32, count: usize) -> Vec<u32> {
        let mut bytes = vec![0; count * 4];
        memory.read(address, &mut bytes).unwrap();
        bytes.as_chunks().0.iter().map(|&word| u32::from_le_bytes(word)).collect()
    }

    /// The target, or `None` if it failed.
    fn run(blit: Blit, source: &[u32], target: &[u32]) -> Option<Vec<u32>> {
        let mut memory = Memory::new();
        memory.add(RAM, 0x3000, true).unwrap();
        let memory = Arc::new(memory);
        write_words(&memory, SOURCE, source);
        write_words(&memory, TARGET, target);
        write_words(&memory, BLIT, unsafe { &*(&raw const blit).cast::<[u32; WORDS]>() });
        let on = Arc::new(AtomicBool::new(false));
        let line = Box::new(TestLine(on.clone()));
        let blitter = Engine::new(Board { memory: memory.clone(), clock: Arc::default(), line });
        std::thread::scope(|scope| {
            scope.spawn(|| blitter.run());
            blitter.write(SUBMIT, BLIT).unwrap();
            while !on.load(Ordering::Relaxed) {
                std::thread::yield_now();
            }
            blitter.stop();
        });
        assert_eq!([blitter.read(DONE), blitter.read(DONE)], [Some(BLIT), Some(0)]);
        assert!(!on.load(Ordering::Relaxed));
        let status = read_words(&memory, BLIT + STATUS, 1)[0];
        (status == BLIT_OK).then(|| read_words(&memory, TARGET, target.len()))
    }

    fn transform(turns: u32, width: u32, height: u32) -> Blit {
        Blit {
            operation: BLIT_TRANSFORM,
            target: picture(TARGET, width, height),
            sources: [picture(SOURCE, 3, 2), BlitPicture::default()],
            scale_x: BLIT_SCALE_ONE,
            scale_y: BLIT_SCALE_ONE,
            turns,
            ..Default::default()
        }
    }

    const PICTURE: [u32; 6] = [1, 2, 3, 4, 5, 6];

    #[test]
    fn turns_counter_clockwise_and_then_mirrors() {
        let turned = |turns, width, height| run(transform(turns, width, height), &PICTURE, &[0; 6]).unwrap();
        assert_eq!(turned(0, 3, 2), PICTURE);
        assert_eq!(turned(1, 2, 3), [3, 6, 2, 5, 1, 4]);
        assert_eq!(turned(2, 3, 2), [6, 5, 4, 3, 2, 1]);
        assert_eq!(turned(3, 2, 3), [4, 1, 5, 2, 6, 3]);
        let mirrored = Blit { mirror_x: 1, ..transform(1, 2, 3) };
        assert_eq!(run(mirrored, &PICTURE, &[0; 6]).unwrap(), [6, 3, 5, 2, 4, 1]);
        assert!(run(transform(1, 3, 2), &PICTURE, &[0; 6]).is_none());
    }

    #[test]
    fn scales_between_pixels() {
        let blit = Blit {
            sources: [picture(SOURCE, 2, 1), BlitPicture::default()],
            scale_x: 2 * BLIT_SCALE_ONE,
            ..transform(0, 4, 1)
        };
        assert_eq!(run(blit, &[0, 0x80], &[9; 5]).unwrap(), [0, 0x20, 0x60, 0x80, 9]);
    }

    #[test]
    fn blends_over_the_target() {
        let mask = BlitPicture { format: BLIT_A8, pitch: 4, ..picture(SOURCE, 4, 1) };
        let blit = Blit {
            operation: BLIT_BLEND,
            target: picture(TARGET, 4, 1),
            sources: [picture(TARGET, 4, 1), mask],
            color: 0x00ff_0000,
            ..Default::default()
        };
        let back = [0xff00_00ff, 0xff00_00ff, 0xff00_00ff, 0x0000_00ff];
        let out = run(blit, &[0x80ff_8000], &back).unwrap();
        assert_eq!(out, [0xff00_00ff, 0xff80_007f, 0xffff_0000, 0x80ff_0000]);
    }

    #[test]
    fn fills_only_what_is_in_memory() {
        let blit = Blit { operation: BLIT_FILL, target: picture(TARGET, 2, 1), color: 0x1234_5678, ..Default::default() };
        assert_eq!(run(blit, &[], &[0; 3]).unwrap(), [0x1234_5678, 0x1234_5678, 0]);
        assert!(run(Blit { target: picture(RAM + 0x2ffc, 2, 1), ..blit }, &[], &[]).is_none());
    }
}
