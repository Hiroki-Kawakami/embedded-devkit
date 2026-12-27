/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands that the host gives, one after another.
 */

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::future::poll_fn;
use core::pin::pin;
use core::ptr;
use core::task::Poll;

use super::call::{Line, Running};
use super::protocol::{self, Frame};
use super::touch;
use crate::device::serial::Serial;
use crate::executor::{sleep, timeout};
use crate::heap::Caps;
use crate::platform;
use crate::sync::{Mutex, Signal};
use crate::time::{Duration, Instant};

/// How long after the start a command waits for what it needs, which the
/// program may still set up.
const PATIENCE: Duration = Duration::from_secs(5);
/// Long enough for what is in the buffers to go out.
const RESET_DELAY: Duration = Duration::from_millis(100);
const SEND_INTERVAL: Duration = Duration::from_millis(1);
const SEND_TRIES: usize = 1000;

/// What a command answers. The text is a whole answer by itself. The data, in
/// any memory, is more for those that know the command.
pub struct Answer {
    pub text: String,
    pub data: Vec<u8, Caps>,
}

impl From<String> for Answer {
    fn from(text: String) -> Self {
        Self { text, data: Vec::new_in(Caps::DEFAULT) }
    }
}

/// Made by `#[console::command]`, for `console::commands!`.
pub struct Command {
    name: &'static str,
    /// Its address is that in the section of the ELF file, which may be 0.
    schema: *const (),
    run: fn(Line) -> Running,
}

// Nothing is ever read through the pointer.
unsafe impl Send for Command {}
unsafe impl Sync for Command {}

impl Command {
    #[doc(hidden)]
    pub const fn new(name: &'static str, schema: *const (), run: fn(Line) -> Running) -> Self {
        Self { name, schema, run }
    }
}

static COMMANDS: Mutex<Vec<&'static [Command]>> = Mutex::new(Vec::new());
static ADDED: Signal<()> = Signal::new();
static REQUEST: Signal<(u8, String)> = Signal::new();

const RESET: &str = "reset";
const BUILT_IN: &[Command] = super::commands![touch::tap, touch::down, touch::r#move, touch::up, reset, help];

/// Adds commands, each of them instead of one of the same name if there is one.
/// They run on the thread of the drivers, so they must not block, and are
/// dropped if the host gives another command before they return.
pub fn register(commands: &'static [Command]) {
    let mut all = COMMANDS.lock();
    // The latest ones are those that count.
    all.retain(|other| !ptr::eq(*other, commands));
    all.push(commands);
    drop(all);
    ADDED.signal(());
}

fn all() -> Vec<&'static Command> {
    let mut all: Vec<_> = BUILT_IN.iter().collect();
    for command in COMMANDS.lock().iter().copied().flatten() {
        match all.iter().position(|c| c.name == command.name) {
            Some(at) if at >= BUILT_IN.len() => all[at] = command,
            Some(_) => {}
            None => all.push(command),
        }
    }
    all
}

/// Starts the program again.
#[super::command]
async fn reset() -> Result<String, String> {
    // `run` does it, once the answer is sent.
    Ok(String::new())
}

/// Lists the commands.
#[super::command]
async fn help() -> Result<Answer, String> {
    let mut answer = Answer::from(names());
    for command in all() {
        let data = &mut answer.data;
        data.push(command.name.len() as u8);
        data.extend_from_slice(command.name.as_bytes());
        data.push(protocol::SCHEMA_ADDRESS);
        data.extend_from_slice(&(command.schema.addr() as u32).to_le_bytes());
    }
    Ok(answer)
}

fn names() -> String {
    all().iter().map(|command| command.name).collect::<Vec<_>>().join(", ")
}

pub(super) fn request(number: u8, line: String) {
    REQUEST.signal((number, line));
}

pub(super) async fn run(serial: Serial) {
    let mut next = None;
    loop {
        let (number, line) = match next.take() {
            Some(request) => request,
            None => REQUEST.wait_async().await,
        };
        let is_reset = line.trim() == RESET;
        {
            // The host gives another one once it has the answer, or no longer
            // waits for it.
            let mut answer = pin!(async {
                let result = execute(line).await;
                send(&serial, number, result).await;
            });
            let mut other = pin!(REQUEST.wait_async());
            next = poll_fn(|cx| match answer.as_mut().poll(cx) {
                Poll::Ready(()) => Poll::Ready(None),
                Poll::Pending => other.as_mut().poll(cx).map(Some),
            })
            .await;
        }
        if is_reset && next.is_none() {
            sleep(RESET_DELAY).await;
            platform::reset();
        }
    }
}

async fn execute(line: String) -> Result<Answer, String> {
    let Some(name) = line.split_whitespace().next() else { return Ok(String::new().into()) };
    let find = || all().into_iter().find(|c| c.name == name);
    match when_set_up(&ADDED, find).await {
        Some(command) => (command.run)(line).await,
        None => Err(format!("`{line}` is none of: {}", names())),
    }
}

/// What `find` returns, for which it is called again after `changed` while the
/// program may still start.
pub(super) async fn when_set_up<T>(changed: &Signal<()>, find: impl Fn() -> Option<T>) -> Option<T> {
    loop {
        let found = find();
        let left = PATIENCE.saturating_sub(Instant::now().since_boot());
        if found.is_some() || left.is_zero() {
            return found;
        }
        // Looks once more after the time is up.
        let _ = timeout(left, changed.wait_async()).await;
    }
}

async fn send(serial: &Serial, number: u8, answer: Result<Answer, String>) {
    let (kind, Answer { text, data }) = match answer {
        Ok(answer) => (protocol::ANSWER_OK, answer),
        Err(text) => (protocol::ANSWER_ERROR, text.into()),
    };
    let mut sent = 0;
    let parts = data.chunks(protocol::MAX_ANSWER_PART).map(|part| (protocol::ANSWER_DATA, part));
    let (texts, last) = text.as_bytes().split_at(text.len() - text.len().min(protocol::MAX_ANSWER_END));
    let texts = texts.chunks(protocol::MAX_ANSWER_PART).map(|part| (protocol::ANSWER_PART, part));
    for (kind, part) in parts.chain(texts) {
        let mut frame = Frame::new(protocol::COMMAND);
        frame.push(&[number, kind]);
        frame.push(part);
        send_frame(serial, frame.finish()).await;
        sent += part.len() as u32;
    }
    let mut frame = Frame::new(protocol::COMMAND);
    frame.push(&[number, kind]);
    frame.push(&sent.to_le_bytes());
    frame.push(last);
    send_frame(serial, frame.finish()).await;
}

/// Without keeping the drivers' thread while there is no room.
async fn send_frame(serial: &Serial, frame: &[u8]) {
    for _ in 0..SEND_TRIES {
        match serial.try_write(frame) {
            Some(true) => return,
            Some(false) => sleep(SEND_INTERVAL).await,
            None => {
                serial.write(frame);
                return;
            }
        }
    }
}
