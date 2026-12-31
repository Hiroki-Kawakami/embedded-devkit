/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The I2S controller as a bus of the HAL that sends on one line and receives on
 * another, on any pins through the GPIO matrix, from the APLL.
 */

use alloc::sync::Arc;
use core::arch::asm;

use devkit::claim::{Claim, Claims};
use devkit::hal::i2s::{Bus, Formats, ReceiveBus, ReceiveRing, Ring, SharedBus};
use devkit::hal::{self, Error};
use devkit::sync::critical;
use devkit::time::{Duration, Instant, spin};
use devkit_config::soc::CPU_CLOCK_HZ;

use crate::ahb_gdma;
use crate::apll::{self, Apll};
use crate::gpio::{GPIO, Pin};
use crate::regs::{HP_SYS_CLKRST, I2S0, LP_AON_CLKRST};

const BCLK_SIGNAL: u32 = 25;
const MCLK_SIGNAL: u32 = 26;
const WS_SIGNAL: u32 = 27;
const DATA_SIGNAL: u32 = 28;
const DATA_INPUT_SIGNAL: usize = 28;
const DMA_PERIPHERAL: u32 = 3;
const SOURCE_APLL: u32 = 1;

const SLOTS: u32 = 2;
const RECEIVED_BITS: u32 = 16;
/// Rates that the APLL makes both 48 kHz and 44.1 kHz and most of their
/// multiples from.
const APLL_HZ: [u32; 2] = [98_304_000, 90_316_800];
const MAX_RATE: u32 = 192_000;
const MIN_RATE: u32 = 8000;
/// The lowest that MCLK and BCLK are divided by.
const MIN_DIVIDER: u32 = 2;
const MAX_BCLK_DIVIDER: u32 = 64;
/// A frame lasts 125 us at most.
const WS_TIMEOUT: Duration = Duration::from_millis(10);
/// Reads of WS in a row, during which nothing may interrupt.
const WS_READS: usize = 32;
const START_TRIES: usize = 100;
const PRIMING_FRAMES: u32 = 4;

static CLAIMS: Claims = Claims::new();
static OUTPUTS: Claims = Claims::new();
static INPUTS: Claims = Claims::new();

/// Frames in the format of Philips: the first half while WS is low, each from
/// the second BCLK on, most significant bit first. A half is one slot of a line
/// that sends, and one or two of 16 bits or more of a line that receives.
pub struct Config {
    /// If what is connected needs it.
    pub mclk: Option<usize>,
    pub bclk: usize,
    pub ws: usize,
    /// MCLK per frame, such as 256.
    pub mclk_multiple: u32,
    /// BCLK per slot that is sent: 16, 24 or 32. Samples of fewer bits have
    /// zeros after them.
    pub slot_bits: u8,
}

/// The controller and the pins of its clocks. One line sends, stereo, or mono
/// in both slots, and one receives.
pub struct I2s {
    bclk: Pin,
    ws: Pin,
    mclk: Option<Pin>,
    bclk_divider: u32,
    mclk_multiple: u32,
    slot_bits: u8,
    /// Of the last start of the clocks.
    rate: u32,
    /// Something was sent since then.
    primed: bool,
    apll: Option<Apll>,
    _claim: Claim,
}

