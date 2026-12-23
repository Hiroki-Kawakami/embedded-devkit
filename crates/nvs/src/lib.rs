/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Keys and values in a partition of the flash, kept until they are changed.
 */

#![cfg_attr(target_os = "none", no_std)]

extern crate alloc;

mod format;
mod store;
#[cfg(test)]
mod tests;
mod value;

use alloc::string::String;
use alloc::sync::{Arc, Weak};
use alloc::vec::Vec;
use core::marker::PhantomData;

use devkit::hal;
use devkit::hal::flash::SharedFlash;
use devkit::partition::{Kind, Partition};
use devkit::sync::Mutex;

use store::{Change, Store};
pub use value::{Raw, Value};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Flash(hal::Error),
    /// There is no partition of that name, or no flash.
    NoPartition,
    /// It has contents, but not of this format; `Nvs::format` erases it.
    Unformatted,
    /// It was written by another version of the format.
    Version,
    /// Its blocks are not a power of two and a multiple of the flash's erase
    /// size, up to 64 KB, or there are fewer than three.
    BlockSize,
    /// A namespace or key that is empty or longer than 32 bytes.
    InvalidName,
    /// A value that does not fit in a block.
    TooLarge,
    /// The partition is too full for what is committed.
    NoSpace,
    TooManyNamespaces,
    /// The value has another type.
    TypeMismatch,
}

impl From<hal::Error> for Error {
    fn from(e: hal::Error) -> Self {
        Error::Flash(e)
    }
}

pub type Result<T> = core::result::Result<T, Error>;

/// A key of values of type `T`.
pub struct Key<T> {
    name: &'static str,
    _value: PhantomData<fn() -> T>,
}

impl<T> Key<T> {
    /// Panics if `name` is empty or longer than 32 bytes, which in a `const`
    /// fails the build.
    pub const fn new(name: &'static str) -> Self {
        assert!(!name.is_empty() && name.len() <= format::MAX_NAME, "keys are 1 to 32 bytes");
        Self { name, _value: PhantomData }
    }

    pub const fn name(&self) -> &'static str {
        self.name
    }
}

impl<T> Clone for Key<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Key<T> {}

type Opened = ((usize, usize), Weak<Store>);

/// The partitions open, by the address of their flash and their offset.
static OPEN: Mutex<Vec<Opened>> = Mutex::new(Vec::new());

/// A partition of keys and values. Opening it again returns the same one.
#[derive(Clone)]
pub struct Nvs {
    store: Arc<Store>,
}

impl Nvs {
    /// The partition `name` of the flash the program boots from. An erased one
    /// is formatted, with blocks of the flash's erase size.
    pub async fn open(name: &str) -> Result<Nvs> {
        let (flash, partition) = boot_partition(name)?;
        Self::open_in(flash, partition.offset(), partition.size()).await
    }

    /// As `open`, the first partition for NVS, whatever its name.
    pub async fn open_first() -> Result<Nvs> {
        let partition = Partition::all().iter().find(|p| p.kind() == Kind::Nvs).ok_or(Error::NoPartition)?;
        Self::open(partition.name()).await
    }

    /// Erases the partition `name` and formats it with blocks of `block_size`.
    /// Fails if it is open.
    pub async fn format(name: &str, block_size: usize) -> Result<()> {
        let (flash, partition) = boot_partition(name)?;
        Self::format_in(flash, partition.offset(), partition.size(), block_size).await
    }

    /// `size` bytes of `flash` from `offset`, as a partition.
    pub async fn open_in(flash: &'static SharedFlash, offset: usize, size: usize) -> Result<Nvs> {
        let id = (flash as *const SharedFlash as usize, offset);
        let find = |open: &mut Vec<((usize, usize), Weak<Store>)>| {
            open.retain(|(_, store)| store.strong_count() > 0);
            open.iter().find(|(at, _)| *at == id).and_then(|(_, store)| store.upgrade())
        };
        if let Some(store) = find(&mut OPEN.lock()) {
            return Ok(Nvs { store });
        }
        let store = Arc::new(Store::open(flash, offset, size, flash.erase_size()).await?);
        let mut open = OPEN.lock();
        if let Some(store) = find(&mut open) {
            return Ok(Nvs { store });
        }
        open.push((id, Arc::downgrade(&store)));
        Ok(Nvs { store })
    }

