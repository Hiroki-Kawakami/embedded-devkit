/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands, from a file or the command line.
 */

use std::process::ExitCode;

use devkit_console::client::Client;
use devkit_console::wire::{Event, Lock};

use crate::Options;
use crate::plain::{Lines, subscribe};

const CLOSED: &str = "the connection is closed";

/// Ends at an error, or at `quit`.
pub fn run_file(options: &Options, file: &str) -> Result<ExitCode, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let mut client = options.connect()?;
    let mut lines = Lines::new(options);
    // Asked for before whoever started this goes on, to be the next.
    let lock = if options.wait {
        Some(client.start_lock(Lock::Script).map_err(|e| e.to_string())?)
    } else {
        client.lock(Lock::Script, false)?;
        None
    };
    if !subscribe(&mut client, options)? {
        return Ok(ExitCode::FAILURE);
    }
    if let Some(id) = lock {
        answer(&mut client, &mut lines, id)?;
    }
    for (number, line) in text.lines().enumerate() {
        let result = command(&mut client, &mut lines, line);
        if line.trim() == "quit" {
            return Ok(ExitCode::SUCCESS);
        }
        let text = result.map_err(|error| format!("{file}: line {}: {error}", number + 1))?;
        if !text.is_empty() {
            lines.notice(&text)?;
        }
    }
    // The program may be over by now, which is an error.
    command(&mut client, &mut lines, "").map_err(|error| format!("{file}: at its end: {error}"))?;
    Ok(ExitCode::SUCCESS)
}

fn command(client: &mut Client, lines: &mut Lines, line: &str) -> Result<String, String> {
    let id = client.start_command(line).map_err(|_| CLOSED)?;
    answer(client, lines, id)
}

/// Prints what comes before it.
fn answer(client: &mut Client, lines: &mut Lines, wanted: u32) -> Result<String, String> {
    loop {
        match client.next().map_err(|_| CLOSED)? {
            Event::Answer { id, result } if id == wanted => return result,
            event => lines.event(&event)?,
        }
    }
}

/// Prints only the answers.
pub fn run_lines(options: &Options, lines: &[String]) -> Result<ExitCode, String> {
    let mut client = options.connect()?;
    if lines.len() > 1 {
        client.lock(Lock::Script, false)?;
    }
    for line in lines {
        let result = client.command(line);
        if line.trim() == "quit" {
            break;
        }
        let text = result?;
        if !text.is_empty() {
            println!("{text}");
        }
    }
    Ok(ExitCode::SUCCESS)
}
