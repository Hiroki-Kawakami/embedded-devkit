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
use crate::saved::Saved;

mod audio;
#[path = "../../../../crates/driver/sim/audio/src/protocol.rs"]
pub mod audio_protocol;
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
mod sd_card;
mod touch;
#[path = "../../../../crates/driver/sim/touch/src/protocol.rs"]
pub mod touch_protocol;
pub mod usb;

pub use audio::{Audio, Format as AudioFormat, Heard, Listener};
pub use blitter::Blitter;
pub use console::{Console, Output};
pub use display::{Display, Screen};
pub use flash::Flash;
pub use imu::{Imu, Lies};
pub use random::Random;
pub use sd_card::{Access, Choice, SdCard, Shown as ShownSdCard};
pub use touch::Touch;
pub use usb::{UsbDevice, UsbHost};

/// Of the host, for what stays after the simulator ends. Nothing does without
/// them.
#[derive(Clone, Default, Debug)]
pub struct Files {
    /// The contents of the flash.
    pub flash: Option<PathBuf>,
    /// What the devices keep in `Saved`.
    pub state: Option<PathBuf>,
}

/// All of them, and those that have more for their user than commands.
pub struct Devices {
    pub console: Arc<Console>,
    pub flash: Arc<Flash>,
    pub display: Arc<Display>,
    pub touch: Arc<Touch>,
    pub imu: Arc<Imu>,
    pub sd_card: Arc<SdCard>,
    pub audio: Arc<Audio>,
    pub usb_device: Arc<UsbDevice>,
    pub usb_host: Arc<UsbHost>,
    slots: Vec<Slot>,
}

impl Devices {
    pub fn new(output: Output, files: Files) -> Result<Self, String> {
        let saved = Arc::new(Saved::new(files.state));
        let console = Arc::new(Console::new(output));
        let flash = Arc::new(Flash::new(files.flash));
        let display = Arc::new(Display::default());
        let touch = Arc::new(Touch::default());
        let imu = Arc::new(Imu::default());
        let sd_card = Arc::new(SdCard::new(saved));
        let audio = Arc::new(Audio::default());
        let usb_device = Arc::new(UsbDevice::default());
        let usb_host = Arc::new(UsbHost::default());
        let slot = |address, interrupt, part: Arc<dyn Part>| Slot { address, interrupt, part };
        let slots = vec![
            slot(CONSOLE, Some(CONSOLE_INTERRUPT), console.clone()),
            slot(RANDOM, None, Arc::new(Random::new()?)),
            slot(FLASH, None, flash.clone()),
            slot(BLITTER, Some(BLITTER_INTERRUPT), Arc::new(Blitter)),
            slot(display_protocol::ADDRESS, Some(display_protocol::INTERRUPT), display.clone()),
            slot(touch_protocol::ADDRESS, Some(touch_protocol::INTERRUPT), touch.clone()),
            slot(imu_protocol::ADDRESS, None, imu.clone()),
            slot(sd_card::protocol::ADDRESS, Some(sd_card::protocol::INTERRUPT), sd_card.clone()),
            slot(audio_protocol::ADDRESS, Some(audio_protocol::INTERRUPT), audio.clone()),
            slot(usb::device_protocol::ADDRESS, Some(usb::device_protocol::INTERRUPT), usb_device.clone()),
            slot(usb::host_protocol::ADDRESS, Some(usb::host_protocol::INTERRUPT), usb_host.clone()),
        ];
        Ok(Self { console, flash, display, touch, imu, sd_card, audio, usb_device, usb_host, slots })
    }

    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }
}
