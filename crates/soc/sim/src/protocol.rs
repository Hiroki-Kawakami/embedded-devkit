/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where the devices of the virtual SoC are and their registers. The simulator
 * compiles this file too, so it depends on nothing.
 */

/// RISC-V ACLINT.
pub const ACLINT: usize = 0x0200_0000;
/// One word for each hart.
pub const ACLINT_MSIP: usize = 0x0000;
/// Two words for each hart.
pub const ACLINT_MTIMECMP: usize = 0x4000;
/// Two words, in microseconds.
pub const ACLINT_MTIME: usize = 0xbff8;

/// RISC-V PLIC. Context n is hart n in machine mode.
pub const PLIC: usize = 0x0c00_0000;
pub const PLIC_PRIORITY: usize = 0x0000;
pub const PLIC_PENDING: usize = 0x1000;
pub const PLIC_ENABLE: usize = 0x2000;
pub const PLIC_ENABLE_STRIDE: usize = 0x80;
pub const PLIC_THRESHOLD: usize = 0x20_0000;
pub const PLIC_CLAIM: usize = 0x20_0004;
pub const PLIC_CONTEXT_STRIDE: usize = 0x1000;

/// Each device has a window of this size, and takes accesses of whole words.
pub const WINDOW: usize = 0x1000;

pub const CONSOLE: usize = 0x1000_0000;
/// Its source at the PLIC, which is on while it is enabled and there is
/// something to receive.
pub const CONSOLE_INTERRUPT: usize = 4;
/// Writing sends the lowest byte.
pub const CONSOLE_TX: usize = 0x00;
/// Writing the address of two words, that of some bytes and how many there are,
/// sends the bytes, with nothing of the other harts in between.
pub const CONSOLE_SEND: usize = 0x04;
/// Reading takes the oldest byte received, or is `CONSOLE_NONE`.
pub const CONSOLE_RX: usize = 0x08;
pub const CONSOLE_NONE: u32 = 0x100;
/// 1 enables the interrupt.
pub const CONSOLE_INTERRUPT_ENABLE: usize = 0x0c;

pub const SYSTEM: usize = 0x1000_1000;
/// Writing ends the simulator, with this exit status.
pub const SYSTEM_EXIT: usize = 0x00;
/// Writing starts the program again, as after power-on but with the flash as
/// it is.
pub const SYSTEM_RESET: usize = 0x04;
/// One word for each hart: writing an address starts the hart there, once.
pub const SYSTEM_START: usize = 0x10;

pub const RANDOM: usize = 0x1000_2000;
/// Another random word at each read.
pub const RANDOM_DATA: usize = 0x00;

pub const FLASH: usize = 0x1000_3000;
/// Writing carries out one of `FLASH_ERASE` and `FLASH_PROGRAM` before the
/// write ends.
pub const FLASH_COMMAND: usize = 0x00;
/// In bytes from the start of the flash.
pub const FLASH_OFFSET: usize = 0x04;
/// Where the data to program is in memory.
pub const FLASH_ADDRESS: usize = 0x08;
/// 1 if the last command succeeded, else 0.
pub const FLASH_STATUS: usize = 0x0c;
/// Sets the bits of the sector at the offset.
pub const FLASH_ERASE: u32 = 1;
/// Clears the bits of the page at the offset that are 0 in the data.
pub const FLASH_PROGRAM: u32 = 2;
pub const FLASH_SECTOR: usize = 0x1000;
pub const FLASH_PAGE: usize = 0x100;

/// Transforms, blends and fills pictures, one after the other.
pub const BLITTER: usize = 0x1000_4000;
/// Its source at the PLIC, which is on while there is something in
/// `BLITTER_DONE`.
pub const BLITTER_INTERRUPT: usize = 1;
/// Writing the address of a `Blit` queues it.
pub const BLITTER_SUBMIT: usize = 0x00;
/// Reading takes the address of a `Blit` that is done, the oldest first, or 0.
pub const BLITTER_DONE: usize = 0x04;

/// The first source, scaled, turned counter-clockwise and then mirrored.
pub const BLIT_TRANSFORM: u32 = 1;
/// The second source over the first one, both of the size of the target.
pub const BLIT_BLEND: u32 = 2;
/// The color, whose alpha is stored rather than blended.
pub const BLIT_FILL: u32 = 3;

pub const BLIT_PENDING: u32 = 0;
pub const BLIT_OK: u32 = 1;
pub const BLIT_FAILED: u32 = 2;

pub const BLIT_ARGB8888: u32 = 0;
pub const BLIT_RGB888: u32 = 1;
pub const BLIT_BGR888: u32 = 2;
pub const BLIT_RGB565: u32 = 3;
/// Of sources only. The rest of the pixel is that of `Blit::color`.
pub const BLIT_A8: u32 = 4;

pub const BLIT_ALPHA_KEEP: u32 = 0;
pub const BLIT_ALPHA_FIXED: u32 = 1;
/// Multiplied by n / 256.
pub const BLIT_ALPHA_SCALE: u32 = 2;
pub const BLIT_ALPHA_INVERT: u32 = 3;

pub const BLIT_SCALE_ONE: u32 = 16;

/// A rectangle of pixels.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BlitPicture {
    /// The address of the first one.
    pub pixels: u32,
    /// Bytes from the start of a row to that of the next.
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub format: u32,
    /// Of sources only, as what follows: 1 exchanges red and blue.
    pub rgb_swap: u32,
    /// 1 reverses the bytes of each pixel, of `BLIT_ARGB8888` and
    /// `BLIT_RGB565` only.
    pub byte_swap: u32,
    pub alpha_mode: u32,
    pub alpha: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Blit {
    pub operation: u32,
    /// `BLIT_PENDING` until the blitter writes the result.
    pub status: u32,
    pub target: BlitPicture,
    pub sources: [BlitPicture; 2],
    /// As ARGB8888.
    pub color: u32,
    /// In units of 1 / `BLIT_SCALE_ONE`. The target has the size that the source
    /// comes to, rounded down.
    pub scale_x: u32,
    pub scale_y: u32,
    /// Quarters.
    pub turns: u32,
    pub mirror_x: u32,
    pub mirror_y: u32,
}
