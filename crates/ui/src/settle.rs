/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The console's command that waits until the UI is idle.
 */

use alloc::string::{String, ToString};
use alloc::sync::{Arc, Weak};

use devkit::console;
use devkit::executor::sleep;
use devkit::sync::Mutex;
use devkit::time::{Duration, Instant};

use crate::app::{Probe, Shared};

const TIMEOUT: u32 = 5000;
const INTERVAL: Duration = Duration::from_millis(50);
/// It is idle for a moment between an event and what comes of it.
const TIMES: usize = 3;

/// The last one that was made.
static UI: Mutex<Weak<Shared>> = Mutex::new(Weak::new());

pub(crate) fn add_command(shared: &Arc<Shared>) {
    let old = core::mem::replace(&mut *UI.lock(), Arc::downgrade(shared));
    drop(old);
    console::register(console::commands![settle]);
}

/// Waits until nothing moves on the screen, for up to MS milliseconds, or 5
/// seconds.
#[console::command]
async fn settle(ms: Option<u32>) -> Result<String, String> {
    let timeout = Duration::from_millis(ms.unwrap_or(TIMEOUT).into());
    let shared = UI.lock().clone();
    let start = Instant::now();
    let mut idle = 0;
    while idle < TIMES {
        if start.elapsed() > timeout {
            return Ok("the UI is still busy".to_string());
        }
        sleep(INTERVAL).await;
        let probe = Probe { shared: shared.upgrade().ok_or("the UI is gone")? };
        idle = if probe.idle() { idle + 1 } else { 0 };
    }
    Ok(String::new())
}
