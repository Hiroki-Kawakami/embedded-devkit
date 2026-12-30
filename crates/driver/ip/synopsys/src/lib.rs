/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Peripherals that Synopsys designs and SoC vendors license: registers and
 * control. The SoC's crate gives them addresses, clocks, pins and interrupts.
 */

#![cfg_attr(not(test), no_std)]

pub mod dw_apb_i2c;
pub mod dw_apb_ssi;
pub mod dw_axi_dmac;
pub mod dw_mipi_dsi;
pub mod dw_mshc;
pub mod dwc2;
