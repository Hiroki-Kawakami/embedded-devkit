/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The touch panel of driver_sim_touch.
 */

use std::collections::VecDeque;
use std::sync::Mutex;

use super::touch_protocol as protocol;
use crate::bus::{Device, Line};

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Finger {
    /// Stays the same while it touches.
    pub id: u8,
    pub x: u32,
    pub y: u32,
}

#[derive(Default)]
struct State {
    width: u32,
    height: u32,
    enabled: bool,
    samples: VecDeque<Vec<Finger>>,
}

pub struct Touch {
    line: Box<dyn Line>,
    state: Mutex<State>,
}

impl Touch {
    pub fn new(line: Box<dyn Line>) -> Self {
        Self { line, state: Mutex::default() }
    }

    /// The fingers that touch the panel from now on; none once they all left.
    /// The program gets every change, also if it is late.
    pub fn set(&self, fingers: &[Finger]) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        let State { width, height, .. } = *state;
        if width == 0 || height == 0 {
            return Err("the program uses no touch panel".into());
        }
        if fingers.len() > protocol::MAX_FINGERS {
            return Err(format!("the touch panel takes {} fingers", protocol::MAX_FINGERS));
        }
        if let Some(Finger { x, y, .. }) = fingers.iter().find(|f| f.x >= width || f.y >= height) {
            return Err(format!("{x},{y} is not on the touch panel of {width}x{height}"));
        }
        if state.samples.len() >= MAX_SAMPLES {
            return Err("the program does not read the touch panel".into());
        }
        state.samples.push_back(fingers.to_vec());
        self.update(&state);
        Ok(())
    }

    fn update(&self, state: &State) {
        self.line.set(state.enabled && !state.samples.is_empty());
    }
}

impl Device for Touch {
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
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    struct TestLine(Arc<AtomicBool>);

    impl Line for TestLine {
        fn set(&self, on: bool) {
            self.0.store(on, Ordering::Relaxed);
        }
    }

    #[test]
    fn samples_wait_until_they_are_read() {
        let on = Arc::new(AtomicBool::new(false));
        let is_on = || on.load(Ordering::Relaxed);
        let touch = Touch::new(Box::new(TestLine(on.clone())));
        let finger = Finger { id: 4, x: 9, y: 19 };
        assert!(touch.set(&[finger]).is_err());
        touch.write(WIDTH, 10).unwrap();
        touch.write(HEIGHT, 20).unwrap();
        assert!(touch.set(&[Finger { x: 10, ..finger }]).is_err());
        touch.set(&[finger]).unwrap();
        touch.set(&[]).unwrap();
        assert!(!is_on());
        touch.write(INTERRUPT_ENABLE, 1).unwrap();
        assert!(is_on());

        let read = |offset| touch.read(offset);
        assert_eq!([read(SAMPLES), read(COUNT)], [Some(2), Some(1)]);
        let registers = [FINGER_X, FINGER_Y, FINGER_ID].map(|r| read(FINGERS + r));
        assert_eq!(registers, [Some(9), Some(19), Some(4)]);
        assert_eq!(read(FINGERS + FINGER_STRIDE), None);
        touch.write(NEXT, 0).unwrap();
        assert_eq!(([read(SAMPLES), read(COUNT)], is_on()), ([Some(1), Some(0)], true));
        touch.write(NEXT, 0).unwrap();
        assert!(!is_on());
    }
}