impl I2s {
    /// `InvalidArgument` if there are no such pins, or BCLK is not MCLK divided
    /// by 2 to 64.
    pub fn new(config: &Config) -> hal::Result<Arc<SharedBus<Self>>> {
        if !matches!(config.slot_bits, 16 | 24 | 32) {
            return Err(Error::InvalidArgument);
        }
        let bclk_divider = bclk_divider(config.mclk_multiple, config.slot_bits).ok_or(Error::InvalidArgument)?;
        let claim = CLAIMS.claim(0)?;
        let mut bus = Self {
            mclk: config.mclk.map(Pin::new).transpose()?,
            bclk: Pin::new(config.bclk)?,
            ws: Pin::new(config.ws)?,
            bclk_divider,
            mclk_multiple: config.mclk_multiple,
            slot_bits: config.slot_bits,
            rate: MIN_RATE,
            primed: false,
            apll: None,
            _claim: claim,
        };

        HP_SYS_CLKRST.soc_clk_ctrl2().modify(|w| w.set_reg_i2s0_apb_clk_en(true));
        HP_SYS_CLKRST.hp_rst_en2().modify(|w| w.set_reg_rst_en_i2s0_apb(true));
        HP_SYS_CLKRST.hp_rst_en2().modify(|w| w.set_reg_rst_en_i2s0_apb(false));
        LP_AON_CLKRST.hp_clk_ctrl().modify(|w| w.set_hp_pad_i2s0_mclk_en(true));
        HP_SYS_CLKRST.peri_clk_ctrl14().modify(|w| w.set_reg_i2s0_mst_clk_sel(true));

        let signals = [MCLK_SIGNAL, BCLK_SIGNAL, WS_SIGNAL];
        for (pin, signal) in [bus.mclk.as_mut(), Some(&mut bus.bclk), Some(&mut bus.ws)].into_iter().zip(signals) {
            if let Some(pin) = pin {
                pin.connect_output(signal);
                GPIO.set_output_enable(pin.number(), true);
            }
        }
        Ok(SharedBus::new(bus))
    }

    /// Calls `f` as the second half of a frame begins. False if that was not
    /// done within the first part of the half: code that is not in the cache
    /// yet takes longer.
    fn at_second_half(&self, f: impl Fn()) -> hal::Result<bool> {
        let tenth = CPU_CLOCK_HZ / 10 / self.rate;
        let start = Instant::now();
        while start.elapsed() < WS_TIMEOUT {
            let done = critical(|| {
                let mut low = None;
                for _ in 0..WS_READS {
                    let now = cycles();
                    if !self.ws.is_high() {
                        low = Some(now);
                    } else if let Some(low) = low {
                        // It may still be taking a sample as WS changes.
                        while cycles().wrapping_sub(low) < tenth {}
                        f();
                        return Some(cycles().wrapping_sub(low) < 3 * tenth);
                    } else {
                        return None;
                    }
                }
                None
            });
            if let Some(in_time) = done {
                return Ok(in_time);
            }
        }
        Err(Error::Timeout)
    }
}

/// Of the CPU's clock.
fn cycles() -> u32 {
    let count;
    unsafe { asm!("csrr {}, mcycle", out(reg) count, options(nomem, nostack)) };
    count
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

/// Of the part that receives, which samples BCLK with it: the fastest one.
fn start_input_clock() {
    HP_SYS_CLKRST.peri_clk_ctrl11().modify(|w| {
        w.set_reg_i2s0_rx_clk_src_sel(SOURCE_APLL);
        w.set_reg_i2s0_rx_clk_en(true);
    });
    HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| {
        w.set_reg_i2s0_rx_div_yn1(false);
        w.set_reg_i2s0_rx_div_z(0);
    });
    HP_SYS_CLKRST.peri_clk_ctrl12().modify(|w| {
        w.set_reg_i2s0_rx_div_n(MIN_DIVIDER);
        w.set_reg_i2s0_rx_div_x(0);
        w.set_reg_i2s0_rx_div_y(0);
    });
}

fn set_samples(bits: u8, mono: bool) {
    I2S0.tx_conf().modify(|w| {
        w.set_tx_mono(mono);
        w.set_tx_chan_equal(mono);
    });
    I2S0.tx_conf1().modify(|w| w.set_tx_bits_mod(u32::from(bits) - 1));
    I2S0.tx_tdm_ctrl().write(|w| {
        // With `tx_chan_equal`, a slot that is off sends what the one
        // before did.
        w.set_tx_tdm_chan0_en(true);
        w.set_tx_tdm_chan1_en(!mono);
        w.set_tx_tdm_tot_chan_num(SLOTS - 1);
        w.set_tx_tdm_skip_msk_en(false);
    });
    I2S0.tx_conf().modify(|w| w.set_tx_update(true));
    while I2S0.tx_conf().read().tx_update() {}
}

