/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The state of a volume, and what changes it.
 *
 * Any of the futures may be dropped at any time. What has to be finished then
 * is kept as a `Task`, set in the same poll as the change that needs it, and
 * the next operation goes on with it.
 */

use alloc::sync::Arc;
use alloc::vec::Vec;

use devkit::sync::Mutex;
use devkit::time::{Duration, SystemTime};

use super::cluster::{Geometry, Stream};
use super::directory::{self, Entries, Fields, Item, Raw, create, now};
use super::exfat::{self, Tables};
use super::space::Space;
use super::storage::Storage;
use super::{Format, fat};
use crate::{Error, FileType, Metadata, OpenOptions, ReadBuffer, Result, WriteBuffer, thread};

/// How long what changed may be in memory only.
const SAVE_AFTER: Duration = Duration::from_secs(1);

pub struct Shared {
    pub state: Mutex<State>,
    pub geometry: Geometry,
    pub root: Stream,
}

/// Of a file or directory that is open, or that has changed and is not saved.
/// It is open while something else has the `token`.
struct Record {
    token: Arc<()>,
    is_dir: bool,
    places: Vec<u64>,
    stream: Stream,
    len: u64,
    valid: u64,
    modified: Option<SystemTime>,
    is_changed: bool,
    /// Whether it may have more clusters than `len` takes.
    has_excess: bool,
}

impl Record {
    fn is_open(&self) -> bool {
        Arc::strong_count(&self.token) > 1
    }

    fn metadata(&self) -> Metadata {
        Metadata::new(if self.is_dir { FileType::Directory } else { FileType::File }, self.len, self.modified)
    }
}

enum Task {
    Remove(Vec<u64>),
    /// Once the medium has nothing any more that refers to them.
    Free(Stream),
}

pub struct State {
    pub storage: Storage,
    space: Space,
    tables: Option<Tables>,
    records: Vec<Record>,
    tasks: Vec<Task>,
    is_loaded: bool,
    /// Whether the medium says that the volume is changing.
    is_marked: bool,
    /// Whether it said so before, so that it has to be checked.
    was_marked: bool,
    /// Whether `idle` runs soon.
    is_awaited: bool,
}

impl State {
    pub fn new(storage: Storage) -> Self {
        Self {
            storage,
            space: Space::new(),
            tables: None,
            records: Vec::new(),
            tasks: Vec::new(),
            is_loaded: false,
            is_marked: false,
            was_marked: false,
            is_awaited: false,
        }
    }

    /// Comes before all that reads directories.
    pub async fn begin_read(&mut self, volume: &Shared) -> Result<()> {
        self.storage.session()?;
        if self.tasks.is_empty() { Ok(()) } else { self.settle(volume).await }
    }

    pub fn check_writable(&self, volume: &Shared) -> Result<()> {
        if self.storage.session()?.info().read_only {
            return Err(Error::ReadOnly);
        }
        if volume.geometry.is_writable { Ok(()) } else { Err(Error::Unsupported) }
    }

    /// Comes before all changes.
    async fn begin_write(&mut self, volume: &Arc<Shared>) -> Result<()> {
        self.check_writable(volume)?;
        let geometry = &volume.geometry;
        if !self.is_loaded {
            if geometry.format == Format::ExFat {
                let tables = exfat::tables(&volume.root, geometry, &mut self.storage).await?;
                self.space.bitmap = tables.bitmap.clone();
                self.tables = Some(tables);
            }
            self.space.load(geometry, &mut self.storage).await?;
            self.was_marked = self.mark(geometry, None).await?;
            if self.was_marked {
                devkit::warn!("the volume was not unmounted the last time, and may have errors");
            }
            self.is_loaded = true;
        }
        if !self.is_awaited {
            let later = volume.clone();
            thread::spawn_after(SAVE_AFTER, async move { later.state.lock_async().await.awaited(&later).await })?;
            self.is_awaited = true;
        }
        if !self.is_marked {
            self.mark(geometry, Some(true)).await?;
            self.storage.flush().await?;
            self.is_marked = true;
        }
        self.settle(volume).await
    }

