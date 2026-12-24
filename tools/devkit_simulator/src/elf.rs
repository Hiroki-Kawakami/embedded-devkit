/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * 32-bit little-endian ELF files.
 */

const PT_LOAD: u32 = 1;
const SHT_SYMTAB: u32 = 2;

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

    /// The address of a symbol.
    pub fn symbol(&self, name: &str) -> Option<u32> {
        let (table, size, count) =
            (self.word(0x20).ok()? as usize, self.half(0x2e).ok()?, self.half(0x30).ok()?);
        let field = |section: usize, index: usize| Some(self.word(table + section * size + index * 4).ok()? as usize);
        let section = (0..count).find(|&s| field(s, 1) == Some(SHT_SYMTAB as usize))?;
        let (offset, len, strings) = (field(section, 4)?, field(section, 5)?, field(field(section, 6)?, 4)?);
        (offset..offset + len).step_by(16).find_map(|at| {
            let start = strings + self.word(at).ok()? as usize;
            let found = self.bytes(start, name.len() + 1).ok()?;
            (found[..name.len()] == *name.as_bytes() && found[name.len()] == 0).then(|| self.word(at + 4).ok())?
        })
    }
}
