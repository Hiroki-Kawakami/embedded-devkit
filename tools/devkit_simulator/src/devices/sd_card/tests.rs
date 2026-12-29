/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::os::unix::fs::{MetadataExt, symlink};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::directory_protocol::{self as requests, Request, Response};
use super::*;

const RAM: u32 = 0x8000_0000;

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("devkit-sd-card-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }

    fn put(&self, name: &str, data: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, data).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct TestLine(Arc<AtomicBool>);

impl Line for TestLine {
    fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}

/// A machine that has `card` in its slot.
struct Machine {
    memory: Arc<Memory>,
    device: Arc<dyn Device>,
    line: Arc<AtomicBool>,
}

impl Machine {
    fn start(card: &SdCard) -> Self {
        let mut memory = Memory::new();
        memory.add(RAM, 0x4000, true).unwrap();
        let memory = Arc::new(memory);
        let line = Arc::new(AtomicBool::new(false));
        let board = Board { memory: memory.clone(), clock: Arc::default(), line: Box::new(TestLine(line.clone())) };
        let device = card.start(board).unwrap();
        std::thread::spawn({
            let device = device.clone();
            move || device.run()
        });
        Self { memory, device, line }
    }

    fn get(&self, register: u32) -> u32 {
        self.device.read(register).unwrap()
    }

    fn set(&self, register: u32, value: u32) {
        self.device.write(register, value).unwrap();
    }

    /// Returns the status, once the interrupt tells that it is there.
    fn transfer(&self, card: u32, command: u32, block: u64) -> u32 {
        self.set(TRANSFER_CARD, card);
        self.set(TRANSFER_BLOCK_LOW, block as u32);
        self.set(TRANSFER_BLOCK_HIGH, (block >> 32) as u32);
        self.set(TRANSFER_COUNT, 1);
        self.set(TRANSFER_ADDRESS, RAM);
        self.set(COMMAND, command);
        while self.get(EVENTS) & protocol::EVENT_DONE == 0 {
            std::thread::yield_now();
        }
        assert!(self.line.load(Ordering::Relaxed));
        self.set(EVENTS, protocol::EVENT_DONE);
        self.get(STATUS)
    }

    fn read(&self, block: u64) -> Result<u8, u32> {
        self.memory.write(RAM, &[0xee; BLOCK]).unwrap();
        let status = self.transfer(self.get(CARD), protocol::COMMAND_READ, block);
        let mut out = [0; BLOCK];
        self.memory.read(RAM, &mut out).unwrap();
        assert!(out.iter().all(|byte| *byte == out[0]));
        if status == protocol::STATUS_OK { Ok(out[0]) } else { Err(status) }
    }

    fn write(&self, block: u64, byte: u8) -> Result<(), u32> {
        self.memory.write(RAM, &[byte; BLOCK]).unwrap();
        let status = self.transfer(self.get(CARD), protocol::COMMAND_WRITE, block);
        if status == protocol::STATUS_OK { Ok(()) } else { Err(status) }
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        self.device.stop();
    }
}

/// Of three blocks that are all 1, 2 and 3.
fn image(folder: &Folder) -> PathBuf {
    folder.put("card.img", &[[1; BLOCK], [2; BLOCK], [3; BLOCK]].concat())
}

#[test]
fn what_is_written_goes_where_it_is_to() {
    let folder = Folder::new();
    let path = image(&folder);
    for (access, written, kept) in
        [(Access::ReadOnly, Err(protocol::STATUS_FAILED), 2), (Access::Discard, Ok(()), 2), (Access::Write, Ok(()), 7)]
    {
        let card = SdCard::new(Arc::default());
        card.insert(&path, access).unwrap();
        let machine = Machine::start(&card);
        assert_eq!([machine.get(BLOCKS_LOW), machine.get(READ_ONLY)], [3, (access == Access::ReadOnly).into()]);
        assert_eq!([0, 1, 2].map(|block| machine.read(block)), [Ok(1), Ok(2), Ok(3)]);
        assert_eq!(machine.read(3), Err(protocol::STATUS_FAILED));
        assert_eq!(machine.read(1 << 32), Err(protocol::STATUS_FAILED));
        assert_eq!(machine.write(1, 7), written);
        let now = if written.is_ok() { 7 } else { 2 };
        assert_eq!(machine.read(1), Ok(now));
        assert_eq!(fs::read(&path).unwrap()[BLOCK], kept);
        drop(machine);
        // After a reset it is as it was left.
        assert_eq!(Machine::start(&card).read(1), Ok(now));
        card.eject().unwrap();
        card.insert_again().unwrap();
        assert_eq!(Machine::start(&card).read(1), Ok(kept));
        // The thread of the machine may have the slot, and so the file, for longer.
        card.eject().unwrap();
    }
}

#[test]
fn cards_come_and_go() {
    let folder = Folder::new();
    let path = image(&folder);
    let card = SdCard::new(Arc::default());
    let machine = Machine::start(&card);
    assert_eq!(machine.get(CARD), 0);
    assert_eq!(machine.read(0), Err(protocol::STATUS_REMOVED));
    assert!(card.eject().is_err() && card.insert_again().is_err());
    card.insert(&path, Access::Write).unwrap();
    assert!(machine.line.load(Ordering::Relaxed));
    assert_eq!(machine.get(EVENTS), protocol::EVENT_CARD);
    machine.set(EVENTS, protocol::EVENT_CARD);
    assert!(!machine.line.load(Ordering::Relaxed));
    let first = machine.get(CARD);
    assert_eq!(machine.read(0), Ok(1));
    card.insert_again().unwrap();
    assert!(![0, first].contains(&machine.get(CARD)));
    assert_eq!(machine.transfer(first, protocol::COMMAND_READ, 0), protocol::STATUS_REMOVED);
    // What cannot be a card leaves the one that is there.
    let now = machine.get(CARD);
    assert!(card.insert(&folder.0.join("none"), Access::Write).is_err());
    assert!(card.insert(&folder.0, Access::Discard).is_err());
    assert_eq!(machine.get(CARD), now);
    card.eject().unwrap();
    assert_eq!(machine.get(CARD), 0);
    assert!(card.eject().is_err());
}

#[test]
fn a_transfer_that_is_given_up_writes_no_memory() {
    let folder = Folder::new();
    let card = SdCard::new(Arc::default());
    card.insert(&image(&folder), Access::Write).unwrap();
    let machine = Machine::start(&card);
    let marked = [0xee; BLOCK];
    for _ in 0..200 {
        machine.set(TRANSFER_CARD, machine.get(CARD));
        machine.set(TRANSFER_COUNT, 1);
        machine.set(TRANSFER_ADDRESS, RAM);
        machine.set(COMMAND, protocol::COMMAND_READ);
        machine.set(CANCEL, 1);
        machine.memory.write(RAM, &marked).unwrap();
        let mut out = [0; BLOCK];
        machine.memory.read(RAM, &mut out).unwrap();
        assert_eq!(out, marked);
        machine.set(EVENTS, protocol::EVENT_DONE);
    }
    assert_eq!(machine.read(2), Ok(3));
}

#[test]
fn a_file_is_shared_only_to_be_read() {
    use Access::{Discard, ReadOnly, Write};
    let folder = Folder::new();
    let path = image(&folder);
    for (first, second, fits) in [
        (Write, Write, false),
        (Write, ReadOnly, false),
        (Write, Discard, false),
        (ReadOnly, Write, false),
        (Discard, Write, false),
        (ReadOnly, ReadOnly, true),
        (ReadOnly, Discard, true),
        (Discard, Discard, true),
    ] {
        let [one, other] = [SdCard::new(Arc::default()), SdCard::new(Arc::default())];
        one.insert(&path, first).unwrap();
        let result = other.insert(&path, second);
        assert_eq!(result.is_ok(), fits, "{first:?} {second:?}");
        let shown = other.shown();
        assert_eq!((shown.has_card, shown.problem), (fits, result.err()));
        one.eject().unwrap();
        other.insert_again().unwrap();
        assert!(other.shown().has_card && other.shown().problem.is_none());
    }
    let small = folder.put("small.img", &[0; BLOCK - 1]);
    assert!(SdCard::new(Arc::default()).insert(&small, Write).is_err());
}

#[test]
fn the_choice_is_kept() {
    let folder = Folder::new();
    let (path, file) = (image(&folder), folder.0.join("kept"));
    let new = || SdCard::new(Arc::new(Saved::new(Some(file.clone()))));
    let first = new();
    assert_eq!(first.shown(), Shown::default());
    assert!(!file.exists());
    first.insert(&path, Access::Discard).unwrap();
    drop(first);
    let choice = |is_inserted| Some(Choice { path: path.clone(), access: Access::Discard, is_inserted });
    let second = new();
    assert_eq!(second.shown(), Shown { choice: choice(true), has_card: true, problem: None });
    second.eject().unwrap();
    drop(second);
    let third = new();
    assert_eq!(third.shown(), Shown { choice: choice(false), has_card: false, problem: None });
    third.insert_again().unwrap();
    drop(third);

    // It stays the choice while it cannot be there.
    let other = SdCard::new(Arc::default());
    other.insert(&path, Access::Write).unwrap();
    let shown = new().shown();
    assert!(shown.choice == choice(true) && !shown.has_card && shown.problem.is_some());
    drop(other);
    fs::rename(&path, folder.0.join("away")).unwrap();
    assert!(!new().shown().has_card);
    fs::rename(folder.0.join("away"), &path).unwrap();
    assert!(new().shown().has_card);
    fs::write(&file, "sd_card damaged").unwrap();
    assert_eq!(new().shown(), Shown::default());
}

#[test]
fn commands_insert_and_eject() {
    let folder = Folder::new();
    let path = image(&folder);
    let card = SdCard::new(Arc::default());
    let text = |text: &str| Value::Str(text.into());
    let run = |name: &str, arguments: &[Value]| card.execute(&Call::new(name, arguments.to_vec()));
    run("sd_insert", &[text(path.to_str().unwrap())]).unwrap();
    assert_eq!(card.shown().choice.unwrap().access, Access::Write);
    run("sd_eject", &[]).unwrap();
    assert!(!card.shown().has_card);
    run("sd_insert", &[]).unwrap();
    assert!(card.shown().has_card);
    run("sd_insert", &[text(folder.0.to_str().unwrap()), text("read-only")]).unwrap();
    let choice = card.shown().choice.unwrap();
    assert_eq!((choice.path, choice.access), (folder.0.clone(), Access::ReadOnly));
}

/// Asks as the file system of driver_sim_directory_fs does.
struct Client(Directory);

impl Client {
    fn new(folder: &Folder, access: Access) -> Self {
        Self(Directory::open(&folder.0, access).unwrap())
    }

    fn ask(&mut self, request: Request, data: &[u8]) -> Result<(Response, Vec<u8>), u32> {
        self.ask_and_close(request, data, &[])
    }

    fn ask_and_close(&mut self, request: Request, data: &[u8], closed: &[u32]) -> Result<(Response, Vec<u8>), u32> {
        let mut message = vec![0; BLOCK];
        Request { len: data.len() as u32, ..request }.write(closed, &mut message);
        message.extend(data);
        message.resize(message.len().next_multiple_of(BLOCK), 0);
        self.0.write(requests::REQUEST, &message).unwrap();
        let mut response = vec![0xee; BLOCK + requests::MAX_DATA];
        self.0.read(requests::RESPONSE, &mut response).unwrap();
        let fields = Response::read(&response);
        if fields.status != requests::OK {
            return Err(fields.status);
        }
        Ok((fields, response[BLOCK..BLOCK + fields.data_len as usize].to_vec()))
    }

    fn path(&mut self, operation: u32, path: &str) -> Result<Response, u32> {
        self.ask(Request { operation, ..Request::default() }, path.as_bytes()).map(|(response, _)| response)
    }

    fn open(&mut self, handle: u32, path: &str, flags: u32) -> Result<Response, u32> {
        let request = Request { operation: requests::OPEN, handle, flags, ..Request::default() };
        self.ask(request, path.as_bytes()).map(|(response, _)| response)
    }

    fn close(&mut self, handle: u32) {
        let request = Request { operation: requests::METADATA, ..Request::default() };
        self.ask_and_close(request, b"", &[handle]).unwrap();
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), u32> {
        let request = Request { operation: requests::RENAME, count: from.len() as u32, ..Request::default() };
        self.ask(request, format!("{from}{to}").as_bytes()).map(drop)
    }

    fn list(&mut self, path: &str) -> Result<Vec<String>, u32> {
        let request = Request { operation: requests::OPEN_DIRECTORY, handle: 99, ..Request::default() };
        self.ask(request, path.as_bytes())?;
        let mut names = Vec::new();
        loop {
            let offset = names.len() as u64;
            let request = Request { operation: requests::ENTRY, handle: 99, offset, ..Request::default() };
            match self.ask(request, b"") {
                Ok((_, name)) => names.push(String::from_utf8(name).unwrap()),
                Err(requests::NOT_FOUND) => break,
                Err(status) => return Err(status),
            }
        }
        self.close(99);
        names.sort();
        Ok(names)
    }
}

const WRITE: u32 = requests::WRITABLE;

#[test]
fn a_directory_is_known_by_its_first_block() {
    let folder = Folder::new();
    let mut client = Client::new(&folder, Access::Write);
    let mut out = [0; 2 * BLOCK];
    client.0.read(0, &mut out).unwrap();
    assert!(out.starts_with(requests::MARK));
    assert!(client.0.write(0, &out).is_err() && client.0.write(requests::RESPONSE, &out).is_err());
    assert_eq!(client.ask(Request { operation: 99, ..Request::default() }, b""), Err(requests::INVALID_INPUT));
}

#[test]
fn files_of_a_directory_are_read_and_written() {
    let folder = Folder::new();
    let path = folder.put("Notes.txt", b"hello");
    let mut client = Client::new(&folder, Access::Write);
    let response = client.path(requests::METADATA, "NOTES.TXT").unwrap();
    assert_eq!((response.kind, response.len), (requests::FILE, 5));
    assert_eq!(response.modified, fs::metadata(&path).unwrap().mtime());

    client.open(1, "notes.txt", WRITE).unwrap();
    let write = Request { operation: requests::WRITE, handle: 1, ..Request::default() };
    assert_eq!(client.ask(Request { offset: 7, ..write }, b"there").unwrap().0.len, 12);
    let at_end = Request { flags: requests::AT_END, ..write };
    assert_eq!(client.ask(at_end, b"!").unwrap().0.len, 13);
    assert_eq!(fs::read(&path).unwrap(), b"hello\0\0there!");
    let read = Request { operation: requests::READ, handle: 1, offset: 5, count: 100, ..Request::default() };
    assert_eq!(client.ask(read, b"").unwrap().1, b"\0\0there!");
    assert_eq!(client.ask(Request { offset: 13, ..read }, b"").unwrap().1, b"");
    client.ask(Request { operation: requests::SET_LEN, handle: 1, offset: 2, ..Request::default() }, b"").unwrap();
    client.ask(Request { operation: requests::SYNC, handle: 1, ..Request::default() }, b"").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"he");

    client.close(1);
    assert_eq!(client.ask(read, b""), Err(requests::INVALID_INPUT));
    client.open(2, "notes.txt", 0).unwrap();
    client.path(requests::START, "").unwrap();
    assert_eq!(client.ask(Request { handle: 2, ..read }, b""), Err(requests::INVALID_INPUT));
}

