/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Counts in the log, answers each line of the standard input, and has commands
 * for the count: `count [N]`, which may set it, and `reach N`, which waits for
 * it.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit::executor::{block_on, join, sleep};
use devkit::sync::Signal;
use devkit::time::Duration;
use devkit::{console, info, println};

devkit::entry!(main);

static COUNT: AtomicU32 = AtomicU32::new(0);
static COUNTED: Signal<()> = Signal::new();

fn number(line: &str) -> Result<Option<u32>, String> {
    let argument = line.split_whitespace().nth(1);
    argument.map(|text| text.parse().map_err(|_| format!("`{text}` is not a number"))).transpose()
}

async fn count(line: String) -> Result<String, String> {
    if let Some(value) = number(&line)? {
        COUNT.store(value, Ordering::Relaxed);
    }
    Ok(format!("{}", COUNT.load(Ordering::Relaxed)))
}

async fn reach(line: String) -> Result<String, String> {
    let value = number(&line)?.ok_or("which number?")?;
    while COUNT.load(Ordering::Relaxed) < value {
        COUNTED.wait_async().await;
    }
    Ok(String::new())
}

fn main() -> ! {
    console::command("count", "[N]", count);
    console::command("reach", "N", reach);
    println!("Type a line:");
    let counting = async {
        loop {
            sleep(Duration::from_secs(1)).await;
            info!("count: {}", COUNT.fetch_add(1, Ordering::Relaxed) + 1);
            COUNTED.signal(());
        }
    };
    let answering = async {
        loop {
            let line = console::read_line().await;
            println!("{} characters: {line}", line.chars().count());
        }
    };
    block_on(async { join!(counting, answering).0 })
}
