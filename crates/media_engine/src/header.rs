/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The headers of baseline JPEG files, up to the scan.
 */

use alloc::vec::Vec;

use devkit::Zeroable;

use crate::error::{Error, Result};

const MAX_TABLES: usize = 4;
/// What decoders take.
const MAX_SIZE: u16 = (1 << 14) - 1;

const ZIGZAG: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47,
    55, 62, 63,
];

const LUMA_DC_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
const CHROMA_DC_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
const DC_VALUES: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const LUMA_AC_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d];
const CHROMA_AC_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];
const LUMA_AC_VALUES: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07, 0x22, 0x71, 0x14,
    0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0, 0x24, 0x33, 0x62, 0x72, 0x82, 0x09,
    0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a,
    0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65,
    0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88,
    0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9,
    0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca,
    0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea,
    0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
];
const CHROMA_AC_VALUES: [u8; 162] = [
    0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71, 0x13, 0x22, 0x32,
    0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0, 0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16,
    0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39,
    0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64,
    0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86,
    0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7,
    0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8,
    0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9,
    0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sampling {
    Gray,
    Yuv444,
    Yuv422,
    Yuv420,
}

/// What a file says about its picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Header {
    pub width: u16,
    pub height: u16,
    /// In whole MCUs, which is what a decoder writes.
    pub padded_width: u16,
    pub padded_height: u16,
    /// The width and height of an MCU.
    pub mcu: (u8, u8),
    pub sampling: Sampling,
    /// Where the marker of the scan is.
    pub(crate) scan: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Component {
    pub id: u8,
    pub h: u8,
    pub v: u8,
    pub quantization: u8,
}

/// What a decoder needs beside the `Header`.
pub(crate) struct Tables {
    pub components: [Component; MAX_TABLES],
    pub component_count: usize,
    pub quantization: [[u32; 64]; MAX_TABLES],
    /// DC and AC, each for luma and chroma.
    pub huffman_bits: [[[u8; 16]; 2]; 2],
    pub huffman_values: [[[u8; 162]; 2]; 2],
    pub restart_interval: u16,
}

unsafe impl Zeroable for Tables {}

impl Header {
    /// `data` is the file, or its start, in as many pieces as it is held in.
    pub fn parse(data: &[&[u8]]) -> Result<Self> {
        read(data, None)
    }
}

/// The pieces are joined only if the header does not end in the first one.
pub(crate) fn read(data: &[&[u8]], mut tables: Option<&mut Tables>) -> Result<Header> {
    let mut joined = Vec::new();
    let mut result = Err(Error::InvalidArgument);
    for (n, piece) in data.iter().enumerate() {
        result = if n == 0 {
            parse(piece, tables.as_deref_mut())
        } else {
            if n == 1 {
                joined.try_reserve(data[0].len()).map_err(|_| Error::NoMemory)?;
                joined.extend_from_slice(data[0]);
            }
            joined.try_reserve(piece.len()).map_err(|_| Error::NoMemory)?;
            joined.extend_from_slice(piece);
            parse(&joined, tables.as_deref_mut())
        };
        if !matches!(result, Err(Error::InvalidArgument)) {
            break;
        }
    }
    result
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn u8(&mut self) -> Result<u8> {
        let byte = *self.data.get(self.at).ok_or(Error::InvalidArgument)?;
        self.at += 1;
        Ok(byte)
    }

    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes([self.u8()?, self.u8()?]))
    }

    /// How much of a segment follows its length.
    fn length(&mut self) -> Result<usize> {
        let left = usize::from(self.u16()?).checked_sub(2);
        left.filter(|&n| n <= self.data.len() - self.at).ok_or(Error::InvalidArgument)
    }
}

