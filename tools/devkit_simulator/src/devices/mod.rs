/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The devices of the virtual SoC, whose registers `protocol` has.
 */

mod console;
mod flash;
mod random;
mod system;

pub use console::{Console, Output};
pub use flash::{Flash, FlashFile};
pub use random::Random;
pub use system::{Control, Exit, System};
