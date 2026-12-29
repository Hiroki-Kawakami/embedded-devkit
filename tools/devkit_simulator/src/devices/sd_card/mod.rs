/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The slot for SD cards of driver_sim_sd_card, and the cards for it.
 */

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::bus::{Device, Line};
use crate::clock::{FOREVER, Waiter};
use crate::memory::Memory;
use crate::part::{Answer, Board, Call, Command, Part, Value};
use crate::saved::Saved;

mod directory;
#[allow(dead_code)]
#[path = "../../../../../crates/driver/sim/directory_fs/src/protocol.rs"]
mod directory_protocol;
mod image;
#[path = "../../../../../crates/driver/sim/sd_card/src/protocol.rs"]
pub mod protocol;
#[cfg(test)]
mod tests;

use directory::Directory;
use image::Image;
use protocol::BLOCK;

const ENABLE: u32 = protocol::ENABLE as u32;
const EVENTS: u32 = protocol::EVENTS as u32;
const CARD: u32 = protocol::CARD as u32;
const BLOCKS_LOW: u32 = protocol::BLOCKS_LOW as u32;
const BLOCKS_HIGH: u32 = protocol::BLOCKS_HIGH as u32;
const READ_ONLY: u32 = protocol::READ_ONLY as u32;
const TRANSFER_CARD: u32 = protocol::TRANSFER_CARD as u32;
const TRANSFER_BLOCK_LOW: u32 = protocol::TRANSFER_BLOCK_LOW as u32;
const TRANSFER_BLOCK_HIGH: u32 = protocol::TRANSFER_BLOCK_HIGH as u32;
const TRANSFER_COUNT: u32 = protocol::TRANSFER_COUNT as u32;
const TRANSFER_ADDRESS: u32 = protocol::TRANSFER_ADDRESS as u32;
const COMMAND: u32 = protocol::COMMAND as u32;
const CANCEL: u32 = protocol::CANCEL as u32;
const STATUS: u32 = protocol::STATUS as u32;

/// In `Saved`.
const NAME: &str = "sd_card";

/// What becomes of what the program writes.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Access {
    #[default]
    Write,
    ReadOnly,
    /// It is there until the card is ejected. The file stays as it is.
    Discard,
}

const ACCESSES: [(Access, &str); 3] =
    [(Access::Write, "write"), (Access::ReadOnly, "read-only"), (Access::Discard, "discard")];

impl Access {
    fn name(self) -> &'static str {
        ACCESSES.iter().find(|(access, _)| *access == self).map_or("", |(_, name)| name)
    }

    fn parse(name: &str) -> Option<Self> {
        ACCESSES.iter().find(|(_, other)| *other == name).map(|(access, _)| *access)
    }
}

trait Card: Send {
    fn blocks(&self) -> u64;
    fn is_read_only(&self) -> bool;
    /// Both of whole blocks, from `block` on.
    fn read(&mut self, block: u64, out: &mut [u8]) -> Result<(), String>;
    fn write(&mut self, block: u64, data: &[u8]) -> Result<(), String>;
}

/// The card that the user chose last.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Choice {
    pub path: PathBuf,
    pub access: Access,
    /// Whether it is to be in the slot, which it may not be if that failed.
    pub is_inserted: bool,
}

impl Choice {
    fn parse(line: &str) -> Option<Self> {
        let (place, rest) = line.split_once(' ')?;
        let (access, path) = rest.split_once(' ')?;
        let is_inserted = match place {
            "inserted" => true,
            "ejected" => false,
            _ => return None,
        };
        Some(Self { path: path.into(), access: Access::parse(access)?, is_inserted })
    }

    fn line(&self) -> Option<String> {
        let place = if self.is_inserted { "inserted" } else { "ejected" };
        Some(format!("{place} {} {}", self.access.name(), self.path.to_str()?))
    }
}

/// What there is to show of the slot.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Shown {
    pub choice: Option<Choice>,
    pub has_card: bool,
    /// Why the choice could not be inserted.
    pub problem: Option<String>,
}

#[derive(Default)]
struct Slot {
    card: Option<Box<dyn Card>>,
    /// That of the last card.
    number: u32,
    choice: Option<Choice>,
    problem: Option<String>,
}

/// Checks what is wrong before anything is changed.
fn check(path: &Path, access: Access) -> Result<(), String> {
    let error = |e: &str| format!("{}: {e}", path.display());
    let metadata = fs::metadata(path).map_err(|e| error(&e.to_string()))?;
    if metadata.is_dir() && access == Access::Discard {
        return Err(error("changes in a directory cannot be discarded"));
    }
    if !metadata.is_dir() && !metadata.is_file() {
        return Err(error("neither a file nor a directory"));
    }
    if path.to_str().is_none_or(|path| path.contains('\n')) {
        return Err(error("such a path cannot be kept"));
    }
    Ok(())
}