fn parse(data: &[u8], mut tables: Option<&mut Tables>) -> Result<Header> {
    let mut r = Reader { data, at: 0 };
    let (mut frame, mut quantization, mut huffman) = (None, 0u8, false);
    if let Some(t) = tables.as_deref_mut() {
        t.restart_interval = 0;
    }
    let scan = loop {
        match r.u16()? {
            0xffe0..=0xffef | 0xfffe => {
                let length = r.length()?;
                r.at += length;
            }
            0xffdb => quantization |= quantization_tables(&mut r, tables.as_deref_mut())?,
            0xffc0 => frame = Some(frame_header(&mut r, tables.as_deref_mut())?),
            0xffc4 => {
                huffman_tables(&mut r, tables.as_deref_mut())?;
                huffman = true;
            }
            0xffc1..=0xffc3 | 0xffc5..=0xffc7 | 0xffc9..=0xffcb | 0xffcd..=0xffcf => return Err(Error::Unsupported),
            0xffdd => {
                if r.length()? != 2 {
                    return Err(Error::InvalidArgument);
                }
                let interval = r.u16()?;
                if let Some(t) = tables.as_deref_mut() {
                    t.restart_interval = interval;
                }
            }
            0xffda => break r.at - 2,
            // Any number of 0xff may come before a marker.
            0xffff => r.at -= 1,
            _ => {}
        }
    };
    let (header, used) = frame.ok_or(Error::InvalidArgument)?;
    if quantization & used != used {
        return Err(Error::InvalidArgument);
    }
    // As in the frames of motion JPEG.
    if !huffman && let Some(t) = tables {
        t.huffman_bits = [[LUMA_DC_BITS, CHROMA_DC_BITS], [LUMA_AC_BITS, CHROMA_AC_BITS]];
        for values in &mut t.huffman_values[0] {
            values[..DC_VALUES.len()].copy_from_slice(&DC_VALUES);
        }
        t.huffman_values[1] = [LUMA_AC_VALUES, CHROMA_AC_VALUES];
    }
    Ok(Header { scan, ..header })
}

/// Which tables there are.
fn quantization_tables(r: &mut Reader<'_>, mut tables: Option<&mut Tables>) -> Result<u8> {
    let end = r.length()? + r.at;
    let mut seen = 0;
    while r.at < end {
        let info = r.u8()?;
        let (precision, id) = (info >> 4, usize::from(info & 0xf));
        if id >= MAX_TABLES || precision > 1 {
            return Err(Error::InvalidArgument);
        }
        for &at in &ZIGZAG {
            let q = if precision == 1 { r.u16()? } else { u16::from(r.u8()?) };
            if let Some(t) = tables.as_deref_mut() {
                t.quantization[id][usize::from(at)] = u32::from(q);
            }
        }
        seen |= 1 << id;
    }
    if r.at == end { Ok(seen) } else { Err(Error::InvalidArgument) }
}

/// The header but for its `scan`, and which quantization tables it uses.
fn frame_header(r: &mut Reader<'_>, tables: Option<&mut Tables>) -> Result<(Header, u8)> {
    let end = r.length()? + r.at;
    if r.u8()? != 8 {
        return Err(Error::Unsupported);
    }
    let (height, width) = (r.u16()?, r.u16()?);
    let count = usize::from(r.u8()?);
    if !matches!(count, 1 | 3) {
        return Err(Error::Unsupported);
    }
    let mut components = [Component::default(); MAX_TABLES];
    let mut used = 0;
    for c in &mut components[..count] {
        let id = r.u8()?;
        let factors = r.u8()?;
        *c = Component { id, h: factors >> 4, v: factors & 0xf, quantization: r.u8()? };
        if usize::from(c.quantization) >= MAX_TABLES {
            return Err(Error::InvalidArgument);
        }
        used |= 1 << c.quantization;
    }
    if r.at > end {
        return Err(Error::InvalidArgument);
    }
    r.at = end;

    let factors = components.map(|c| (c.h, c.v));
    let sampling = match factors[..count] {
        // Whatever its factors are, a single component comes block by block.
        [_] => Sampling::Gray,
        [(1, 1), (1, 1), (1, 1)] => Sampling::Yuv444,
        [(2, 1), (1, 1), (1, 1)] => Sampling::Yuv422,
        [(2, 2), (1, 1), (1, 1)] => Sampling::Yuv420,
        _ => return Err(Error::Unsupported),
    };
    if sampling == Sampling::Gray {
        (components[0].h, components[0].v) = (1, 1);
    }
    let mcu = (components[0].h * 8, components[0].v * 8);
    let padded = |size: u16, unit: u8| {
        let padded = (1..=MAX_SIZE).contains(&size).then(|| size.next_multiple_of(u16::from(unit)));
        padded.filter(|&size| size <= MAX_SIZE).ok_or(Error::InvalidArgument)
    };
    let (padded_width, padded_height) = (padded(width, mcu.0)?, padded(height, mcu.1)?);
    if let Some(t) = tables {
        (t.components, t.component_count) = (components, count);
    }
    Ok((Header { width, height, padded_width, padded_height, mcu, sampling, scan: 0 }, used))
}

