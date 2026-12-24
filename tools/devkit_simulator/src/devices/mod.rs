/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The devices of the virtual SoC, whose registers `protocol` has, and those of
 * boards, whose registers their drivers have.
 */

mod blitter;
mod console;
mod display;
#[path = "../../../../crates/driver/sim/display/src/protocol.rs"]
pub mod display_protocol;
mod flash;
mod random;
mod system;
mod touch;
#[path = "../../../../crates/driver/sim/touch/src/protocol.rs"]
pub mod touch_protocol;

pub use blitter::Blitter;
pub use console::{Console, Output};
pub use display::{Display, Screen};
pub use flash::{Flash, FlashFile};
pub use random::Random;
pub use system::{Control, Exit, System};
pub use touch::{Finger, Touch};
