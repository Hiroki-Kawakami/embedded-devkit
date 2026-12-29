/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A card that is a directory, for the file system of driver_sim_directory_fs:
 * it carries out the requests that are written to its blocks.
 *
 * Names are looked up here one by one, and what a symbolic link leads to is
 * only there if it is in the directory, so that nothing outside is reached.
 */

use std::collections::HashMap;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind};
use std::mem;
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::{Path, PathBuf};

use super::directory_protocol::{self as protocol, BLOCK, MARK, MAX_DATA, REQUEST, RESPONSE, Request, Response};
use super::{Access, Card};

/// The error is a status of the protocol.
type Result<T> = std::result::Result<T, u32>;

/// Tells files apart, whatever their paths are.
type Id = (u64, u64);

struct Item {
    path: PathBuf,
    metadata: Metadata,
}

impl Item {
    fn id(&self) -> Id {
        id(&self.metadata)
    }

    fn is_dir(&self) -> bool {
        self.metadata.is_dir()
    }
}

enum Handle {
    File(File, Id),
    Directory(Vec<(String, Response)>, Id),
}

pub struct Directory {
    /// Without links.
    root: PathBuf,
    is_read_only: bool,
    handles: HashMap<u32, Handle>,
    /// As much of it as was written yet, in whole blocks.
    request: Vec<u8>,
    response: Vec<u8>,
}

fn id(metadata: &Metadata) -> Id {
    (metadata.dev(), metadata.ino())
}

fn status(error: io::Error) -> u32 {
    match error.kind() {
        ErrorKind::NotFound => protocol::NOT_FOUND,
        ErrorKind::AlreadyExists => protocol::ALREADY_EXISTS,
        ErrorKind::NotADirectory => protocol::NOT_A_DIRECTORY,
        ErrorKind::IsADirectory => protocol::IS_A_DIRECTORY,
        ErrorKind::DirectoryNotEmpty => protocol::DIRECTORY_NOT_EMPTY,
        ErrorKind::PermissionDenied => protocol::PERMISSION_DENIED,
        ErrorKind::ReadOnlyFilesystem => protocol::READ_ONLY,
        ErrorKind::InvalidInput => protocol::INVALID_INPUT,
        ErrorKind::InvalidFilename => protocol::INVALID_FILENAME,
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => protocol::STORAGE_FULL,
        ErrorKind::FileTooLarge => protocol::FILE_TOO_LARGE,
        _ => {
            eprintln!("simulator: the SD card: {error}");
            protocol::FAILED
        }
    }
}

fn describe(metadata: &Metadata) -> Response {
    let (kind, len) = if metadata.is_dir() { (protocol::DIRECTORY, 0) } else { (protocol::FILE, metadata.len()) };
    Response { kind, len, modified: metadata.mtime(), ..Response::default() }
}

/// As the file systems of real cards have it.
fn check_name(name: &str) -> Result<()> {
    let is_allowed = |c: char| c >= ' ' && !"\"*/:<>?\\|\x7f".contains(c);
    let is_short = name.encode_utf16().count() <= 255;
    let is_name = is_short && name.chars().all(is_allowed) && !name.ends_with([' ', '.']);
    if is_name { Ok(()) } else { Err(protocol::INVALID_FILENAME) }
}

fn is_same_name(one: &str, other: &str) -> bool {
    one.chars().flat_map(char::to_lowercase).eq(other.chars().flat_map(char::to_lowercase))
}

impl Directory {
    pub fn open(path: &Path, access: Access) -> std::result::Result<Self, String> {
        let root = path.canonicalize().map_err(|e| e.to_string())?;
        fs::read_dir(&root).map_err(|e| e.to_string())?;
        let is_read_only = access != Access::Write;
        Ok(Self { root, is_read_only, handles: HashMap::new(), request: Vec::new(), response: Vec::new() })
    }

    /// `None` for what a card does not have.
    fn item(&self, path: PathBuf) -> Option<Item> {
        let is_inside = path.canonicalize().is_ok_and(|real| real.starts_with(&self.root));
        let metadata = fs::metadata(&path).ok().filter(|m| is_inside && (m.is_file() || m.is_dir()))?;
        Some(Item { path, metadata })
    }

    fn look(&self, dir: &Item, name: &str) -> Result<Option<Item>> {
        if !dir.is_dir() {
            return Err(protocol::NOT_A_DIRECTORY);
        }
        if matches!(name, "" | "." | "..") || name.contains(['/', '\0']) {
            return Err(protocol::INVALID_INPUT);
        }
        let exact = dir.path.join(name);
        if exact.symlink_metadata().is_ok() {
            return Ok(self.item(exact));
        }
        let entries = fs::read_dir(&dir.path).map_err(status)?.flatten();
        let names = entries.filter_map(|entry| entry.file_name().into_string().ok());
        // The same one each time, if there are several.
        let found = names.filter(|other| is_same_name(other, name)).min();
        Ok(found.and_then(|name| self.item(dir.path.join(name))))
    }

