/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Prints what the program sends, until it ends.
 */

use std::io::{IsTerminal, Stdout, stdout};
use std::process::ExitCode;

use devkit_console::client::Client;
use devkit_console::printer::Printer;
use devkit_console::wire::{Event, Request};

use crate::Options;
use crate::elf::ElfFile;

pub struct Lines {
    elf: ElfFile,
    printer: Printer<Stdout>,
}

impl Lines {
    pub fn new(options: &Options) -> Self {
        let mut elf = options.elf();
        let printer = Printer::new(stdout(), elf.decoder(), stdout().is_terminal());
        Self { elf, printer }
    }

    pub fn event(&mut self, event: &Event) -> Result<(), String> {
        self.elf.update(self.printer.decoder(), event);
        self.printer.event(event).map_err(|e| e.to_string())
    }

    pub fn notice(&mut self, text: &str) -> Result<(), String> {
        self.printer.notice(text).map_err(|e| e.to_string())
    }
}

/// Has the client get everything from now on, and starts the program if it is
/// to, or waits until whoever started this did. False if it did not start.
pub fn subscribe(client: &mut Client, options: &Options) -> Result<bool, String> {
    client.subscribe()?;
    if options.start {
        client.send(&Request::Start).map_err(|e| e.to_string())?;
    }
    options.tell_ready();
    Ok(options.wait_started())
}

pub fn run(options: &Options) -> Result<ExitCode, String> {
    let mut client = options.connect()?;
    let mut lines = Lines::new(options);
    if !subscribe(&mut client, options)? {
        return Ok(ExitCode::FAILURE);
    }
    loop {
        let event = client.next().map_err(|_| "the connection is closed")?;
        lines.event(&event)?;
        if let Event::Ended { status, .. } = event {
            return Ok(status.into());
        }
    }
}