fn huffman_tables(r: &mut Reader<'_>, mut tables: Option<&mut Tables>) -> Result<()> {
    let end = r.length()? + r.at;
    while r.at < end {
        let info = r.u8()?;
        let (class, id) = (usize::from(info >> 4), usize::from(info & 0xf));
        if class > 1 || id > 1 {
            return Err(Error::InvalidArgument);
        }
        let mut bits = [0; 16];
        for b in &mut bits {
            *b = r.u8()?;
        }
        let count = bits.iter().map(|&b| usize::from(b)).sum::<usize>();
        let limit = if class == 0 { DC_VALUES.len() } else { LUMA_AC_VALUES.len() };
        let values = r.data.get(r.at..r.at + count).filter(|_| count <= limit).ok_or(Error::InvalidArgument)?;
        r.at += count;
        if let Some(t) = tables.as_deref_mut() {
            t.huffman_bits[class][id] = bits;
            t.huffman_values[class][id][..count].copy_from_slice(values);
        }
    }
    if r.at == end { Ok(()) } else { Err(Error::InvalidArgument) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(marker: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![0xff, marker];
        out.extend_from_slice(&(body.len() as u16 + 2).to_be_bytes());
        out.extend_from_slice(body);
        out
    }

    fn quantization(id: u8) -> Vec<u8> {
        let mut body = vec![id];
        body.extend(1..=64);
        segment(0xdb, &body)
    }

    fn frame(width: u16, height: u16, factors: &[u8]) -> Vec<u8> {
        let mut body = vec![8];
        body.extend_from_slice(&height.to_be_bytes());
        body.extend_from_slice(&width.to_be_bytes());
        body.push(factors.len() as u8);
        for (n, &f) in factors.iter().enumerate() {
            body.extend_from_slice(&[n as u8 + 1, f, u8::from(n > 0)]);
        }
        segment(0xc0, &body)
    }

    fn file(segments: &[Vec<u8>]) -> Vec<u8> {
        let mut out = vec![0xff, 0xd8];
        out.extend(segments.iter().flatten());
        out.extend(segment(0xda, &[1, 1, 0, 0, 63, 0]));
        out
    }

    fn picture(width: u16, height: u16, factors: &[u8]) -> Vec<u8> {
        file(&[segment(0xe0, b"JFIF\0"), quantization(0), quantization(1), frame(width, height, factors)])
    }

    fn tables(data: &[&[u8]]) -> (Header, Box<Tables>) {
        let mut tables = unsafe { Box::<Tables>::new_zeroed().assume_init() };
        (read(data, Some(&mut tables)).unwrap(), tables)
    }

    #[test]
    fn sizes_round_up_to_whole_mcus() {
        for (factors, mcu, padded, sampling) in [
            (&[0x22, 0x11, 0x11][..], (16, 16), (112, 48), Sampling::Yuv420),
            (&[0x21, 0x11, 0x11], (16, 8), (112, 40), Sampling::Yuv422),
            (&[0x11, 0x11, 0x11], (8, 8), (104, 40), Sampling::Yuv444),
            (&[0x11], (8, 8), (104, 40), Sampling::Gray),
            (&[0x22], (8, 8), (104, 40), Sampling::Gray),
        ] {
            let h = Header::parse(&[&picture(100, 36, factors)]).unwrap();
            assert_eq!((h.width, h.height, h.mcu, h.sampling), (100, 36, mcu, sampling));
            assert_eq!((h.padded_width, h.padded_height), padded);
        }
    }

    #[test]
    fn pieces_read_as_the_whole_does() {
        let data = picture(64, 64, &[0x22, 0x11, 0x11]);
        let whole = Header::parse(&[&data]).unwrap();
        assert_eq!(data[whole.scan..][..2], [0xff, 0xda]);
        for cut in 0..data.len() {
            let (a, b) = data.split_at(cut);
            assert_eq!(Header::parse(&[a, &[], b]), Ok(whole), "{cut}");
        }
    }

    #[test]
    fn tables_are_read() {
        let mut dht = vec![0x11];
        dht.extend_from_slice(&[0, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        dht.extend_from_slice(&[7, 8, 9]);
        let data = file(&[
            quantization(0),
            quantization(1),
            segment(0xc4, &dht),
            segment(0xdd, &[1, 2]),
            vec![0xff, 0xff],
            frame(16, 16, &[0x11, 0x11, 0x11]),
        ]);
        let (_, t) = tables(&[&data]);
        assert_eq!(t.quantization[1][..4], [1, 2, 6, 7]);
        assert_eq!(t.quantization[1][8], 3);
        assert_eq!((t.huffman_bits[1][1][1], t.huffman_values[1][1][..3].to_vec()), (2, vec![7, 8, 9]));
        assert_eq!((t.restart_interval, t.component_count, t.components[2].id), (0x102, 3, 3));
    }

    #[test]
    fn files_without_huffman_tables_use_the_standard_ones() {
        let (_, t) = tables(&[&picture(16, 16, &[0x11])]);
        assert_eq!(t.huffman_bits[0][0], LUMA_DC_BITS);
        assert_eq!(t.huffman_values[1][1], CHROMA_AC_VALUES);
        for class in 0..2 {
            for id in 0..2 {
                let count = t.huffman_bits[class][id].iter().map(|&b| usize::from(b)).sum::<usize>();
                assert_eq!(count, [12, 162][class]);
            }
        }
    }

    #[test]
    fn what_cannot_be_decoded_is_refused() {
        let error = |data: &[u8]| Header::parse(&[data]).err();
        assert_eq!(Header::parse(&[]).err(), Some(Error::InvalidArgument));
        assert_eq!(error(&[0xff, 0xd8, 0xff]), Some(Error::InvalidArgument));
        assert_eq!(error(&picture(0, 16, &[0x11])), Some(Error::InvalidArgument));
        assert_eq!(error(&picture(16384, 16, &[0x11])), Some(Error::InvalidArgument));
        assert_eq!(error(&picture(16, 16, &[0x41, 0x11, 0x11])), Some(Error::Unsupported));
        assert_eq!(error(&picture(16, 16, &[0x22, 0x21, 0x11])), Some(Error::Unsupported));
        assert_eq!(error(&picture(16, 16, &[0x11; 4])), Some(Error::Unsupported));
        assert_eq!(error(&file(&[quantization(0), frame(16, 16, &[0x11; 3])])), Some(Error::InvalidArgument));
        let mut progressive = picture(16, 16, &[0x11]);
        let at = progressive.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
        progressive[at + 1] = 0xc2;
        assert_eq!(error(&progressive), Some(Error::Unsupported));
    }
}