    fn find(&self, path: &str) -> Result<Item> {
        let mut item = self.item(self.root.clone()).ok_or(protocol::NOT_FOUND)?;
        if !path.is_empty() {
            for name in path.split('/') {
                item = self.look(&item, name)?.ok_or(protocol::NOT_FOUND)?;
            }
        }
        Ok(item)
    }

    /// The directory that `path` is in, and its name there.
    fn parent<'a>(&self, path: &'a str) -> Result<(Item, &'a str)> {
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        Ok((self.find(parent)?, name))
    }

    fn check_writable(&self) -> Result<()> {
        if self.is_read_only { Err(protocol::READ_ONLY) } else { Ok(()) }
    }

    fn check_removable(&self, item: &Item) -> Result<()> {
        if item.metadata.permissions().readonly() {
            return Err(protocol::PERMISSION_DENIED);
        }
        let mut open = self.handles.values().map(|(Handle::File(_, id) | Handle::Directory(_, id))| *id);
        if open.any(|id| id == item.id()) { Err(protocol::IN_USE) } else { Ok(()) }
    }

    fn file(&self, handle: u32) -> Result<&File> {
        match self.handles.get(&handle) {
            Some(Handle::File(file, _)) => Ok(file),
            _ => Err(protocol::INVALID_INPUT),
        }
    }

    fn open_file(&self, path: &str, flags: u32) -> Result<(File, Metadata)> {
        let is_set = |flag| flags & flag != 0;
        if is_set(protocol::WRITABLE) {
            self.check_writable()?;
        }
        if path.is_empty() {
            return Err(protocol::IS_A_DIRECTORY);
        }
        let mut options = OpenOptions::new();
        options.read(true).write(is_set(protocol::WRITABLE));
        let (dir, name) = self.parent(path)?;
        let file = match self.look(&dir, name)? {
            Some(_) if is_set(protocol::CREATE_NEW) => return Err(protocol::ALREADY_EXISTS),
            Some(item) if item.is_dir() => return Err(protocol::IS_A_DIRECTORY),
            Some(item) => options.truncate(is_set(protocol::TRUNCATE)).open(item.path),
            None if is_set(protocol::CREATE) => {
                check_name(name)?;
                // Not `create`, which would follow a link that leads outside.
                options.create_new(true).open(dir.path.join(name))
            }
            None => return Err(protocol::NOT_FOUND),
        };
        let file = file.map_err(status)?;
        let metadata = file.metadata().map_err(status)?;
        Ok((file, metadata))
    }

    fn entries(&self, dir: &Item) -> Result<Vec<(String, Response)>> {
        let entries = fs::read_dir(&dir.path).map_err(status)?.flatten().filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            Some((name, describe(&self.item(entry.path())?.metadata)))
        });
        Ok(entries.collect())
    }

    fn remove(&self, path: &str, is_dir: bool) -> Result<()> {
        self.check_writable()?;
        let item = self.find(path)?;
        match (item.is_dir(), is_dir) {
            (true, false) => return Err(protocol::IS_A_DIRECTORY),
            (false, true) => return Err(protocol::NOT_A_DIRECTORY),
            _ => {}
        }
        if path.is_empty() {
            return Err(protocol::INVALID_INPUT);
        }
        self.check_removable(&item)?;
        if is_dir { fs::remove_dir(item.path) } else { fs::remove_file(item.path) }.map_err(status)
    }

    fn rename(&self, from: &str, to: &str) -> Result<()> {
        self.check_writable()?;
        if from.is_empty() || to.is_empty() {
            return Err(protocol::INVALID_INPUT);
        }
        let source = self.find(from)?;
        let (parent, name) = self.parent(to)?;
        let real = |item: &Item| item.path.canonicalize().map_err(status);
        if source.is_dir() && real(&parent)?.starts_with(real(&source)?) {
            return Err(protocol::INVALID_INPUT);
        }
        let mut path = parent.path.join(name);
        match self.look(&parent, name)? {
            Some(target) if target.id() == source.id() => {}
            Some(target) => {
                match (source.is_dir(), target.is_dir()) {
                    (true, false) => return Err(protocol::NOT_A_DIRECTORY),
                    (false, true) => return Err(protocol::IS_A_DIRECTORY),
                    _ => self.check_removable(&target)?,
                }
                path = target.path;
            }
            None if path.symlink_metadata().is_ok() => return Err(protocol::ALREADY_EXISTS),
            None => {}
        }
        check_name(name)?;
        fs::rename(source.path, path).map_err(status)
    }

    /// Returns the fields of the response, and its data.
    fn execute(&mut self, request: &Request, data: &[u8]) -> Result<(Response, Vec<u8>)> {
        let done = |()| (Response::default(), Vec::new());
        let text = |bytes| str::from_utf8(bytes).map_err(|_| protocol::INVALID_FILENAME);
        let Request { operation, handle, flags, offset, .. } = *request;
        match operation {
            protocol::START => {
                self.handles.clear();
                Ok(done(()))
            }
            protocol::OPEN => {
                let (file, metadata) = self.open_file(text(data)?, flags)?;
                self.handles.insert(handle, Handle::File(file, id(&metadata)));
                Ok((describe(&metadata), Vec::new()))
            }
            protocol::OPEN_DIRECTORY => {
                let dir = self.find(text(data)?)?;
                if !dir.is_dir() {
                    return Err(protocol::NOT_A_DIRECTORY);
                }
                self.handles.insert(handle, Handle::Directory(self.entries(&dir)?, dir.id()));
                Ok((describe(&dir.metadata), Vec::new()))
            }
            protocol::ENTRY => {
                let Some(Handle::Directory(entries, _)) = self.handles.get(&handle) else {
                    return Err(protocol::INVALID_INPUT);
                };
                let (name, response) = entries.get(offset as usize).ok_or(protocol::NOT_FOUND)?;
                Ok((*response, name.clone().into_bytes()))
            }
            protocol::METADATA => Ok((describe(&self.find(text(data)?)?.metadata), Vec::new())),
            protocol::HANDLE_METADATA => Ok((describe(&self.file(handle)?.metadata().map_err(status)?), Vec::new())),
            protocol::READ => {
                let mut out = vec![0; MAX_DATA.min(request.count as usize)];
                let len = self.file(handle)?.read_at(&mut out, offset).map_err(status)?;
                out.truncate(len);
                Ok((Response::default(), out))
            }
            protocol::WRITE => {
                let file = self.file(handle)?;
                let is_at_end = flags & protocol::AT_END != 0;
                let start = if is_at_end { file.metadata().map_err(status)?.len() } else { offset };
                let len = start.checked_add(data.len() as u64).ok_or(protocol::FILE_TOO_LARGE)?;
                file.write_all_at(data, start).map_err(status)?;
                Ok((Response { len, ..Response::default() }, Vec::new()))
            }
            protocol::SET_LEN => self.file(handle)?.set_len(offset).map_err(status).map(done),
            protocol::SYNC => self.file(handle)?.sync_all().map_err(status).map(done),
            protocol::CREATE_DIRECTORY => {
                self.check_writable()?;
                let path = text(data)?;
                if path.is_empty() {
                    return Err(protocol::ALREADY_EXISTS);
                }
                let (parent, name) = self.parent(path)?;
                if self.look(&parent, name)?.is_some() {
                    return Err(protocol::ALREADY_EXISTS);
                }
                check_name(name)?;
                fs::create_dir(parent.path.join(name)).map_err(status).map(done)
            }
            protocol::REMOVE_FILE => self.remove(text(data)?, false).map(done),
            protocol::REMOVE_DIRECTORY => self.remove(text(data)?, true).map(done),
            protocol::RENAME => {
                let (from, to) = data.split_at_checked(request.count as usize).ok_or(protocol::INVALID_INPUT)?;
                self.rename(text(from)?, text(to)?).map(done)
            }
            _ => Err(protocol::INVALID_INPUT),
        }
    }
}

