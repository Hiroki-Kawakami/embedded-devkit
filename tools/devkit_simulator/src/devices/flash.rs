/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A NOR flash, which harts read in the address space, saved in a file.
 */

use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::bus::Device;
use crate::image::FlashImage;
use crate::memory::Memory;
use crate::part::{Board, Part};
use crate::protocol::{
    FLASH_ADDRESS, FLASH_COMMAND, FLASH_ERASE, FLASH_OFFSET, FLASH_PAGE, FLASH_PROGRAM, FLASH_SECTOR, FLASH_STATUS,
};

const COMMAND: u32 = FLASH_COMMAND as u32;
const OFFSET: u32 = FLASH_OFFSET as u32;
const ADDRESS: u32 = FLASH_ADDRESS as u32;
const STATUS: u32 = FLASH_STATUS as u32;

const ERASED: u8 = 0xff;

#[derive(Default)]
struct Store {
    file: Option<PathBuf>,
    /// Where the flash is in the address space.
    start: u32,
    /// Empty before the first load, and without a flash.
    data: Vec<u8>,
    is_changed: bool,
}

impl Store {
    fn write(&mut self, offset: usize, data: &[u8]) {
        let old = &mut self.data[offset..offset + data.len()];
        self.is_changed |= old != data;
        old.copy_from_slice(data);
    }
}

pub struct Flash {
    store: Arc<Mutex<Store>>,
}

impl Flash {
    /// `file` is read at the first load, and only written by `save`.
    pub fn new(file: Option<PathBuf>) -> Self {
        Self { store: Arc::new(Mutex::new(Store { file, ..Default::default() })) }
    }

    /// Writes what `image` has, and leaves the rest as programs left it, unless
    /// the size or the partition table has changed. Without an image, there is
    /// no flash, and the file stays as it is.
    pub fn load(&self, image: Option<&FlashImage>) -> Result<(), String> {
        let mut store = self.store.lock().unwrap();
        let Some(image) = image else {
            store.data.clear();
            return Ok(());
        };
        store.start = image.start;
        if let (Some(file), true) = (&store.file, store.data.is_empty()) {
            store.data = match std::fs::read(file) {
                Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
                read => read.map_err(|e| format!("cannot read the flash: {}: {e}", file.display()))?,
            };
        }
        let table = &image.table;
        if store.data.len() != image.len || !store.data[table.offset..].starts_with(&table.data) {
            store.data = vec![ERASED; image.len];
            store.is_changed = true;
        }
        for content in [table].into_iter().chain(&image.contents) {
            let mut data = content.data.clone();
            data.resize(content.len, ERASED);
            store.write(content.offset, &data);
        }
        Ok(())
    }

    /// Replaces the file as a whole, if the contents are not those that were
    /// loaded or saved last. Others may have saved theirs meanwhile.
    pub fn save(&self) -> Result<(), String> {
        let mut store = self.store.lock().unwrap();
        let Some(file) = store.file.as_ref().filter(|_| store.is_changed && !store.data.is_empty()) else {
            return Ok(());
        };
        let mut new = file.clone().into_os_string();
        new.push(format!(".{}", std::process::id()));
        std::fs::write(&new, &store.data)
            .and_then(|()| std::fs::rename(&new, file))
            .map_err(|e| format!("cannot save the flash: {}: {e}", file.display()))?;
        store.is_changed = false;
        Ok(())
    }

    /// Empty without a flash.
    pub fn contents(&self) -> Vec<u8> {
        self.store.lock().unwrap().data.clone()
    }
}

impl Part for Flash {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let store = self.store.lock().unwrap();
        if !store.data.is_empty() {
            board.memory.write(store.start, &store.data).ok_or("the flash is in no memory")?;
        }
        let registers = Mutex::default();
        Ok(Arc::new(Controller { store: self.store.clone(), memory: board.memory, registers }))
    }
}

#[derive(Default)]
struct Registers {
    offset: u32,
    address: u32,
    status: u32,
}

struct Controller {
    store: Arc<Mutex<Store>>,
    memory: Arc<Memory>,
    registers: Mutex<Registers>,
}

