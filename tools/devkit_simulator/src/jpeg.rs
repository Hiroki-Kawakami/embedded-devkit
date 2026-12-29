/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * JPEG files, the same as devkit_image makes, without subsampling.
 */

// Shared with the firmware side, which uses parts the simulator does not.
#[allow(dead_code)]
#[path = "../../../crates/lib/image/src/jpeg_code.rs"]
mod jpeg_code;

use jpeg_code::{Coder, Input, STAGING_BYTES, Shape, Tables};

/// `pixels` has red, green and blue of each pixel, without gaps. `quality` is
/// from 1 to 100.
pub fn encode(width: u16, height: u16, pixels: &[u8], quality: u8) -> Vec<u8> {
    let (width, height) = (usize::from(width), usize::from(height));
    assert_eq!(pixels.len(), width * height * 3);
    let shape = Shape { width, height, input: Input::Rgb888, subsampling: (1, 1) };
    // It only has integers.
    let tables = unsafe { Box::<Tables>::new_zeroed().assume_init() };
    let (blocks, staging) = (vec![0; shape.blocks_len()], vec![0; STAGING_BYTES]);
    let mut out = Vec::new();
    let mut sink = |bytes: &[u8]| {
        out.extend_from_slice(bytes);
        true
    };
    let mut coder = Coder::new(&shape, quality, tables, blocks, staging, &mut sink);
    pixels.chunks_exact(width * 3).for_each(|row| coder.push_row(&mut sink, row));
    coder.finish(&mut sink);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_has_its_size_and_quality() {
        let pixels: Vec<u8> = (0..20 * 10 * 3).map(|i| (i * 7) as u8).collect();
        let picture = encode(20, 10, &pixels, 90);
        assert!(picture.starts_with(&[0xff, 0xd8]) && picture.ends_with(&[0xff, 0xd9]));
        // The height, the width, and three components of which none is smaller.
        let frame = picture.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
        assert_eq!(picture[frame + 5..frame + 12], [0, 10, 0, 20, 3, 1, 0x11]);
        assert!(encode(20, 10, &pixels, 10).len() < picture.len());
    }
}
