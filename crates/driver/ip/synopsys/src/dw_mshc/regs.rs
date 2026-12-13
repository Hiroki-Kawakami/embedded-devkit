/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the DW_mshc that the driver uses, and the words of its
 * DMA descriptors, as components/soc/esp32p4/register/hw_ver1/soc/sdmmc_struct.h
 * of ESP-IDF v6.1 describes them.
 */

use devkit::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Mshc {
        0x0 ctrl: RW Ctrl,
        0x8 clkdiv: RW Bits,
        0xc clksrc: RW Bits,
        0x10 clkena: RW Clkena,
        0x14 tmout: RW Tmout,
        0x18 ctype: RW Ctype,
        0x1c blksiz: RW Bits,
        0x20 bytcnt: RW Bits,
        0x24 intmask: RW Bits,
        0x28 cmdarg: RW Bits,
        0x2c cmd: RW Cmd,
        0x30 resp[0..4; 4]: R Bits,
        0x40 mintsts: R Bits,
        0x44 rintsts: RW Bits,
        0x48 status: R Status,
        0x80 bmod: RW Bmod,
        0x84 pldmnd: W Bits,
        0x88 dbaddr: RW Bits,
        0x8c idsts: RW Bits,
        0x90 idinten: RW Bits,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Ctrl {
        controller_reset[0],
        fifo_reset[1],
        dma_reset[2],
        int_enable[4],
        dma_enable[5],
        use_internal_dma[25],
    }

    pub struct Clkena {
        cclk_enable[15:0],
        lp_enable[31:16],
    }

    pub struct Tmout {
        response_timeout[7:0],
        data_timeout[31:8],
    }

    pub struct Ctype {
        card_width[15:0],
        card_width_8[31:16],
    }

    pub struct Cmd {
        cmd_index[5:0],
        response_expect[6],
        response_long[7],
        check_response_crc[8],
        data_expected[9],
        rw[10],
        send_auto_stop[12],
        wait_complete[13],
        stop_abort_cmd[14],
        send_init[15],
        card_num[20:16],
        update_clk_reg[21],
        use_hold_reg[29],
        start_command[31],
    }

    pub struct Status {
        data_busy[9],
    }

    pub struct Bmod {
        sw_reset[0],
        fb[1],
        enable[7],
    }
}

/// The interrupts of RINTSTS, INTMASK and MINTSTS.
pub const RESPONSE_ERROR: u32 = 1 << 1;
pub const COMMAND_DONE: u32 = 1 << 2;
pub const DATA_OVER: u32 = 1 << 3;
pub const RESPONSE_CRC: u32 = 1 << 6;
pub const DATA_CRC: u32 = 1 << 7;
pub const RESPONSE_TIMEOUT: u32 = 1 << 8;
pub const DATA_TIMEOUT: u32 = 1 << 9;
pub const HOST_TIMEOUT: u32 = 1 << 10;
pub const HARDWARE_LOCKED: u32 = 1 << 12;
pub const START_BIT: u32 = 1 << 13;
pub const END_BIT: u32 = 1 << 15;
pub const fn sdio(slot: usize) -> u32 {
    1 << (16 + slot)
}

/// All of IDSTS.
pub const DMA_ALL: u32 = 0x3ff;

/// The first word of a descriptor.
pub const DESC_LAST: u32 = 1 << 2;
pub const DESC_FIRST: u32 = 1 << 3;
pub const DESC_CHAINED: u32 = 1 << 4;
pub const DESC_OWNED: u32 = 1 << 31;
