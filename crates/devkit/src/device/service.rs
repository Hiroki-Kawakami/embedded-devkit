/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use crate::executor::{JoinHandle, Spawner};
use crate::sync::OnceLock;
use crate::thread::{self, SpawnError};

static SPAWNER: OnceLock<Spawner> = OnceLock::new();

/// Starts the thread that runs the drivers, and the callbacks of
/// subscriptions. Called once, before devices are registered.
pub fn start() -> Result<(), SpawnError> {
    let spawner =
        thread::Builder::new().name("device").config(devkit_config::device::THREAD).spawn_local_executor(|_| {})?;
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
