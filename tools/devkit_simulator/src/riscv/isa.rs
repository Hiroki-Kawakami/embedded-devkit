/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Which extensions the harts have. Instructions of others are illegal.
 */

use std::str::FromStr;

/// Zicsr and Zifencei are always there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Isa {
    pub m: bool,
    pub a: bool,
    pub f: bool,
    pub c: bool,
}

impl Isa {
    /// As `misa` has it.
    pub fn misa(self) -> u32 {
        let extension = |on: bool, letter: u8| u32::from(on) << (letter - b'a');
        1 << 30
            | extension(true, b'i')
            | extension(self.m, b'm')
            | extension(self.a, b'a')
            | extension(self.f, b'f')
            | extension(self.c, b'c')
    }
}

impl FromStr for Isa {
    type Err = String;

    /// Such as `rv32imac`.
    fn from_str(name: &str) -> Result<Self, String> {
        let letters = name.strip_prefix("rv32i").ok_or_else(|| format!("ISA `{name}`: expected rv32i..."))?;
        let mut isa = Self::default();
        for letter in letters.chars() {
            match letter {
                'm' => isa.m = true,
                'a' => isa.a = true,
                'f' => isa.f = true,
                'c' => isa.c = true,
                _ => return Err(format!("ISA `{name}`: there is no extension `{letter}`")),
            }
        }
        Ok(isa)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names() {
        assert_eq!("rv32imac".parse(), Ok(Isa { m: true, a: true, f: false, c: true }));
        assert_eq!("rv32i".parse(), Ok(Isa::default()));
        assert!("rv32imacv".parse::<Isa>().is_err());
        assert!("rv64i".parse::<Isa>().is_err());
    }
}
