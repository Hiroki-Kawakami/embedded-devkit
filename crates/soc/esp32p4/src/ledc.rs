/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The outputs of the LED PWM controller as PWMs of the HAL, from the crystal,
 * on any pins through the GPIO matrix.
 */

use devkit_core::claim::{Claim, Claims};
use devkit_core::hal::pwm;
use devkit_core::hal::{self, Error};
use devkit_core::sync::OnceLock;
use driver_espressif::ledc::{CHANNELS, Ledc};

use crate::gpio::{GPIO, Pin};
use crate::regs::HP_SYS_CLKRST;

const XTAL_HZ: u32 = 40_000_000;
const FIRST_SIGNAL: u32 = 126;

static LEDC: Ledc = unsafe { Ledc::new(0x500d_3000) };
static CLAIMS: Claims = Claims::new();
static CLOCKS: OnceLock<()> = OnceLock::new();

pub struct Config {
    pub pin: usize,
    pub frequency_hz: u32,
    /// Of the duty, up to 20 and fewer for higher frequencies.
    pub bits: u32,
}

/// An output, low until a duty is set, and again once dropped. Outputs of the
/// same frequency and bits share a timer, of which there are 4.
pub struct Pwm {
    channel: usize,
    timer: usize,
    bits: u32,
    pin: Pin,
    _claim: Claim,
}

impl Pwm {
    /// `InvalidArgument` if there is no such pin, `Unsupported` for a
    /// frequency and bits that the crystal cannot be divided to, `InUse` if
    /// all channels, or all timers, are in use.
    pub fn new(config: &Config) -> hal::Result<Self> {
        let (channel, claim) = (0..CHANNELS)
            .find_map(|channel| CLAIMS.claim(channel).ok().map(|claim| (channel, claim)))
            .ok_or(Error::InUse)?;
        let mut pin = Pin::new(config.pin)?;
        CLOCKS.get_or_init(|| {
            HP_SYS_CLKRST.soc_clk_ctrl3().modify(|w| w.set_reg_ledc_apb_clk_en(true));
            HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_ledc(true));
            HP_SYS_CLKRST.hp_rst_en1().modify(|w| w.set_reg_rst_en_ledc(false));
            HP_SYS_CLKRST.peri_clk_ctrl22().modify(|w| {
                w.set_reg_ledc_clk_src_sel(0);
                w.set_reg_ledc_clk_en(true);
            });
        });
        let timer = LEDC.take_timer(XTAL_HZ, config.frequency_hz, config.bits)?;
        LEDC.start(channel, timer, 0);
        pin.connect_output(FIRST_SIGNAL + channel as u32);
        GPIO.set_output_enable(pin.number(), true);
        Ok(Self { channel, timer, bits: config.bits, pin, _claim: claim })
    }
}

impl Drop for Pwm {
    fn drop(&mut self) {
        GPIO.set_output_enable(self.pin.number(), false);
        LEDC.stop(self.channel);
        LEDC.release_timer(self.timer);
    }
}

impl pwm::Pwm for Pwm {
    fn max_duty(&self) -> u32 {
        1 << self.bits
    }

    async fn set_duty(&mut self, duty: u32) -> hal::Result<()> {
        if duty > 1 << self.bits {
            return Err(Error::InvalidArgument);
        }
        LEDC.set_duty(self.channel, duty);
        Ok(())
    }
}
