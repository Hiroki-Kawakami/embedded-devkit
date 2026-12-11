/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The registers of the DesignWare MIPI DSI host that the driver uses, as
 * components/soc/esp32p4/register/hw_ver1/soc/mipi_dsi_host_reg.h of ESP-IDF
 * v6.1 describes them.
 */

use devkit_core::reg::{reg_block, reg_fields};

reg_block! {
    pub struct Host {
        0x4 pwr_up: RW PwrUp,
        0x8 clkmgr_cfg: RW ClkmgrCfg,
        0xc dpi_vcid: RW DpiVcid,
        0x10 dpi_color_coding: RW DpiColorCoding,
        0x14 dpi_cfg_pol: RW Bits,
        0x2c pckhdl_cfg: RW PckhdlCfg,
        0x30 gen_vcid: RW GenVcid,
        0x34 mode_cfg: RW ModeCfg,
        0x38 vid_mode_cfg: RW VidModeCfg,
        0x3c vid_pkt_size: RW VidPktSize,
        0x40 vid_num_chunks: RW VidNumChunks,
        0x44 vid_null_size: RW VidNullSize,
        0x48 vid_hsa_time: RW VidHsaTime,
        0x4c vid_hbp_time: RW VidHbpTime,
        0x50 vid_hline_time: RW VidHlineTime,
        0x54 vid_vsa_lines: RW VidVsaLines,
        0x58 vid_vbp_lines: RW VidVbpLines,
        0x5c vid_vfp_lines: RW VidVfpLines,
        0x60 vid_vactive_lines: RW VidVactiveLines,
        0x68 cmd_mode_cfg: RW CmdModeCfg,
        0x6c gen_hdr: RW GenHdr,
        0x70 gen_pld_data: RW Bits,
        0x74 cmd_pkt_status: R CmdPktStatus,
        0x78 to_cnt_cfg: RW Bits,
        0x7c hs_rd_to_cnt: RW Bits,
        0x80 lp_rd_to_cnt: RW Bits,
        0x84 hs_wr_to_cnt: RW Bits,
        0x88 lp_wr_to_cnt: RW Bits,
        0x8c bta_to_cnt: RW Bits,
        0x94 lpclk_ctrl: RW LpclkCtrl,
        0x98 phy_tmr_lpclk_cfg: RW PhyTmrLpclkCfg,
        0x9c phy_tmr_cfg: RW PhyTmrCfg,
        0xa0 phy_rstz: RW PhyRstz,
        0xa4 phy_if_cfg: RW PhyIfCfg,
        0xb0 phy_status: R PhyStatus,
        0xb4 phy_tst_ctrl0: RW Bits,
        0xb8 phy_tst_ctrl1: RW Bits,
        0xf4 phy_tmr_rd_cfg: RW PhyTmrRdCfg,
    }
}

reg_fields! {
    pub struct Bits {}

    pub struct PwrUp {
        shutdownz[0],
    }

    pub struct ClkmgrCfg {
        tx_esc_clk_division[7:0],
        to_clk_division[15:8],
    }

    pub struct DpiVcid {
        dpi_vcid[1:0],
    }

    pub struct DpiColorCoding {
        dpi_color_coding[3:0],
    }

    pub struct PckhdlCfg {
        eotp_tx_en[0],
        bta_en[2],
        ecc_rx_en[3],
        crc_rx_en[4],
    }

    pub struct GenVcid {
        gen_vcid_rx[1:0],
    }

    pub struct ModeCfg {
        cmd_video_mode[0],
    }

    pub struct VidModeCfg {
        vid_mode_type[1:0],
        lp_vsa_en[8],
        lp_vbp_en[9],
        lp_vfp_en[10],
        lp_vact_en[11],
        lp_hbp_en[12],
        lp_hfp_en[13],
        frame_bta_ack_en[14],
        lp_cmd_en[15],
    }

    pub struct VidPktSize {
        vid_pkt_size[13:0],
    }

    pub struct VidNumChunks {
        vid_num_chunks[12:0],
    }

    pub struct VidNullSize {
        vid_null_size[12:0],
    }

    pub struct VidHsaTime {
        vid_hsa_time[11:0],
    }

    pub struct VidHbpTime {
        vid_hbp_time[11:0],
    }

    pub struct VidHlineTime {
        vid_hline_time[14:0],
    }

    pub struct VidVsaLines {
        vsa_lines[9:0],
    }

    pub struct VidVbpLines {
        vbp_lines[9:0],
    }

    pub struct VidVfpLines {
        vfp_lines[9:0],
    }

    pub struct VidVactiveLines {
        v_active_lines[13:0],
    }

    pub struct CmdModeCfg {
        ack_rqst_en[1],
        gen_sw_0p_tx[8],
        gen_sw_1p_tx[9],
        gen_sw_2p_tx[10],
        gen_sr_0p_tx[11],
        gen_sr_1p_tx[12],
        gen_sr_2p_tx[13],
        gen_lw_tx[14],
        dcs_sw_0p_tx[16],
        dcs_sw_1p_tx[17],
        dcs_sr_0p_tx[18],
        dcs_lw_tx[19],
        max_rd_pkt_size[24],
    }

    pub struct GenHdr {
        gen_dt[5:0],
        gen_vc[7:6],
        gen_wc_lsbyte[15:8],
        gen_wc_msbyte[23:16],
    }

    pub struct CmdPktStatus {
        gen_cmd_empty[0],
        gen_cmd_full[1],
        gen_pld_w_empty[2],
        gen_pld_w_full[3],
        gen_pld_r_empty[4],
        gen_rd_cmd_busy[6],
    }

    pub struct LpclkCtrl {
        phy_txrequestclkhs[0],
        auto_clklane_ctrl[1],
    }

    pub struct PhyTmrLpclkCfg {
        phy_clklp2hs_time[9:0],
        phy_clkhs2lp_time[25:16],
    }

    pub struct PhyTmrCfg {
        phy_lp2hs_time[9:0],
        phy_hs2lp_time[25:16],
    }

    pub struct PhyRstz {
        phy_shutdownz[0],
        phy_rstz[1],
        phy_enableclk[2],
        phy_forcepll[3],
    }

    pub struct PhyIfCfg {
        n_lanes[1:0],
        phy_stop_wait_time[15:8],
    }

    pub struct PhyStatus {
        phy_lock[0],
        phy_stopstateclklane[2],
        phy_stopstate0lane[4],
        phy_stopstate1lane[7],
    }

    pub struct PhyTmrRdCfg {
        max_rd_time[14:0],
    }
}