fn reset_output_fifo() {
    I2S0.tx_conf().modify(|w| w.set_tx_fifo_reset(true));
    I2S0.tx_conf().modify(|w| w.set_tx_fifo_reset(false));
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

/// The part that receives, with its pin and its channel of the DMA.
pub struct Input {
    _pin: Pin,
    dma: ahb_gdma::Input,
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

    /// Also starts the part that sends, which makes BCLK and WS: it sends
    /// zeros while there is nothing in its FIFO.
    fn start_clock(&mut self, rate: u32) -> hal::Result<()> {
        let (hz, divider) = apll_hz(rate * self.mclk_multiple);
        self.apll = Some(Apll::start(hz)?);
        self.rate = rate;
        self.primed = false;
        HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| {
            w.set_reg_i2s0_tx_clk_src_sel(SOURCE_APLL);
            w.set_reg_i2s0_tx_clk_en(true);
        });
        set_divider(divider);

        let slot_bits = u32::from(self.slot_bits);
        I2S0.tx_conf().modify(|w| w.set_tx_reset(true));
        I2S0.tx_conf().modify(|w| w.set_tx_reset(false));
        I2S0.tx_conf().modify(|w| {
            w.set_tx_slave_mod(false);
            w.set_tx_stop_en(false);
            w.set_tx_big_endian(false);
            w.set_tx_msb_shift(true);
            w.set_tx_left_align(true);
            w.set_tx_24_fill_en(false);
            w.set_tx_ws_idle_pol(false);
            w.set_tx_bit_order(false);
            w.set_tx_tdm_en(true);
            w.set_tx_pdm_en(false);
            w.set_tx_pcm_bypass(true);
            w.set_tx_bck_div_num(self.bclk_divider - 1);
            w.set_sig_loopback(true);
        });
        I2S0.tx_conf1().modify(|w| {
            w.set_tx_tdm_ws_width(slot_bits - 1);
            w.set_tx_half_sample_bits(slot_bits - 1);
            w.set_tx_tdm_chan_bits(slot_bits - 1);
        });
        reset_output_fifo();
        set_samples(self.slot_bits, false);
        I2S0.tx_conf().modify(|w| w.set_tx_start(true));
        Ok(())
    }

    fn stop_clock(&mut self) {
        I2S0.tx_conf().modify(|w| w.set_tx_start(false));
        HP_SYS_CLKRST.peri_clk_ctrl13().modify(|w| w.set_reg_i2s0_tx_clk_en(false));
        self.apll = None;
    }

    fn start(&mut self, output: &mut Output, ring: Arc<Ring>) -> hal::Result<()> {
        let format = *ring.format();
        output.dma.reset();
        output.dma.prepare(ring)?;
        set_samples(format.bits, format.channels == 1);
        if !self.primed {
            // As it started with nothing to send, left and right are the other
            // way round until it has sent something: the silence of the ring.
            self.at_second_half(|| output.dma.start())?;
            spin(Duration::from_micros((PRIMING_FRAMES * 1_000_000).div_ceil(self.rate).into()));
            self.at_second_half(|| output.dma.rewind())?;
            self.primed = true;
        }
        // Samples are taken half a frame ahead: what comes in the first half
        // would swap left and right.
        for _ in 0..START_TRIES {
            if self.at_second_half(reset_output_fifo)? && self.at_second_half(|| output.dma.start())? {
                return Ok(());
            }
            self.at_second_half(|| output.dma.rewind())?;
        }
        Err(Error::Timeout)
    }

    fn stop(&mut self, output: &mut Output) {
        // If the DMA stops while a sample is taken, those of all later starts
        // are shifted by some bytes, until the clocks stop.
        let stopped = self.at_second_half(|| output.dma.rewind()).and_then(|_| self.at_second_half(reset_output_fifo));
        if let Err(error) = stopped {
            devkit::error!("I2S: stopping the output: {error:?}");
        }
        output.dma.reset();
    }
}