impl Slot {
    /// Puts the choice in, if it is to be there.
    fn fill(&mut self) -> Result<(), String> {
        self.card = None;
        self.problem = None;
        let Some(Choice { path, access, is_inserted: true }) = &self.choice else { return Ok(()) };
        let opened = check(path, *access).and_then(|()| {
            let opened = if path.is_dir() {
                Directory::open(path, *access).map(|card| Box::new(card) as Box<dyn Card>)
            } else {
                Image::open(path, *access).map(|card| Box::new(card) as Box<dyn Card>)
            };
            opened.map_err(|e| format!("{}: {e}", path.display()))
        });
        match opened {
            Ok(card) => {
                self.card = Some(card);
                self.number = self.number.wrapping_add(1).max(1);
                Ok(())
            }
            Err(error) => {
                self.problem = Some(error.clone());
                Err(error)
            }
        }
    }

    fn info(&self) -> Info {
        self.card.as_ref().map_or(Info::default(), |card| Info {
            number: self.number,
            blocks: card.blocks(),
            is_read_only: card.is_read_only(),
        })
    }
}

/// The card stays in the slot across resets.
pub struct SdCard {
    slot: Arc<Mutex<Slot>>,
    reader: Mutex<Option<Arc<Reader>>>,
    saved: Arc<Saved>,
}

impl SdCard {
    /// Starts with the card that is in `saved`, and keeps there which one the
    /// user chooses.
    pub fn new(saved: Arc<Saved>) -> Self {
        let line = saved.get(NAME);
        let choice = line.as_deref().and_then(Choice::parse);
        if let (Some(line), None) = (line, &choice) {
            eprintln!("simulator: cannot tell which SD card there was from `{line}`");
        }
        let mut slot = Slot { choice, ..Slot::default() };
        if let Err(error) = slot.fill() {
            eprintln!("simulator: starts without the SD card: {error}");
        }
        Self { slot: Arc::new(Mutex::new(slot)), reader: Mutex::default(), saved }
    }

    /// In place of the card that is there. A file is the blocks of the card, and
    /// a directory has the files on it. If nothing can be there, the card stays;
    /// if something else uses the file, the slot is empty.
    pub fn insert(&self, path: &Path, access: Access) -> Result<(), String> {
        let path = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
        check(&path, access)?;
        self.choose(|_| Ok(Choice { path, access, is_inserted: true }))
    }

    /// The card that was ejected.
    pub fn insert_again(&self) -> Result<(), String> {
        self.choose(|last| match last {
            Some(choice) => {
                check(&choice.path, choice.access)?;
                Ok(Choice { is_inserted: true, ..choice })
            }
            None => Err("no SD card was chosen yet".into()),
        })
    }

    pub fn eject(&self) -> Result<(), String> {
        self.choose(|last| {
            let inserted = last.filter(|choice| choice.is_inserted).ok_or("there is no SD card")?;
            Ok(Choice { is_inserted: false, ..inserted })
        })
    }

    fn choose(&self, choose: impl FnOnce(Option<Choice>) -> Result<Choice, String>) -> Result<(), String> {
        let mut slot = self.slot.lock().unwrap();
        slot.choice = Some(choose(slot.choice.clone())?);
        let result = slot.fill();
        if let Some(line) = slot.choice.as_ref().and_then(Choice::line) {
            self.saved.set(NAME, &line);
        }
        if let Some(reader) = &*self.reader.lock().unwrap() {
            reader.change(slot.info());
        }
        result
    }

    pub fn shown(&self) -> Shown {
        let slot = self.slot.lock().unwrap();
        Shown { choice: slot.choice.clone(), has_card: slot.card.is_some(), problem: slot.problem.clone() }
    }

    /// Whether the last program that started has set it up.
    pub fn is_used(&self) -> bool {
        self.reader.lock().unwrap().as_ref().is_some_and(|reader| reader.state.lock().unwrap().is_enabled)
    }
}

