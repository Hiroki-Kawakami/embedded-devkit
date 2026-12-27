/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A process that uses a hub.
 */

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::call::Call;
use crate::wire::{Answer, Event, Lock, Request};

/// A hub that ends does not answer any more.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Client {
    reader: BufReader<UnixStream>,
    sender: Sender,
    description: String,
    next_id: u32,
    /// What came before an answer that was waited for.
    events: VecDeque<Event>,
}

/// The half that sends, for another thread.
pub struct Sender(UnixStream);

impl Sender {
    pub fn send(&self, request: &Request) -> io::Result<()> {
        request.write(&mut &self.0)
    }
}

impl Client {
    /// `InvalidData` if the hub is of another version.
    pub fn connect(path: &Path) -> io::Result<Self> {
        let stream = UnixStream::connect(path)?;
        stream.set_read_timeout(Some(HELLO_TIMEOUT))?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let Event::Hello(description) = Event::read(&mut reader)? else {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "it is no console"));
        };
        stream.set_read_timeout(None)?;
        Ok(Self { reader, sender: Sender(stream), description, next_id: 1, events: VecDeque::new() })
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn sender(&self) -> io::Result<Sender> {
        Ok(Sender(self.sender.0.try_clone()?))
    }

    pub fn send(&self, request: &Request) -> io::Result<()> {
        self.sender.send(request)
    }

    /// Ends the connection, also for each `sender`.
    pub fn close(&self) {
        // Fails if the hub is gone.
        let _ = self.sender.0.shutdown(Shutdown::Both);
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> io::Result<Event> {
        match self.events.pop_front() {
            Some(event) => Ok(event),
            None => Event::read(&mut self.reader),
        }
    }

    /// `None` if nothing comes in this time, or before a signal.
    pub fn next_timeout(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        if let Some(event) = self.events.pop_front() {
            return Ok(Some(event));
        }
        self.read_timeout(timeout)
    }

    fn read_timeout(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        if self.reader.buffer().is_empty() {
            // Zero would be to wait for ever.
            self.reader.get_ref().set_read_timeout(Some(timeout.max(Duration::from_micros(1))))?;
            // Takes nothing, so that no event is cut in two.
            let filled = self.reader.fill_buf().map(|_| ());
            self.reader.get_ref().set_read_timeout(None)?;
            use io::ErrorKind::{Interrupted, TimedOut, WouldBlock};
            match filled {
                Err(e) if matches!(e.kind(), WouldBlock | TimedOut | Interrupted) => return Ok(None),
                filled => filled?,
            }
        }
        Event::read(&mut self.reader).map(Some)
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// Gets everything from now on, for `next`.
    pub fn subscribe(&mut self) -> Result<(), String> {
        let id = self.start_subscribe().map_err(|e| e.to_string())?;
        self.answer(id).map(|_| ())
    }

    /// Returns the id of the answer, which comes with the other events.
    pub fn start_subscribe(&mut self) -> io::Result<u32> {
        let id = self.id();
        self.send(&Request::Subscribe { id })?;
        Ok(id)
    }

    /// As `start_subscribe`.
    pub fn start_command(&mut self, call: Call) -> io::Result<u32> {
        let id = self.id();
        self.send(&Request::Command { id, call })?;
        Ok(id)
    }

    /// As `start_subscribe`. With `wait`, the answer comes once nobody else has
    /// a lock, instead of an error.
    pub fn start_lock(&mut self, lock: Lock, wait: bool) -> io::Result<u32> {
        let id = self.id();
        self.send(&Request::Lock { id, lock, wait })?;
        Ok(id)
    }

    /// Waits for the answer, and keeps the events before it for `next`.
    pub fn command(&mut self, call: Call) -> Result<Answer, String> {
        let id = self.start_command(call).map_err(|e| e.to_string())?;
        self.answer(id)
    }

    /// As `start_lock`, but waits for the answer.
    pub fn lock(&mut self, lock: Lock, wait: bool) -> Result<(), String> {
        let id = self.start_lock(lock, wait).map_err(|e| e.to_string())?;
        self.answer(id).map(|_| ())
    }

    fn answer(&mut self, wanted: u32) -> Result<Answer, String> {
        loop {
            match Event::read(&mut self.reader).map_err(|_| "the connection is closed")? {
                Event::Answer { id, result } if id == wanted => return result,
                event => self.events.push_back(event),
            }
        }
    }

    /// The answer `wanted`, or `None` if it does not come in this time. Keeps
    /// the events before it for `next`.
    pub fn answer_timeout(&mut self, wanted: u32, timeout: Duration) -> io::Result<Option<Result<Answer, String>>> {
        let end = Instant::now() + timeout;
        loop {
            match self.read_timeout(end.saturating_duration_since(Instant::now()))? {
                Some(Event::Answer { id, result }) if id == wanted => return Ok(Some(result)),
                Some(event) => self.events.push_back(event),
                None => return Ok(None),
            }
            if Instant::now() >= end {
                return Ok(None);
            }
        }
    }
}