#[test]
fn a_request_can_come_in_parts() {
    let folder = Folder::new();
    let mut client = Client::new(&folder, Access::Write);
    client.open(1, "a", WRITE | requests::CREATE).unwrap();
    let data: Vec<u8> = (0..requests::MAX_DATA).map(|i| (i / 7) as u8).collect();
    let mut message = vec![0; BLOCK];
    let request = Request { operation: requests::WRITE, handle: 1, len: data.len() as u32, ..Request::default() };
    request.write(&[], &mut message);
    message.extend(&data);
    let len = || fs::metadata(folder.0.join("a")).unwrap().len() as usize;
    for blocks in [1, 3, 32] {
        client.ask(Request { operation: requests::SET_LEN, handle: 1, ..Request::default() }, b"").unwrap();
        // One that is given up leaves nothing behind.
        client.0.write(requests::REQUEST, &message[..2 * BLOCK]).unwrap();
        for (i, part) in message.chunks(blocks * BLOCK).enumerate() {
            assert_eq!(len(), 0);
            client.0.write(requests::REQUEST + (i * blocks) as u64, part).unwrap();
        }
        assert_eq!(fs::read(folder.0.join("a")).unwrap(), data);
    }
    client.0.write(requests::REQUEST, &message[..BLOCK]).unwrap();
    assert!(client.0.write(requests::REQUEST + 2, &message[..BLOCK]).is_err());
    assert!(client.0.write(requests::REQUEST, &[0xff; BLOCK]).is_err());

    let read = Request { operation: requests::READ, handle: 1, count: data.len() as u32, ..Request::default() };
    client.ask(read, b"").unwrap();
    for (i, expected) in data.chunks(BLOCK).enumerate() {
        let mut out = [0; BLOCK];
        client.0.read(requests::RESPONSE + 1 + i as u64, &mut out).unwrap();
        assert_eq!(out, expected);
    }
}

