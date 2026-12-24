/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::regs::{EXIT, RESET};

fn halt() -> ! {
    arch::interrupt::turn_off();
    loop {
        arch::thread::idle();
    }
}

/// Ends the simulator, whose exit status the lowest 8 bits are.
pub fn exit(status: u32) -> ! {
    EXIT.write_value(status);
    halt()
}

/// Starts the program again, with the flash as it is.
pub fn reset() -> ! {
    RESET.write_value(1);
    halt()
}
