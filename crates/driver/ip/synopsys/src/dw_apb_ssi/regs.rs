/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the DW_apb_ssi that the driver and its users use, as
 * RP2040.svd of pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Ssi {
        0x0 ctrlr0: RW Ctrlr0,
        0x4 ctrlr1: RW Bits,
        0x8 ssienr: RW Ssienr,
        0x14 baudr: RW Baudr,
        0x28 sr: R Sr,
        0x60 dr0: RW Bits,
        0xf0 rx_sample_dly: RW RxSampleDly,
        0xf4 spi_ctrlr0: RW SpiCtrlr0,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Ctrlr0 {
        tmod[9:8],
        dfs_32[20:16],
        spi_frf[22:21],
    }

    pub struct Ssienr {
        ssi_en[0],
    }

    pub struct Baudr {
        sckdv[15:0],
    }

    pub struct Sr {
        busy[0],
        tfe[2],
    }

    pub struct RxSampleDly {
        rsd[7:0],
    }

    pub struct SpiCtrlr0 {
        trans_type[1:0],
        addr_l[5:2],
        inst_l[9:8],
        wait_cycles[15:11],
        xip_cmd[31:24],
    }
}
