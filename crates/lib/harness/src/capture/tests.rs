/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit::device::Result;
use devkit::device::display::{Driver, Formats, Info, LayerConfig, LayerInfo, Scanout, Size};
use devkit::heap::{self, Caps, HeapRegion};
use devkit_image::{DecodeOptions, JpegDecoder, SliceStream};

use super::*;
use crate::tests::start_devices;

const SCREEN: Size = Size::new(20, 10);

struct Screen(Info);

impl Driver for Screen {
    fn info(&self) -> &Info {
        &self.0
    }

    fn layout(&self, _: usize, format: Format, size: Size) -> Result<Layout> {
        let pitch = format.row_bytes(size.width) + 4;
        Ok(Layout { format, size, pitch, len: pitch * usize::from(size.height), align: 64, caps: Caps::DEFAULT })
    }

    async fn start(&self) -> Result<()> {
        Ok(())
    }

    async fn stop(&self) -> Result<()> {
        Ok(())
    }

    async fn configure(&self, _: usize, _: &LayerConfig, _: &Scanout) -> Result<()> {
        Ok(())
    }

    async fn present(&self, _: usize, _: &Scanout) -> Result<()> {
        Ok(())
    }

    fn scanning(&self, _: usize) -> Option<usize> {
        None
    }

    async fn wait_frame(&self) -> Result<()> {
        Ok(())
    }
}

fn show(display: &Display, layer: usize, format: Format, pixel: &[u8]) {
    let mut buffer = display.layout(layer, format, SCREEN).unwrap().allocate(Caps::empty()).unwrap();
    let pitch = buffer.layout().pitch;
    for row in buffer.pixels_mut().chunks_mut(pitch) {
        row.chunks_exact_mut(pixel.len()).for_each(|p| p.copy_from_slice(pixel));
    }
    block_on(display.layer(layer).configure(&LayerConfig::default(), buffer)).unwrap();
}

// One test, as they would share the display.
#[test]
fn a_picture_of_what_is_shown() {
    let memory = Box::leak(vec![0u64; 1 << 18].into_boxed_slice());
    let caps = Caps::DEFAULT | Caps::INTERNAL;
    let region = HeapRegion { start: memory.as_mut_ptr().cast(), len: memory.len() * 8, caps, cache_line: 1 };
    unsafe { heap::add_region(region) }.unwrap();
    start_devices();
    let formats = Formats::of(&[Format::Rgb565, Format::Bgr888, Format::Argb8888]);
    let layer = LayerInfo { formats, placement: false, alpha: false };
    let info = Info { size: SCREEN, ppi: 100, layers: vec![layer; 2], mount: None };
    let display = Display::register(Screen(info));
    let error = || block_on(capture()).err().unwrap();

    show(&display, 0, Format::Bgr888, &[0, 0, 255]);
    let waiting = std::thread::spawn(|| block_on(capture()));
    std::thread::sleep(core::time::Duration::from_millis(50));
    assert!(!waiting.is_finished());
    block_on(display.start()).unwrap();
    let first = waiting.join().unwrap().unwrap();
    assert_eq!(first.text, "20x10");

    show(&display, 0, Format::Rgb565, &0xf800u16.to_ne_bytes());
    let second = block_on(capture()).unwrap();
    for answer in [&first, &second] {
        let options = DecodeOptions { format: Some(ImageFormat::Rgb888), ..Default::default() };
        let mut decoder = JpegDecoder::open(SliceStream::new(&answer.data), &options).unwrap();
        let mut row = [0; 60];
        for _ in 0..SCREEN.height {
            decoder.next_row(&mut row).unwrap();
            assert!(row.chunks(3).all(|p| p[0] > 250 && p[1] < 5 && p[2] < 5), "{row:?}");
        }
    }

    // Given up at the first bytes.
    assert!(compress(&display, || false).is_err());

    show(&display, 1, Format::Rgb565, &[0; 2]);
    assert_eq!(error(), "the display shows more than one layer");
    block_on(display.stop()).unwrap();
    show(&display, 0, Format::Argb8888, &[0; 4]);
    block_on(display.start()).unwrap();
    assert_eq!(error(), "there is no way to compress Argb8888");
}
