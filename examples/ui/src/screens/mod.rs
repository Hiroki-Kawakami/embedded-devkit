/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use devkit::sync::Mutex;
use devkit_gfx::FontChain;
use devkit_ui::{Icon, Strips};

mod canvas;
mod files;
mod gestures;
mod home;
mod log;
mod presence;
mod settings;
mod status_bar;
mod transitions;
mod video;

pub use home::Home;
pub use settings::{set_input, set_rotation};
pub use status_bar::{StatusBar, StatusMsg};

static CAPTION: FontChain = FontChain::new(&[&resources::CAPTION_20, &resources::JP_20]);
static BODY: FontChain = FontChain::new(&[&resources::BODY_24, &resources::JP_24]);
static SMALL_ICONS: FontChain = FontChain::new(&[&resources::ICON_28]);
static ICONS: FontChain = FontChain::new(&[&resources::ICON_40]);

const fn icon(glyph: char) -> Icon {
    Icon { font: &ICONS, glyph }
}

const fn small_icon(glyph: char) -> Icon {
    Icon { font: &SMALL_ICONS, glyph }
}

/// The strip memory not in use.
static SPARE_STRIPS: Mutex<Option<Strips>> = Mutex::new(None);

const STATUS_BAR_HEIGHT: i16 = 40;
