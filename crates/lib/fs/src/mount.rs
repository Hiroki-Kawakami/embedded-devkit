/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::executor::block_on;
use devkit::sync::Mutex;

use crate::path::{below, normalize};
use crate::{Error, FileSystem, Result};

struct Mounted {
    path: String,
    filesystem: Box<dyn FileSystem>,
}

static MOUNTS: Mutex<Vec<Arc<Mounted>>> = Mutex::new(Vec::new());

/// Shows what `filesystem` has below `path`, an absolute path that need not
/// exist, until `Mount::unmount`. `InUse` if something is mounted at `path`.
pub fn mount(path: &str, filesystem: impl FileSystem) -> Result<Mount> {
    let mounted = Arc::new(Mounted { path: normalize(path)?, filesystem: Box::new(filesystem) });
    let mut mounts = MOUNTS.lock();
    if mounts.iter().any(|other| other.path == mounted.path) {
        return Err(Error::InUse);
    }
    mounts.push(mounted.clone());
    Ok(Mount(mounted))
}

/// What is mounted, in the order that it was.
pub fn mounts() -> Vec<Mount> {
    MOUNTS.lock().iter().cloned().map(Mount).collect()
}

/// A mounted file system. Clones are of the same one, and dropping them does
/// not unmount it.
#[derive(Clone)]
pub struct Mount(Arc<Mounted>);

impl Mount {
    pub fn path(&self) -> String {
        format!("/{}", self.0.path)
    }

    /// Saves what changed and takes the file system away from its path, also if
    /// saving fails. What is open on it stays, but its calls return `Removed`.
    /// Returns once the device is free. `Removed` if it is unmounted already,
    /// or if the medium was removed before all was saved.
    pub fn unmount(&self) -> Result<()> {
        block_on(self.unmount_async())
    }

    pub async fn unmount_async(&self) -> Result<()> {
        {
            let mut mounts = MOUNTS.lock();
            let index = mounts.iter().position(|other| Arc::ptr_eq(other, &self.0)).ok_or(Error::Removed)?;
            mounts.remove(index);
        }
        self.0.filesystem.unmount().await
    }
}

/// What `path` is on, and its path there.
pub(crate) struct Resolved {
    mounted: Arc<Mounted>,
    path: String,
    start: usize,
}

impl Resolved {
    pub fn new(path: &str) -> Result<Self> {
        let path = normalize(path)?;
        let mounts = MOUNTS.lock();
        let deepest = mounts
            .iter()
            .filter_map(|mounted| Some((mounted, below(&path, &mounted.path)?.len())))
            .min_by_key(|(_, rest)| *rest);
        let (mounted, rest) = deepest.ok_or(Error::NotFound)?;
        let (mounted, start) = (mounted.clone(), path.len() - rest);
        Ok(Self { mounted, path, start })
    }

    pub fn filesystem(&self) -> &dyn FileSystem {
        &*self.mounted.filesystem
    }

    pub fn path(&self) -> &str {
        &self.path[self.start..]
    }

    pub fn is_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.mounted, &other.mounted)
    }
}
