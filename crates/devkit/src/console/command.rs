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

use super::call::{Bytes, Running, damaged};
use super::protocol::{self, Frame};
use crate::device::serial::Serial;
use crate::executor::{sleep, timeout};
use crate::heap::Caps;
use crate::sync::{Mutex, Signal};
use crate::time::{Duration, Instant};

/// How long after the start the program may still add a command that the host
/// gives.
const PATIENCE: Duration = Duration::from_secs(5);
const SEND_INTERVAL: Duration = Duration::from_millis(1);
const SEND_TRIES: usize = 1000;

/// What a command with `data` returns. The text is for a person to read. The
/// data, in any memory, is of the type that the command names.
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
    run: fn(Bytes) -> Running,
}

// Nothing is ever read through the pointer.
unsafe impl Send for Command {}
unsafe impl Sync for Command {}

impl Command {
    #[doc(hidden)]
    pub const fn new(name: &'static str, schema: *const (), run: fn(Bytes) -> Running) -> Self {
        Self { name, schema, run }
    }
}

static COMMANDS: Mutex<Vec<&'static [Command]>> = Mutex::new(Vec::new());
static ADDED: Signal<()> = Signal::new();
/// With the port that it came from, which the answer goes to.
static REQUEST: Signal<(u8, Bytes, Serial)> = Signal::new();

const BUILT_IN: &[Command] = super::commands![help];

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

/// Tells what the commands do.
#[super::command(data = "application/vnd.devkit.commands")]
async fn help() -> Result<Answer, String> {
    let commands = all();
    let mut answer = Answer::from(names(&commands));
    for command in commands {
        let data = &mut answer.data;
        data.push(command.name.len() as u8);
        data.extend_from_slice(command.name.as_bytes());
        data.push(protocol::SCHEMA_ADDRESS);
        data.extend_from_slice(&(command.schema.addr() as u32).to_le_bytes());
    }
    Ok(answer)
}

fn names(commands: &[&Command]) -> String {
    commands.iter().map(|command| command.name).collect::<Vec<_>>().join(", ")
}

pub(super) fn request(number: u8, call: Bytes, serial: Serial) {
    REQUEST.signal((number, call, serial));
}

pub(super) async fn run() {
    let mut next = None;
    loop {
        let (number, call, serial) = match next.take() {
            Some(request) => request,
            None => REQUEST.wait_async().await,
        };
        // The host gives another one once it has the answer, or no longer waits
        // for it.
        let mut answer = pin!(async {
            let result = execute(call).await;
            send(&serial, number, result).await;
        });
        let mut other = pin!(REQUEST.wait_async());
        next = poll_fn(|cx| match answer.as_mut().poll(cx) {
            Poll::Ready(()) => Poll::Ready(None),
            Poll::Pending => other.as_mut().poll(cx).map(Some),
        })
        .await;
    }
}

async fn execute(mut call: Bytes) -> Result<Answer, String> {
    let (&len, rest) = call.split_first().ok_or_else(damaged)?;
    let name = rest.get(..usize::from(len)).and_then(|name| str::from_utf8(name).ok()).ok_or_else(damaged)?;
    let command = find(name).await?;
    call.drain(..1 + usize::from(len));
    (command.run)(call).await
}

/// Waits for one that the program may still add.
async fn find(name: &str) -> Result<&'static Command, String> {
    loop {
        let left = PATIENCE.saturating_sub(Instant::now().since_boot());
        let all = all();
        if let Some(command) = all.iter().find(|c| c.name == name) {
            return Ok(command);
        }
        if left.is_zero() {
            return Err(format!("`{name}` is none of: {}", names(&all)));
        }
        // Looks once more after the time is up.
        let _ = timeout(left, ADDED.wait_async()).await;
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
