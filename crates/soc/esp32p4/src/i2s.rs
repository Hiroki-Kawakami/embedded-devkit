/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The I2S controller as a bus of the HAL that sends on one line, on any pins
 * through the GPIO matrix, from the APLL.
 */

use alloc::sync::Arc;

use devkit::claim::{Claim, Claims};
use devkit::hal::i2s::{Bus, Formats, Ring, SharedBus};
use devkit::hal::{self, Error};

use crate::ahb_gdma;
use crate::apll::{self, Apll};
use crate::gpio::{GPIO, Pin};
use crate::regs::{HP_SYS_CLKRST, I2S0, LP_AON_CLKRST};

const BCLK_SIGNAL: u32 = 25;
const MCLK_SIGNAL: u32 = 26;
const WS_SIGNAL: u32 = 27;
const DATA_SIGNAL: u32 = 28;
const DMA_PERIPHERAL: u32 = 3;
const SOURCE_APLL: u32 = 1;

const SLOTS: u32 = 2;
/// Rates that the APLL makes both 48 kHz and 44.1 kHz and most of their
/// multiples from.
const APLL_HZ: [u32; 2] = [98_304_000, 90_316_800];
const MAX_RATE: u32 = 192_000;
const MIN_RATE: u32 = 8000;
/// The lowest that MCLK and BCLK are divided by.
const MIN_DIVIDER: u32 = 2;
const MAX_BCLK_DIVIDER: u32 = 64;

static CLAIMS: Claims = Claims::new();
static OUTPUTS: Claims = Claims::new();

/// Frames of two slots in the format of Philips: the left one while WS is low,
/// each from the second BCLK on, most significant bit first.
pub struct Config {
    /// If what is connected needs it.
    pub mclk: Option<usize>,
    pub bclk: usize,
    pub ws: usize,
    /// MCLK per frame, such as 256.
    pub mclk_multiple: u32,
    /// BCLK per slot: 16, 24 or 32. Samples of fewer bits have zeros after them.
    pub slot_bits: u8,
}

/// The controller and the pins of its clocks. One line sends, stereo, or mono
/// in both slots.
pub struct I2s {
    _clocks: [Pin; 2],
    _mclk: Option<Pin>,
    mclk_multiple: u32,
    slot_bits: u8,
    apll: Option<Apll>,
    _claim: Claim,
}

impl I2s {
    /// `InvalidArgument` if there are no such pins, or BCLK is not MCLK divided
    /// by 2 to 64.
    pub fn new(config: &Config) -> hal::Result<Arc<SharedBus<Self>>> {
        if !matches!(config.slot_bits, 16 | 24 | 32) || bclk_divider(config.mclk_multiple, config.slot_bits).is_none() {
            return Err(Error::InvalidArgument);
        }
        let claim = CLAIMS.claim(0)?;
        let mut mclk = config.mclk.map(Pin::new).transpose()?;
        let mut clocks = [Pin::new(config.bclk)?, Pin::new(config.ws)?];

        HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_i2s0_apb_clk_en(true));
        HP_SYS_CLKRST.hp_rst_en2().modify(|w| w.set_reg_rst_en_i2s0_apb(true));
        HP_SYS_CLKRST.hp_rst_en2().modify(|w| w.set_reg_rst_en_i2s0_apb(false));
        LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_pad_i2s0_mclk_en(true));
        HP_SYS_CLKRST.peri_clk_ctrl14().modify(|w| w.set_reg_i2s0_mst_clk_sel(true));

        let signals = [MCLK_SIGNAL, BCLK_SIGNAL, WS_SIGNAL];
        let [bclk, ws] = &mut clocks;
        for (pin, signal) in [mclk.as_mut(), Some(bclk), Some(ws)].into_iter().zip(signals) {
            if let Some(pin) = pin {
                pin.connect_output(signal);
                GPIO.set_output_enable(pin.number(), true);
            }
        }
        Ok(SharedBus::new(Self {
            _clocks: clocks,
            _mclk: mclk,
            mclk_multiple: config.mclk_multiple,
            slot_bits: config.slot_bits,
            apll: None,
            _claim: claim,
        }))
    }
}

fn bclk_divider(mclk_multiple: u32, slot_bits: u8) -> Option<u32> {
    let bits = SLOTS * u32::from(slot_bits);
    let divider = mclk_multiple / bits;
    let fits = mclk_multiple.is_multiple_of(bits) && (MIN_DIVIDER..=MAX_BCLK_DIVIDER).contains(&divider);
    fits.then_some(divider)
}

/// What the APLL runs at for `mclk_hz`, and is divided by.
fn apll_hz(mclk_hz: u32) -> (u32, u32) {
    let hz = APLL_HZ.into_iter().find(|hz| hz.is_multiple_of(mclk_hz)).unwrap_or(apll::MAX_HZ / mclk_hz * mclk_hz);
    (hz, hz / mclk_hz)
}

