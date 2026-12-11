/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The FIFOs of SIO between the two cores, as the calling core sees them: one
 * to the other core and one from it.
 */

pub mod regs;

use devkit_core::code;

#[derive(Clone, Copy)]
pub struct Fifo {
    regs: regs::Fifo,
}

impl Fifo {
    /// # Safety
    /// `sio` must be the address of SIO.
    pub const unsafe fn new(sio: usize) -> Self {
        Self { regs: unsafe { regs::Fifo::new(sio) } }
    }

    #[inline(always)]
    pub fn can_pop(self) -> bool {
        self.regs.fifo_st().read().vld()
    }

    /// Waits for a word from the other core.
    pub fn pop(self) -> u32 {
        while !self.can_pop() {}
        self.regs.fifo_rd().read()
    }

    /// Waits for room, then sends `word` to the other core.
    pub fn push(self, word: u32) {
        while !self.try_push(word) {}
    }

    /// Sends `word` unless the FIFO to the other core is full.
    #[inline(always)]
    pub fn try_push(self, word: u32) -> bool {
        let room = self.regs.fifo_st().read().rdy();
        if room {
            self.regs.fifo_wr().write_value(word);
        }
        room
    }

    /// Reads and drops what the other core has sent.
    #[code(kernel)]
    pub fn drain(self) {
        while self.can_pop() {
            self.regs.fifo_rd().read();
        }
    }

    /// Clears the overflow and underflow flags, which raise the interrupt of
    /// the FIFO as words do.
    #[code(kernel)]
    pub fn clear_errors(self) {
        self.regs.fifo_st().write(|w| {
            w.set_wof(true);
            w.set_roe(true);
        });
    }
}
