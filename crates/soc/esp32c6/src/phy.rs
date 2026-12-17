/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The PHY of the radio, for the Wi-Fi MAC: libphy of ESP-IDF, in phy_blob/.
 */

use alloc::vec;
use core::ffi::{c_char, c_int};
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use devkit::sync::Mutex;
use devkit::time::{Duration, spin};

use crate::clocks::XTAL_HZ;
use crate::modem::{self, Module};
use crate::rom;

const CALIBRATION_SIZE: usize = 1904;
const CAL_FULL: u32 = 2;

unsafe extern "C" {
    fn register_chipv7_phy(init: *const [u8; 128], calibration: *mut u8, mode: u32) -> i32;
    fn phy_wakeup_init();
    fn phy_close_rf();
    fn phy_xpd_tsens();
    fn phy_wait_freq_hw_hop_done();
    fn phy_wifi_enable_set(enable: u8);
    fn phy_init_param_set(param: u8);
    fn phy_param_track_tot(wifi: bool, ble_154: bool);
    fn phy_change_channel(mhz: u32, a: u32, b: u32, bandwidth: u32);
    fn phy_get_max_pwr(rate: u8, power: *mut [i8; 2]);
}

static INIT_DATA: [u8; 128] = {
    let mut data = [0; 128];
    let head = [
        0x0a, 0x00, 0x50, 0x50, 0x50, 0x50, 0x50, 0x4c, 0x4c, 0x4c, 0x4c, 0x48, 0x44, 0x3c, 0x3c, 0x3c, 0x4c, 0x4c,
        0x4c, 0x48,
    ];
    let mut i = 0;
    while i < head.len() {
        data[i] = head[i];
        i += 1;
    }
    data[127] = 0x51;
    data
};

static CALIBRATED: Mutex<bool> = Mutex::new(false);

pub(crate) fn enable() {
    let mut calibrated = CALIBRATED.lock();
    modem::enable(Module::Phy);
    modem::enable(Module::PhyCalibration);
    if *calibrated {
        unsafe { phy_wakeup_init() };
    } else {
        let mut data = vec![0u8; CALIBRATION_SIZE];
        data[4..10].copy_from_slice(&modem::mac_address(0));
        unsafe {
            phy_init_param_set(1);
            register_chipv7_phy(&INIT_DATA, data.as_mut_ptr(), CAL_FULL);
        }
        *calibrated = true;
    }
    modem::disable(Module::PhyCalibration);
    unsafe {
        phy_param_track_tot(true, false);
        phy_wifi_enable_set(1);
    }
}

pub(crate) fn disable() {
    let _calibrated = CALIBRATED.lock();
    unsafe {
        phy_wifi_enable_set(0);
        phy_close_rf();
        phy_xpd_tsens();
        phy_wait_freq_hw_hop_done();
    }
    modem::disable(Module::Phy);
}

/// `above` is `None` for 20 MHz, else where the secondary channel is.
pub(crate) fn set_channel(channel: u8, above: Option<bool>) {
    let mhz = if channel == 14 { 2484 } else { 2407 + 5 * u32::from(channel) };
    let (mhz, bandwidth) = match above {
        None => (mhz, 0),
        Some(true) => (mhz + 10, 2),
        Some(false) => (mhz - 10, 3),
    };
    unsafe { phy_change_channel(mhz, 1, 0, bandwidth) };
}

/// In dBm, of a rate by the code that the MAC takes, once enabled: at 20 MHz,
/// then at 40 MHz.
pub(crate) fn max_power(rate: u8) -> [i8; 2] {
    let mut power = [0; 2];
    unsafe { phy_get_max_pwr(rate, &mut power) };
    power
}

pub(crate) fn track() {
    unsafe { phy_param_track_tot(true, false) };
}

pub(crate) fn disable_low_rate() {
    unsafe { rom::phy_disable_low_rate() };
}

static I2C_DEPTH: AtomicU32 = AtomicU32::new(0);
static I2C_INTERRUPTS_ON: AtomicBool = AtomicBool::new(false);

/// libphy's weak defaults do nothing.
#[unsafe(no_mangle)]
extern "C" fn phy_i2c_enter_critical() {
    let on = arch::interrupt::is_on();
    arch::interrupt::turn_off();
    if I2C_DEPTH.fetch_add(1, Ordering::Relaxed) == 0 {
        I2C_INTERRUPTS_ON.store(on, Ordering::Relaxed);
    }
}

#[unsafe(no_mangle)]
extern "C" fn phy_i2c_exit_critical() {
    if I2C_DEPTH.fetch_sub(1, Ordering::Relaxed) == 1 && I2C_INTERRUPTS_ON.load(Ordering::Relaxed) {
        unsafe { arch::interrupt::turn_on() };
    }
}

#[unsafe(no_mangle)]
extern "C" fn ets_delay_us(us: u32) {
    spin(Duration::from_micros(us.into()));
}

#[unsafe(no_mangle)]
extern "C" fn rtc_clk_xtal_freq_get() -> u32 {
    XTAL_HZ / 1_000_000
}

/// Only for libphy's version string: the arguments are left alone.
#[unsafe(no_mangle)]
unsafe extern "C" fn sprintf(dest: *mut c_char, _format: *const c_char) -> c_int {
    unsafe { *dest = 0 };
    0
}

#[unsafe(no_mangle)]
extern "C" fn phy_printf(_format: *const c_char) -> c_int {
    0
}
