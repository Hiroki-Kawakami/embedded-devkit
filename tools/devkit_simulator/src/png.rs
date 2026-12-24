/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PNG files, without compression.
 */

const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";
/// 8 bits for each of red, green and blue.
const HEADER_END: [u8; 5] = [8, 2, 0, 0, 0];
const ZLIB_HEADER: [u8; 2] = [0x78, 0x01];
/// Of a block of deflate that is stored as it is.
const MAX_BLOCK: usize = 0xffff;

/// `pixels` has red, green and blue of each pixel, without gaps.
pub fn encode(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    let row_len = width as usize * 3;
    assert_eq!(pixels.len(), row_len * height as usize);
    let mut rows = Vec::with_capacity(pixels.len() + height as usize);
    for row in pixels.chunks_exact(row_len.max(1)) {
        rows.push(0);
        rows.extend_from_slice(row);
    }

    let mut data = ZLIB_HEADER.to_vec();
    let mut blocks = rows.chunks(MAX_BLOCK).peekable();
    while let Some(block) = blocks.next() {
        let len = block.len() as u16;
        data.push(blocks.peek().is_none().into());
        data.extend_from_slice(&len.to_le_bytes());
        data.extend_from_slice(&(!len).to_le_bytes());
        data.extend_from_slice(block);
    }
    data.extend_from_slice(&adler32(&rows).to_be_bytes());

    let header = [&width.to_be_bytes()[..], &height.to_be_bytes(), &HEADER_END].concat();
    let mut out = SIGNATURE.to_vec();
    for (kind, data) in [(b"IHDR", &header), (b"IDAT", &data), (b"IEND", &Vec::new())] {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1, 0);
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    b << 16 | a
}

fn crc32(data: &[u8]) -> u32 {
    let table: [u32; 256] = std::array::from_fn(|i| {
        (0..8).fold(i as u32, |crc, _| if crc & 1 != 0 { crc >> 1 ^ 0xedb8_8320 } else { crc >> 1 })
    });
    !data.iter().fold(!0, |crc, &byte| crc >> 8 ^ table[(crc as u8 ^ byte) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn a_picture_of_one_pixel() {
        let png = encode(1, 1, &[1, 2, 3]);
        assert_eq!(png[8..25], *b"\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01\x08");
        let data = png.windows(4).position(|w| w == b"IDAT").unwrap() + 4;
        assert_eq!(png[data..data + 11], [0x78, 0x01, 1, 4, 0, 0xfb, 0xff, 0, 1, 2, 3]);
    }
}
