/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The board in the simulator, over the socket for its screen.
 */

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;

pub use protocol::{Access, Event, Lies, Request};

#[path = "../../devkit_simulator/src/view/protocol.rs"]
mod protocol;

pub struct Simulator(UnixStream);

impl Simulator {
    pub fn connect(socket: &Path) -> Result<Self, String> {
        UnixStream::connect(socket).map(Self).map_err(|e| format!("{}: {e}", socket.display()))
    }

    /// Has `send` get everything, until it returns false. Only once.
    pub fn start(&self, send: impl Fn(Event) -> bool + Send + 'static) {
        let Ok(stream) = self.0.try_clone() else { return };
        thread::spawn(move || {
            let lines = BufReader::new(stream).lines().map_while(Result::ok);
            lines.filter_map(|line| line.parse().ok()).all(send)
        });
    }

    pub fn send(&self, request: Request) {
        // Fails if the simulator is gone, which the connection to its console
        // tells.
        let _ = writeln!(&self.0, "{request}");
    }
}