#[test]
fn a_directory_changes_as_a_card_does() {
    let folder = Folder::new();
    let mut client = Client::new(&folder, Access::Write);
    let new = WRITE | requests::CREATE;
    assert_eq!(client.open(1, "a.txt", WRITE), Err(requests::NOT_FOUND));
    client.open(1, "a.txt", new).unwrap();
    assert_eq!(client.open(2, "A.TXT", new | requests::CREATE_NEW), Err(requests::ALREADY_EXISTS));
    for name in ["a:b", "a*", "end.", "end ", "tab\t"] {
        assert_eq!(client.open(2, name, new), Err(requests::INVALID_FILENAME), "{name}");
        assert_eq!(client.path(requests::CREATE_DIRECTORY, name), Err(requests::INVALID_FILENAME));
        assert_eq!(client.rename("a.txt", name), Err(requests::INVALID_FILENAME));
    }
    client.path(requests::CREATE_DIRECTORY, "dir").unwrap();
    assert_eq!(client.path(requests::CREATE_DIRECTORY, "DIR"), Err(requests::ALREADY_EXISTS));
    assert_eq!(client.path(requests::CREATE_DIRECTORY, "a.txt/x"), Err(requests::NOT_A_DIRECTORY));
    client.open(2, "dir/b.txt", new).unwrap();

    // What is open can be moved, but neither removed nor replaced.
    assert_eq!(client.path(requests::REMOVE_FILE, "a.txt"), Err(requests::IN_USE));
    assert_eq!(client.rename("dir/b.txt", "a.txt"), Err(requests::IN_USE));
    client.rename("a.txt", "dir/c.txt").unwrap();
    client.rename("DIR/C.txt", "dir/C.TXT").unwrap();
    assert_eq!(client.list("dir").unwrap(), ["C.TXT", "b.txt"]);
    client.close(1);
    client.rename("dir/b.txt", "dir/c.txt").unwrap();
    assert_eq!(client.list("dir").unwrap(), ["C.TXT"]);
    assert_eq!(client.path(requests::REMOVE_FILE, "dir/c.txt"), Err(requests::IN_USE));
    client.close(2);

    assert_eq!(client.rename("dir", "dir/dir"), Err(requests::INVALID_INPUT));
    assert_eq!(client.path(requests::REMOVE_FILE, "dir"), Err(requests::IS_A_DIRECTORY));
    assert_eq!(client.path(requests::REMOVE_DIRECTORY, "dir"), Err(requests::DIRECTORY_NOT_EMPTY));
    assert_eq!(client.path(requests::REMOVE_DIRECTORY, "dir/c.txt"), Err(requests::NOT_A_DIRECTORY));
    client.path(requests::REMOVE_FILE, "dir/c.txt").unwrap();
    client.path(requests::REMOVE_DIRECTORY, "dir").unwrap();
    assert_eq!(client.path(requests::REMOVE_DIRECTORY, ""), Err(requests::INVALID_INPUT));
    assert_eq!(client.list("").unwrap(), [""; 0]);
}

