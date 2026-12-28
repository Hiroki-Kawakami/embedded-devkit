/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The devices of the virtual SoC, whose registers `protocol` has, and those of
 * boards, whose registers their drivers have.
 */

use std::path::PathBuf;
use std::sync::Arc;

use crate::part::{Part, Slot};
use crate::protocol::{BLITTER, BLITTER_INTERRUPT, CONSOLE, CONSOLE_INTERRUPT, FLASH, RANDOM};

mod blitter;
mod console;
mod display;
#[path = "../../../../crates/driver/sim/display/src/protocol.rs"]
pub mod display_protocol;
mod flash;
mod imu;
#[path = "../../../../crates/driver/sim/imu/src/protocol.rs"]
pub mod imu_protocol;
mod random;
mod touch;
#[path = "../../../../crates/driver/sim/touch/src/protocol.rs"]
pub mod touch_protocol;

pub use blitter::Blitter;
pub use console::{Console, Output};
pub use display::{Display, Screen};
pub use flash::Flash;
pub use imu::{Imu, Lies};
pub use random::Random;
pub use touch::Touch;

/// All of them, and those that have more for their user than commands.
pub struct Devices {
    pub console: Arc<Console>,
    pub flash: Arc<Flash>,
    pub display: Arc<Display>,
    pub touch: Arc<Touch>,
    pub imu: Arc<Imu>,
    slots: Vec<Slot>,
}

impl Devices {
    pub fn new(output: Output, flash: Option<PathBuf>) -> Result<Self, String> {
        let console = Arc::new(Console::new(output));
        let flash = Arc::new(Flash::new(flash));
        let display = Arc::new(Display::default());
        let touch = Arc::new(Touch::default());
        let imu = Arc::new(Imu::default());
        let slot = |address, interrupt, part: Arc<dyn Part>| Slot { address, interrupt, part };
        let slots = vec![
            slot(CONSOLE, Some(CONSOLE_INTERRUPT), console.clone()),
            slot(RANDOM, None, Arc::new(Random::new()?)),
            slot(FLASH, None, flash.clone()),
            slot(BLITTER, Some(BLITTER_INTERRUPT), Arc::new(Blitter)),
            slot(display_protocol::ADDRESS, Some(display_protocol::INTERRUPT), display.clone()),
            slot(touch_protocol::ADDRESS, Some(touch_protocol::INTERRUPT), touch.clone()),
            slot(imu_protocol::ADDRESS, None, imu.clone()),
        ];
        Ok(Self { console, flash, display, touch, imu, slots })
    }

    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }
}
