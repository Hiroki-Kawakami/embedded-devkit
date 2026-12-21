/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use crate::executor::{JoinHandle, Spawner};
use crate::sync::OnceLock;
use crate::thread::{self, SpawnError};

static SPAWNER: OnceLock<Spawner> = OnceLock::new();

/// Of the thread that runs the drivers, and the callbacks of subscriptions.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub priority: u32,
    pub stack_size: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self { priority: 5, stack_size: devkit_config::device::STACK_SIZE as usize }
    }
}

/// Starts the thread that runs the drivers. Boards call it once, before they
/// register devices.
pub fn start(config: Config) -> Result<(), SpawnError> {
    let spawner = thread::Builder::new()
        .name("device")
        .priority(config.priority)
        .stack_size(config.stack_size)
        .spawn_local_executor(|_| {})?;
    assert!(SPAWNER.set(spawner).is_ok(), "the device thread was started twice");
    Ok(())
}

/// Runs `future` on the thread of the drivers. Panics before `start`.
pub fn spawn(future: impl Future<Output = ()> + Send + 'static) {
    drop(spawn_task(future));
}

pub(crate) fn spawn_task(future: impl Future<Output = ()> + Send + 'static) -> JoinHandle<()> {
    SPAWNER.get().expect("the device thread is not started").spawn(future)
}
