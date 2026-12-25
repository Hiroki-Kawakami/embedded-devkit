/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of `protocol`.
 */

use devkit::reg::{R, RW, Reg, W};

use crate::protocol::*;

const fn reg<A>(address: usize) -> Reg<u32, A> {
    unsafe { Reg::new(address) }
}

pub(crate) const fn msip(hart: usize) -> Reg<u32, RW> {
    reg(ACLINT + ACLINT_MSIP + hart * 4)
}

pub(crate) const fn mtimecmp(hart: usize) -> Reg<u32, RW> {
    reg(ACLINT + ACLINT_MTIMECMP + hart * 8)
}

pub(crate) const fn mtimecmph(hart: usize) -> Reg<u32, RW> {
    reg(ACLINT + ACLINT_MTIMECMP + hart * 8 + 4)
}

pub(crate) const MTIME: Reg<u32, R> = reg(ACLINT + ACLINT_MTIME);
pub(crate) const MTIMEH: Reg<u32, R> = reg(ACLINT + ACLINT_MTIME + 4);

pub(crate) const fn plic_priority(source: usize) -> Reg<u32, RW> {
    reg(PLIC + PLIC_PRIORITY + source * 4)
}

pub(crate) const fn plic_enable(hart: usize) -> Reg<u32, RW> {
    reg(PLIC + PLIC_ENABLE + hart * PLIC_ENABLE_STRIDE)
}

pub(crate) const fn plic_claim(hart: usize) -> Reg<u32, RW> {
    reg(PLIC + PLIC_CLAIM + hart * PLIC_CONTEXT_STRIDE)
}

pub(crate) const CONSOLE_SEND: Reg<u32, W> = reg(CONSOLE + crate::protocol::CONSOLE_SEND);
pub(crate) const CONSOLE_RX: Reg<u32, R> = reg(CONSOLE + crate::protocol::CONSOLE_RX);
pub(crate) const CONSOLE_INTERRUPT_ENABLE: Reg<u32, W> = reg(CONSOLE + crate::protocol::CONSOLE_INTERRUPT_ENABLE);

pub(crate) const EXIT: Reg<u32, W> = reg(SYSTEM + SYSTEM_EXIT);
pub(crate) const RESET: Reg<u32, W> = reg(SYSTEM + SYSTEM_RESET);

pub(crate) const fn start(hart: usize) -> Reg<u32, W> {
    reg(SYSTEM + SYSTEM_START + hart * 4)
}

pub(crate) const RANDOM_DATA: Reg<u32, R> = reg(RANDOM + crate::protocol::RANDOM_DATA);

pub(crate) const FLASH_COMMAND: Reg<u32, W> = reg(FLASH + crate::protocol::FLASH_COMMAND);
pub(crate) const FLASH_OFFSET: Reg<u32, RW> = reg(FLASH + crate::protocol::FLASH_OFFSET);
pub(crate) const FLASH_ADDRESS: Reg<u32, RW> = reg(FLASH + crate::protocol::FLASH_ADDRESS);
pub(crate) const FLASH_STATUS: Reg<u32, R> = reg(FLASH + crate::protocol::FLASH_STATUS);

pub(crate) const BLITTER_SUBMIT: Reg<u32, W> = reg(BLITTER + crate::protocol::BLITTER_SUBMIT);
pub(crate) const BLITTER_DONE: Reg<u32, R> = reg(BLITTER + crate::protocol::BLITTER_DONE);
