/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the DW_axi_dmac that the driver uses, and the control
 * words of its linked list items, as
 * components/soc/esp32p4/register/hw_ver1/soc/dw_gdma_reg.h of ESP-IDF v6.1
 * describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Dmac {
        0x10 cfg0: RW Cfg0,
        0x18 chen0: RW Bits,
        0x1c chen1: RW Bits,
        0x58 reset0: RW Reset0,
        0x120 ch_cfg0[1..5; 0x100]: RW ChCfg0,
        0x124 ch_cfg1[1..5; 0x100]: RW ChCfg1,
        0x128 ch_llp0[1..5; 0x100]: RW ChLlp0,
        0x12c ch_llp1[1..5; 0x100]: RW Bits,
        0x180 ch_intstatus_enable0[1..5; 0x100]: RW Bits,
        0x188 ch_intstatus0[1..5; 0x100]: R Bits,
        0x190 ch_intsignal_enable0[1..5; 0x100]: RW Bits,
        0x198 ch_intclear0[1..5; 0x100]: W Bits,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct Cfg0 {
        dmac_en[0],
        int_en[1],
    }

    pub struct Reset0 {
        dmac_rst[0],
    }

    pub struct ChCfg0 {
        ch_src_multblk_type[1:0],
        ch_dst_multblk_type[3:2],
    }

    pub struct ChCfg1 {
        ch_tt_fc[2:0],
        ch_hs_sel_src[3],
        ch_hs_sel_dst[4],
        ch_dst_per[13:12],
        ch_ch_prior[19:17],
        ch_src_osr_lmt[26:23],
        ch_dst_osr_lmt[30:27],
    }

    pub struct ChLlp0 {
        ch_lms[0],
        ch_loc0[31:6],
    }

    pub struct ChCtl0 {
        ch_sms[0],
        ch_dms[2],
        ch_sinc[4],
        ch_dinc[6],
        ch_src_tr_width[10:8],
        ch_dst_tr_width[13:11],
        ch_src_msize[17:14],
        ch_dst_msize[21:18],
    }

    pub struct ChCtl1 {
        ch_arlen_en[6],
        ch_arlen[14:7],
        ch_awlen_en[15],
        ch_awlen[23:16],
        ch_shadowreg_or_lli_last[30],
        ch_shadowreg_or_lli_valid[31],
    }
}