    pub async fn format_in(flash: &'static SharedFlash, offset: usize, size: usize, block_size: usize) -> Result<()> {
        let id = (flash as *const SharedFlash as usize, offset);
        if OPEN.lock().iter().any(|(at, store)| *at == id && store.strong_count() > 0) {
            return Err(Error::Flash(hal::Error::InUse));
        }
        Store::format(flash, offset, size, block_size).await.map(drop)
    }

    /// The keys of `name`, with changes of their own until committed. Writes
    /// nothing; a new namespace is stored with its first commit.
    pub fn namespace(&self, name: &str) -> Result<Namespace> {
        check_name(name)?;
        Ok(Namespace { store: self.store.clone(), name: name.into(), changes: Mutex::new(Vec::new()) })
    }
}

fn boot_partition(name: &str) -> Result<(&'static SharedFlash, &'static Partition)> {
    let flash = hal::flash::boot().ok_or(Error::NoPartition)?;
    let partition = Partition::find(name).ok_or(Error::NoPartition)?;
    Ok((flash, partition))
}

fn check_name(name: &str) -> Result<()> {
    if name.is_empty() || name.len() > format::MAX_NAME {
        return Err(Error::InvalidName);
    }
    Ok(())
}

/// The keys of one namespace. `set` and `remove` change them for this handle
/// only, until `commit` stores them all at once. Other handles see them then.
pub struct Namespace {
    store: Arc<Store>,
    name: String,
    changes: Mutex<Vec<Change>>,
}

impl Namespace {
    /// None if it is not set; `TypeMismatch` if it holds another type, or a
    /// value that `T` rejects.
    pub async fn get<T: Value>(&self, key: Key<T>) -> Result<Option<T>> {
        let change = self.changes.lock().iter().find(|c| c.key == key.name).map(|c| c.value.clone());
        let stored = match change {
            Some(value) => value,
            None => self.store.find(&self.name, key.name).await?.map(|f| (f.kind, f.value)),
        };
        let Some((kind, bytes)) = stored else { return Ok(None) };
        if kind != T::Raw::KIND {
            return Err(Error::TypeMismatch);
        }
        let raw = T::Raw::decode(&bytes).ok_or(Error::TypeMismatch)?;
        T::from_raw(raw).map(Some).ok_or(Error::TypeMismatch)
    }

    pub fn set<T: Value>(&self, key: Key<T>, value: &T) {
        let mut bytes = Vec::new();
        value.to_raw().encode(&mut bytes);
        self.change(key.name, Some((T::Raw::KIND, bytes)));
    }

    pub fn remove<T>(&self, key: Key<T>) {
        self.change(key.name, None);
    }

    fn change(&self, key: &str, value: Option<(u8, Vec<u8>)>) {
        let mut changes = self.changes.lock();
        match changes.iter_mut().find(|c| c.key == key) {
            Some(change) => change.value = value,
            None => changes.push(Change { key: key.into(), value }),
        }
    }

    /// Whether there are changes to commit.
    pub fn is_changed(&self) -> bool {
        !self.changes.lock().is_empty()
    }

    /// Stores the changes, all or none. Values that are already stored are not
    /// written again. On failure, they are kept for another try.
    pub async fn commit(&self) -> Result<()> {
        let changes = core::mem::take(&mut *self.changes.lock());
        match self.store.commit(&self.name, &changes).await {
            Ok(()) => Ok(()),
            Err(e) => {
                let mut kept = self.changes.lock();
                let newer = core::mem::replace(&mut *kept, changes);
                for change in newer {
                    self.change_locked(&mut kept, change);
                }
                Err(e)
            }
        }
    }

    fn change_locked(&self, changes: &mut Vec<Change>, change: Change) {
        match changes.iter_mut().find(|c| c.key == change.key) {
            Some(old) => old.value = change.value,
            None => changes.push(change),
        }
    }

    /// Drops the changes not committed yet.
    pub fn revert(&self) {
        self.changes.lock().clear();
    }

    /// The keys that are stored, without the changes not committed yet.
    pub async fn keys(&self) -> Result<Vec<String>> {
        self.store.keys(&self.name).await
    }
}
