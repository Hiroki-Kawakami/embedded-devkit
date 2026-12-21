/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The clocks of the modem, which has the radio, and what drivers of the radio
 * need of the chip besides them.
 */

use devkit::reg::{RW, Reg};
use devkit::sync::Spinlock;
use devkit::time::{Duration, spin};

use crate::clocks::XTAL_HZ;
use crate::regs::{EFUSE, LP_AON, LPPERI, PCR, PMU, TIMG0};

const MODEM_SYSCON: usize = 0x600a_9800;
const MODEM_LPCON: usize = 0x600a_f000;

const SYSCON_CLK_CONF: usize = 0x4;
const SYSCON_CLK_CONF_POWER_ST: usize = 0xc;
const LPCON_CLK_CONF_POWER_ST: usize = 0x20;
const SYSCON_RST_CONF: usize = 0x10;
const SYSCON_CLK_CONF1: usize = 0x14;
const LPCON_WIFI_LP_CLK_CONF: usize = 0xc;
const LPCON_I2C_MST_CLK_CONF: usize = 0x10;
const LPCON_CLK_CONF: usize = 0x18;

const CLK_ETM_EN: u32 = 1 << 22;
const RST_WIFIMAC: u32 = 1 << 10;
const CLK_WIFIBB: u32 = 0x1ff;
const CLK_WIFIMAC_EN: u32 = 1 << 9;
const CLK_WIFI_APB_EN: u32 = 1 << 10;
const CLK_FE_80M_EN: u32 = 1 << 13;
const CLK_FE_160M_EN: u32 = 1 << 14;
const CLK_FE_CAL_160M_EN: u32 = 1 << 15;
const CLK_FE_APB_EN: u32 = 1 << 16;
const CLK_BT_APB_EN: u32 = 1 << 17;
const CLK_BT_EN: u32 = 1 << 18;
const CLK_WIFIBB_480M_EN: u32 = 1 << 19;
const CLK_FE_480M_EN: u32 = 1 << 20;
const CLK_FE_ANAMODE_40M_EN: u32 = 1 << 21;
const CLK_FE_ANAMODE_80M_EN: u32 = 1 << 22;
const CLK_WIFIPWR_LP_SEL_OSC_SLOW: u32 = 1 << 0;
const CLK_WIFIPWR_EN: u32 = 1 << 0;
const CLK_COEX_EN: u32 = 1 << 1;
const CLK_I2C_MST_EN: u32 = 1 << 2;
/// The analog I2C master, through which the PHY sets up the radio, does
/// nothing at its clock after a reset.
const CLK_I2C_MST_SEL_160M: u32 = 1 << 0;

/// Of the power modes, in the maps of where a clock domain runs.
const ICG_MODEM: u32 = 1 << 1;
const ICG_ACTIVE: u32 = 1 << 2;
const ICG_MODEM_CODE_ACTIVE: u32 = 2;
/// The power modes that each clock domain runs in, in nibbles.
const SYSCON_ICG: u32 = ICG_ACTIVE << 8
    | (ICG_ACTIVE | ICG_MODEM) << 12
    | ICG_ACTIVE << 16
    | (ICG_ACTIVE | ICG_MODEM) << 20
    | ICG_ACTIVE << 24
    | (ICG_ACTIVE | ICG_MODEM) << 28;
const LPCON_ICG: u32 = (ICG_ACTIVE | ICG_MODEM) * (1 << 16 | 1 << 20 | 1 << 24 | 1 << 28);

const RC_SLOW_HZ: u32 = 136_000;
const SLOW_CLOCK_STORE: usize = 1;
const CAL_CYCLES: u32 = 1024;
const CAL_CLK_RC_SLOW: u32 = 3;
const CAL_FRACT: u32 = 19;

/// What the modem is used for, of which each needs some of its clocks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Module {
    Wifi,
    Phy,
    PhyCalibration,
    Coexistence,
    Etm,
}

#[derive(Clone, Copy)]
enum Clock {
    WifiMac,
    WifiBb,
    Coexist,
    BtI154Bb,
    Etm,
    AdcCommonFe,
    PrivateFe,
    I2cMaster,
}

const CLOCKS: usize = 8;