    async fn awaited(&mut self, volume: &Shared) {
        self.is_awaited = false;
        if let Err(error) = self.idle(volume).await {
            devkit::error!("what changed on a volume is not saved: {error}");
        }
    }

    /// Changes whether the medium says that the volume is changing, unless that
    /// is `None`. Returns whether it said so.
    async fn mark(&mut self, geometry: &Geometry, is_changing: Option<bool>) -> Result<bool> {
        match geometry.format {
            Format::Fat12 => Ok(false),
            Format::Fat16 | Format::Fat32 => {
                // The bit is of a volume that is clean.
                let bit = (geometry.mask() >> 1) + 1;
                let flags = geometry.get(&mut self.storage, 1).await?;
                if let Some(is_changing) = is_changing {
                    let flags = if is_changing { flags & !bit } else { flags | bit };
                    geometry.set(&mut self.storage, 1, flags).await?;
                }
                Ok(flags & bit == 0)
            }
            Format::ExFat => {
                let flags = self.storage.page(exfat::FLAGS).await?[0];
                if let Some(is_changing) = is_changing {
                    let flags = if is_changing { flags | exfat::FLAG_DIRTY } else { flags & !exfat::FLAG_DIRTY };
                    self.storage.update(exfat::FLAGS, |bytes: &mut [u8; 1]| *bytes = [flags]).await?;
                }
                Ok(flags & exfat::FLAG_DIRTY != 0)
            }
        }
    }

    /// Finishes what was begun.
    async fn settle(&mut self, volume: &Shared) -> Result<()> {
        let geometry = &volume.geometry;
        for index in 0..self.records.len() {
            let record = &mut self.records[index];
            if record.has_excess {
                let count = geometry.clusters_of(record.len);
                let rest = record.stream.cut(geometry, &mut self.storage, count).await?;
                record.has_excess = false;
                self.tasks.extend(rest.map(Task::Free));
            }
        }
        while !self.tasks.is_empty() {
            if matches!(self.tasks[0], Task::Free(_)) {
                self.save(volume).await?;
            }
            match &mut self.tasks[0] {
                Task::Remove(places) => {
                    let is_exfat = geometry.format == Format::ExFat;
                    while let Some(&place) = if is_exfat { places.first() } else { places.last() } {
                        directory::remove(geometry, &mut self.storage, place).await?;
                        places.remove(if is_exfat { 0 } else { places.len() - 1 });
                    }
                }
                Task::Free(stream) => match self.space.free(geometry, &mut self.storage, stream).await {
                    Err(Error::InvalidData) => devkit::error!("not all clusters of a file were freed"),
                    result => result?,
                },
            }
            self.tasks.remove(0);
        }
        Ok(())
    }

    /// Writes all to the medium: what files have, and then their entries.
    async fn save(&mut self, volume: &Shared) -> Result<()> {
        self.storage.flush().await?;
        for index in 0..self.records.len() {
            self.save_record(volume, index).await?;
        }
        self.storage.flush().await
    }

    async fn save_record(&mut self, volume: &Shared, index: usize) -> Result<()> {
        let record = &self.records[index];
        if !record.is_changed {
            return Ok(());
        }
        let format = volume.geometry.format;
        let fields = Fields {
            first: record.stream.first(),
            len: record.len,
            valid: record.valid,
            is_contiguous: matches!(record.stream, Stream::Contiguous { .. }),
            modified: record.modified,
        };
        let change = |raw: &mut Raw| directory::fill(format, raw, &fields);
        directory::update(&volume.geometry, &mut self.storage, &record.places, change).await?;
        self.records[index].is_changed = false;
        Ok(())
    }

    /// Leaves the medium so that it can be removed.
    pub async fn idle(&mut self, volume: &Shared) -> Result<()> {
        if !self.is_marked {
            return Ok(());
        }
        self.storage.session()?;
        self.settle(volume).await?;
        self.save(volume).await?;
        self.space.save(&volume.geometry, &mut self.storage).await?;
        self.storage.flush().await?;
        if !self.was_marked {
            self.mark(&volume.geometry, Some(false)).await?;
            self.storage.flush().await?;
        }
        self.is_marked = false;
        self.sweep();
        Ok(())
    }

