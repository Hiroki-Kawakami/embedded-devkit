/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the I2C controller that the driver uses, as
 * components/soc/esp32c6/register/soc/i2c_reg.h of ESP-IDF v6.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct I2c {
        0x0 scl_low_period: RW SclLowPeriod,
        0x4 ctr: RW Ctr,
        0xc to: RW To,
        0x18 fifo_conf: RW FifoConf,
        0x1c data: RW Data,
        0x20 int_raw: RW Bits,
        0x24 int_clr: W Bits,
        0x28 int_ena: RW Bits,
        0x30 sda_hold: RW SdaHold,
        0x34 sda_sample: RW SdaSample,
        0x38 scl_high_period: RW SclHighPeriod,
        0x40 scl_start_hold: RW SclStartHold,
        0x44 scl_rstart_setup: RW SclRstartSetup,
        0x48 scl_stop_hold: RW SclStopHold,
        0x4c scl_stop_setup: RW SclStopSetup,
        0x50 filter_cfg: RW FilterCfg,
        0x58 comd[8; 0x4]: RW Comd,
        0x80 scl_sp_conf: RW SclSpConf,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct SclLowPeriod {
        scl_low_period[8:0],
    }

    pub struct Ctr {
        sda_force_out[0],
        scl_force_out[1],
        ms_mode[4],
        trans_start[5],
        clk_en[8],
        fsm_rst[10],
        conf_upgate[11],
    }

    pub struct To {
        time_out_value[4:0],
        time_out_en[5],
    }

    pub struct FifoConf {
        nonfifo_en[10],
        fifo_addr_cfg_en[11],
        rx_fifo_rst[12],
        tx_fifo_rst[13],
    }

    pub struct Data {
        fifo_rdata[7:0],
    }

    pub struct SdaHold {
        sda_hold_time[8:0],
    }

    pub struct SdaSample {
        sda_sample_time[8:0],
    }

    pub struct SclHighPeriod {
        scl_high_period[8:0],
        scl_wait_high_period[15:9],
    }

    pub struct SclStartHold {
        scl_start_hold_time[8:0],
    }

    pub struct SclRstartSetup {
        scl_rstart_setup_time[8:0],
    }

    pub struct SclStopHold {
        scl_stop_hold_time[8:0],
    }

    pub struct SclStopSetup {
        scl_stop_setup_time[8:0],
    }

    pub struct FilterCfg {
        scl_filter_thres[3:0],
        sda_filter_thres[7:4],
        scl_filter_en[8],
        sda_filter_en[9],
    }

    pub struct Comd {
        command[13:0],
        command_done[31],
    }

    pub struct SclSpConf {
        scl_rst_slv_en[0],
        scl_rst_slv_num[5:1],
    }
}
