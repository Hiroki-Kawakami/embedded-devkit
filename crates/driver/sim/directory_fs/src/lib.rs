/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The file system of cards of the simulator that are directories of the host.
 */

#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU32, Ordering};

use devkit::device::block::Session;
use devkit::sync::Mutex;
use devkit::time::SystemTime;
use devkit::{IoBuffer, device};
use devkit_fs::block::MediaFormat;
use devkit_fs::{
    BoxFuture, DirEntry, Directory, Error, FileNode, FileSystem, FileType, Metadata, OpenOptions, ReadBuffer, Result,
    WriteBuffer,
};

use protocol::{BLOCK, MAX_DATA, Request, Response};

#[allow(dead_code)]
mod protocol;

/// The longest name of an entry, in bytes.
const MAX_NAME: usize = 1024;

/// For `devkit_fs::block::add_format`.
pub struct HostDirectory;

impl MediaFormat for HostDirectory {
    fn is_on<'a>(&'a self, session: &'a Session) -> BoxFuture<'a, Result<bool>> {
        Box::pin(async {
            let info = session.info();
            if (info.block_size, info.blocks) != (BLOCK, protocol::BLOCKS) {
                return Ok(false);
            }
            let mut block = IoBuffer::new(BLOCK).map_err(|_| Error::NoMemory)?;
            session.read(0, &mut block).await?;
            Ok(block.starts_with(protocol::MARK))
        })
    }

    fn open(&self, session: Session) -> BoxFuture<'_, Result<Box<dyn FileSystem>>> {
        Box::pin(async {
            let messages = IoBuffer::new(BLOCK + MAX_DATA).map_err(|_| Error::NoMemory)?;
            let shared = Arc::new(Shared {
                state: Mutex::new(State { session: Some(session), messages }),
                closed: Mutex::new(Vec::new()),
                next_handle: AtomicU32::new(1),
            });
            shared.ask(Request { operation: protocol::START, ..Request::default() }, &[]).await?;
            Ok(Box::new(Root(shared)) as Box<dyn FileSystem>)
        })
    }
}

struct State {
    /// `None` once it is unmounted.
    session: Option<Session>,
    /// A request, and then its response.
    messages: IoBuffer,
}

struct Shared {
    state: Mutex<State>,
    /// Handles that the host does not know yet to be closed.
    closed: Mutex<Vec<u32>>,
    next_handle: AtomicU32,
}

impl Shared {
    async fn ask(&self, request: Request, data: &[&[u8]]) -> Result<Response> {
        self.state.lock_async().await.ask(self, request, data, 0).await
    }

    async fn ask_path(&self, operation: u32, path: &str) -> Result<Response> {
        self.ask(Request { operation, ..Request::default() }, &[path.as_bytes()]).await
    }

    fn handle(self: &Arc<Self>) -> Handle {
        Handle { shared: self.clone(), id: self.next_handle.fetch_add(1, Ordering::Relaxed) }
    }
}

impl State {
    /// Leaves the data of the response, up to `max_data` bytes, in `messages`
    /// after the first block.
    async fn ask(&mut self, shared: &Shared, mut request: Request, data: &[&[u8]], max_data: usize) -> Result<Response> {
        let session = self.session.as_ref().ok_or(Error::Removed)?;
        let len = data.iter().map(|part| part.len()).sum::<usize>();
        if len > MAX_DATA {
            return Err(Error::InvalidFilename);
        }
        request.len = len as u32;
        let (head, mut rest) = self.messages.split_at_mut(BLOCK);
        let closed_count = {
            let closed = shared.closed.lock();
            let count = closed.len().min(protocol::MAX_CLOSED);
            request.write(&closed[..count], head);
            count
        };
        for part in data {
            let place;
            (place, rest) = rest.split_at_mut(part.len());
            place.copy_from_slice(part);
        }
        session.write(protocol::REQUEST, self.messages.slice(..blocks(len))).await?;
        session.read(protocol::RESPONSE, self.messages.slice_mut(..blocks(max_data))).await?;
        shared.closed.lock().drain(..closed_count);
        let response = Response::read(&self.messages);
        check(response.status)?;
        if response.data_len as usize > max_data { Err(Error::InvalidData) } else { Ok(response) }
    }
}

/// The bytes of the blocks that a message with this much data takes.
fn blocks(data: usize) -> usize {
    BLOCK + data.next_multiple_of(BLOCK)
}

fn check(status: u32) -> Result<()> {
    Err(match status {
        protocol::OK => return Ok(()),
        protocol::NOT_FOUND => Error::NotFound,
        protocol::ALREADY_EXISTS => Error::AlreadyExists,
        protocol::NOT_A_DIRECTORY => Error::NotADirectory,
        protocol::IS_A_DIRECTORY => Error::IsADirectory,
        protocol::DIRECTORY_NOT_EMPTY => Error::DirectoryNotEmpty,
        protocol::PERMISSION_DENIED => Error::PermissionDenied,
        protocol::READ_ONLY => Error::ReadOnly,
        protocol::INVALID_INPUT => Error::InvalidInput,
        protocol::INVALID_FILENAME => Error::InvalidFilename,
        protocol::STORAGE_FULL => Error::StorageFull,
        protocol::FILE_TOO_LARGE => Error::FileTooLarge,
        protocol::IN_USE => Error::InUse,
        _ => Error::Device(device::Error::Hardware(devkit::hal::Error::Bus)),
    })
}

fn metadata(response: &Response) -> Metadata {
    let file_type = if response.kind == protocol::DIRECTORY { FileType::Directory } else { FileType::File };
    let modified = (response.modified != i64::MIN).then(|| SystemTime::from_unix(response.modified));
    Metadata::new(file_type, response.len, modified)
}

