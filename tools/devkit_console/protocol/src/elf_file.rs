/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The ELF file of the program, which may be built again in the meantime.
 */

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::decoder::{Decoder, Message, Program};
use crate::packet;
use crate::wire::Event;

pub struct ElfFile {
    path: PathBuf,
    read: Option<SystemTime>,
}

impl ElfFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path, read: None }
    }

    /// A decoder with the file as it is now, if there is one.
    pub fn decoder(&mut self) -> Decoder {
        Decoder::new(self.changed().unwrap_or_default())
    }

    /// Gives the decoder the file again if `event` tells of another program.
    /// Before it is decoded.
    pub fn update(&mut self, decoder: &mut Decoder, event: &Event) {
        if let Event::Packet { kind: packet::STATUS, content } = event
            && let Some(Message::Status { matches: false, .. }) = decoder.decode(packet::STATUS, content)
            && let Some(program) = self.changed()
        {
            decoder.set_program(program);
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the file is still that of the program that runs.
    pub fn is_of_running(&self, decoder: &Decoder) -> bool {
        self.parse().is_some_and(|program| decoder.runs(&program))
    }

    fn parse(&self) -> Option<Program> {
        Program::parse(&fs::read(&self.path).ok()?).ok()
    }

    fn changed(&mut self) -> Option<Program> {
        let modified = fs::metadata(&self.path).and_then(|metadata| metadata.modified()).ok()?;
        if self.read == Some(modified) {
            return None;
        }
        let program = self.parse()?;
        self.read = Some(modified);
        Some(program)
    }
}
