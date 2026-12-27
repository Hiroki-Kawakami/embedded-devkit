/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use devkit_console_protocol::call::Call;
use devkit_console_protocol::link::{self, Link};
use devkit_console_protocol::wire::{Answer, Event};

use crate::bus::{Device, Line};
use crate::memory::Memory;
use crate::part::{Board, Part};
use crate::protocol::{CONSOLE_INTERRUPT_ENABLE, CONSOLE_NONE, CONSOLE_RX, CONSOLE_SEND, CONSOLE_TX};

const TX: u32 = CONSOLE_TX as u32;
const SEND: u32 = CONSOLE_SEND as u32;
const RX: u32 = CONSOLE_RX as u32;
const INTERRUPT_ENABLE: u32 = CONSOLE_INTERRUPT_ENABLE as u32;

/// Takes what the program sends, one after another.
pub type Output = Arc<dyn Fn(&Event) + Send + Sync>;

struct Sent {
    output: Output,
    link: Mutex<Link>,
}

impl Sent {
    /// Tells the output with the lock, which keeps the order.
    fn tell(&self, events: impl FnOnce(&mut Link) -> Vec<Event>) {
        let mut link = self.link.lock().unwrap();
        events(&mut link).iter().for_each(|event| (self.output)(event));
    }
}

pub struct Console {
    sent: Arc<Sent>,
    port: Mutex<Option<Arc<Port>>>,
}

impl Console {
    pub fn new(output: Output) -> Self {
        Self { sent: Arc::new(Sent { output, link: Mutex::default() }), port: Mutex::default() }
    }

    pub fn input(&self, bytes: &[u8]) -> Result<(), String> {
        if !self.takes_requests() {
            return Err("the program does not read the console".into());
        }
        self.send(&link::input(bytes))
    }

    /// Whether the program takes requests.
    pub fn takes_requests(&self) -> bool {
        self.sent.link.lock().unwrap().is_ready()
    }

    /// Gives the program a command, whose answer `answer` has later.
    pub fn request(&self, call: &Call) -> Result<(), String> {
        let bytes = self.sent.link.lock().unwrap().request(call);
        self.send(&bytes)
    }

    pub fn answer(&self) -> Option<Result<Answer, String>> {
        self.sent.link.lock().unwrap().answer()
    }

    /// How much of the answer has come.
    pub fn answer_len(&self) -> usize {
        self.sent.link.lock().unwrap().answer_len()
    }

    fn send(&self, bytes: &[u8]) -> Result<(), String> {
        let port = self.port.lock().unwrap().clone().ok_or("there is no program")?;
        let mut state = port.state.lock().unwrap();
        state.received.extend(bytes);
        port.update(&state);
        Ok(())
    }
}

impl Part for Console {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        self.sent.link.lock().unwrap().lost();
        let port = Port { sent: self.sent.clone(), memory: board.memory, line: board.line, state: Mutex::default() };
        let port = Arc::new(port);
        *self.port.lock().unwrap() = Some(port.clone());
        Ok(port)
    }
}

#[derive(Default)]
struct State {
    received: VecDeque<u8>,
    enabled: bool,
}

struct Port {
    sent: Arc<Sent>,
    memory: Arc<Memory>,
    line: Box<dyn Line>,
    state: Mutex<State>,
}

impl Port {
    fn update(&self, state: &State) {
        self.line.set(state.enabled && !state.received.is_empty());
    }

    /// The bytes that the two words at `address` tell of.
    fn bytes(&self, address: u32) -> Option<Vec<u8>> {
        let mut words = [0; 8];
        self.memory.read(address, &mut words)?;
        let [start, len] = [0, 4].map(|at| u32::from_le_bytes(words[at..at + 4].try_into().unwrap()));
        if len == 0 {
            return Some(Vec::new());
        }
        // Before there is a buffer of a size that may be wrong.
        self.memory.find(start, len as usize)?;
        let mut bytes = vec![0; len as usize];
        self.memory.read(start, &mut bytes)?;
        Some(bytes)
    }
}

impl Device for Port {
    fn read(&self, offset: u32) -> Option<u32> {
        if offset != RX {
            return None;
        }
        let mut state = self.state.lock().unwrap();
        let byte = state.received.pop_front();
        self.update(&state);
        Some(byte.map_or(CONSOLE_NONE, u32::from))
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        match offset {
            TX => self.sent.tell(|link| link.received(&[value as u8])),
            SEND => {
                let bytes = self.bytes(value)?;
                // Packets are sent whole, so the rest is text.
                self.sent.tell(|link| [link.received(&bytes), link.idle()].concat());
            }
            INTERRUPT_ENABLE => {
                let mut state = self.state.lock().unwrap();
                state.enabled = value & 1 != 0;
                self.update(&state);
            }
            _ => return None,
        }
        Some(())
    }

    fn stop(&self) {
        self.sent.tell(|link| {
            link.lost();
            link.idle()
        });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    struct TestLine(Arc<AtomicBool>);

    impl Line for TestLine {
        fn set(&self, on: bool) {
            self.0.store(on, Ordering::Relaxed);
        }
    }

    #[test]
    fn text_is_told_at_once() {
        let told = Arc::new(Mutex::new(Vec::new()));
        let events = told.clone();
        let console = Console::new(Arc::new(move |event| events.lock().unwrap().push(event.clone())));
        let mut memory = Memory::new();
        memory.add(0, 4096, true).unwrap();
        memory.write(0, &[&8u32.to_le_bytes()[..], &5u32.to_le_bytes(), b"\0text"].concat()).unwrap();
        let line = Box::new(TestLine(Arc::default()));
        let device = console.start(Board { memory: Arc::new(memory), clock: Arc::default(), line }).unwrap();
        device.write(SEND, 0).unwrap();
        assert_eq!(*told.lock().unwrap(), [Event::Raw(b"text".to_vec())]);
    }

    #[test]
    fn what_is_received_waits_until_it_is_read() {
        let on = Arc::new(AtomicBool::new(false));
        let is_on = || on.load(Ordering::Relaxed);
        let console = Console::new(Arc::new(|_| {}));
        assert!(console.send(b"x").is_err() && console.input(b"x").is_err());
        let line = Box::new(TestLine(on.clone()));
        let device = console.start(Board { memory: Arc::new(Memory::new()), clock: Arc::default(), line }).unwrap();
        assert!(console.input(b"x").is_err());
        console.request(&Call::new("x", vec![])).unwrap();
        assert!(!is_on());
        device.write(INTERRUPT_ENABLE, 1).unwrap();
        assert!(is_on());
        let mut bytes = Vec::new();
        while let Some(byte @ 0..CONSOLE_NONE) = device.read(RX) {
            bytes.push(byte as u8);
        }
        assert_eq!(bytes, Link::default().request(&Call::new("x", vec![])));
        assert!(!is_on());
        assert_eq!(device.write(SEND, 0x8000_0000), None);
    }
}
