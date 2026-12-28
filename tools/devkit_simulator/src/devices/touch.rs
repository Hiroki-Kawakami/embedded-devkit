/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The touch panel of driver_sim_touch.
 */

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use super::touch_protocol as protocol;
use crate::bus::{Device, Line};
use crate::part::{Answer, Board, Call, Command, Part, Value};

const WIDTH: u32 = protocol::WIDTH as u32;
const HEIGHT: u32 = protocol::HEIGHT as u32;
const INTERRUPT_ENABLE: u32 = protocol::INTERRUPT_ENABLE as u32;
const SAMPLES: u32 = protocol::SAMPLES as u32;
const NEXT: u32 = protocol::NEXT as u32;
const COUNT: u32 = protocol::COUNT as u32;
const FINGERS: u32 = protocol::FINGERS as u32;
const FINGERS_END: u32 = FINGERS + (protocol::MAX_FINGERS * protocol::FINGER_STRIDE) as u32 - 1;
const FINGER_STRIDE: u32 = protocol::FINGER_STRIDE as u32;
const FINGER_X: u32 = protocol::FINGER_X as u32;
const FINGER_Y: u32 = protocol::FINGER_Y as u32;
const FINGER_ID: u32 = protocol::FINGER_ID as u32;

const MAX_SAMPLES: usize = 1024;

/// What fingers do. The program gets every change, also if it is late. A reset
/// lifts all of them.
#[derive(Default)]
pub struct Touch {
    panel: Mutex<Option<Arc<Panel>>>,
}

impl Touch {
    /// Finger `id` touches here from now on, whether or not it did before.
    pub fn down(&self, id: u8, x: u32, y: u32) -> Result<(), String> {
        self.panel()?.down(Finger { id, x, y })
    }

    pub fn up(&self, id: u8) -> Result<(), String> {
        self.panel()?.up(id)
    }

    pub fn is_down(&self, id: u8) -> bool {
        self.panel().is_ok_and(|panel| panel.state.lock().unwrap().fingers.iter().any(|finger| finger.id == id))
    }

    /// Whether the last program that started has set it up.
    pub fn is_used(&self) -> bool {
        self.panel().is_ok_and(|panel| panel.state.lock().unwrap().width != 0)
    }

    fn panel(&self) -> Result<Arc<Panel>, String> {
        self.panel.lock().unwrap().clone().ok_or_else(|| "there is no program".into())
    }
}

