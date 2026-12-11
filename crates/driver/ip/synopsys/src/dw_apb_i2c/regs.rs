/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the DW_apb_i2c that the driver uses, as RP2040.svd of
 * pico-sdk 2.3.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct I2c {
        0x0 con: RW Con,
        0x4 tar: RW Tar,
        0x10 data_cmd: RW DataCmd,
        0x1c fs_scl_hcnt: RW FsSclHcnt,
        0x20 fs_scl_lcnt: RW FsSclLcnt,
        0x30 intr_mask: RW IntrMask,
        0x34 raw_intr_stat: R RawIntrStat,
        0x38 rx_tl: RW RxTl,
        0x3c tx_tl: RW TxTl,
        0x40 clr_intr: R Bits,
        0x54 clr_tx_abrt: R Bits,
        0x60 clr_stop_det: R Bits,
        0x6c enable: RW Enable,
        0x70 status: R Status,
        0x74 txflr: R Txflr,
        0x7c sda_hold: RW SdaHold,
        0x80 tx_abrt_source: R TxAbrtSource,
        0xa0 fs_spklen: RW FsSpklen,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Con {
        master_mode[0],
        speed[2:1],
        ic_10bitaddr_master[4],
        ic_restart_en[5],
        ic_slave_disable[6],
    }

    pub struct Tar {
        ic_tar[9:0],
    }

    pub struct DataCmd {
        dat[7:0],
        cmd[8],
        stop[9],
        restart[10],
    }

    pub struct FsSclHcnt {
        ic_fs_scl_hcnt[15:0],
    }

    pub struct FsSclLcnt {
        ic_fs_scl_lcnt[15:0],
    }

    pub struct IntrMask {
        m_rx_full[2],
        m_tx_empty[4],
        m_tx_abrt[6],
        m_stop_det[9],
    }

    pub struct RawIntrStat {
        tx_abrt[6],
        stop_det[9],
    }

    pub struct RxTl {
        rx_tl[7:0],
    }

    pub struct TxTl {
        tx_tl[7:0],
    }

    pub struct Enable {
        enable[0],
        abort[1],
    }

    pub struct Status {
        tfe[2],
        rfne[3],
        mst_activity[5],
    }

    pub struct Txflr {
        txflr[4:0],
    }

    pub struct SdaHold {
        ic_sda_tx_hold[15:0],
    }

    pub struct TxAbrtSource {
        abrt_7b_addr_noack[0],
        abrt_10addr1_noack[1],
        abrt_10addr2_noack[2],
        abrt_txdata_noack[3],
        arb_lost[12],
    }

    pub struct FsSpklen {
        ic_fs_spklen[7:0],
    }
}
