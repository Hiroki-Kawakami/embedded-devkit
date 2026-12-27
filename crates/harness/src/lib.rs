/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands of the console for scripts that try a program out on a board.
 */

#![cfg_attr(target_os = "none", no_std)]

extern crate alloc;

mod capture;
mod touch;

use alloc::string::String;

use devkit::executor::sleep;
use devkit::time::Duration;
use devkit::{console, device, platform};

/// How long after the start the program may still set a device up.
const PATIENCE: Duration = Duration::from_secs(5);
/// Long enough for the answer to go out after all that is in the buffers, and
/// less than the host waits before it looks for the new program.
const RESET_DELAY: Duration = Duration::from_millis(200);

/// Adds the commands to the console.
pub fn start() {
    console::register(console::commands![
        touch::tap,
        touch::down,
        touch::r#move,
        touch::up,
        capture::capture,
        reset,
    ]);
}

/// Starts the program again.
#[console::command]
async fn reset() -> Result<String, String> {
    device::spawn(async {
        sleep(RESET_DELAY).await;
        platform::reset();
    });
    Ok(String::new())
}

#[cfg(test)]
mod tests {
    use std::sync::Once;

    use super::*;

    /// The tests share the devices.
    pub fn start_devices() {
        static START: Once = Once::new();
        START.call_once(|| device::start(device::Config::default()).unwrap());
    }
}