    fn sweep(&mut self) {
        self.records.retain(|record| record.is_open() || record.is_changed || record.has_excess);
    }

    /// That of the item with the primary entry at `place`.
    fn record_at(&self, geometry: &Geometry, place: Option<u64>) -> Option<usize> {
        let place = place?;
        self.records.iter().position(|record| directory::primary(&record.places, geometry.format) == Some(place))
    }

    fn record_of(&self, token: &Arc<()>) -> Result<usize> {
        self.records.iter().position(|record| Arc::ptr_eq(&record.token, token)).ok_or(Error::Removed)
    }

    /// `InvalidInput` if the item with the primary entry `outside` is on the way.
    async fn find(&mut self, volume: &Shared, path: &str, outside: Option<u64>) -> Result<Item> {
        let geometry = &volume.geometry;
        let mut item = Item::root(volume.root.clone());
        for name in path.split('/').filter(|name| !name.is_empty()) {
            if !item.is_dir {
                return Err(Error::NotADirectory);
            }
            let found = directory::find(&item.stream, name, geometry, &mut self.storage).await?;
            (item, _) = found.ok_or(Error::NotFound)?;
            if outside.is_some() && item.primary(geometry.format) == outside {
                return Err(Error::InvalidInput);
            }
        }
        Ok(item)
    }

