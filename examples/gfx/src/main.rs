/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Draws text, shapes and an image on the board's display, in RGB565 and then in
 * BGR888, and logs how long drawing takes.
 */

#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;

use devkit::device::display::{Buffer, Display, Format, LayerConfig};
use devkit::executor::block_on;
use devkit::heap::Caps;
use devkit::time::{Duration, Instant};
use devkit::{error, info};
use devkit_gfx::{
    ArcMask, Bgr888, ClipStore, Color, CornerMask, DisplayList, FontChain, GlyphCache, Pixel, Prepared, Rect, Rgb565, ShadowMask,
    Sides, Surface, TextOptions, TextRun, draw,
};

devkit::entry!(main);

static TITLE: FontChain = FontChain::new(&[&resources::TITLE_40]);
static BODY: FontChain = FontChain::new(&[&resources::BODY_24, &resources::JP_24]);
static ICONS: FontChain = FontChain::new(&[&resources::ICON_40]);

const FRAMES: u32 = 60;
const MARGIN: i16 = 40;

const PARAGRAPH: &str = "吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。\
                         The quick brown fox jumps over the lazy dog. 何でも薄暗いじめじめした所で\
                         ニャーニャー泣いていた事だけは記憶している。";

struct Scene {
    screen: Rect,
    corner: CornerMask,
    ring: CornerMask,
    shadow: ShadowMask,
    arc: ArcMask,
    title: TextRun,
    paragraph: TextRun,
    button: TextRun,
    icons: TextRun,
    wave: Vec<(f32, f32)>,
}

fn main() -> ! {
    if !resources::mount() {
        error!("only the title has a font");
    }
    let Some(display) = Display::first() else {
        error!("no display");
        loop {
            devkit::thread::sleep(Duration::from_secs(1));
        }
    };
    let size = display.info().size;
    let scene = Scene::new(Rect::new(0, 0, size.width as i16, size.height as i16));
    let mut cache = GlyphCache::new(128 * 1024);
    block_on(async {
        loop {
            if let Err(e) = show::<Rgb565>(&display, Format::Rgb565, &scene, &mut cache).await {
                error!("RGB565: {e:?}");
            }
            if let Err(e) = show::<Bgr888>(&display, Format::Bgr888, &scene, &mut cache).await {
                error!("BGR888: {e:?}");
            }
            devkit::thread::sleep(Duration::from_secs(1));
        }
    })
}

async fn show<P: Pixel>(display: &Display, format: Format, scene: &Scene, cache: &mut GlyphCache) -> devkit::device::Result<()> {
    let layout = display.layout(0, format, display.info().size)?;
    let mut front = layout.allocate(Caps::empty())?;
    let mut back = layout.allocate(Caps::empty())?;

    let start = Instant::now();
    scene.draw::<P>(&mut front, cache, 0.0);
    info!("{format:?}: first frame in {} us", start.elapsed().as_micros());
    drop(display.configure(&LayerConfig::default(), front).await?);
    display.start().await?;
    display.set_brightness(60).await?;

    let mut drawing = 0;
    for frame in 1..=FRAMES {
        let start = Instant::now();
        scene.draw::<P>(&mut back, cache, frame as f32 / FRAMES as f32);
        drawing += start.elapsed().as_micros();
        back = display.present(back).await?;
    }
    info!("{format:?}: {} us a frame", drawing / u128::from(FRAMES));
    devkit::thread::sleep(Duration::from_secs(5));
    Ok(())
}

impl Scene {
    fn new(screen: Rect) -> Self {
        let text = |chain: &FontChain, text: &str, options: TextOptions| {
            let mut run = TextRun::new();
            run.layout(chain, text, &options);
            run
        };
        let width = screen.w - MARGIN * 4;
        let icons = [resources::icons::WIFI, resources::icons::FOLDER, resources::icons::BATTERY];
        let icons: alloc::string::String = icons.iter().collect();
        let step = f32::from(width) / 24.0;
        Self {
            screen,
            corner: CornerMask::new_in(24, Caps::INTERNAL),
            ring: CornerMask::ring_in(24, 3, Caps::INTERNAL),
            shadow: ShadowMask::new_in(20, 24, Caps::INTERNAL),
            arc: ArcMask::new_in(80, 16, Caps::EXTERNAL),
            title: text(&TITLE, "devkit_gfx", TextOptions::default()),
            paragraph: text(&BODY, PARAGRAPH, TextOptions { max_width: Some(width), wrap: true, ..Default::default() }),
            button: text(&BODY, "ダウンロード Download", TextOptions::default()),
            icons: text(&ICONS, &icons, TextOptions::default()),
            wave: (0..=24).map(|i| (i as f32 * step, [0.0, 50.0, 100.0, 50.0][i % 4])).collect(),
        }
    }

    fn draw<P: Pixel>(&self, buffer: &mut Buffer, cache: &mut GlyphCache, progress: f32) {
        let screen = self.screen;
        let (left, width) = (MARGIN, screen.w - MARGIN * 2);
        let ink = Color::hex(0x1d2126);
        let blue = Color::hex(0x2196f3);

        let mut list = DisplayList::new();
        list.fill(screen, Color::hex(0xe3f2fd));
        list.text(left, 40, &self.title, ink);
        list.text(screen.w - MARGIN - 120, 44, &self.icons, blue);

        let card = Rect::new(left, 130, width, 300);
        list.shadow(card.offset(0, 6), self.shadow, Color::rgba(0, 0, 0, 90));
        list.round_rect(card, self.corner, Color::hex(0xffffff));
        list.text(left + MARGIN, card.y + 30, &self.paragraph, ink);

        let button = Rect::new(left, 480, width, 72);
        list.gradient(button, Some(self.corner), blue, Color::hex(0x7e57c2), false);
        list.text(left + MARGIN, button.y + 20, &self.button, Color::hex(0xffffff));
        let outline = button.offset(0, 100);
        list.round_rect(outline, self.corner, Color::rgba(255, 255, 255, 100));
        list.border(outline, Some(self.ring), 3, Sides::ALL, blue);
        list.text(left + MARGIN, outline.y + 20, &self.button, blue);

        list.arc(left, 700, self.arc, 0.0, 1.0, Color::rgba(0, 0, 0, 40), Color::rgba(0, 0, 0, 40));
        list.arc(left, 700, self.arc, 0.0, progress, blue, Color::hex(0xe91e63));
        list.image(left + 220, 700, &resources::DISC, Color::hex(0xffffff));
        list.fill(Rect::new(left + 440, 700, 80, 160), Color::rgba(233, 30, 99, 128));
        list.fill(Rect::new(left + 480, 740, 80, 80), Color::rgba(33, 150, 243, 128));

        list.polyline((left + MARGIN, 940), &self.wave, 6.0, Color::hex(0xe91e63));
        for i in 0..8 {
            let x = f32::from(left + MARGIN + i * 70);
            list.line((x, 1090.0), (x + 50.0, 1090.0 + f32::from(i) * 12.0), f32::from(i + 1), ink);
        }

        let mut prepared = Prepared::new();
        prepared.prepare(&list, &[screen], cache);
        if prepared.missing() > 0 {
            error!("{} glyphs do not fit the cache", prepared.missing());
        }
        let pitch = buffer.layout().pitch;
        let surface = unsafe { Surface::new(buffer.pixels_mut().as_mut_ptr(), pitch, screen) };
        draw::<P, _, _, _>(&list, &prepared, &mut ClipStore::new(), &surface);
        buffer.writeback_all();
    }
}