impl Module {
    fn clocks(self) -> &'static [Clock] {
        match self {
            Self::Wifi => &[Clock::WifiMac, Clock::WifiBb, Clock::Coexist],
            Self::Phy => &[Clock::AdcCommonFe, Clock::PrivateFe, Clock::I2cMaster],
            Self::PhyCalibration => &[Clock::WifiBb, Clock::BtI154Bb],
            Self::Coexistence => &[Clock::Coexist],
            Self::Etm => &[Clock::Etm],
        }
    }
}

struct State {
    users: [u16; CLOCKS],
    gating: bool,
    wifi_initialized: bool,
    wifi_low_power_clock: bool,
}

static STATE: Spinlock<State> =
    Spinlock::new(State { users: [0; CLOCKS], gating: false, wifi_initialized: false, wifi_low_power_clock: false });

/// Keeps the clock domains of the modem running while the chip is active,
/// which the PMU gates otherwise.
fn ungate() {
    PMU.hp_active_icg_modem().modify(|w| w.set_hp_active_dig_icg_modem_code(ICG_MODEM_CODE_ACTIVE));
    set(syscon(SYSCON_CLK_CONF_POWER_ST), SYSCON_ICG, true);
    set(lpcon(LPCON_CLK_CONF_POWER_ST), LPCON_ICG, true);
    PMU.imm_modem_icg().write(|w| w.set_update_dig_icg_modem_en(true));
    PMU.imm_sleep_sysclk().write(|w| w.set_update_dig_icg_switch(true));
}

fn syscon(offset: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(MODEM_SYSCON + offset) }
}

fn lpcon(offset: usize) -> Reg<u32, RW> {
    unsafe { Reg::new(MODEM_LPCON + offset) }
}

fn set(reg: Reg<u32, RW>, mask: u32, on: bool) {
    reg.write_value(if on { reg.read() | mask } else { reg.read() & !mask });
}

/// The front end's clocks are only ever turned on.
fn configure(clock: Clock, on: bool, state: &State) {
    match clock {
        Clock::WifiMac if on || !state.wifi_initialized => {
            set(syscon(SYSCON_CLK_CONF1), CLK_WIFI_APB_EN | CLK_WIFIMAC_EN, on)
        }
        Clock::WifiBb if on || !state.wifi_initialized => set(syscon(SYSCON_CLK_CONF1), CLK_WIFIBB, on),
        Clock::WifiMac | Clock::WifiBb => {}
        Clock::Coexist => set(lpcon(LPCON_CLK_CONF), CLK_COEX_EN, on),
        Clock::BtI154Bb => set(syscon(SYSCON_CLK_CONF1), CLK_BT_APB_EN | CLK_BT_EN, on),
        Clock::Etm => set(syscon(SYSCON_CLK_CONF), CLK_ETM_EN, on),
        Clock::AdcCommonFe if on => set(syscon(SYSCON_CLK_CONF1), CLK_FE_APB_EN | CLK_FE_80M_EN, true),
        // ESP-IDF sets only the 160 MHz ones, though its PHY asks for the
        // others too, which are off after a reset.
        Clock::PrivateFe if on => set(
            syscon(SYSCON_CLK_CONF1),
            CLK_FE_CAL_160M_EN
                | CLK_FE_160M_EN
                | CLK_WIFIBB_480M_EN
                | CLK_FE_480M_EN
                | CLK_FE_ANAMODE_40M_EN
                | CLK_FE_ANAMODE_80M_EN,
            true,
        ),
        Clock::AdcCommonFe | Clock::PrivateFe => {}
        Clock::I2cMaster => {
            if on {
                lpcon(LPCON_I2C_MST_CLK_CONF).write_value(CLK_I2C_MST_SEL_160M);
            }
            set(lpcon(LPCON_CLK_CONF), CLK_I2C_MST_EN, on)
        }
    }
}

/// Counts its users: the clocks stay on until each has disabled it. From any
/// context.
pub fn enable(module: Module) {
    STATE.with(|state| {
        if !state.gating {
            ungate();
            state.gating = true;
        }
        if module == Module::Wifi && !state.wifi_low_power_clock {
            lpcon(LPCON_WIFI_LP_CLK_CONF).write_value(CLK_WIFIPWR_LP_SEL_OSC_SLOW);
            set(lpcon(LPCON_CLK_CONF), CLK_WIFIPWR_EN, true);
            state.wifi_low_power_clock = true;
        }
        for &clock in module.clocks() {
            state.users[clock as usize] += 1;
            if state.users[clock as usize] == 1 {
                configure(clock, true, state);
            }
        }
    });
}

