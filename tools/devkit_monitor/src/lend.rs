/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Keeps others from the port while another tool writes to the flash.
 */

use std::io::{Write, stdin, stdout};
use std::process::ExitCode;

use devkit_console::wire::{Lock, Request};

use crate::Options;
use crate::port::Port;

pub fn run(options: &Options) -> Result<ExitCode, String> {
    let say = |text: &str| writeln!(stdout(), "{text}").map_err(|e| e.to_string());
    let Some(port) = Port::choose(&options.wanted)? else {
        say("none")?;
        return Ok(ExitCode::SUCCESS);
    };
    let mut client = port.connect(true)?;
    client.lock(Lock::Flash { close: !options.shared }, false)?;
    say(&format!("ready {}", port.path))?;
    // To a line or the end, which also comes if the other tool is killed.
    let _ = stdin().read_line(&mut String::new());
    client.send(&Request::Unlock).map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}