/// What the host has open, or may have. Closed when dropped.
struct Handle {
    shared: Arc<Shared>,
    id: u32,
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.shared.closed.lock().push(self.id);
    }
}

impl Handle {
    fn request(&self, operation: u32) -> Request {
        Request { operation, handle: self.id, ..Request::default() }
    }
}

struct Root(Arc<Shared>);

impl FileSystem for Root {
    fn open<'a>(&'a self, path: &'a str, options: &'a OpenOptions) -> BoxFuture<'a, Result<Box<dyn FileNode>>> {
        Box::pin(async move {
            let handle = self.0.handle();
            let flags = [
                (options.is_write(), protocol::WRITABLE),
                (options.is_create(), protocol::CREATE),
                (options.is_create_new(), protocol::CREATE_NEW),
                (options.is_truncate(), protocol::TRUNCATE),
            ];
            let flags = flags.iter().filter(|(is_set, _)| *is_set).fold(0, |flags, (_, flag)| flags | flag);
            self.0.ask(Request { flags, ..handle.request(protocol::OPEN) }, &[path.as_bytes()]).await?;
            Ok(Box::new(Node(handle)) as Box<dyn FileNode>)
        })
    }

    fn read_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Box<dyn Directory>>> {
        Box::pin(async move {
            let handle = self.0.handle();
            self.0.ask(handle.request(protocol::OPEN_DIRECTORY), &[path.as_bytes()]).await?;
            Ok(Box::new(List { handle, index: 0 }) as Box<dyn Directory>)
        })
    }

    fn metadata<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<Metadata>> {
        Box::pin(async move { Ok(metadata(&self.0.ask_path(protocol::METADATA, path).await?)) })
    }

    fn create_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.ask_path(protocol::CREATE_DIRECTORY, path).await.map(drop) })
    }

    fn remove_file<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.ask_path(protocol::REMOVE_FILE, path).await.map(drop) })
    }

    fn remove_dir<'a>(&'a self, path: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.0.ask_path(protocol::REMOVE_DIRECTORY, path).await.map(drop) })
    }

    fn rename<'a>(&'a self, from: &'a str, to: &'a str) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let request = Request { operation: protocol::RENAME, count: from.len() as u32, ..Request::default() };
            self.0.ask(request, &[from.as_bytes(), to.as_bytes()]).await.map(drop)
        })
    }

    fn unmount(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            // Only so that the host closes its files: nothing waits to be saved.
            let _ = self.0.ask(Request { operation: protocol::START, ..Request::default() }, &[]).await;
            self.0.state.lock_async().await.session = None;
            Ok(())
        })
    }
}

struct List {
    handle: Handle,
    index: u64,
}

impl Directory for List {
    fn next(&mut self) -> BoxFuture<'_, Result<Option<DirEntry>>> {
        Box::pin(async move {
            let mut state = self.handle.shared.state.lock_async().await;
            let request = Request { offset: self.index, ..self.handle.request(protocol::ENTRY) };
            let response = match state.ask(&self.handle.shared, request, &[], MAX_NAME).await {
                Err(Error::NotFound) => return Ok(None),
                response => response?,
            };
            self.index += 1;
            let name = &state.messages[BLOCK..BLOCK + response.data_len as usize];
            let name = str::from_utf8(name).map_err(|_| Error::InvalidData)?;
            Ok(Some(DirEntry::new(String::from(name), metadata(&response))))
        })
    }
}

struct Node(Handle);

impl FileNode for Node {
    fn read_at<'a>(&'a self, offset: u64, mut buffer: ReadBuffer<'a>) -> BoxFuture<'a, Result<usize>> {
        Box::pin(async move {
            let count = buffer.len().min(MAX_DATA);
            if count == 0 {
                return Ok(0);
            }
            let mut state = self.0.shared.state.lock_async().await;
            let request = Request { offset, count: count as u32, ..self.0.request(protocol::READ) };
            let len = state.ask(&self.0.shared, request, &[], count).await?.data_len as usize;
            buffer[..len].copy_from_slice(&state.messages[BLOCK..BLOCK + len]);
            Ok(len)
        })
    }

    fn write_at<'a>(&'a self, offset: Option<u64>, data: WriteBuffer<'a>) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move {
            let mut state = self.0.shared.state.lock_async().await;
            let (mut at, mut rest) = (offset, &data[..]);
            loop {
                let part;
                (part, rest) = rest.split_at(rest.len().min(MAX_DATA));
                let flags = if at.is_none() { protocol::AT_END } else { 0 };
                let request = Request { flags, offset: at.unwrap_or(0), ..self.0.request(protocol::WRITE) };
                let end = state.ask(&self.0.shared, request, &[part], 0).await?.len;
                if rest.is_empty() {
                    return Ok(end);
                }
                at = Some(end);
            }
        })
    }

    fn set_len(&self, len: u64) -> BoxFuture<'_, Result<()>> {
        let request = Request { offset: len, ..self.0.request(protocol::SET_LEN) };
        Box::pin(async move { self.0.shared.ask(request, &[]).await.map(drop) })
    }

    fn sync(&self) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move { self.0.shared.ask(self.0.request(protocol::SYNC), &[]).await.map(drop) })
    }

    fn metadata(&self) -> BoxFuture<'_, Result<Metadata>> {
        let request = self.0.request(protocol::HANDLE_METADATA);
        Box::pin(async move { Ok(metadata(&self.0.shared.ask(request, &[]).await?)) })
    }
}
