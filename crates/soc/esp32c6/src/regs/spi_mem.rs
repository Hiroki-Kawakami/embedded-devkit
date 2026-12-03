/*
 * SPDX-License-Identifier: Apache-2.0 OR MIT
 * Copyright (c) Espressif Systems (Shanghai) CO LTD
 *
 * Generated from components/soc/esp32c6/register/soc/spi_mem_reg.h of ESP-IDF v6.1.
 */

use devkit_core::reg::{RW, Reg};

#[derive(Clone, Copy)]
pub struct SpiMem {
    address: usize,
}

impl SpiMem {
    pub(super) const unsafe fn new(address: usize) -> Self { Self { address } }

    pub const fn reg(self) -> Reg<RegReg, RW> { unsafe { Reg::new(self.address + 0x0) } }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegReg(pub u32);
