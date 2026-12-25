/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The ELF file of the program, which may be built again in the meantime.
 */

use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use devkit_console::decoder::{Decoder, Message, Program};
use devkit_console::protocol;
use devkit_console::wire::Event;

pub struct ElfFile {
    path: Option<PathBuf>,
    read: Option<SystemTime>,
}

impl ElfFile {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self { path, read: None }
    }

    /// A decoder with the file as it is now, if there is one.
    pub fn decoder(&mut self) -> Decoder {
        Decoder::new(self.changed().unwrap_or_default())
    }

    /// Gives the decoder the file again if `event` tells of another program.
    /// Before it is decoded.
    pub fn update(&mut self, decoder: &mut Decoder, event: &Event) {
        if let Event::Packet { kind: protocol::STATUS, content } = event
            && let Some(Message::Status { matches: false, .. }) = decoder.decode(protocol::STATUS, content)
            && let Some(program) = self.changed()
        {
            decoder.set_program(program);
        }
    }

    fn changed(&mut self) -> Option<Program> {
        let path = self.path.as_ref()?;
        let modified = fs::metadata(path).and_then(|metadata| metadata.modified()).ok()?;
        if self.read == Some(modified) {
            return None;
        }
        let program = Program::parse(&fs::read(path).ok()?).ok()?;
        self.read = Some(modified);
        Some(program)
    }
}