impl ReceiveBus for I2s {
    type Input = Input;

    fn receive_formats(&self) -> Formats {
        let channels: &[u8] = if u32::from(self.slot_bits) >= 2 * RECEIVED_BITS { &[2, 4] } else { &[2] };
        Formats { bits: &[RECEIVED_BITS as u8], channels, ..self.formats() }
    }

    fn attach_input(&mut self, line: usize) -> hal::Result<Input> {
        let claim = INPUTS.claim(0)?;
        let mut pin = Pin::new(line)?;
        let dma = ahb_gdma::Input::new(DMA_PERIPHERAL)?;
        pin.connect_input(DATA_INPUT_SIGNAL);
        Ok(Input { _pin: pin, dma, _claim: claim })
    }

    fn start_input(&mut self, input: &mut Input, ring: Arc<ReceiveRing>) -> hal::Result<()> {
        let slots = u32::from(ring.format().channels);
        let half_bits = u32::from(self.slot_bits);
        let block_bytes = ring.block_bytes() as u32;

        start_input_clock();
        I2S0.rx_conf().modify(|w| w.set_rx_reset(true));
        I2S0.rx_conf().modify(|w| w.set_rx_reset(false));
        I2S0.rx_conf().modify(|w| {
            w.set_rx_slave_mod(true);
            w.set_rx_stop_mode(0);
            w.set_rx_mono(false);
            w.set_rx_mono_fst_vld(false);
            w.set_rx_big_endian(false);
            w.set_rx_msb_shift(true);
            w.set_rx_left_align(true);
            w.set_rx_24_fill_en(false);
            w.set_rx_ws_idle_pol(false);
            w.set_rx_bit_order(false);
            w.set_rx_tdm_en(true);
            w.set_rx_pdm_en(false);
            w.set_rx_pcm_bypass(true);
        });
        I2S0.rx_conf1().modify(|w| {
            w.set_rx_tdm_ws_width(half_bits - 1);
            w.set_rx_bits_mod(RECEIVED_BITS - 1);
            w.set_rx_half_sample_bits(half_bits - 1);
            w.set_rx_tdm_chan_bits(2 * half_bits / slots - 1);
        });
        I2S0.rx_tdm_ctrl().write(|w| {
            w.set_rx_tdm_pdm_chan0_en(true);
            w.set_rx_tdm_pdm_chan1_en(true);
            w.set_rx_tdm_pdm_chan2_en(slots > 2);
            w.set_rx_tdm_pdm_chan3_en(slots > 2);
            w.set_rx_tdm_tot_chan_num(slots - 1);
        });

        input.dma.reset();
        I2S0.rx_conf().modify(|w| w.set_rx_fifo_reset(true));
        I2S0.rx_conf().modify(|w| w.set_rx_fifo_reset(false));
        if let Err(error) = input.dma.start(ring) {
            self.stop_input(input);
            return Err(error);
        }
        I2S0.rxeof_num().write(|w| w.set_rx_eof_num(block_bytes));
        I2S0.rx_conf().modify(|w| w.set_rx_update(true));
        while I2S0.rx_conf().read().rx_update() {}
        I2S0.rx_conf().modify(|w| w.set_rx_start(true));
        Ok(())
    }

    fn stop_input(&mut self, input: &mut Input) {
        I2S0.rx_conf().modify(|w| w.set_rx_start(false));
        input.dma.reset();
        HP_SYS_CLKRST.peri_clk_ctrl11().modify(|w| w.set_reg_i2s0_rx_clk_en(false));
    }
}