fn set_divider(divider: u32) {
    let set_integer = |n| HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| w.set_reg_i2s0_tx_div_n(n));
    let set_fraction = |y| {
        HP_SYS_CLKRST.peri_clk_ctrl14().modify(|w| {
            w.set_reg_i2s0_tx_div_yn1(false);
            w.set_reg_i2s0_tx_div_z(0);
            w.set_reg_i2s0_tx_div_y(y);
        });
        HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| w.set_reg_i2s0_tx_div_x(0));
    };
    // Without this step, as ESP-IDF has it, the clock may be divided twice.
    set_integer(2);
    set_fraction(1);
    set_fraction(0);
    set_integer(divider);
}

impl Drop for I2s {
    fn drop(&mut self) {
        LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_pad_i2s0_mclk_en(false));
        HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_i2s0_apb_clk_en(false));
    }
}

/// The part that sends, with its pin and its channel of the DMA.
pub struct Output {
    _pin: Pin,
    dma: ahb_gdma::Output,
    _claim: Claim,
}

impl Bus for I2s {
    /// The number of a pin.
    type Line = usize;
    type Output = Output;

    fn formats(&self) -> Formats {
        let bits: &[u8] = match self.slot_bits {
            16 => &[16],
            24 => &[16, 24],
            _ => &[16, 24, 32],
        };
        let max = (apll::MAX_HZ / MIN_DIVIDER / self.mclk_multiple).min(MAX_RATE);
        Formats { rates: MIN_RATE..=max, bits, channels: &[1, 2] }
    }

    fn attach(&mut self, line: usize) -> hal::Result<Output> {
        let claim = OUTPUTS.claim(0)?;
        let mut pin = Pin::new(line)?;
        let dma = ahb_gdma::Output::new(DMA_PERIPHERAL)?;
        pin.connect_output(DATA_SIGNAL);
        GPIO.set_output_enable(pin.number(), true);
        Ok(Output { _pin: pin, dma, _claim: claim })
    }

    fn start_clock(&mut self, rate: u32) -> hal::Result<()> {
        let (hz, divider) = apll_hz(rate * self.mclk_multiple);
        self.apll = Some(Apll::start(hz)?);
        HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| {
            w.set_reg_i2s0_tx_clk_src_sel(SOURCE_APLL);
            w.set_reg_i2s0_tx_clk_en(true);
        });
        set_divider(divider);
        Ok(())
    }

    fn stop_clock(&mut self) {
        HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| w.set_reg_i2s0_tx_clk_en(false));
        self.apll = None;
    }

    fn start(&mut self, output: &mut Output, ring: Arc<Ring>) -> hal::Result<()> {
        let format = *ring.format();
        let slot_bits = u32::from(self.slot_bits);
        let bclk_divider = bclk_divider(self.mclk_multiple, self.slot_bits).ok_or(Error::InvalidArgument)?;
        let mono = format.channels == 1;

        I2S0.tx_conf().modify(|w| w.set_tx_reset(true));
        I2S0.tx_conf().modify(|w| w.set_tx_reset(false));
        I2S0.tx_conf().modify(|w| {
            w.set_tx_slave_mod(false);
            w.set_tx_stop_en(false);
            w.set_tx_mono(mono);
            w.set_tx_chan_equal(mono);
            w.set_tx_big_endian(false);
            w.set_tx_msb_shift(true);
            w.set_tx_left_align(true);
            w.set_tx_24_fill_en(false);
            w.set_tx_ws_idle_pol(false);
            w.set_tx_bit_order(false);
            w.set_tx_tdm_en(true);
            w.set_tx_pdm_en(false);
            w.set_tx_pcm_bypass(true);
            w.set_tx_bck_div_num(bclk_divider - 1);
        });
        I2S0.tx_conf1().modify(|w| {
            w.set_tx_tdm_ws_width(slot_bits - 1);
            w.set_tx_bits_mod(u32::from(format.bits) - 1);
            w.set_tx_half_sample_bits(slot_bits - 1);
            w.set_tx_tdm_chan_bits(slot_bits - 1);
        });
        I2S0.tx_tdm_ctrl().write(|w| {
            // With `tx_chan_equal`, a slot that is off sends what the one
            // before did.
            w.set_tx_tdm_chan0_en(true);
            w.set_tx_tdm_chan1_en(!mono);
            w.set_tx_tdm_tot_chan_num(SLOTS - 1);
            w.set_tx_tdm_skip_msk_en(false);
        });

        output.dma.reset();
        I2S0.tx_conf().modify(|w| w.set_tx_fifo_reset(true));
        I2S0.tx_conf().modify(|w| w.set_tx_fifo_reset(false));
        output.dma.start(ring)?;
        I2S0.tx_conf().modify(|w| w.set_tx_update(true));
        while I2S0.tx_conf().read().tx_update() {}
        I2S0.tx_conf().modify(|w| w.set_tx_start(true));
        Ok(())
    }

    fn stop(&mut self, output: &mut Output) {
        I2S0.tx_conf().modify(|w| w.set_tx_start(false));
        output.dma.reset();
    }
}