impl Controller {
    fn execute(&self, command: u32, registers: &Registers) -> Option<()> {
        let mut store = self.store.lock().unwrap();
        let offset = registers.offset as usize;
        let len = match command {
            FLASH_ERASE => FLASH_SECTOR,
            FLASH_PROGRAM => FLASH_PAGE,
            _ => return None,
        };
        if !offset.is_multiple_of(len) || offset + len > store.data.len() {
            return None;
        }
        let at = store.start + registers.offset;
        let mut data = vec![ERASED; len];
        if command == FLASH_PROGRAM {
            let mut old = vec![0; len];
            self.memory.read(at, &mut old)?;
            self.memory.read(registers.address, &mut data)?;
            data.iter_mut().zip(old).for_each(|(new, old)| *new &= old);
        }
        self.memory.write(at, &data)?;
        store.write(offset, &data);
        Some(())
    }
}

impl Device for Controller {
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
    use crate::bus::Line;
    use crate::image::Content;

    const START: u32 = 0x4000_0000;
    const RAM: u32 = 0x8000_0000;

    struct TestLine;

    impl Line for TestLine {
        fn set(&self, _: bool) {}
    }

    fn image(len: usize, table: &[u8], data: &[u8]) -> FlashImage {
        let content = |offset, data: &[u8]| Content { offset, len: FLASH_SECTOR, data: data.to_vec() };
        FlashImage { start: START, len, table: content(0, table), contents: vec![content(0x1000, data)] }
    }

    #[test]
    fn programs_and_erases_what_the_file_gets() {
        let path = std::env::temp_dir().join(format!("devkit-simulator-flash-{}", std::process::id()));
        let saved = || std::fs::read(&path).unwrap();
        let mut memory = Memory::new();
        memory.add(START, 0x3000, false).unwrap();
        memory.add(RAM, 0x1000, true).unwrap();
        let memory = Arc::new(memory);
        let flash = Flash::new(Some(path.clone()));
        flash.load(Some(&image(0x3000, b"table", b"data"))).unwrap();
        let other = Flash::new(Some(path.clone()));
        other.load(Some(&image(0x3000, b"table", b"data"))).unwrap();
        let board = Board { memory: memory.clone(), clock: Arc::default(), line: Box::new(TestLine) };
        let controller = flash.start(board).unwrap();
        let run = |command, offset| {
            controller.write(OFFSET, offset).unwrap();
            controller.write(ADDRESS, RAM).unwrap();
            controller.write(COMMAND, command).unwrap();
            controller.read(STATUS).unwrap()
        };

        memory.write(RAM, &[0x0f; FLASH_PAGE]).unwrap();
        assert_eq!(run(FLASH_PROGRAM, 0x2100), 1);
        memory.write(RAM, &[0x3c; FLASH_PAGE]).unwrap();
        assert_eq!(run(FLASH_PROGRAM, 0x2100), 1);
        let mut out = [0; 2];
        memory.read(START + 0x20ff, &mut out).unwrap();
        assert_eq!(out, [0xff, 0x0c]);
        assert_eq!([run(FLASH_PROGRAM, 0x2180), run(FLASH_ERASE, 0x3000), run(3, 0)], [0, 0, 0]);
        assert!(!path.exists());
        flash.save().unwrap();
        assert_eq!(saved(), flash.contents());

        // The last one wins, but only if it has something to save.
        other.save().unwrap();
        assert_eq!(saved()[0x2100], ERASED);
        flash.save().unwrap();
        assert_eq!(saved()[0x2100], ERASED);
        memory.write(RAM, &[0x04; FLASH_PAGE]).unwrap();
        assert_eq!(run(FLASH_PROGRAM, 0x2200), 1);
        flash.save().unwrap();
        assert_eq!(saved(), flash.contents());

        // As another run finds it.
        let next = Flash::new(Some(path.clone()));
        next.load(Some(&image(0x3000, b"table", b"new"))).unwrap();
        next.save().unwrap();
        let contents = saved();
        assert_eq!((&contents[0x1000..0x1004], &contents[0x20ff..0x2101]), (&b"new\xff"[..], &[0xff, 0x0c][..]));
        // A program that is loaded later gets what this one had, not the file.
        flash.load(Some(&image(0x3000, b"table", b""))).unwrap();
        assert_eq!(flash.contents()[0x2200], 0x04);
        next.load(Some(&image(0x3000, b"other", b""))).unwrap();
        next.save().unwrap();
        assert!(saved()[5..].iter().all(|&b| b == ERASED));
        next.load(Some(&image(0x4000, b"other", b""))).unwrap();
        next.save().unwrap();
        assert_eq!(saved().len(), 0x4000);
        std::fs::remove_file(path).unwrap();
    }
}
