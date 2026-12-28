/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The display of driver_sim_display, which shows frames from memory.
 */

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::display_protocol as protocol;
use crate::bus::{Device, Line};
use crate::clock::{Clock, FOREVER, Waiter};
use crate::jpeg;
use crate::memory::Memory;
use crate::part::{Answer, Board, Call, Command, Part};
use crate::pixels::Format;

const WIDTH: u32 = protocol::WIDTH as u32;
const HEIGHT: u32 = protocol::HEIGHT as u32;
const FORMAT: u32 = protocol::FORMAT as u32;
const PITCH: u32 = protocol::PITCH as u32;
const BUFFER: u32 = protocol::BUFFER as u32;
const CONTROL: u32 = protocol::CONTROL as u32;
const SCANNING: u32 = protocol::SCANNING as u32;
const FRAMES: u32 = protocol::FRAMES as u32;
const INTERRUPT_CLEAR: u32 = protocol::INTERRUPT_CLEAR as u32;
const BRIGHTNESS: u32 = protocol::BRIGHTNESS as u32;

/// Of a picture, as on a board.
const QUALITY: u8 = 90;

/// What is on the screen.
#[derive(PartialEq, Eq, Debug)]
pub struct Screen {
    pub width: u32,
    pub height: u32,
    /// From 0 to 100. The pixels are as they are at 100.
    pub brightness: u32,
    /// Red, green and blue of each, without gaps.
    pub pixels: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Frame {
    width: u32,
    height: u32,
    format: Format,
    pitch: u32,
    buffer: u32,
}

impl Frame {
    fn row(&self, y: u32) -> Option<(u32, usize)> {
        let start = y.checked_mul(self.pitch)?.checked_add(self.buffer)?;
        Some((start, self.width as usize * self.format.bytes()))
    }

    fn is_in(&self, memory: &Memory) -> bool {
        let last = self.height.checked_sub(1).and_then(|y| self.row(y));
        last.is_some_and(|(start, len)| {
            len != 0 && memory.find(self.buffer, (start - self.buffer) as usize + len).is_some()
        })
    }
}

#[derive(Default)]
struct State {
    width: u32,
    height: u32,
    format: u32,
    pitch: u32,
    brightness: u32,
    next: Option<Frame>,
    /// `None` while the screen is off.
    shown: Option<Frame>,
    frames: u32,
    /// When the next frame starts.
    due: u64,
    stop: bool,
}

#[derive(Default)]
pub struct Display {
    /// That of the last machine, which goes on to show what it did.
    panel: Mutex<Option<Arc<Panel>>>,
    changes: Arc<Changes>,
}

/// Of what the screen shows, across machines.
#[derive(Default)]
struct Changes {
    count: Mutex<u64>,
    changed: Condvar,
}

impl Changes {
    fn tell(&self) {
        *self.count.lock().unwrap() += 1;
        self.changed.notify_all();
    }
}

impl Display {
    /// Waits until a frame starts or the screen goes off after the change
    /// `last`, for `timeout` at most. Returns the last change there was.
    pub fn wait_change(&self, last: u64, timeout: Duration) -> u64 {
        let count = self.changes.count.lock().unwrap();
        *self.changes.changed.wait_timeout_while(count, timeout, |count| *count == last).unwrap().0
    }

    /// As the program set it up, also while it is off. `None` before that.
    pub fn size(&self) -> Option<(u32, u32)> {
        let panel = self.panel.lock().unwrap().clone()?;
        let state = panel.state.lock().unwrap();
        state.next.map(|frame| (frame.width, frame.height))
    }

    pub fn brightness(&self) -> u32 {
        self.panel.lock().unwrap().as_ref().map_or(0, |panel| panel.state.lock().unwrap().brightness)
    }

    /// Turns the screen off, as the board has no power any more.
    pub fn turn_off(&self) {
        self.panel.lock().unwrap().take();
        self.changes.tell();
    }

    /// `None` while it is off. No frame starts meanwhile, so that a program that
    /// draws only in buffers that are not shown does not change it.
    pub fn screen(&self) -> Option<Screen> {
        let panel = self.panel.lock().unwrap().clone();
        panel?.screen()
    }

