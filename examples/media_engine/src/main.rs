/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Shows a JPEG picture on the board's display twice, upright and turned, with a
 * translucent disc that moves over it, all drawn by the hardware. Logs how long
 * each part takes.
 */

#![no_std]
#![no_main]

use devkit::device::display::{Buffer, Display, Format, LayerConfig};
use devkit::executor::block_on;
use devkit::heap::Caps;
use devkit::time::{Duration, Instant};
use devkit::{error, info};
use devkit_gfx::{Color, ImageBuf, ImageFormat, Rect, Rotation, Size, Target};
use media_engine::{Blend, Decoder, Fill, Placement, Result, Slot, Yuv, YuvRange, YuvStandard, blend, fill};

devkit::entry!(main);

static PICTURE: &[u8] = include_bytes!("picture.jpg");
const PICTURE_WIDTH: u16 = 960;
const STRIP_ROWS: u16 = 32;
const DISC: i16 = 200;
const FRAMES: i16 = 120;

struct Scene {
    decoder: Decoder,
    strips: [ImageBuf<Caps>; 2],
    disc: ImageBuf<Caps>,
    slot: Slot,
}

#[derive(Default)]
struct Times {
    fill: Duration,
    render: Duration,
    blend: Duration,
}

fn main() -> ! {
    let Some(display) = Display::first() else {
        error!("no display");
        loop {
            devkit::thread::sleep(Duration::from_secs(1));
        }
    };
    match Scene::new() {
        Ok(mut scene) => block_on(async {
            if let Err(e) = show(&display, &mut scene).await {
                error!("display: {e:?}");
            }
        }),
        Err(e) => error!("{e}"),
    }
    loop {
        devkit::thread::sleep(Duration::from_secs(1));
    }
}

async fn show(display: &Display, scene: &mut Scene) -> devkit::device::Result<()> {
    let layout = display.layout(0, Format::Rgb565, display.info().size)?;
    let mut front = layout.allocate(Caps::empty())?;
    let mut back = layout.allocate(Caps::empty())?;
    draw(scene, &mut front, 0, &mut Times::default()).await;
    drop(display.configure(&LayerConfig::default(), front).await?);
    display.start().await?;
    display.set_brightness(60).await?;
    loop {
        let mut times = Times::default();
        for frame in 0..FRAMES {
            draw(scene, &mut back, frame, &mut times).await;
            back = display.present(back).await?;
        }
        let us = |time: Duration| time.as_micros() / FRAMES as u128;
        info!("fill {} us, two pictures {} us, blend {} us a frame", us(times.fill), us(times.render), us(times.blend));
    }
}

async fn draw(scene: &mut Scene, buffer: &mut Buffer, frame: i16, times: &mut Times) {
    let (size, pitch) = (buffer.layout().size, buffer.layout().pitch);
    let stride = pitch * 8 / ImageFormat::Rgb565.bits();
    let target = Target::new(buffer.pixels_mut(), ImageFormat::Rgb565, Size::new(size.width, size.height), stride);
    let Some(mut target) = target else {
        error!("the buffer of the display is too small");
        return;
    };
    if let Err(e) = scene.draw(&mut target, frame, times).await {
        error!("frame {frame}: {e}");
    }
}

impl Scene {
    fn new() -> Result<Self> {
        let strip = || {
            let caps = Caps::INTERNAL | Caps::DMA;
            let stride = usize::from(PICTURE_WIDTH);
            ImageBuf::new_in(ImageFormat::Rgb565, PICTURE_WIDTH, STRIP_ROWS, stride, media_engine::BUFFER_ALIGN, caps)
        };
        let size = DISC as u16;
        let mut disc = ImageBuf::new_in(ImageFormat::A8, size, size, usize::from(size), 1, Caps::DEFAULT)?;
        let radius = i32::from(DISC) / 2;
        for (i, alpha) in disc.pixels_mut().iter_mut().enumerate() {
            let (x, y) = (i as i32 % i32::from(DISC) - radius, i as i32 / i32::from(DISC) - radius);
            *alpha = if x * x + y * y < radius * radius { 160 } else { 0 };
        }
        Ok(Self {
            decoder: Decoder::new(ImageFormat::Rgb565, Yuv { range: YuvRange::Full, standard: YuvStandard::Bt601 })?,
            strips: [strip()?, strip()?],
            disc,
            slot: Slot::new(),
        })
    }

    async fn draw(&mut self, target: &mut Target<'_>, frame: i16, times: &mut Times) -> Result<()> {
        let start = Instant::now();
        let background = Fill { rect: target.area(), color: Color::hex(0x1c1e3a) };
        fill(&background, target, &mut self.slot)?.await?;
        times.fill += start.elapsed();

        let start = Instant::now();
        let [a, b] = &mut self.strips;
        let mut buffers = [a.pixels_mut(), b.pixels_mut()];
        let upright = Placement { scale_x: 0.75, scale_y: 0.75, ..Placement::at(0, 60) };
        self.decoder.render(&[PICTURE], &mut buffers, &upright, target)?.await?;
        let turned = Placement { rotation: Rotation::R90, scale_x: 0.75, scale_y: 0.75, ..Placement::at(158, 520) };
        self.decoder.render(&[PICTURE], &mut buffers, &turned, target)?.await?;
        times.render += start.elapsed();

        let start = Instant::now();
        let Rect { w, h, .. } = target.area();
        let along = |length: i16| ((i32::from(length - DISC)) * i32::from(frame) / i32::from(FRAMES)) as i16;
        let mut disc = Blend::new(self.disc.image(), (along(w), along(h)));
        disc.color = Color::hex(0xffffff);
        blend(&disc, target, &mut self.slot)?.await?;
        times.blend += start.elapsed();
        Ok(())
    }
}
