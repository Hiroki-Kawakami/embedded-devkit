/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands that the host gives, one after another.
 */

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::pin::{Pin, pin};
use core::task::Poll;

use super::protocol::{self, Frame};
use super::touch;
use crate::device::serial::Serial;
use crate::executor::{sleep, timeout};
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

pub(super) type Answer = Result<String, String>;
type Running = Pin<Box<dyn Future<Output = Answer> + Send>>;

struct Command {
    name: &'static str,
    usage: &'static str,
    run: Arc<dyn Fn(String) -> Running + Send + Sync>,
}

static COMMANDS: Mutex<Vec<Command>> = Mutex::new(Vec::new());
static ADDED: Signal<()> = Signal::new();
static REQUEST: Signal<(u8, String)> = Signal::new();

const RESET: &str = "reset";
const USAGE: &str = "tap X Y [ID], down X Y [ID], move X Y [ID], up [ID], reset, help";

/// Makes `run` the command `name`, instead of one of that name if there is one.
/// It gets the whole line, with `name`, and returns what to answer. It runs on
/// the thread of the drivers, so it must not block, and is dropped if the host
/// gives another command before it returns. `usage` tells its arguments, for a
/// person to read.
pub fn command<R: Future<Output = Result<String, String>> + Send + 'static>(
    name: &'static str,
    usage: &'static str,
    run: impl Fn(String) -> R + Send + Sync + 'static,
) {
    let command = Command { name, usage, run: Arc::new(move |line| Box::pin(run(line))) };
    let mut commands = COMMANDS.lock();
    let old = match commands.iter().position(|c| c.name == name) {
        Some(at) => Some(core::mem::replace(&mut commands[at], command)),
        None => {
            commands.push(command);
            None
        }
    };
    drop(commands);
    drop(old);
    ADDED.signal(());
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
                let result = if is_reset { Ok(String::new()) } else { execute(line).await };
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

async fn execute(line: String) -> Answer {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some((&name, args)) = words.split_first() else { return Ok(String::new()) };
    if let Some(answer) = touch::execute(name, args).await {
        return answer;
    }
    if name == "help" {
        return Ok(usage());
    }
    let find = || COMMANDS.lock().iter().find(|c| c.name == name).map(|c| c.run.clone());
    match when_set_up(&ADDED, find).await {
        Some(run) => run(line).await,
        None => Err(format!("`{line}` is none of: {}", usage())),
    }
}

fn usage() -> String {
    let mut usage = USAGE.to_string();
    for command in COMMANDS.lock().iter() {
        usage.push_str(", ");
        usage.push_str(command.name);
        if !command.usage.is_empty() {
            usage.push(' ');
            usage.push_str(command.usage);
        }
    }
    usage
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

async fn send(serial: &Serial, number: u8, answer: Answer) {
    let (kind, text) = match answer {
        Ok(text) => (protocol::ANSWER_OK, text),
        Err(text) => (protocol::ANSWER_ERROR, text),
    };
    let mut left = text.as_bytes();
    loop {
        let mut frame = Frame::new(protocol::COMMAND);
        let is_last = left.len() <= frame.room() - 2;
        frame.push(&[number, if is_last { kind } else { protocol::ANSWER_PART }]);
        let taken = frame.push(left);
        left = &left[taken..];
        send_frame(serial, frame.finish()).await;
        if is_last {
            return;
        }
    }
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
