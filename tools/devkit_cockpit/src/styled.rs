/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Lines for a terminal, as parts that each have one style.
 */

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Tint {
    #[default]
    None,
    Red,
    Green,
    Yellow,
    Blue,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Look {
    pub tint: Tint,
    pub is_bold: bool,
    pub is_dim: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Part {
    pub text: String,
    pub look: Look,
}

impl Look {
    fn change(&mut self, codes: &str) {
        let mut codes = codes.split(';').map(|code| code.parse().unwrap_or(0));
        while let Some(code) = codes.next() {
            match code {
                0 => *self = Self::default(),
                1 => self.is_bold = true,
                2 => self.is_dim = true,
                22 => (self.is_bold, self.is_dim) = (false, false),
                30..=37 => self.tint = tint(code - 30),
                39 => self.tint = Tint::None,
                90..=97 => self.tint = tint(code - 90),
                // One of a palette, whose first are the same.
                38 if codes.next() == Some(5) => self.tint = codes.next().map_or(Tint::None, |code| tint(code % 8)),
                _ => {}
            }
        }
    }
}

fn tint(color: u32) -> Tint {
    match color {
        1 => Tint::Red,
        2 => Tint::Green,
        3 => Tint::Yellow,
        4 | 6 => Tint::Blue,
        _ => Tint::None,
    }
}

/// `look` is that at the end of the line before, and then of this one.
pub fn parts(line: &str, look: &mut Look) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut add = |text: &str, look| {
        if !text.is_empty() {
            parts.push(Part { text: text.into(), look });
        }
    };
    let mut rest = line;
    while let Some((text, escape)) = rest.split_once("\x1b[") {
        add(text, *look);
        let end = escape.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(escape.len());
        if escape[end..].starts_with('m') {
            look.change(&escape[..end]);
        }
        rest = escape.get(end + 1..).unwrap_or("");
    }
    add(rest, *look);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_parted_by_its_styles() {
        let mut look = Look::default();
        let line = "\x1b[1m\x1b[38;5;9merror[E1]\x1b[0m\x1b[1m: no\x1b[0m\x1b[K \x1b[2;36mmore";
        let part = |text: &str, tint, is_bold, is_dim| Part { text: text.into(), look: Look { tint, is_bold, is_dim } };
        let expected = [
            part("error[E1]", Tint::Red, true, false),
            part(": no", Tint::None, true, false),
            part(" ", Tint::None, false, false),
            part("more", Tint::Blue, false, true),
        ];
        assert_eq!(parts(line, &mut look), expected);
        assert_eq!(parts("goes on\x1b[39;22m\x1b[", &mut look), [part("goes on", Tint::Blue, false, true)]);
        assert_eq!(look, Look::default());
    }
}
