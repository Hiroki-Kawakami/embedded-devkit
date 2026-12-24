/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Pixels in the memory of the program, and as words of ARGB8888.
 */

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Argb8888,
    Rgb888,
    Bgr888,
    Rgb565,
    A8,
}

const OPAQUE: u32 = 0xff00_0000;

pub fn argb([a, r, g, b]: [u8; 4]) -> u32 {
    u32::from_be_bytes([a, r, g, b])
}

fn from_565(word: u16) -> u32 {
    let word = u32::from(word);
    let (r, g, b) = (word >> 11, word >> 5 & 0x3f, word & 0x1f);
    OPAQUE | (r << 3 | r >> 2) << 16 | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2)
}

fn to_565(argb: u32) -> u16 {
    (argb >> 8 & 0xf800 | argb >> 5 & 0x07e0 | argb >> 3 & 0x001f) as u16
}

impl Format {
    pub fn bytes(self) -> usize {
        match self {
            Self::Argb8888 => 4,
            Self::Rgb888 | Self::Bgr888 => 3,
            Self::Rgb565 => 2,
            Self::A8 => 1,
        }
    }

    /// Appends the pixels of `row` to `out`. Those of `A8` are black. With
    /// `byte_swap`, the bytes of `Argb8888` and `Rgb565` are the other way
    /// around.
    pub fn decode(self, row: &[u8], byte_swap: bool, out: &mut Vec<u32>) {
        let pixels = row.chunks_exact(self.bytes());
        match (self, byte_swap) {
            (Self::Argb8888, false) => out.extend(pixels.map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]]))),
            (Self::Argb8888, true) => out.extend(pixels.map(|p| u32::from_be_bytes([p[0], p[1], p[2], p[3]]))),
            (Self::Rgb888, _) => out.extend(pixels.map(|p| argb([0xff, p[0], p[1], p[2]]))),
            (Self::Bgr888, _) => out.extend(pixels.map(|p| argb([0xff, p[2], p[1], p[0]]))),
            (Self::Rgb565, false) => out.extend(pixels.map(|p| from_565(u16::from_le_bytes([p[0], p[1]])))),
            (Self::Rgb565, true) => out.extend(pixels.map(|p| from_565(u16::from_be_bytes([p[0], p[1]])))),
            (Self::A8, _) => out.extend(pixels.map(|p| u32::from(p[0]) << 24)),
        }
    }

    /// Fills `row` with `pixels`.
    pub fn encode(self, pixels: &[u32], row: &mut [u8]) {
        let out = row.chunks_exact_mut(self.bytes()).zip(pixels);
        match self {
            Self::Argb8888 => out.for_each(|(p, v)| p.copy_from_slice(&v.to_le_bytes())),
            Self::Rgb888 => out.for_each(|(p, v)| p.copy_from_slice(&v.to_be_bytes()[1..])),
            Self::Bgr888 => out.for_each(|(p, v)| p.copy_from_slice(&v.to_le_bytes()[..3])),
            Self::Rgb565 => out.for_each(|(p, &v)| p.copy_from_slice(&to_565(v).to_le_bytes())),
            Self::A8 => out.for_each(|(p, v)| p[0] = (v >> 24) as u8),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_are_as_they_are_named() {
        let pixel = 0x80ff_4a21;
        let cases: [(Format, &[u8], u32); 5] = [
            (Format::Argb8888, &[0x21, 0x4a, 0xff, 0x80], pixel),
            (Format::Rgb888, &[0xff, 0x4a, 0x21], pixel | OPAQUE),
            (Format::Bgr888, &[0x21, 0x4a, 0xff], pixel | OPAQUE),
            (Format::Rgb565, &[0x44, 0xfa], 0xffff_4921),
            (Format::A8, &[0x80], 0x8000_0000),
        ];
        for (format, bytes, decoded) in cases {
            let mut row = vec![0; format.bytes()];
            format.encode(&[pixel], &mut row);
            assert_eq!(row, bytes, "{format:?}");
            let mut out = Vec::new();
            format.decode(&row, false, &mut out);
            assert_eq!(out, [decoded], "{format:?}");
        }
    }

    #[test]
    fn swapped_bytes_are_put_in_order() {
        let mut out = Vec::new();
        Format::Argb8888.decode(&[0x80, 0xff, 0x4a, 0x21], true, &mut out);
        Format::Rgb565.decode(&[0xf8, 0x00], true, &mut out);
        assert_eq!(out, [0x80ff_4a21, 0xffff_0000]);
    }
}
