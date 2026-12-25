/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The console's command that waits until the UI is idle.
 */

use alloc::string::{String, ToString};
use alloc::sync::{Arc, Weak};

use devkit::executor::sleep;
use devkit::time::{Duration, Instant};

use crate::app::{Probe, Shared};

const TIMEOUT: Duration = Duration::from_secs(5);
const INTERVAL: Duration = Duration::from_millis(50);
/// It is idle for a moment between an event and what comes of it.
const TIMES: usize = 3;

pub(crate) fn add_command(shared: &Arc<Shared>) {
    let shared = Arc::downgrade(shared);
    devkit::console::command("settle", "[MS]", move |line| settle(shared.clone(), line));
}

async fn settle(shared: Weak<Shared>, line: String) -> Result<String, String> {
    let timeout = match line.split_whitespace().nth(1) {
        Some(ms) => Duration::from_millis(ms.parse().map_err(|_| "settle takes a time in milliseconds")?),
        None => TIMEOUT,
    };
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
