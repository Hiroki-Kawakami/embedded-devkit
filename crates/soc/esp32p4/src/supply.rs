/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The supply of the cores: the external DCDC converter, which the PMU controls,
 * rather than the regulator in the chip that they start on.
 */

use devkit::time::{Duration, Instant};

use crate::regs::{EFUSE, PMU};

/// About 1.25 V.
const DCDC_VSET: u32 = 27;
const HP_DBIAS: u32 = 24;
const LP_DBIAS: u32 = 29;
const MAX_DBIAS: u32 = 31;
const STABLE: Duration = Duration::from_millis(1);

/// Has to come before the cores run at full speed: on the regulator, what both
/// read from the caches is wrong now and then once they are busy. The PMU keeps
/// this until the chip loses power.
pub(crate) fn init() {
    if is_on_dcdc() {
        return;
    }
    let (hp, lp) = dbias();
    PMU.hp_active_hp_regulator0().modify(|w| w.set_hp_active_hp_regulator_xpd(true));
    PMU.hp_active_hp_regulator0().modify(|w| w.set_hp_active_hp_regulator_dbias(hp));
    // That of the LP system while it is active, despite its name.
    PMU.hp_sleep_lp_regulator0().modify(|w| w.set_hp_sleep_lp_regulator_dbias(lp));
    PMU.dcm_ctrl().modify(|w| w.set_dcdc_done_force(false));
    PMU.dcm_ctrl().modify(|w| w.set_dcdc_on_req(true));
    PMU.power_dcdc_switch().modify(|w| {
        w.set_force_dcdc_switch_pu(false);
        w.set_force_dcdc_switch_pd(false);
    });
    PMU.hp_active_bias().modify(|w| w.set_hp_active_dcm_vset(DCDC_VSET));
    PMU.hp_active_hp_regulator0().modify(|w| w.set_dig_regulator0_dbias_sel(true));
    let start = Instant::now();
    while start.elapsed() < STABLE {}
    PMU.hp_active_hp_regulator0().modify(|w| w.set_hp_active_hp_regulator_xpd(false));
}

fn is_on_dcdc() -> bool {
    let regulator = PMU.hp_active_hp_regulator0().read();
    !regulator.hp_active_hp_regulator_xpd()
        && regulator.dig_regulator0_dbias_sel()
        && PMU.hp_active_bias().read().hp_active_dcm_vset() == DCDC_VSET
}

/// Of the HP and the LP regulator, as the eFuse corrects them for this chip.
fn dbias() -> (u32, u32) {
    let (sys2, sys4) = (EFUSE.rd_mac_sys_2().read(), EFUSE.rd_mac_sys_4().read());
    let version = sys2.blk_version_major() * 100 + sys2.blk_version_minor();
    let (hp, lp) = if version >= 2 && version != 100 { (sys4.active_hp_dbias(), sys4.active_lp_dbias()) } else { (0, 0) };
    (
        if hp != 0 { (hp + 16).min(MAX_DBIAS) } else { HP_DBIAS },
        if lp != 0 { (lp + 20).min(MAX_DBIAS) } else { LP_DBIAS },
    )
}
