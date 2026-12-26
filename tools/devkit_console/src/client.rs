/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A process that uses a hub.
 */

use std::collections::VecDeque;
use std::io::{self, BufReader};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use crate::wire::{Event, Lock, Request};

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

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> io::Result<Event> {
        match self.events.pop_front() {
            Some(event) => Ok(event),
            None => Event::read(&mut self.reader),
        }
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// Gets everything from now on, for `next`.
    pub fn subscribe(&mut self) -> Result<(), String> {
        let id = self.id();
        self.send(&Request::Subscribe { id }).map_err(|e| e.to_string())?;
        self.answer(id).map(|_| ())
    }

    /// Returns the id of the answer, which comes with the other events.
    pub fn start_command(&mut self, line: &str) -> io::Result<u32> {
        let id = self.id();
        self.send(&Request::Command { id, line: line.into() })?;
        Ok(id)
    }

    /// As `start_command`. The answer comes once nobody else has a lock.
    pub fn start_lock(&mut self, lock: Lock) -> io::Result<u32> {
        let id = self.id();
        self.send(&Request::Lock { id, lock, wait: true })?;
        Ok(id)
    }

    /// Waits for the answer, and keeps the events before it for `next`.
    pub fn command(&mut self, line: &str) -> Result<String, String> {
        let id = self.start_command(line).map_err(|e| e.to_string())?;
        self.answer(id)
    }

    /// With `wait`, once nobody else has a lock, instead of an error.
    pub fn lock(&mut self, lock: Lock, wait: bool) -> Result<(), String> {
        let id = self.id();
        self.send(&Request::Lock { id, lock, wait }).map_err(|e| e.to_string())?;
        self.answer(id).map(|_| ())
    }

    fn answer(&mut self, wanted: u32) -> Result<String, String> {
        loop {
            match Event::read(&mut self.reader).map_err(|_| "the connection is closed")? {
                Event::Answer { id, result } if id == wanted => return result,
                event => self.events.push_back(event),
            }
        }
    }
}
