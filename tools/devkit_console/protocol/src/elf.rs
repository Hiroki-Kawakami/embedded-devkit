/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * 32-bit little-endian ELF files.
 */

const PT_LOAD: u32 = 1;
const SHT_SYMTAB: usize = 2;

pub struct Elf<'a> {
    data: &'a [u8],
    pub entry: u32,
}

/// A part of the file, and where to load it: its physical address.
pub struct Segment<'a> {
    pub address: u32,
    pub data: &'a [u8],
}

impl<'a> Elf<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, String> {
        if data.len() < 52 || data[..6] != *b"\x7fELF\x01\x01" {
            return Err("not a 32-bit little-endian ELF".into());
        }
        let elf = Self { data, entry: 0 };
        Ok(Self { entry: elf.word(0x18)?, ..elf })
    }

    fn bytes(&self, at: usize, len: usize) -> Result<&'a [u8], String> {
        let end = at.checked_add(len).ok_or("the ELF is damaged")?;
        self.data.get(at..end).ok_or_else(|| "the ELF is cut off".into())
    }

    fn word(&self, at: usize) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.bytes(at, 4)?.try_into().unwrap()))
    }

    fn half(&self, at: usize) -> Result<usize, String> {
        Ok(u16::from_le_bytes(self.bytes(at, 2)?.try_into().unwrap()).into())
    }

    /// Without those that have nothing in the file.
    pub fn segments(&self) -> Result<Vec<Segment<'a>>, String> {
        let (table, size, count) = (self.word(0x1c)? as usize, self.half(0x2a)?, self.half(0x2c)?);
        let mut segments = Vec::new();
        for at in (0..count).map(|i| table + i * size) {
            let len = self.word(at + 16)? as usize;
            if self.word(at)? == PT_LOAD && len > 0 {
                let data = self.bytes(self.word(at + 4)? as usize, len)?;
                segments.push(Segment { address: self.word(at + 12)?, data });
            }
        }
        Ok(segments)
    }

    /// Whether the program has something at this virtual address.
    pub fn has(&self, address: u32) -> bool {
        let word = |at| self.word(at).ok();
        let header = || Some((word(0x1c)? as usize, self.half(0x2a).ok()?, self.half(0x2c).ok()?));
        let Some((table, size, count)) = header() else { return false };
        (0..count).map(|i| table + i * size).any(|at| {
            let offset = word(at + 8).and_then(|start| address.checked_sub(start));
            word(at) == Some(PT_LOAD) && offset.is_some_and(|offset| word(at + 20).is_some_and(|len| offset < len))
        })
    }

    /// A word of the header of a section.
    fn section_word(&self, section: usize, index: usize) -> Option<usize> {
        let (table, size) = (self.word(0x20).ok()? as usize, self.half(0x2e).ok()?);
        Some(self.word(table + section * size + index * 4).ok()? as usize)
    }

    fn sections(&self) -> std::ops::Range<usize> {
        0..self.half(0x30).unwrap_or(0)
    }

    /// Whether `name` is at `at` of the strings of a section.
    fn is_name(&self, strings: usize, at: usize, name: &str) -> bool {
        let start = self.section_word(strings, 4).and_then(|start| start.checked_add(at));
        let found = start.and_then(|start| self.bytes(start, name.len() + 1).ok());
        found.is_some_and(|found| found[..name.len()] == *name.as_bytes() && found[name.len()] == 0)
    }

    /// What it is for, as `e_machine` tells.
    pub fn machine(&self) -> usize {
        self.half(0x12).unwrap_or(0)
    }

    pub fn section(&self, name: &str) -> Option<&'a [u8]> {
        self.section_at(name).map(|(_, bytes)| bytes)
    }

    /// With its address.
    pub fn section_at(&self, name: &str) -> Option<(u32, &'a [u8])> {
        let strings = self.half(0x32).ok()?;
        let named = |&s: &usize| self.section_word(s, 0).is_some_and(|at| self.is_name(strings, at, name));
        let section = self.sections().find(named)?;
        let bytes = self.bytes(self.section_word(section, 4)?, self.section_word(section, 5)?).ok()?;
        Some((self.section_word(section, 3)? as u32, bytes))
    }

    pub fn symbol(&self, name: &str) -> Option<u32> {
        let section = self.sections().find(|&s| self.section_word(s, 1) == Some(SHT_SYMTAB))?;
        let (offset, len) = (self.section_word(section, 4)?, self.section_word(section, 5)?);
        let strings = self.section_word(section, 6)?;
        let named = |&at: &usize| self.word(at).is_ok_and(|n| self.is_name(strings, n as usize, name));
        let at = (offset..offset.checked_add(len)?).step_by(16).find(named)?;
        self.word(at + 4).ok()
    }
}