impl Part for Touch {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let panel = Arc::new(Panel::new(board.line));
        *self.panel.lock().unwrap() = Some(panel.clone());
        Ok(panel)
    }

    fn commands(&self) -> &'static [Command] {
        &[
            Command {
                name: "down",
                arguments: &["x integer 0 65535", "y integer 0 65535", "?id integer 0 255"],
                data: None,
                about: "A finger touches the panel here. ID tells it from others.",
            },
            Command {
                name: "move",
                arguments: &["x integer 0 65535", "y integer 0 65535", "?id integer 0 255"],
                data: None,
                about: "The finger is here now.",
            },
            Command {
                name: "up",
                arguments: &["?id integer 0 255"],
                data: None,
                about: "The finger does not touch the panel any more.",
            },
        ]
    }

    fn is_ready(&self) -> bool {
        self.panel.lock().unwrap().as_ref().is_some_and(|p| p.state.lock().unwrap().enabled)
    }

    fn execute(&self, call: &Call) -> Result<Answer, String> {
        let number = |value: &Value| match value {
            Value::Unsigned(number) => u32::try_from(*number).ok(),
            _ => None,
        };
        let numbers = call.arguments.iter().map(number).collect::<Option<Vec<_>>>();
        match (&call.name[..], numbers.as_deref()) {
            ("up", Some([])) => self.up(0)?,
            ("up", Some(&[id @ 0..=255])) => self.up(id as u8)?,
            ("down" | "move", Some(&[x, y])) => self.down(0, x, y)?,
            ("down" | "move", Some(&[x, y, id @ 0..=255])) => self.down(id as u8, x, y)?,
            _ => return Err(format!("the touch panel does not take `{call}`")),
        }
        Ok(Answer::default())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Finger {
    id: u8,
    x: u32,
    y: u32,
}

#[derive(Default)]
struct State {
    width: u32,
    height: u32,
    enabled: bool,
    stopped: bool,
    fingers: Vec<Finger>,
    samples: VecDeque<Vec<Finger>>,
}

struct Panel {
    line: Box<dyn Line>,
    state: Mutex<State>,
}

impl Panel {
    fn new(line: Box<dyn Line>) -> Self {
        Self { line, state: Mutex::default() }
    }

    fn down(&self, finger: Finger) -> Result<(), String> {
        let state = &mut *self.state.lock().unwrap();
        let (Finger { id, x, y }, State { width, height, .. }) = (finger, &*state);
        self.check(state)?;
        if x >= *width || y >= *height {
            return Err(format!("{x},{y} is not on the touch panel of {width}x{height}"));
        }
        match state.fingers.iter().position(|f| f.id == id) {
            Some(at) => state.fingers[at] = finger,
            None if state.fingers.len() == protocol::MAX_FINGERS => {
                return Err(format!("the touch panel takes {} fingers", protocol::MAX_FINGERS));
            }
            None => state.fingers.push(finger),
        }
        self.sample(state);
        Ok(())
    }

    fn up(&self, id: u8) -> Result<(), String> {
        let state = &mut *self.state.lock().unwrap();
        self.check(state)?;
        let at = state.fingers.iter().position(|f| f.id == id);
        state.fingers.remove(at.ok_or_else(|| format!("finger {id} does not touch"))?);
        self.sample(state);
        Ok(())
    }

    /// Whether the program can be told of anything.
    fn check(&self, state: &State) -> Result<(), String> {
        if state.stopped {
            return Err("the program is over".into());
        }
        if state.width == 0 || state.height == 0 {
            return Err("the program uses no touch panel".into());
        }
        if state.samples.len() >= MAX_SAMPLES {
            return Err("the program does not read the touch panel".into());
        }
        Ok(())
    }

    fn sample(&self, state: &mut State) {
        state.samples.push_back(state.fingers.clone());
        self.update(state);
    }

    fn update(&self, state: &State) {
        self.line.set(state.enabled && !state.samples.is_empty());
    }
}

impl Device for Panel {
    fn read(&self, offset: u32) -> Option<u32> {
        let state = self.state.lock().unwrap();
        let oldest = state.samples.front();
        match offset {
            SAMPLES => Some(state.samples.len() as u32),
            COUNT => Some(oldest.map_or(0, Vec::len) as u32),
            FINGERS..=FINGERS_END => {
                let at = offset - FINGERS;
                let finger = oldest?.get((at / FINGER_STRIDE) as usize)?;
                match at % FINGER_STRIDE {
                    FINGER_X => Some(finger.x),
                    FINGER_Y => Some(finger.y),
                    FINGER_ID => Some(finger.id.into()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let mut state = self.state.lock().unwrap();
        match offset {
            WIDTH => state.width = value,
            HEIGHT => state.height = value,
            INTERRUPT_ENABLE => state.enabled = value & 1 != 0,
            NEXT => drop(state.samples.pop_front()),
            _ => return None,
        }
        self.update(&state);
        Some(())
    }

    fn stop(&self) {
        self.state.lock().unwrap().stopped = true;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;
    use crate::memory::Memory;

    struct TestLine(Arc<AtomicBool>);

    impl Line for TestLine {
        fn set(&self, on: bool) {
            self.0.store(on, Ordering::Relaxed);
        }
    }

    fn start(touch: &Touch, line: &Arc<AtomicBool>) -> Arc<dyn Device> {
        let line = Box::new(TestLine(line.clone()));
        let device = touch.start(Board { memory: Arc::new(Memory::new()), clock: Arc::default(), line }).unwrap();
        device.write(WIDTH, 10).unwrap();
        device.write(HEIGHT, 20).unwrap();
        device
    }

    #[test]
    fn samples_wait_until_they_are_read() {
        let on = Arc::new(AtomicBool::new(false));
        let is_on = || on.load(Ordering::Relaxed);
        let touch = Touch::default();
        assert!(touch.down(4, 9, 19).is_err());
        let device = start(&touch, &on);
        assert!(touch.down(4, 10, 19).is_err() && touch.up(4).is_err());
        touch.down(4, 9, 19).unwrap();
        touch.up(4).unwrap();
        assert!(!is_on());
        device.write(INTERRUPT_ENABLE, 1).unwrap();
        assert!(is_on());

        let read = |offset| device.read(offset);
        assert_eq!([read(SAMPLES), read(COUNT)], [Some(2), Some(1)]);
        let registers = [FINGER_X, FINGER_Y, FINGER_ID].map(|r| read(FINGERS + r));
        assert_eq!(registers, [Some(9), Some(19), Some(4)]);
        assert_eq!(read(FINGERS + FINGER_STRIDE), None);
        device.write(NEXT, 0).unwrap();
        assert_eq!(([read(SAMPLES), read(COUNT)], is_on()), ([Some(1), Some(0)], true));
        device.write(NEXT, 0).unwrap();
        assert!(!is_on());
    }

    #[test]
    fn fingers_move_apart_and_a_reset_lifts_them() {
        let touch = Touch::default();
        let device = start(&touch, &Arc::default());
        let execute = |name: &str, numbers: &[u64]| {
            touch.execute(&Call::new(name, numbers.iter().copied().map(Value::Unsigned).collect()))
        };
        for (name, numbers) in [("down", &[1, 2][..]), ("move", &[3, 4, 7]), ("move", &[5, 6]), ("up", &[7])] {
            execute(name, numbers).unwrap();
        }
        let mut samples = Vec::new();
        while device.read(SAMPLES) != Some(0) {
            let count = device.read(COUNT).unwrap();
            let register = |i, r| device.read(FINGERS + i * FINGER_STRIDE + r).unwrap();
            samples.push((0..count).map(|i| (register(i, FINGER_ID), register(i, FINGER_X))).collect::<Vec<_>>());
            device.write(NEXT, 0).unwrap();
        }
        assert_eq!(samples, [vec![(0, 1)], vec![(0, 1), (7, 3)], vec![(0, 5), (7, 3)], vec![(0, 5)]]);

        for (name, numbers) in [("down", &[1][..]), ("down", &[1, 2, 256]), ("up", &[256]), ("up", &[1, 2])] {
            assert!(execute(name, numbers).is_err());
        }
        assert!(touch.execute(&Call::new("up", vec![Value::Bool(true)])).is_err());
        device.stop();
        assert!(touch.up(0).is_err());
        start(&touch, &Arc::default());
        assert!(touch.up(0).is_err());
        (0..10).for_each(|id| touch.down(id, 0, 0).unwrap());
        assert!(touch.down(10, 0, 0).is_err());
    }
}
