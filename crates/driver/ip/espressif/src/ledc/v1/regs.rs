/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the first LED PWM controller that the driver uses, as
 * components/soc/esp32c6/register/soc/ledc_reg.h of ESP-IDF v6.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Ledc {
        0x0 ch_conf0[6; 0x14]: RW ChConf0,
        0x4 ch_hpoint[6; 0x14]: RW ChHpoint,
        0x8 ch_duty[6; 0x14]: RW ChDuty,
        0xc ch_conf1[6; 0x14]: RW ChConf1,
        0xa0 timer_conf[4; 0x8]: RW TimerConf,
        0x100 ch_gamma_wr[6; 0x10]: RW Bits,
        0x104 ch_gamma_wr_addr[6; 0x10]: RW ChGammaWrAddr,
        0x180 ch_gamma_conf[6; 0x4]: RW ChGammaConf,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct ChConf0 {
        timer_sel_ch[1:0],
        sig_out_en_ch[2],
        idle_lv_ch[3],
        para_up_ch[4],
    }

    pub struct ChHpoint {
        hpoint_ch[19:0],
    }

    pub struct ChDuty {
        duty_ch[24:0],
    }

    pub struct ChConf1 {
        duty_start_ch[31],
    }

    pub struct TimerConf {
        timer_duty_res[4:0],
        clk_div_timer[22:5],
        timer_pause[23],
        timer_rst[24],
        timer_para_up[26],
    }

    pub struct ChGammaWrAddr {
        ch_gamma_wr_addr[3:0],
    }

    pub struct ChGammaConf {
        ch_gamma_entry_num[4:0],
    }
}