#[test]
fn a_directory_can_be_read_only() {
    let folder = Folder::new();
    folder.put("a", b"1");
    let mut client = Client::new(&folder, Access::ReadOnly);
    client.open(1, "a", 0).unwrap();
    client.close(1);
    assert_eq!(client.open(1, "a", WRITE), Err(requests::READ_ONLY));
    assert_eq!(client.path(requests::REMOVE_FILE, "a"), Err(requests::READ_ONLY));
    assert_eq!(client.path(requests::CREATE_DIRECTORY, "b"), Err(requests::READ_ONLY));
    assert_eq!(client.rename("a", "b"), Err(requests::READ_ONLY));
    assert_eq!(client.list("").unwrap(), ["a"]);
}

#[test]
fn nothing_outside_a_directory_is_reached() {
    let outside = Folder::new();
    let secret = outside.put("secret", b"1");
    let folder = Folder::new();
    folder.put("real", b"22");
    symlink("real", folder.0.join("inside")).unwrap();
    symlink(&secret, folder.0.join("file")).unwrap();
    symlink(&outside.0, folder.0.join("dir")).unwrap();
    symlink(outside.0.join("new"), folder.0.join("nowhere")).unwrap();
    let mut client = Client::new(&folder, Access::Write);
    assert_eq!(client.list("").unwrap(), ["inside", "real"]);
    assert_eq!(client.path(requests::METADATA, "inside").unwrap().len, 2);
    let new = WRITE | requests::CREATE;
    for path in ["file", "dir", "nowhere"] {
        assert_eq!(client.open(1, path, 0), Err(requests::NOT_FOUND), "{path}");
        assert_eq!(client.open(1, path, new), Err(requests::ALREADY_EXISTS), "{path}");
        assert_eq!(client.path(requests::REMOVE_FILE, path), Err(requests::NOT_FOUND));
        assert_eq!(client.rename("real", path), Err(requests::ALREADY_EXISTS));
    }
    assert_eq!(client.open(1, "dir/secret", 0), Err(requests::NOT_FOUND));
    assert_eq!(client.open(1, "dir/new", new), Err(requests::NOT_FOUND));
    for path in ["..", "../x", "./real", "/etc/x", "a//b"] {
        assert!(client.open(1, path, new).is_err(), "{path}");
    }
    assert_eq!(fs::read_dir(&outside.0).unwrap().count(), 1);
    // The link goes, and not what it leads to.
    client.path(requests::REMOVE_FILE, "inside").unwrap();
    assert_eq!(client.list("").unwrap(), ["real"]);
}