    /// The pixels of the `screen` as words of ARGB8888, with its width and height.
    pub fn picture(&self) -> Option<(u32, u32, Vec<u32>)> {
        let panel = self.panel.lock().unwrap().clone()?;
        let state = panel.state.lock().unwrap();
        let frame = state.shown?;
        Some((frame.width, frame.height, panel.words(&frame)?))
    }
}

impl Part for Display {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let panel = Arc::new(Panel::new(board, self.changes.clone()));
        *self.panel.lock().unwrap() = Some(panel.clone());
        Ok(panel)
    }

    fn commands(&self) -> &'static [Command] {
        &[Command {
            name: "capture",
            arguments: &[],
            data: Some("image/jpeg"),
            about: "Answers a picture of what the display shows, with its size and brightness.",
        }]
    }

    fn is_ready(&self) -> bool {
        self.panel.lock().unwrap().as_ref().is_some_and(|p| p.state.lock().unwrap().shown.is_some())
    }

    fn execute(&self, _: &Call) -> Result<Answer, String> {
        let Screen { width, height, brightness, pixels } = self.screen().ok_or("the screen is off")?;
        let (Ok(columns), Ok(rows)) = (u16::try_from(width), u16::try_from(height)) else {
            return Err("the screen is too large for a JPEG file".into());
        };
        let data = jpeg::encode(columns, rows, &pixels, QUALITY);
        Ok(Answer { text: format!("{width}x{height}, brightness {brightness}"), data })
    }
}

struct Panel {
    memory: Arc<Memory>,
    clock: Arc<Clock>,
    line: Box<dyn Line>,
    state: Mutex<State>,
    waiter: Waiter,
    changes: Arc<Changes>,
}

impl Panel {
    fn new(board: Board, changes: Arc<Changes>) -> Self {
        let Board { memory, clock, line } = board;
        Self { waiter: Waiter::new(clock.clone()), memory, clock, line, state: Mutex::default(), changes }
    }

    fn screen(&self) -> Option<Screen> {
        let state = self.state.lock().unwrap();
        let frame = state.shown?;
        let words = self.words(&frame)?;
        let mut pixels = vec![0; words.len() * 3];
        Format::Rgb888.encode(&words, &mut pixels);
        Some(Screen { width: frame.width, height: frame.height, brightness: state.brightness, pixels })
    }

    fn words(&self, frame: &Frame) -> Option<Vec<u32>> {
        let mut words = Vec::with_capacity(frame.width as usize * frame.height as usize);
        for y in 0..frame.height {
            let (start, len) = frame.row(y)?;
            let mut row = vec![0; len];
            self.memory.read(start, &mut row)?;
            frame.format.decode(&row, false, &mut words);
        }
        Some(words)
    }

    fn start_frame(&self, state: &mut State, now: u64) {
        state.shown = state.next;
        state.frames = state.frames.wrapping_add(1);
        // Frames that the host was too late for are left out.
        let due = state.due + protocol::FRAME_MICROSECONDS;
        state.due = if due > now { due } else { now + protocol::FRAME_MICROSECONDS };
        self.line.set(true);
        self.changes.tell();
    }

    fn set_buffer(&self, state: &mut State, buffer: u32) -> Option<()> {
        let format = match state.format {
            protocol::FORMAT_RGB565 => Format::Rgb565,
            protocol::FORMAT_BGR888 => Format::Bgr888,
            _ => return None,
        };
        let frame = Frame { width: state.width, height: state.height, format, pitch: state.pitch, buffer };
        state.next = Some(frame).filter(|f| f.is_in(&self.memory));
        state.next.map(|_| ())
    }
}

impl Device for Panel {
    fn read(&self, offset: u32) -> Option<u32> {
        let state = self.state.lock().unwrap();
        match offset {
            SCANNING => Some(state.shown.map_or(0, |frame| frame.buffer)),
            FRAMES => Some(state.frames),
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let mut state = self.state.lock().unwrap();
        match offset {
            WIDTH => state.width = value,
            HEIGHT => state.height = value,
            FORMAT => state.format = value,
            PITCH => state.pitch = value,
            BUFFER => self.set_buffer(&mut state, value)?,
            CONTROL if value == 0 => {
                state.shown = None;
                self.line.set(false);
                self.changes.tell();
            }
            CONTROL => {
                state.next?;
                state.due = self.clock.now();
                let now = state.due;
                self.start_frame(&mut state, now);
                self.waiter.wake();
            }
            INTERRUPT_CLEAR => self.line.set(false),
            BRIGHTNESS if value <= 100 => state.brightness = value,
            _ => return None,
        }
        Some(())
    }

    /// Starts frame after frame while the screen is on.
    fn run(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            let now = self.clock.now();
            if state.stop {
                return;
            } else if state.shown.is_none() {
                self.waiter.wait(state, FOREVER);
            } else if now < state.due {
                let due = state.due;
                self.waiter.wait(state, due);
            } else {
                self.start_frame(&mut state, now);
            }
        }
    }

