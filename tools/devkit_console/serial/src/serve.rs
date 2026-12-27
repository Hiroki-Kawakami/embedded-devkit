/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The process that shares a serial port, until nobody uses it any more.
 */

use std::io::{self, Write};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use devkit_console_protocol::call::{Call, Value};
use devkit_console_protocol::hub::{Hub, Machine, Socket};
use devkit_console_protocol::link::{self, Link};
use devkit_console_protocol::schema::{self, Command};
use devkit_console_protocol::splitter::IDLE;
use devkit_console_protocol::wire::{Answer, Event, Port as PortState};
use serialport::{ClearBuffer, SerialPort};

use crate::port::Port;

/// That of the boards' UARTs. USB devices do not care.
const BAUD_RATE: u32 = 115_200;
const OPEN_INTERVAL: Duration = Duration::from_millis(100);
/// How long a port is tried that is there but does not open.
const OPEN_TIMEOUT: Duration = Duration::from_secs(1);
const READY_TIMEOUT: Duration = Duration::from_secs(10);
const STATUS_INTERVAL: Duration = Duration::from_millis(500);
/// Without any more of the answer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
/// Until the old program is gone after it answered `reset`.
const RESET_DELAY: Duration = Duration::from_millis(300);

/// Those that do not go to the program.
const COMMANDS: [Command; 2] = [
    Command {
        name: "wait",
        arguments: &["ms integer 0 4294967295"],
        data: None,
        about: "Waits on the host for this many milliseconds.",
    },
    Command { name: "quit", arguments: &[], data: None, about: "Ends a script." },
];

struct State {
    link: Link,
    is_open: bool,
    /// Somebody wants to see the program, or sent it something.
    is_wanted: bool,
    /// Why it does not open, although it is there.
    failure: Option<String>,
    /// Another process uses the port.
    is_lent: bool,
    is_quitting: bool,
}

struct Serial {
    port: Port,
    hub: Arc<Hub>,
    state: Mutex<State>,
    changed: Condvar,
    writer: Mutex<Option<Box<dyn SerialPort>>>,
}

fn open(path: &str) -> Result<Box<dyn SerialPort>, String> {
    let error = |e: serialport::Error| format!("{path}: {e}");
    let mut port = serialport::new(path, BAUD_RATE).timeout(IDLE).open().map_err(error)?;
    // Both, or neither, let the chips run that are reset through them.
    port.write_data_terminal_ready(true).map_err(error)?;
    port.write_request_to_send(true).map_err(error)?;
    Ok(port)
}

impl Serial {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    fn write(&self, bytes: &[u8]) -> Result<(), String> {
        match &mut *self.writer.lock().unwrap() {
            Some(writer) => writer.write_all(bytes).map_err(|e| match e.kind() {
                io::ErrorKind::TimedOut => "the program does not read the console".into(),
                _ => e.to_string(),
            }),
            None => Err("the port is gone".into()),
        }
    }

    /// Tells the hub with the lock, which keeps the order.
    fn tell(&self, events: impl FnOnce(&mut Link) -> Vec<Event>) {
        let mut state = self.lock();
        events(&mut state.link).iter().for_each(|event| self.hub.publish(event));
        self.changed.notify_all();
    }

    fn set_open(&self, is_open: bool) {
        let mut state = self.lock();
        if state.is_open && !is_open {
            state.link.idle().iter().for_each(|event| self.hub.publish(event));
        }
        state.is_open = is_open;
        state.link.lost();
        if !state.is_lent {
            self.hub.publish(&Event::Port(if is_open { PortState::Open } else { PortState::Gone }));
        }
        self.changed.notify_all();
    }

    fn run(&self, mut first: Option<Box<dyn SerialPort>>) {
        loop {
            {
                let is_idle = |s: &mut State| (s.is_lent || !s.is_wanted) && !s.is_quitting;
                let state = self.changed.wait_while(self.lock(), is_idle).unwrap();
                if state.is_quitting {
                    return;
                }
            }
            let port = first.take().map(Ok).or_else(|| self.port.find().map(|path| open(&path)));
            let mut port = match port {
                Some(Ok(port)) => port,
                failed => {
                    self.lock().failure = failed.and_then(Result::err);
                    thread::sleep(OPEN_INTERVAL);
                    continue;
                }
            };
            let Ok(writer) = port.try_clone() else { continue };
            *self.writer.lock().unwrap() = Some(writer);
            self.set_open(true);
            let _ = self.write(&link::status_request());
            self.read(&mut *port);
            *self.writer.lock().unwrap() = None;
            drop(port);
            self.set_open(false);
        }
    }

    /// Until the port is gone, or somebody else wants it.
    fn read(&self, port: &mut dyn SerialPort) {
        let mut buffer = [0; 4096];
        loop {
            match port.read(&mut buffer) {
                Ok(0) => return,
                Ok(len) => self.tell(|link| link.received(&buffer[..len])),
                Err(error) if error.kind() == io::ErrorKind::TimedOut => self.tell(Link::idle),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => return,
            }
            let state = self.lock();
            if state.is_lent || state.is_quitting {
                return;
            }
        }
    }

    /// Waits until `find` finds something, or `timeout`.
    fn wait<T>(&self, timeout: Duration, mut find: impl FnMut(&mut State) -> Option<T>) -> Option<T> {
        let end = Instant::now() + timeout;
        let mut state = self.lock();
        loop {
            let found = find(&mut state);
            let left = end.saturating_duration_since(Instant::now());
            if found.is_some() || left.is_zero() || state.is_quitting {
                return found;
            }
            state = self.changed.wait_timeout(state, left).unwrap().0;
        }
    }

