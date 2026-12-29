/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The thread for what file systems do later.
 */

use core::future::Future;

use devkit::executor::{Spawner, sleep};
use devkit::sync::OnceLock;
use devkit::thread::Builder;
use devkit::time::Duration;

use crate::{Error, Result};

static SPAWNER: OnceLock<Spawner> = OnceLock::new();

/// The first call starts the thread.
pub(crate) fn spawn_after(delay: Duration, future: impl Future<Output = ()> + Send + 'static) -> Result<()> {
    let spawner = SPAWNER.get_or_try_init(|| {
        Builder::new().name("fs").config(devkit_config::fs::THREAD).spawn_local_executor(|_| {}).map_err(|error| {
            devkit::error!("fs: the thread did not start: {error:?}");
            Error::NoMemory
        })
    })?;
    drop(spawner.spawn(async move {
        sleep(delay).await;
        future.await;
    }));
    Ok(())
}