pub fn disable(module: Module) {
    STATE.with(|state| {
        for &clock in module.clocks() {
            let users = &mut state.users[clock as usize];
            if *users == 0 {
                continue;
            }
            *users -= 1;
            if *users == 0 {
                configure(clock, false, state);
            }
        }
    });
}

/// Once the Wi-Fi is initialized, its MAC and baseband keep their clocks, as
/// they keep state that its driver relies on.
pub fn set_wifi_initialized(initialized: bool) {
    STATE.with(|state| state.wifi_initialized = initialized);
}

/// The clocks that the modem has on, of which the PHY needs some.
pub fn clock_bits() -> u32 {
    syscon(SYSCON_CLK_CONF1).read()
}

pub fn reset_wifi_mac() {
    set(syscon(SYSCON_RST_CONF), RST_WIFIMAC, true);
    set(syscon(SYSCON_RST_CONF), RST_WIFIMAC, false);
}

pub const fn xtal_hz() -> u32 {
    XTAL_HZ
}

/// The address that the chip came with, of which the station's is the first,
/// that of an access point the second and that of Bluetooth the third.
pub fn mac_address(index: u8) -> [u8; 6] {
    let low = EFUSE.rd_mac_spi_sys_0().read().0;
    let high = EFUSE.rd_mac_spi_sys_1().read().0;
    let base = u64::from(high & 0xffff) << 32 | u64::from(low);
    let address = (base + u64::from(index)).to_be_bytes();
    [address[2], address[3], address[4], address[5], address[6], address[7]]
}

/// Random only while the radio is on, which the generator takes noise from.
pub fn random() -> u32 {
    LPPERI.clk_en().modify(|w| w.set_rng_ck_en(true));
    LPPERI.rng_data().read().0
}

/// As `random`, the source of `devkit::random`.
pub fn fill_random(buffer: &mut [u8]) {
    for chunk in buffer.chunks_mut(4) {
        chunk.copy_from_slice(&random().to_le_bytes()[..chunk.len()]);
    }
}

/// The period of the clock of the low-power domain, in microseconds with 19
/// fractional bits, as the radio's sleep needs it, also kept where the boot
/// ROM's functions look it up. Takes about 8 ms; 0 if it could not be measured.
pub fn slow_clock_period() -> u32 {
    if TIMG0.rtccalicfg().read().rtc_cali_start_cycling() {
        TIMG0.rtccalicfg2().modify(|w| w.set_rtc_cali_timeout_thres(1));
        while !TIMG0.rtccalicfg().read().rtc_cali_rdy() && !TIMG0.rtccalicfg2().read().rtc_cali_timeout() {}
    }
    PCR.ctrl_32k_conf().modify(|w| w.set_32k_sel(CAL_CLK_RC_SLOW));
    TIMG0.rtccalicfg().modify(|w| {
        w.set_rtc_cali_start_cycling(false);
        w.set_rtc_cali_max(CAL_CYCLES);
    });
    TIMG0.rtccalicfg2().modify(|w| w.set_rtc_cali_timeout_thres(CAL_CYCLES << 10));
    TIMG0.rtccalicfg().modify(|w| w.set_rtc_cali_start(false));
    TIMG0.rtccalicfg().modify(|w| w.set_rtc_cali_start(true));
    spin(Duration::from_micros(u64::from(CAL_CYCLES) * 1_000_000 / u64::from(RC_SLOW_HZ)));
    let xtal_cycles = loop {
        if TIMG0.rtccalicfg().read().rtc_cali_rdy() {
            break TIMG0.rtccalicfg1().read().rtc_cali_value();
        }
        if TIMG0.rtccalicfg2().read().rtc_cali_timeout() {
            break 0;
        }
    };
    TIMG0.rtccalicfg().modify(|w| w.set_rtc_cali_start(false));
    let divisor = u64::from(CAL_CYCLES) * u64::from(XTAL_HZ / 1_000_000);
    let period = ((u64::from(xtal_cycles) << CAL_FRACT) / divisor) as u32;
    if period != 0 {
        LP_AON.store(SLOW_CLOCK_STORE).write(|w| w.set_store(period));
    }
    period
}
