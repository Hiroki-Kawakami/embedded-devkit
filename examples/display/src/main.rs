/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Shows test patterns on the board's display from two buffers in turn, in
 * RGB565 and then in BGR888, and steps its brightness.
 */

#![no_std]
#![no_main]

use devkit::device::display::{Buffer, Display, Format, LayerConfig};
use devkit::executor::block_on;
use devkit::heap::Caps;
use devkit::time::{Duration, Instant};
use devkit::{error, info};

devkit::entry!(main);

const BARS: [(u8, u8, u8); 8] = [
    (255, 255, 255),
    (255, 255, 0),
    (0, 255, 255),
    (0, 255, 0),
    (255, 0, 255),
    (255, 0, 0),
    (0, 0, 255),
    (0, 0, 0),
];

fn main() -> ! {
    let Some(display) = Display::first() else {
        error!("no display");
        loop {
            devkit::thread::sleep(Duration::from_secs(1));
        }
    };
    let info = display.info();
    info!("display: {}x{}, {} ppi, {} layers", info.size.width, info.size.height, info.ppi, info.layers.len());
    block_on(async {
        loop {
            for format in [Format::Rgb565, Format::Bgr888] {
                if let Err(e) = show(&display, format).await {
                    error!("{format:?}: {e:?}");
                }
            }
        }
    })
}

async fn show(display: &Display, format: Format) -> devkit::device::Result<()> {
    let layout = display.layout(0, format, display.info().size)?;
    let mut front = layout.allocate(Caps::empty())?;
    let mut back = layout.allocate(Caps::empty())?;
    draw(&mut front, false);
    draw(&mut back, true);
    info!("{format:?}: buffers at {:p} and {:p}, {} bytes", front.pixels().as_ptr(), back.pixels().as_ptr(), layout.len);

    let start = Instant::now();
    let replaced = display.configure(&LayerConfig::default(), front).await?;
    drop(replaced);
    display.start().await?;
    info!("{format:?}: shown in {} ms", start.elapsed().as_millis());

    for level in [0, 1, 25, 50, 75, 100] {
        display.set_brightness(level).await?;
        devkit::thread::sleep(Duration::from_millis(400));
    }

    let start = Instant::now();
    let mut frames = 0;
    while start.elapsed() < Duration::from_secs(1) {
        display.wait_frame().await?;
        frames += 1;
    }
    info!("{format:?}: {frames} frames in a second");

    for _ in 0..6 {
        back = display.present(back).await?;
        devkit::thread::sleep(Duration::from_millis(500));
    }
    Ok(())
}

/// Color bars across, gray steps below, a frame on the edge and a red square
/// at the top left, or upside down with a blue square.
fn draw(buffer: &mut Buffer, flipped: bool) {
    let layout = *buffer.layout();
    let (width, height) = (usize::from(layout.size.width), usize::from(layout.size.height));
    let pixels = buffer.pixels_mut();
    for y in 0..height {
        let row = if flipped { height - 1 - y } else { y };
        for x in 0..width {
            let edge = x == 0 || y == 0 || x == width - 1 || y == height - 1;
            let corner = x < 64 && row < 64;
            let color = if edge {
                (255, 255, 255)
            } else if corner {
                if flipped { (0, 0, 255) } else { (255, 0, 0) }
            } else if row < height / 2 {
                BARS[x * BARS.len() / width]
            } else {
                let level = (x * 16 / width * 17) as u8;
                (level, level, level)
            };
            put(pixels, layout.format, y * layout.pitch, x, color);
        }
    }
    buffer.writeback_all();
}

fn put(pixels: &mut [u8], format: Format, row: usize, x: usize, (r, g, b): (u8, u8, u8)) {
    match format {
        Format::Rgb565 => {
            let word = u16::from(r >> 3) << 11 | u16::from(g >> 2) << 5 | u16::from(b >> 3);
            pixels[row + x * 2..row + x * 2 + 2].copy_from_slice(&word.to_le_bytes());
        }
        Format::Bgr888 => pixels[row + x * 3..row + x * 3 + 3].copy_from_slice(&[b, g, r]),
        _ => {}
    }
}