impl Part for SdCard {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let slot = self.slot.lock().unwrap();
        let reader = Arc::new(Reader::new(board, self.slot.clone(), slot.info()));
        *self.reader.lock().unwrap() = Some(reader.clone());
        Ok(reader)
    }

    fn commands(&self) -> &'static [Command] {
        &[
            Command {
                name: "sd_insert",
                arguments: &["?path text", "?access choice write read-only discard"],
                data: None,
                about: "Inserts an SD card: a disk image, or a directory with what is on it. Without PATH, it is the \
                        one that was ejected.",
            },
            Command { name: "sd_eject", arguments: &[], data: None, about: "Takes the SD card out." },
        ]
    }

    fn execute(&self, call: &Call) -> Result<Answer, String> {
        match (&call.name[..], &call.arguments[..]) {
            ("sd_eject", []) => self.eject()?,
            ("sd_insert", []) => self.insert_again()?,
            ("sd_insert", [Value::Str(path)]) => self.insert(Path::new(path), Access::default())?,
            ("sd_insert", [Value::Str(path), Value::Str(access)]) if let Some(access) = Access::parse(access) => {
                self.insert(Path::new(path), access)?;
            }
            _ => return Err(format!("the slot for SD cards does not take `{call}`")),
        }
        Ok(Answer::default())
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Info {
    number: u32,
    blocks: u64,
    is_read_only: bool,
}

#[derive(Clone, Default)]
struct Transfer {
    card: u32,
    block: u64,
    count: u32,
    address: u32,
}

struct Job {
    id: u64,
    transfer: Transfer,
    /// To write, or else it reads.
    data: Option<Vec<u8>>,
}

#[derive(Default)]
struct State {
    is_enabled: bool,
    events: u32,
    info: Info,
    transfer: Transfer,
    jobs: VecDeque<Job>,
    last_id: u64,
    /// The job that the program waits for.
    awaited: Option<u64>,
    status: u32,
    stop: bool,
}

struct Reader {
    memory: Arc<Memory>,
    line: Box<dyn Line>,
    slot: Arc<Mutex<Slot>>,
    state: Mutex<State>,
    waiter: Waiter,
}

impl Reader {
    fn new(board: Board, slot: Arc<Mutex<Slot>>, info: Info) -> Self {
        let Board { memory, clock, line } = board;
        let state = Mutex::new(State { info, ..State::default() });
        Self { memory, line, slot, state, waiter: Waiter::new(clock) }
    }

    fn change(&self, info: Info) {
        let mut state = self.state.lock().unwrap();
        state.info = info;
        self.tell(&mut state, protocol::EVENT_CARD);
    }

    fn tell(&self, state: &mut State, event: u32) {
        state.events |= event;
        self.line.set(state.events != 0);
    }

    fn submit(&self, state: &mut State, command: u32) -> Option<()> {
        let transfer = state.transfer.clone();
        let len = transfer.count as usize * BLOCK;
        self.memory.find(transfer.address, len)?;
        let data = match command {
            protocol::COMMAND_READ => None,
            protocol::COMMAND_WRITE => {
                let mut data = vec![0; len];
                self.memory.read(transfer.address, &mut data)?;
                Some(data)
            }
            _ => return None,
        };
        state.last_id += 1;
        state.jobs.push_back(Job { id: state.last_id, transfer, data });
        state.awaited = Some(state.last_id);
        state.status = protocol::STATUS_RUNNING;
        self.waiter.wake();
        Some(())
    }

    /// Returns the status, and what was read.
    fn execute(&self, job: Job) -> (u32, Vec<u8>) {
        let mut slot = self.slot.lock().unwrap();
        let number = slot.number;
        let Some(card) = slot.card.as_mut().filter(|_| number == job.transfer.card) else {
            return (protocol::STATUS_REMOVED, Vec::new());
        };
        let Transfer { block, count, .. } = job.transfer;
        let mut read = Vec::new();
        let result = match &job.data {
            Some(data) => card.write(block, data),
            None => {
                read.resize(count as usize * BLOCK, 0);
                card.read(block, &mut read)
            }
        };
        match result {
            Ok(()) => (protocol::STATUS_OK, read),
            Err(error) => {
                eprintln!("simulator: the SD card, {count} blocks from {block} on: {error}");
                (protocol::STATUS_FAILED, Vec::new())
            }
        }
    }
}

impl Device for Reader {
    fn read(&self, offset: u32) -> Option<u32> {
        let state = self.state.lock().unwrap();
        match offset {
            EVENTS => Some(state.events),
            CARD => Some(state.info.number),
            BLOCKS_LOW => Some(state.info.blocks as u32),
            BLOCKS_HIGH => Some((state.info.blocks >> 32) as u32),
            READ_ONLY => Some(state.info.is_read_only.into()),
            STATUS => Some(state.status),
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let state = &mut *self.state.lock().unwrap();
        let transfer = &mut state.transfer;
        match offset {
            ENABLE => state.is_enabled = value & 1 != 0,
            EVENTS => {
                state.events &= !value;
                self.tell(state, 0);
            }
            TRANSFER_CARD => transfer.card = value,
            TRANSFER_BLOCK_LOW => transfer.block = transfer.block >> 32 << 32 | u64::from(value),
            TRANSFER_BLOCK_HIGH => transfer.block = transfer.block & 0xffff_ffff | u64::from(value) << 32,
            TRANSFER_COUNT => transfer.count = value,
            TRANSFER_ADDRESS => transfer.address = value,
            COMMAND => self.submit(state, value)?,
            CANCEL => state.awaited = None,
            _ => return None,
        }
        Some(())
    }

    fn run(&self) {
        loop {
            let mut state = self.state.lock().unwrap();
            if state.stop {
                return;
            }
            let Some(job) = state.jobs.pop_front() else {
                self.waiter.wait(state, FOREVER);
                continue;
            };
            drop(state);
            let (id, address) = (job.id, job.transfer.address);
            let (status, read) = self.execute(job);
            let mut state = self.state.lock().unwrap();
            // With the lock, so that nothing is written once it was given up.
            if state.awaited == Some(id) {
                let _ = self.memory.write(address, &read);
                state.awaited = None;
                state.status = status;
                self.tell(&mut state, protocol::EVENT_DONE);
            }
        }
    }

    fn stop(&self) {
        self.state.lock().unwrap().stop = true;
        self.waiter.wake();
    }
}