    fn stop(&self) {
        self.state.lock().unwrap().stop = true;
        self.waiter.wake();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Sender, channel};

    use super::*;

    const RAM: u32 = 0x8000_0000;

    struct TestLine(Sender<bool>);

    impl Line for TestLine {
        fn set(&self, on: bool) {
            let _ = self.0.send(on);
        }
    }

    fn panel(memory: Memory, sender: Sender<bool>) -> Panel {
        let board = Board { memory: Arc::new(memory), clock: Arc::default(), line: Box::new(TestLine(sender)) };
        Panel::new(board, Arc::default())
    }

    #[test]
    fn a_new_buffer_is_shown_from_the_next_frame_on() {
        let mut memory = Memory::new();
        memory.add(RAM, 0x1000, true).unwrap();
        memory.write(RAM, &[0x00, 0xf8, 0x1f, 0x00]).unwrap();
        memory.write(RAM + 0x100, &[1, 2, 3, 4, 5, 6]).unwrap();
        let (sender, line) = channel();
        let display = panel(memory, sender);
        let write = |register, value| display.write(register, value);

        assert_eq!(write(CONTROL, 1), None);
        for (register, value) in [(WIDTH, 2), (HEIGHT, 1), (PITCH, 4), (BRIGHTNESS, 40), (BUFFER, RAM)] {
            write(register, value).unwrap();
        }
        assert_eq!((display.read(SCANNING), display.screen()), (Some(0), None));
        write(CONTROL, 1).unwrap();
        assert!(line.recv().unwrap());
        assert_eq!((display.read(SCANNING), display.read(FRAMES)), (Some(RAM), Some(1)));

        for (register, value) in [(FORMAT, protocol::FORMAT_BGR888), (PITCH, 6), (BUFFER, RAM + 0x100)] {
            write(register, value).unwrap();
        }
        let screen = |pixels: [u8; 6]| Some(Screen { width: 2, height: 1, brightness: 40, pixels: pixels.to_vec() });
        assert_eq!(display.screen(), screen([255, 0, 0, 0, 0, 255]));
        std::thread::scope(|scope| {
            scope.spawn(|| display.run());
            assert!(line.recv().unwrap());
            display.stop();
        });
        assert_eq!(display.read(SCANNING), Some(RAM + 0x100));
        assert_eq!(display.screen(), screen([3, 2, 1, 6, 5, 4]));
        write(CONTROL, 0).unwrap();
        assert_eq!(display.screen(), None);
    }

    #[test]
    fn captures_are_pictures_of_the_screen() {
        let mut memory = Memory::new();
        memory.add(RAM, 0x1000, true).unwrap();
        let panel = panel(memory, channel().0);
        let registers = [(WIDTH, 2), (HEIGHT, 1), (PITCH, 4), (BRIGHTNESS, 40), (BUFFER, RAM), (CONTROL, 1)];
        registers.into_iter().for_each(|(register, value)| panel.write(register, value).unwrap());
        let display = Display { panel: Mutex::new(Some(Arc::new(panel))), ..Display::default() };
        let capture = |display: &Display| display.execute(&Call::new("capture", vec![]));

        let picture = capture(&display).unwrap();
        assert_eq!((&picture.text[..], &picture.data[..2]), ("2x1, brightness 40", &[0xff, 0xd8][..]));
        assert_eq!(picture.data, jpeg::encode(2, 1, &[0; 6], QUALITY));
        assert_eq!(capture(&Display::default()), Err("the screen is off".into()));
    }

    #[test]
    fn a_buffer_has_to_be_in_memory() {
        let mut memory = Memory::new();
        memory.add(RAM, 0x1000, true).unwrap();
        let display = panel(memory, channel().0);
        assert_eq!(display.write(BUFFER, RAM), None);
        for (register, value) in [(WIDTH, 2), (HEIGHT, 2), (PITCH, 0x800)] {
            display.write(register, value).unwrap();
        }
        assert_eq!(display.write(BUFFER, RAM + 0x7fc), Some(()));
        assert_eq!(display.write(BUFFER, RAM + 0x7fe), None);
    }
}