impl Card for Directory {
    fn blocks(&self) -> u64 {
        protocol::BLOCKS
    }

    /// The requests are written, also if nothing in the directory is.
    fn is_read_only(&self) -> bool {
        false
    }

    fn read(&mut self, block: u64, out: &mut [u8]) -> std::result::Result<(), String> {
        out.fill(0);
        let (start, content) = if block < REQUEST { (0, MARK) } else { (RESPONSE, &self.response[..]) };
        let offset = block.checked_sub(start).map(|blocks| blocks as usize * BLOCK);
        if let Some(rest) = offset.and_then(|offset| content.get(offset..)) {
            let len = rest.len().min(out.len());
            out[..len].copy_from_slice(&rest[..len]);
        }
        Ok(())
    }

    fn write(&mut self, block: u64, data: &[u8]) -> std::result::Result<(), String> {
        let written = (self.request.len() / BLOCK) as u64;
        let start = block.checked_sub(REQUEST).filter(|start| *start <= written).ok_or("this is no disk")?;
        self.request.truncate(start as usize * BLOCK);
        self.request.extend(data);
        let Some((fields, data)) = self.request.split_at_checked(BLOCK) else { return Ok(()) };
        let request = Request::read(fields);
        if request.len as usize > MAX_DATA {
            self.request.clear();
            return Err("this is no disk".into());
        }
        if data.len() < request.len as usize {
            return Ok(());
        }
        let message = mem::take(&mut self.request);
        let (fields, data) = message.split_at(BLOCK);
        let data = &data[..request.len as usize];
        for handle in Request::closed(fields) {
            self.handles.remove(&handle);
        }
        let (response, data) = self.execute(&request, data).unwrap_or_else(|status| {
            let response = Response { status, ..Response::default() };
            (response, Vec::new())
        });
        self.response = vec![0; BLOCK];
        Response { data_len: data.len() as u32, ..response }.write(&mut self.response);
        self.response.extend(data);
        Ok(())
    }
}
