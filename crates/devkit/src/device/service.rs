/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;

use super::audio;
use crate::executor::{JoinHandle, Spawner};
use crate::platform;
use crate::sync::OnceLock;
use crate::thread::{self, SpawnError};
use crate::time::Duration;

/// A device that hangs must not keep the chip from its reset.
const QUIESCE_TIMEOUT: Duration = Duration::from_millis(500);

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

/// Resets the chip, as `platform::reset`, once the devices are ready for it:
/// audio is silent, so that the reset makes no noise.
pub async fn restart() -> ! {
    audio::quiesce_all(QUIESCE_TIMEOUT).await;
    platform::reset()
}

pub(crate) fn spawn_task(future: impl Future<Output = ()> + Send + 'static) -> JoinHandle<()> {
    SPAWNER.get().expect("the device thread is not started").spawn(future)
}
