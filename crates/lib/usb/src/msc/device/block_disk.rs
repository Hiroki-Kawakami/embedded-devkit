/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;

use devkit::device::block::{BlockDevice, MediaInfo, Session};
use devkit::device::{Error, Result};
use devkit::sync::Mutex;
use devkit::{IoSlice, IoSliceMut};

use super::Disk;

/// The medium of a block device. The host has it open while it uses it. As long
/// as another has it open, there is no medium for the host.
pub struct BlockDisk {
    device: BlockDevice,
    session: Mutex<Option<Arc<Session>>>,
}

impl BlockDisk {
    pub fn new(device: BlockDevice) -> Self {
        Self { device, session: Mutex::new(None) }
    }

    fn session(&self) -> Result<Arc<Session>> {
        self.session.lock().clone().ok_or(Error::Removed)
    }
}

impl Disk for BlockDisk {
    fn media(&self) -> Option<MediaInfo> {
        let mut session = self.session.lock();
        if let Some(open) = &*session {
            if !open.is_removed() {
                return Some(*open.info());
            }
            // The next one is another medium.
            *session = None;
            return None;
        }
        let open = self.device.open().ok()?;
        Some(*session.insert(Arc::new(open)).info())
    }

    async fn read(&self, lba: u64, out: IoSliceMut<'_>) -> Result<()> {
        self.session()?.read(lba, out).await
    }

    async fn write(&self, lba: u64, data: IoSlice<'_>) -> Result<()> {
        self.session()?.write(lba, data).await
    }

    fn released(&self) {
        *self.session.lock() = None;
    }
}