    fn wait_ready(&self) -> Result<(), String> {
        let end = Instant::now() + READY_TIMEOUT;
        while self.wait(STATUS_INTERVAL, |state| state.link.is_ready().then_some(())).is_none() {
            if self.lock().is_quitting || Instant::now() >= end {
                return Err("the program does not take commands: does it run, with `console.format` \"packet\"?".into());
            }
            // Fails while the port is gone, which it may be after a reset.
            let _ = self.write(&link::status_request());
        }
        Ok(())
    }

    fn want(&self) {
        self.lock().is_wanted = true;
        self.changed.notify_all();
    }

    fn ask(&self, call: &Call) -> Result<Answer, String> {
        self.want();
        self.wait_ready()?;
        let bytes = self.lock().link.request(call);
        self.write(&bytes)?;
        let mut len = 0;
        loop {
            let more = self.wait(ANSWER_TIMEOUT, |state| {
                let answer = state.link.answer();
                let last_len = std::mem::replace(&mut len, state.link.answer_len());
                (answer.is_some() || len != last_len).then_some(answer)
            });
            match more {
                Some(Some(answer)) => return answer,
                Some(None) => {}
                None => return Err(format!("the program did not answer `{call}` in time")),
            }
        }
    }
}

impl Machine for Serial {
    fn open(&self) -> Result<(), String> {
        self.want();
        match self.wait(OPEN_TIMEOUT, |state| (state.is_open || state.is_lent).then_some(())) {
            Some(()) => Ok(()),
            None => self.lock().failure.clone().map_or(Ok(()), Err),
        }
    }

    fn input(&self, bytes: &[u8]) -> Result<(), String> {
        if !self.lock().link.is_ready() {
            return Err("the program does not read the console".into());
        }
        self.write(&link::input(bytes))
    }

    fn execute(&self, call: &Call) -> Result<Answer, String> {
        match (&call.name[..], &call.arguments[..]) {
            ("" | "quit", _) => Ok(Answer::default()),
            ("wait", &[Value::Unsigned(time)]) => {
                self.wait(Duration::from_millis(time), |_| None::<()>);
                Ok(Answer::default())
            }
            ("help", []) => Ok(schema::help(&COMMANDS, &self.ask(call)?)),
            ("help", [Value::Str(name)]) => {
                let answer = schema::help_with(&COMMANDS, name);
                if answer.data.is_empty() {
                    // The client finds it in the ELF file, once it knows what runs.
                    self.want();
                    self.wait_ready()?;
                }
                Ok(answer)
            }
            ("reset", _) => {
                self.ask(call)?;
                self.wait(RESET_DELAY, |_| None::<()>);
                self.lock().link.lost();
                self.wait_ready().map(|()| Answer::default())
            }
            _ => self.ask(call),
        }
    }

    fn begin_flash(&self, close: bool) -> Result<(), String> {
        self.lock().is_lent = close;
        let is_used = |state: &mut State| close && state.is_open && !state.is_quitting;
        let mut state = self.changed.wait_while(self.lock(), is_used).unwrap();
        state.link.lost();
        // After all that came through the port until it was closed.
        self.hub.publish(&Event::Port(PortState::Flashing));
        Ok(())
    }

    fn end_flash(&self) {
        let mut state = self.lock();
        let was_closed = std::mem::take(&mut state.is_lent);
        // Another program may run.
        state.link.lost();
        if !was_closed {
            let is_open = state.is_open;
            self.hub.publish(&Event::Port(if is_open { PortState::Open } else { PortState::Gone }));
        }
        self.changed.notify_all();
        drop(state);
        if !was_closed {
            let _ = self.write(&link::status_request());
        }
    }

    fn quit(&self) {
        self.lock().is_quitting = true;
        self.changed.notify_all();
    }
}

/// Says what became of it on stdout first. With `is_idle`, the port is only
/// opened once somebody wants it.
pub fn serve(path: &str, is_idle: bool) {
    let port = Port::at(path);
    let started = port.socket().and_then(|socket| Ok((socket, start(port, is_idle)?)));
    match started {
        Ok((path, Some((serial, port, socket)))) => {
            println!("ready {}", path.display());
            serial.run(port);
            serial.hub.end();
            serial.port.remove_note();
            drop(socket);
        }
        Ok((path, None)) => println!("busy {}", path.display()),
        Err(error) => println!("{error}"),
    }
}

type Started = (Arc<Serial>, Option<Box<dyn SerialPort>>, (Socket, std::fs::File));

fn start(port: Port, is_idle: bool) -> Result<Option<Started>, String> {
    let Some(lock) = port.lock()? else { return Ok(None) };
    // It may just come or go.
    let begin = Instant::now();
    let opened = loop {
        match port.find().filter(|_| !is_idle).map(|path| open(&path)) {
            None => break None,
            Some(Ok(opened)) => break Some(opened),
            Some(Err(error)) if begin.elapsed() > OPEN_TIMEOUT => return Err(error),
            Some(Err(_)) => thread::sleep(OPEN_INTERVAL),
        }
    };
    if let Some(opened) = &opened {
        // What came while nobody was there may be cut off.
        let _ = opened.clear(ClearBuffer::Output);
    }
    let hub = Hub::new(&port.path, true);
    let state = State {
        link: Link::default(),
        is_open: false,
        is_wanted: !is_idle,
        failure: None,
        is_lent: false,
        is_quitting: false,
    };
    let serial = Arc::new(Serial {
        port,
        hub: hub.clone(),
        state: Mutex::new(state),
        changed: Condvar::new(),
        writer: Mutex::new(None),
    });
    let socket = Socket::listen(&serial.port.socket()?)?;
    serial.port.note()?;
    let socket = hub.serve(socket, serial.clone())?;
    Ok(Some((serial, opened, (socket, lock))))
}
