/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The files that the simulator runs: a program, what its flash has, and the
 * machine it is for. See docs/simulator.md.
 */

use crate::riscv::Isa;

const FORMAT: &str = "devkit-simulator 1";

/// What a part of the flash has before the program starts.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Content {
    pub offset: usize,
    /// What is not in `data` is erased.
    pub len: usize,
    pub data: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FlashImage {
    pub start: u32,
    pub len: usize,
    /// The partition table. A flash with another one is erased.
    pub table: Content,
    pub contents: Vec<Content>,
}

pub struct Image {
    pub isa: Isa,
    pub cores: usize,
    /// The addresses and sizes of the memories that programs can write to.
    pub ram: Vec<(u32, usize)>,
    pub flash: Option<FlashImage>,
    pub elf: Vec<u8>,
}

fn number(text: &str) -> Result<usize, String> {
    let parsed = match text.strip_prefix("0x") {
        Some(hex) => usize::from_str_radix(hex, 16),
        None => text.parse(),
    };
    parsed.map_err(|_| format!("`{text}` is not a number"))
}

fn address(value: usize) -> Result<u32, String> {
    value.try_into().map_err(|_| format!("{value:#x} is not an address of 32 bits"))
}

fn take<'a>(data: &mut &'a [u8], len: usize) -> Result<&'a [u8], String> {
    data.split_off(..len).ok_or_else(|| "the file is cut off".into())
}

impl Image {
    /// Lines up to an empty one, then the data that they tell the sizes of, in
    /// the same order.
    pub fn parse(file: &[u8]) -> Result<Self, String> {
        let end = file.windows(2).position(|w| w == b"\n\n").ok_or("not a file for the simulator")?;
        let header = str::from_utf8(&file[..end]).map_err(|_| "not a file for the simulator")?;
        let mut rest = &file[end + 2..];
        let mut lines = header.lines();
        if lines.next() != Some(FORMAT) {
            return Err(format!("not a file for this simulator, which reads `{FORMAT}`"));
        }

        let (mut isa, mut cores, mut ram, mut elf) = (None, None, Vec::new(), None);
        let (mut flash, mut table, mut contents) = (None, None, Vec::new());
        for line in lines {
            let error = || format!("cannot read `{line}`");
            let (name, values) = line.split_once(' ').ok_or_else(error)?;
            if name == "isa" {
                isa = Some(values.parse()?);
                continue;
            }
            let values = values.split(' ').map(number).collect::<Result<Vec<_>, _>>()?;
            match (name, &values[..]) {
                ("cores", &[count]) if count > 0 => cores = Some(count),
                ("ram", &[start, len]) => ram.push((address(start)?, len)),
                ("flash", &[start, len]) => flash = Some((address(start)?, len)),
                ("table" | "data", &[offset, len, size]) if size <= len => {
                    let content = Content { offset, len, data: take(&mut rest, size)?.to_vec() };
                    if name == "table" {
                        table = Some(content);
                    } else {
                        contents.push(content);
                    }
                }
                ("elf", &[size]) => elf = Some(take(&mut rest, size)?.to_vec()),
                _ => return Err(error()),
            }
        }

        let flash = match (flash, table) {
            (Some((start, len)), Some(table)) => Some(FlashImage { start, len, table, contents }),
            (None, None) if contents.is_empty() => None,
            _ => return Err("a flash needs a table, and data a flash".into()),
        };
        if let Some(flash) = &flash {
            let fits = |c: &Content| c.offset.checked_add(c.len).is_some_and(|end| end <= flash.len);
            if !fits(&flash.table) || !flash.contents.iter().all(fits) {
                return Err("there is data beyond the flash".into());
            }
        }
        Ok(Self {
            isa: isa.ok_or("there is no isa")?,
            cores: cores.ok_or("there are no cores")?,
            ram,
            flash,
            elf: elf.ok_or("there is no elf")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "devkit-simulator 1\nisa rv32imac\ncores 2\nram 0x80000000 0x1000\n";

    #[test]
    fn data_follows_in_the_order_of_the_lines() {
        let flash = "flash 0x40000000 0x3000\ntable 0x0 0x1000 2\ndata 0x2000 4096 3\n";
        let file = [HEADER, flash, "elf 5\n\ntb", "dat", "\n\nelf"].concat();
        let image = Image::parse(file.as_bytes()).unwrap();
        assert_eq!((image.cores, image.ram, &image.elf[..]), (2, vec![(0x8000_0000, 0x1000)], &b"\n\nelf"[..]));
        let content = |offset, data: &[u8]| Content { offset, len: 0x1000, data: data.to_vec() };
        let contents = vec![content(0x2000, b"dat")];
        let flash = FlashImage { start: 0x4000_0000, len: 0x3000, table: content(0, b"tb"), contents };
        assert_eq!(image.flash, Some(flash));
    }

    #[test]
    fn a_damaged_file_is_an_error() {
        let parse = |rest: &str| Image::parse([HEADER, rest].concat().as_bytes()).map(|_| ());
        assert_eq!(parse("elf 1\n\nx"), Ok(()));
        for rest in [
            "elf 1\n",
            "elf 2\n\nx",
            "elf x\n\nx",
            "\n",
            "elf 1\nother 1\n\nx",
            "elf 1\ndata 0 1 1\n\nxx",
            "elf 1\nflash 0 0x1000\n\nx",
            "elf 1\nflash 0 0x1000\ntable 0x1000 1 1\n\nxx",
            "elf 1\nflash 0 0x1000\ntable 0 1 2\n\nxxx",
        ] {
            assert!(parse(rest).is_err(), "{rest}");
        }
        assert!(Image::parse(b"\x7fELF\n\n").is_err());
    }
}