    /// The directory that `path` is in, and its name there. `path` is not the
    /// root.
    async fn parent<'a>(&mut self, volume: &Shared, path: &'a str, outside: Option<u64>) -> Result<(Item, &'a str)> {
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        let parent = self.find(volume, parent, outside).await?;
        if parent.is_dir { Ok((parent, name)) } else { Err(Error::NotADirectory) }
    }

    pub async fn metadata(&mut self, volume: &Shared, path: &str) -> Result<Metadata> {
        self.begin_read(volume).await?;
        let item = self.find(volume, path, None).await?;
        Ok(self.metadata_of(volume, &item))
    }

    /// As it is now, which the entry may not tell yet.
    pub fn metadata_of(&self, volume: &Shared, item: &Item) -> Metadata {
        let record = self.record_at(&volume.geometry, item.primary(volume.geometry.format));
        record.map_or_else(|| item.metadata(), |index| self.records[index].metadata())
    }

    pub fn metadata_at(&self, token: &Arc<()>) -> Result<Metadata> {
        self.storage.session()?;
        Ok(self.records[self.record_of(token)?].metadata())
    }

    fn open_item(&mut self, volume: &Shared, item: Item) -> usize {
        self.sweep();
        if let Some(index) = self.record_at(&volume.geometry, item.primary(volume.geometry.format)) {
            return index;
        }
        self.records.push(Record {
            token: Arc::new(()),
            is_dir: item.is_dir,
            places: item.places,
            stream: item.stream,
            len: item.len,
            valid: item.valid,
            modified: item.modified,
            is_changed: false,
            has_excess: false,
        });
        self.records.len() - 1
    }

    pub async fn open_dir(&mut self, volume: &Shared, path: &str) -> Result<(Arc<()>, Entries)> {
        self.begin_read(volume).await?;
        let item = self.find(volume, path, None).await?;
        if !item.is_dir {
            return Err(Error::NotADirectory);
        }
        let entries = Entries::new(item.stream.clone());
        let index = self.open_item(volume, item);
        Ok((self.records[index].token.clone(), entries))
    }

    pub async fn open(&mut self, volume: &Arc<Shared>, path: &str, options: &OpenOptions) -> Result<Arc<()>> {
        self.begin_read(volume).await?;
        if options.is_write() {
            self.check_writable(volume)?;
        }
        if path.is_empty() {
            return Err(Error::IsADirectory);
        }
        let geometry = &volume.geometry;
        let (mut parent, name) = self.parent(volume, path, None).await?;
        let index = match directory::find(&parent.stream, name, geometry, &mut self.storage).await? {
            Some(_) if options.is_create_new() => return Err(Error::AlreadyExists),
            Some((item, _)) if item.is_dir => return Err(Error::IsADirectory),
            Some((item, _)) if item.is_read_only && options.is_write() => return Err(Error::PermissionDenied),
            Some((item, _)) => self.open_item(volume, item),
            None if options.is_create() => {
                directory::check_name(name)?;
                self.begin_write(volume).await?;
                let raw = create(geometry.format, false);
                let stream = self.empty(volume);
                let places = self.add(volume, &mut parent, name, &raw).await?;
                let item = Item { is_dir: false, modified: Some(now()), places, ..Item::root(stream) };
                self.open_item(volume, item)
            }
            None => return Err(Error::NotFound),
        };
        let token = self.records[index].token.clone();
        if options.is_truncate() && self.records[index].len > 0 {
            self.set_len(volume, &token, 0).await?;
        }
        Ok(token)
    }

    fn empty(&self, volume: &Shared) -> Stream {
        match volume.geometry.format {
            Format::ExFat => Stream::Contiguous { first: 0, len: 0 },
            _ => Stream::chain(0),
        }
    }

    async fn add(&mut self, volume: &Shared, dir: &mut Item, name: &str, raw: &Raw) -> Result<Vec<u64>> {
        let (storage, space) = (&mut self.storage, &mut self.space);
        directory::add(dir, name, raw, &volume.geometry, storage, space, self.tables.as_mut()).await
    }

    pub async fn create_dir(&mut self, volume: &Arc<Shared>, path: &str) -> Result<()> {
        self.begin_read(volume).await?;
        self.check_writable(volume)?;
        if path.is_empty() {
            return Err(Error::AlreadyExists);
        }
        let geometry = &volume.geometry;
        let (mut parent, name) = self.parent(volume, path, None).await?;
        if directory::find(&parent.stream, name, geometry, &mut self.storage).await?.is_some() {
            return Err(Error::AlreadyExists);
        }
        directory::check_name(name)?;
        self.begin_write(volume).await?;
        // Freed again unless the directory gets its entry.
        self.tasks.push(Task::Free(self.empty(volume)));
        let Some(Task::Free(stream)) = self.tasks.last_mut() else { return Err(Error::InvalidData) };
        self.space.extend(geometry, &mut self.storage, stream, true).await?;
        let stream = stream.clone();
        if geometry.format != Format::ExFat {
            let dots = fat::dots(stream.first(), parent.stream_in_dots(volume), now());
            let change = |bytes: &mut [u8; 64]| bytes.copy_from_slice(dots.as_flattened());
            self.storage.update(geometry.offset(stream.first()), change).await?;
        }
        self.storage.flush().await?;
        let mut raw = create(geometry.format, true);
        let size = if geometry.format == Format::ExFat { geometry.cluster_len() } else { 0 };
        let fields = Fields { first: stream.first(), len: size, valid: size, is_contiguous: true, modified: None };
        directory::fill(geometry.format, &mut raw, &fields);
        match self.add(volume, &mut parent, name, &raw).await {
            Ok(_) => {
                self.tasks.pop();
                Ok(())
            }
            Err(error) => {
                self.settle(volume).await?;
                Err(error)
            }
        }
    }

    pub async fn remove(&mut self, volume: &Arc<Shared>, path: &str, is_dir: bool) -> Result<()> {
        self.begin_read(volume).await?;
        self.check_writable(volume)?;
        let item = self.find(volume, path, None).await?;
        match (item.is_dir, is_dir) {
            (true, false) => return Err(Error::IsADirectory),
            (false, true) => return Err(Error::NotADirectory),
            _ => {}
        }
        if item.places.is_empty() {
            return Err(Error::InvalidInput);
        }
        self.check_removable(volume, &item).await?;
        self.begin_write(volume).await?;
        let stream = self.forget(volume, &item);
        self.tasks.extend([Task::Remove(item.places), Task::Free(stream)]);
        self.settle(volume).await
    }

    async fn check_removable(&mut self, volume: &Shared, item: &Item) -> Result<()> {
        let geometry = &volume.geometry;
        if item.is_read_only {
            return Err(Error::PermissionDenied);
        }
        let record = self.record_at(geometry, item.primary(geometry.format));
        if record.is_some_and(|index| self.records[index].is_open()) {
            return Err(Error::InUse);
        }
        if item.is_dir && Entries::new(item.stream.clone()).next(geometry, &mut self.storage).await?.is_some() {
            return Err(Error::DirectoryNotEmpty);
        }
        Ok(())
    }

    /// The clusters of an item that is to go, and is not open.
    fn forget(&mut self, volume: &Shared, item: &Item) -> Stream {
        match self.record_at(&volume.geometry, item.primary(volume.geometry.format)) {
            Some(index) => self.records.remove(index).stream,
            None => item.stream.clone(),
        }
    }

    pub async fn rename(&mut self, volume: &Arc<Shared>, from: &str, to: &str) -> Result<()> {
        self.begin_read(volume).await?;
        self.check_writable(volume)?;
        if from.is_empty() || to.is_empty() {
            return Err(Error::InvalidInput);
        }
        let geometry = &volume.geometry;
        let format = geometry.format;
        let (old_parent, name) = self.parent(volume, from, None).await?;
        let found = directory::find(&old_parent.stream, name, geometry, &mut self.storage).await?;
        let (source, _) = found.ok_or(Error::NotFound)?;
        let primary = source.primary(format);
        let outside = if source.is_dir { primary } else { None };
        let (mut parent, name) = self.parent(volume, to, outside).await?;
        let target = directory::find(&parent.stream, name, geometry, &mut self.storage).await?;
        let target = match target {
            Some((target, is_spelled_so)) if target.primary(format) == primary => {
                if is_spelled_so {
                    return Ok(());
                }
                None
            }
            Some((target, _)) => {
                match (source.is_dir, target.is_dir) {
                    (true, false) => return Err(Error::NotADirectory),
                    (false, true) => return Err(Error::IsADirectory),
                    _ => self.check_removable(volume, &target).await?,
                }
                Some(target)
            }
            None => None,
        };
        directory::check_name(name)?;
        self.begin_write(volume).await?;

        // The new entry gets what the old one has, so that has to be right.
        self.storage.flush().await?;
        if let Some(index) = self.record_at(geometry, primary) {
            self.save_record(volume, index).await?;
        }
        let mut raw = [[0; 32]; 2];
        directory::update(geometry, &mut self.storage, &source.places, |entry| raw = *entry).await?;
        let new_dots = parent.stream_in_dots(volume);
        if source.is_dir && format != Format::ExFat && new_dots != old_parent.stream_in_dots(volume) {
            let [_, dots] = fat::dots(source.stream.first(), new_dots, now());
            self.storage.update(geometry.offset(source.stream.first()) + 32, |bytes| *bytes = dots).await?;
        }
        let places = match target {
            Some(target) => {
                let change = |entry: &mut Raw| directory::replace(format, entry, &raw);
                directory::update(geometry, &mut self.storage, &target.places, change).await?;
                let stream = self.forget(volume, &target);
                self.tasks.extend([Task::Remove(source.places), Task::Free(stream)]);
                target.places
            }
            None => {
                let places = self.add(volume, &mut parent, name, &raw).await?;
                self.tasks.push(Task::Remove(source.places));
                places
            }
        };
        if let Some(index) = self.record_at(geometry, primary) {
            self.records[index].places = places;
        }
        self.storage.flush().await?;
        self.settle(volume).await
    }

    /// Reads what is in memory. `None` if the first byte is not.
    pub fn try_read(&mut self, volume: &Shared, token: &Arc<()>, offset: u64, buffer: &mut [u8]) -> Option<Result<usize>> {
        let record = match self.storage.session().and_then(|_| self.record_of(token)) {
            Ok(index) => &self.records[index],
            Err(error) => return Some(Err(error)),
        };
        let left = record.len.saturating_sub(offset).min(buffer.len() as u64);
        if left == 0 {
            return Some(Ok(0));
        }
        let valid = record.valid.saturating_sub(offset).min(left);
        if valid == 0 {
            buffer[..left as usize].fill(0);
            return Some(Ok(left as usize));
        }
        let (at, len) = record.stream.known(&volume.geometry, offset)?;
        let bytes = self.storage.cached(at)?;
        let read = (bytes.len() as u64).min(len).min(valid) as usize;
        buffer[..read].copy_from_slice(&bytes[..read]);
        Some(Ok(read))
    }

    pub async fn read(
        &mut self,
        volume: &Shared,
        token: &Arc<()>,
        offset: u64,
        mut buffer: ReadBuffer<'_>,
    ) -> Result<usize> {
        self.storage.session()?;
        let index = self.record_of(token)?;
        let record = &mut self.records[index];
        let total = record.len.saturating_sub(offset).min(buffer.len() as u64) as usize;
        let valid = record.valid.saturating_sub(offset).min(total as u64) as usize;
        let mut read = 0;
        while read < valid {
            let want = (valid - read) as u64;
            let place = record.stream.locate(&volume.geometry, &mut self.storage, offset + read as u64, want).await?;
            let Some((at, len)) = place else {
                devkit::error!("the chain of a file of {} bytes is too short", record.len);
                return Err(Error::InvalidData);
            };
            let end = read + len.min(want) as usize;
            self.storage.read(at, &mut buffer, read..end).await?;
            read = end;
        }
        buffer[valid..total].fill(0);
        Ok(total)
    }

    /// Writes to what is in memory, if all of it is, and the file has the
    /// clusters. Returns where that ends.
    pub fn try_write(&mut self, volume: &Shared, token: &Arc<()>, offset: Option<u64>, data: &[u8]) -> Option<Result<u64>> {
        if !self.is_marked || !self.is_awaited || !self.tasks.is_empty() {
            return None;
        }
        let index = match self.storage.session().and_then(|_| self.record_of(token)) {
            Ok(index) => index,
            Err(error) => return Some(Err(error)),
        };
        let record = &mut self.records[index];
        let offset = offset.unwrap_or(record.len);
        let end = offset.checked_add(data.len() as u64)?;
        let has_room = end <= u64::from(volume.geometry.clusters_of(record.len)) << volume.geometry.cluster_shift;
        if data.is_empty() || offset > record.valid || !has_room || end > max_len(&volume.geometry) {
            return None;
        }
        let (at, run) = record.stream.known(&volume.geometry, offset)?;
        if run < data.len() as u64 || self.storage.cached(at)?.len() < data.len() {
            return None;
        }
        self.storage.cached_mut(at, data.len())?.copy_from_slice(data);
        record.wrote(end);
        Some(Ok(end))
    }

    /// Writes all of `data` at `offset`, or at the end. Returns where it ends.
    pub async fn write(
        &mut self,
        volume: &Arc<Shared>,
        token: &Arc<()>,
        offset: Option<u64>,
        data: WriteBuffer<'_>,
    ) -> Result<u64> {
        self.storage.session()?;
        let index = self.record_of(token)?;
        let offset = offset.unwrap_or(self.records[index].len);
        if data.is_empty() {
            return Ok(offset);
        }
        let end = offset.checked_add(data.len() as u64).ok_or(Error::FileTooLarge)?;
        self.begin_write(volume).await?;
        self.reserve(volume, index, end).await?;
        self.clear_to(volume, index, offset).await?;
        self.put(volume, index, offset, Some(&data), data.len() as u64).await?;
        let record = &mut self.records[index];
        record.wrote(end);
        record.has_excess = false;
        Ok(end)
    }

    /// Gives the file the clusters for `end` bytes, or leaves it as it is.
    async fn reserve(&mut self, volume: &Shared, index: usize, end: u64) -> Result<()> {
        let geometry = &volume.geometry;
        if end > max_len(geometry) {
            return Err(Error::FileTooLarge);
        }
        let record = &mut self.records[index];
        let need = geometry.clusters_of(end);
        if need <= geometry.clusters_of(record.len) {
            return Ok(());
        }
        let has = record.stream.tail(geometry, &mut self.storage).await?.map_or(0, |(count, _)| count);
        record.has_excess = true;
        for _ in has..need {
            let stream = &mut self.records[index].stream;
            if let Err(error) = self.space.extend(geometry, &mut self.storage, stream, false).await {
                if error == Error::StorageFull {
                    self.settle(volume).await?;
                }
                return Err(error);
            }
        }
        Ok(())
    }

    /// Writes zeros from what is written of the file up to `offset`.
    async fn clear_to(&mut self, volume: &Shared, index: usize, offset: u64) -> Result<()> {
        let valid = self.records[index].valid;
        if offset > valid {
            self.put(volume, index, valid, None, offset - valid).await?;
            let record = &mut self.records[index];
            if volume.geometry.format == Format::ExFat {
                record.valid = offset.min(record.len);
                record.is_changed = true;
            }
        }
        Ok(())
    }

    /// Writes `data`, or as many zeros, to clusters that the file has.
    async fn put(
        &mut self,
        volume: &Shared,
        index: usize,
        offset: u64,
        data: Option<&WriteBuffer<'_>>,
        len: u64,
    ) -> Result<()> {
        let mut done = 0;
        while done < len {
            let stream = &mut self.records[index].stream;
            let place = stream.locate(&volume.geometry, &mut self.storage, offset + done, len - done).await?;
            let Some((at, run)) = place else {
                devkit::error!("the chain of a file is too short to write to");
                return Err(Error::InvalidData);
            };
            // Zeros may be more than memory can have.
            let part = run.min(len - done).min(1 << 30);
            let start = if data.is_some() { done as usize } else { 0 };
            self.storage.write(at, data, start..start + part as usize).await?;
            done += part;
        }
        Ok(())
    }

    pub async fn set_len(&mut self, volume: &Arc<Shared>, token: &Arc<()>, len: u64) -> Result<()> {
        self.storage.session()?;
        let index = self.record_of(token)?;
        if len == self.records[index].len {
            return Ok(());
        }
        self.begin_write(volume).await?;
        self.reserve(volume, index, len).await?;
        if volume.geometry.format != Format::ExFat {
            self.clear_to(volume, index, len).await?;
        }
        let record = &mut self.records[index];
        let is_shorter = len < record.len;
        record.len = len;
        record.valid = if volume.geometry.format == Format::ExFat { record.valid.min(len) } else { len };
        record.modified = Some(now());
        record.is_changed = true;
        record.has_excess = is_shorter;
        self.settle(volume).await
    }

    /// Returns once the medium has all of the file.
    pub async fn sync(&mut self, volume: &Shared, token: &Arc<()>) -> Result<()> {
        self.storage.session()?;
        self.record_of(token)?;
        if !self.is_marked {
            return Ok(());
        }
        self.settle(volume).await?;
        self.save(volume).await
    }

    pub fn close(&mut self) {
        self.storage.close();
        self.records.clear();
        self.tasks.clear();
        self.is_marked = false;
    }
}

impl Record {
    fn wrote(&mut self, end: u64) {
        self.valid = self.valid.max(end);
        self.len = self.len.max(end);
        self.modified = Some(now());
        self.is_changed = true;
    }
}

impl Item {
    /// What `..` of a directory in this one has as its cluster.
    fn stream_in_dots(&self, volume: &Shared) -> u32 {
        if self.places.is_empty() || volume.geometry.format == Format::ExFat { 0 } else { self.stream.first() }
    }
}

fn max_len(geometry: &Geometry) -> u64 {
    let all = u64::from(geometry.clusters) << geometry.cluster_shift;
    // More than there is fails for want of space, which tells the caller more.
    if geometry.format == Format::ExFat { all.saturating_mul(2) } else { u32::MAX.into() }
}
