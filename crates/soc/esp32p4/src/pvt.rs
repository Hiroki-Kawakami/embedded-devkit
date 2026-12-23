/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PVT monitor, which measures how fast the logic of the chip is and has the
 * PMU raise and lower the supply of the cores to keep it so. The values are
 * those of ESP-IDF.
 */

use devkit::time::{Duration, Instant};

use crate::regs::{EFUSE, HP_SYS_CLKRST, PMU, PVT};
use crate::supply;

/// Which cells the monitor compares: units 0 and 1 of site 3, VT1.
const CHANNELS: [u32; 2] = [49, 53];
const CHANNEL_CONFIG: [u32; 3] = [0x11fff, 0x17fff, 0x10000];
const COMMANDS: [u32; 3] = [0x24, 0x5, 0x427];
const OFFSET_SHIFT: u32 = 11;
const OFFSET_NEGATIVE: u32 = 1 << 16;
const MAX_OFFSET: i32 = 15;
const PERIOD: u32 = 0xffff;
const CLOCK_DIV: u32 = 2;
const EDGE_MODE: u32 = 1;
/// The delays that the supply is too high and too low for, before revision 3.
const DELAY_HIGH: u32 = 164;
const DELAY_LOW: u32 = 157;
const EFFECTIVE: Duration = Duration::from_millis(1);

/// Lets the monitor adjust the supply from now on. Does nothing on chips that
/// are not calibrated for it. Has to come after `supply::init`.
pub(crate) fn init() {
    if !supply::is_calibrated() {
        return;
    }
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_pvt_peri_group4(true));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_pvt_peri_group4(false));
    HP_SYS_CLKRST.ref_clk_ctrl2().modify(|w| w.set_reg_ref_160m_clk_en(true));
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_pvt_sys_clk_en(true));
    PVT.dbias_timer().modify(|w| w.set_timer_en(false));
    wait(Duration::from_micros(1));
    PVT.dbias_channel_sel0().modify(|w| {
        w.set_dbias_channel0_sel(CHANNELS[0]);
        w.set_dbias_channel1_sel(CHANNELS[1]);
    });
    for (n, config) in CHANNEL_CONFIG.into_iter().enumerate() {
        PVT.dbias_channel_sel(n).modify(|w| w.set_dbias_channel_cfg(config));
    }
    let offset = lp_offset();
    for (n, command) in COMMANDS.into_iter().enumerate() {
        PVT.dbias_cmd(n).modify(|w| w.set_dbias_cmd(command | offset));
    }
    PVT.dbias_timer().modify(|w| w.set_timer_target(PERIOD));

    HP_SYS_CLKRST.peri_clk_ctrl24().modify(|w| w.set_reg_pvt_clk_div_num(CLOCK_DIV - 1));
    HP_SYS_CLKRST.peri_clk_ctrl25().modify(|w| w.set_reg_pvt_peri_group_clk_div_num(CLOCK_DIV - 1));
    HP_SYS_CLKRST.peri_clk_ctrl24().modify(|w| w.set_reg_pvt_clk_en(true));
    HP_SYS_CLKRST.peri_clk_ctrl25().modify(|w| {
        w.set_reg_pvt_peri_group1_clk_en(true);
        w.set_reg_pvt_peri_group2_clk_en(true);
        w.set_reg_pvt_peri_group3_clk_en(true);
        w.set_reg_pvt_peri_group4_clk_en(true);
    });
    PVT.comb_pd_site3_unit_vt1_conf2(0).modify(|w| w.set_monitor_edg_mod_vt1_pd_site3_unit(EDGE_MODE));
    PVT.comb_pd_site3_unit_vt1_conf1(0).modify(|w| w.set_delay_limit_vt1_pd_site3_unit(DELAY_HIGH));
    PVT.comb_pd_site3_unit_vt1_conf1(1).modify(|w| w.set_delay_limit_vt1_pd_site3_unit(DELAY_LOW));

    // The monitor starts from the voltage that the PMU resets to.
    PMU.hp_active_hp_regulator0().modify(|w| w.set_dig_dbias_init(true));
    PVT.clk_cfg().modify(|w| w.set_monitor_clk_pvt_en(true));
    PVT.comb_pd_site3_unit_vt1_conf1(0).modify(|w| w.set_monitor_en_vt1_pd_site3_unit(true));
    wait(Duration::from_micros(10));
    PMU.hp_active_hp_regulator0().modify(|w| w.set_dig_regulator0_dbias_sel(false));
    PMU.hp_active_hp_regulator0().modify(|w| w.set_dig_dbias_init(false));
    PVT.dbias_timer().modify(|w| w.set_timer_en(true));
    wait(EFFECTIVE);
}

/// What the supply of the LP system differs by from that of the cores, as the
/// eFuse has it for this chip: a sign and a magnitude.
fn lp_offset() -> u32 {
    let gap = EFUSE.rd_mac_sys_5().read().lp_dcdc_dbias_vol_gap();
    let magnitude = (gap & 0xf) as i32;
    let offset = if gap >> 4 != 0 { -magnitude } else { magnitude } - 8;
    let sign = if offset < 0 { OFFSET_NEGATIVE } else { 0 };
    sign | (offset.abs().min(MAX_OFFSET) as u32) << OFFSET_SHIFT
}

fn wait(duration: Duration) {
    let start = Instant::now();
    while start.elapsed() < duration {}
}
