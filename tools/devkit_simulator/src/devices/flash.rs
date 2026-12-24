/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A NOR flash, which harts read in the address space, kept in a file.
 */

use std::fs::{File, OpenOptions};
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::bus::Device;
use crate::memory::Memory;
use crate::protocol::{
    FLASH_ADDRESS, FLASH_COMMAND, FLASH_ERASE, FLASH_OFFSET, FLASH_PAGE, FLASH_PROGRAM, FLASH_SECTOR, FLASH_STATUS,
};

const COMMAND: u32 = FLASH_COMMAND as u32;
const OFFSET: u32 = FLASH_OFFSET as u32;
const ADDRESS: u32 = FLASH_ADDRESS as u32;
const STATUS: u32 = FLASH_STATUS as u32;

const ERASED: u8 = 0xff;

/// The contents of a flash, across resets and runs.
pub struct FlashFile {
    file: File,
    len: usize,
}

impl FlashFile {
    /// Of `len` bytes. What the file does not have is erased.
    pub fn open(path: &Path, len: usize) -> Result<Self, String> {
        let error = |e: std::io::Error| format!("{}: {e}", path.display());
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map_err(error)?;
        let old = file.metadata().map_err(error)?.len() as usize;
        if old < len {
            file.write_all_at(&vec![ERASED; len - old], old as u64).map_err(error)?;
        }
        Ok(Self { file, len })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn read(&self) -> Result<Vec<u8>, String> {
        let mut data = vec![0; self.len];
        self.file.read_exact_at(&mut data, 0).map_err(|e| format!("cannot read the flash: {e}"))?;
        Ok(data)
    }
}

#[derive(Default)]
struct Registers {
    offset: u32,
    address: u32,
    status: u32,
}

pub struct Flash {
    file: Arc<FlashFile>,
    memory: Arc<Memory>,
    /// Where the flash is in the address space.
    start: u32,
    registers: Mutex<Registers>,
}

impl Flash {
    /// `memory` has the contents of `file` at `start`.
    pub fn new(file: Arc<FlashFile>, memory: Arc<Memory>, start: u32) -> Self {
        Self { file, memory, start, registers: Mutex::default() }
    }

    fn execute(&self, command: u32, registers: &Registers) -> Option<()> {
        let offset = registers.offset as usize;
        let len = match command {
            FLASH_ERASE => FLASH_SECTOR,
            FLASH_PROGRAM => FLASH_PAGE,
            _ => return None,
        };
        if !offset.is_multiple_of(len) || offset + len > self.file.len {
            return None;
        }
        let at = self.start + registers.offset;
        let mut data = vec![ERASED; len];
        if command == FLASH_PROGRAM {
            let mut old = vec![0; len];
            self.memory.read(at, &mut old)?;
            self.memory.read(registers.address, &mut data)?;
            data.iter_mut().zip(old).for_each(|(new, old)| *new &= old);
        }
        self.memory.write(at, &data)?;
        self.file.file.write_all_at(&data, offset as u64).inspect_err(|e| eprintln!("simulator: flash: {e}")).ok()
    }
}

impl Device for Flash {
    fn read(&self, offset: u32) -> Option<u32> {
        let registers = self.registers.lock().unwrap();
        match offset {
            OFFSET => Some(registers.offset),
            ADDRESS => Some(registers.address),
            STATUS => Some(registers.status),
            _ => None,
        }
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        let mut registers = self.registers.lock().unwrap();
        match offset {
            COMMAND => registers.status = self.execute(value, &registers).is_some().into(),
            OFFSET => registers.offset = value,
            ADDRESS => registers.address = value,
            _ => return None,
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u32 = 0x4000_0000;
    const RAM: u32 = 0x8000_0000;

    #[test]
    fn programs_and_erases_what_the_file_keeps() {
        let path = std::env::temp_dir().join(format!("devkit-simulator-flash-{}", std::process::id()));
        let file = Arc::new(FlashFile::open(&path, 0x2000).unwrap());
        let mut memory = Memory::new();
        memory.add(START, 0x2000, false).unwrap();
        memory.add(RAM, 0x1000, true).unwrap();
        memory.write(START, &file.read().unwrap()).unwrap();
        let memory = Arc::new(memory);
        let flash = Flash::new(file, memory.clone(), START);
        let run = |command, offset| {
            flash.write(OFFSET, offset).unwrap();
            flash.write(ADDRESS, RAM).unwrap();
            flash.write(COMMAND, command).unwrap();
            flash.read(STATUS).unwrap()
        };

        memory.write(RAM, &[0x0f; FLASH_PAGE]).unwrap();
        assert_eq!(run(FLASH_PROGRAM, 0x1100), 1);
        memory.write(RAM, &[0x3c; FLASH_PAGE]).unwrap();
        assert_eq!(run(FLASH_PROGRAM, 0x1100), 1);
        let mut out = [0; 2];
        memory.read(START + 0x10ff, &mut out).unwrap();
        assert_eq!(out, [0xff, 0x0c]);
        assert_eq!([run(FLASH_PROGRAM, 0x1180), run(FLASH_ERASE, 0x2000), run(3, 0)], [0, 0, 0]);

        assert_eq!(FlashFile::open(&path, 0x2000).unwrap().read().unwrap()[0x10ff..0x1101], [0xff, 0x0c]);
        assert_eq!(run(FLASH_ERASE, 0x1000), 1);
        assert!(FlashFile::open(&path, 0x3000).unwrap().read().unwrap().iter().all(|&b| b == ERASED));
        std::fs::remove_file(path).unwrap();
    }
}
