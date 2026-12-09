/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The MIPI DSI host as one of the HAL, with its bridge, which the DW_GDMA
 * feeds from memory.
 */

use core::ptr::null_mut;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use devkit_core::claim::{Claim, Claims};
use devkit_core::executor::{self, sleep};
use devkit_core::hal::mipi_dsi::{self, Format, Link, Timing, Video};
use devkit_core::hal::{self, Error};
use devkit_core::sync::Signal;
use devkit_core::time::{Duration, Instant};

use crate::dw_gdma::{self, Transfer};
use crate::interrupt::{Interrupt, Source};
use crate::ldo::Ldo;
use crate::regs::{HP_SYS_CLKRST, MIPI_DSI_BRIDGE as BRIDGE, MIPI_DSI_HOST as HOST};

const BRIDGE_FIFO: usize = 0x5010_5000;
const HANDSHAKE_DSI: u32 = 0;
const SPLL_HZ: u64 = 480_000_000;
const PHY_CONFIG_SOURCE_F20M: u32 = 0;
const DPI_SOURCE_F240M: u32 = 1;
const LANE_RATES: core::ops::RangeInclusive<u32> = 80_000_000..=1_500_000_000;
const MAX_LANES: u8 = 2;
const TIMEOUT_CLOCK_HZ: u64 = 10_000_000;
const ESCAPE_CLOCK_HZ: u64 = 18_000_000;
const PLL_LOCK: Duration = Duration::from_millis(100);
const FIFO: Duration = Duration::from_millis(100);
const MIN_FRAME_TIMEOUT: Duration = Duration::from_millis(50);
const CMD_MODE: bool = true;
const LOW_POWER: bool = true;
const BURST_WITH_SYNC_PULSES: u32 = 2;
const COLOR_16BIT: u32 = 0;
const COLOR_24BIT: u32 = 5;
const DCS_SHORT_WRITE_0: u32 = 0x05;
const DCS_SHORT_WRITE_1: u32 = 0x15;
const DCS_LONG_WRITE: u32 = 0x39;
const DCS_READ_0: u32 = 0x06;
const SET_MAXIMUM_RETURN_SIZE: u32 = 0x37;
const BURST_LEN: u32 = 256;
const BRIDGE_FIFO_DEPTH: u32 = 1024;

/// Lane rates up to the end of each range of the PHY's PLL, in Mb/s, and the
/// range's number.
const PLL_RANGES: [(u32, u32); 40] = [
    (89, 0x00), (99, 0x10), (109, 0x20), (129, 0x01), (139, 0x11), (149, 0x21), (169, 0x02), (179, 0x12),
    (199, 0x22), (219, 0x03), (239, 0x13), (249, 0x23), (269, 0x04), (299, 0x14), (329, 0x05), (359, 0x15),
    (399, 0x25), (449, 0x06), (499, 0x16), (549, 0x07), (599, 0x17), (649, 0x08), (699, 0x18), (749, 0x09),
    (799, 0x19), (849, 0x29), (899, 0x39), (949, 0x0a), (999, 0x1a), (1049, 0x2a), (1099, 0x3a), (1149, 0x0b),
    (1199, 0x1b), (1249, 0x2b), (1299, 0x3b), (1349, 0x0c), (1399, 0x1c), (1449, 0x2c), (1500, 0x3c), (u32::MAX, 0x3c),
];

static CLAIMS: Claims = Claims::new();
static PENDING: AtomicUsize = AtomicUsize::new(0);
static FRAME: Signal<()> = Signal::new();
static FRAME_TIMEOUT_US: AtomicU32 = AtomicU32::new(0);
static TRANSFER_LEN: AtomicUsize = AtomicUsize::new(0);

/// The host, its PHY, and the supply of the PHY if the chip gives it.
pub struct Dsi {
    _supply: Option<Ldo>,
    link: Option<Opened>,
    video: Option<Streaming>,
    _claim: Claim,
}

#[derive(Clone, Copy)]
struct Opened {
    lanes: u8,
    lane_rate_hz: u64,
}

struct Streaming {
    _frames: Interrupt,
    _underrun: Interrupt,
}

impl Dsi {
    /// `supply` is the LDO that powers the PHY, at 2.5 V. `InUse` if the host
    /// is taken.
    pub fn new(supply: Option<Ldo>) -> hal::Result<Self> {
        let claim = CLAIMS.claim(0)?;
        Ok(Self { _supply: supply, link: None, video: None, _claim: claim })
    }

    fn opened(&self) -> Opened {
        self.link.expect("the DSI link is not open")
    }
}

impl Drop for Dsi {
    fn drop(&mut self) {
        mipi_dsi::Host::close(self);
    }
}

impl mipi_dsi::Host for Dsi {
    type Scanout = Scanout;

    /// `Unsupported` for more than 2 lanes, or a rate beyond 80 to 1500 Mb/s.
    async fn open(&mut self, link: &Link) -> hal::Result<()> {
        if link.lanes == 0 || link.lanes > MAX_LANES || !LANE_RATES.contains(&link.lane_rate_hz) {
            return Err(Error::Unsupported);
        }
        self.close();
        HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_dsi_sys_clk_en(true));
        HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_dsi_brg(true));
        HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_dsi_brg(false));
        HP_SYS_CLKRST.ref_clk_ctrl2().modify(|w| w.set_reg_ref_20m_clk_en(true));
        HP_SYS_CLKRST.peri_clk_ctrl02().modify(|w| w.set_reg_mipi_dsi_dphy_clk_src_sel(PHY_CONFIG_SOURCE_F20M));
        HP_SYS_CLKRST.peri_clk_ctrl03().modify(|w| {
            w.set_reg_mipi_dsi_dphy_cfg_clk_en(true);
            w.set_reg_mipi_dsi_dphy_pll_refclk_en(true);
        });

        HOST.phy_if_cfg().modify(|w| w.set_n_lanes(u32::from(link.lanes) - 1));
        HOST.pwr_up().write(|w| w.set_shutdownz(true));
        HOST.phy_rstz().modify(|w| w.set_phy_shutdownz(true));
        HOST.phy_rstz().modify(|w| w.set_phy_rstz(false));
        HOST.phy_rstz().modify(|w| w.set_phy_rstz(true));
        HOST.phy_rstz().modify(|w| {
            w.set_phy_enableclk(true);
            w.set_phy_forcepll(true);
        });

        let reference_hz = SPLL_HZ / u64::from(HP_SYS_CLKRST.ref_clk_ctrl1().read().reg_ref_20m_clk_div_num() + 1);
        let lane_rate_hz = set_pll(reference_hz, u64::from(link.lane_rate_hz));
        self.link = Some(Opened { lanes: link.lanes, lane_rate_hz });
        poll(PLL_LOCK, || HOST.phy_status().read().phy_lock()).await?;
        let stopped = 1 << 2 | 1 << 4 | if link.lanes > 1 { 1 << 7 } else { 0 };
        poll(PLL_LOCK, || HOST.phy_status().read().0 & stopped == stopped).await?;

        HOST.mode_cfg().write(|w| w.set_cmd_video_mode(CMD_MODE));
        HOST.lpclk_ctrl().write(|w| {
            w.set_auto_clklane_ctrl(true);
            w.set_phy_txrequestclkhs(true);
        });
        HOST.phy_tmr_cfg().write(|w| {
            w.set_phy_hs2lp_time(50);
            w.set_phy_lp2hs_time(104);
        });
        HOST.phy_tmr_lpclk_cfg().write(|w| {
            w.set_phy_clkhs2lp_time(46);
            w.set_phy_clklp2hs_time(128);
        });
        HOST.pckhdl_cfg().write(|w| {
            w.set_crc_rx_en(true);
            w.set_ecc_rx_en(true);
            w.set_eotp_tx_en(true);
        });
        let byte_clock = lane_rate_hz / 8;
        let divide = |hz: u64| ((byte_clock + hz / 2) / hz) as u32;
        HOST.clkmgr_cfg().write(|w| {
            w.set_to_clk_division(divide(TIMEOUT_CLOCK_HZ));
            w.set_tx_esc_clk_division(divide(ESCAPE_CLOCK_HZ));
        });
        HOST.to_cnt_cfg().write_value(Default::default());
        HOST.hs_rd_to_cnt().write_value(Default::default());
        HOST.lp_rd_to_cnt().write_value(Default::default());
        HOST.hs_wr_to_cnt().write_value(Default::default());
        HOST.lp_wr_to_cnt().write_value(Default::default());
        HOST.bta_to_cnt().write_value(Default::default());
        HOST.phy_tmr_rd_cfg().write(|w| w.set_max_rd_time(6000));
        HOST.phy_if_cfg().modify(|w| w.set_phy_stop_wait_time(0x3f));

        HOST.cmd_mode_cfg().write(|w| {
            w.set_ack_rqst_en(true);
            w.set_gen_sw_0p_tx(LOW_POWER);
            w.set_gen_sw_1p_tx(LOW_POWER);
            w.set_gen_sw_2p_tx(LOW_POWER);
            w.set_gen_sr_0p_tx(LOW_POWER);
            w.set_gen_sr_1p_tx(LOW_POWER);
            w.set_gen_sr_2p_tx(LOW_POWER);
            w.set_gen_lw_tx(LOW_POWER);
            w.set_dcs_sw_0p_tx(LOW_POWER);
            w.set_dcs_sw_1p_tx(LOW_POWER);
            w.set_dcs_sr_0p_tx(LOW_POWER);
            w.set_dcs_lw_tx(LOW_POWER);
            w.set_max_rd_pkt_size(LOW_POWER);
        });
        Ok(())
    }

    async fn write_dcs(&mut self, command: u8, parameters: &[u8]) -> hal::Result<()> {
        self.opened();
        let len = 1 + parameters.len();
        let len16 = u16::try_from(len).map_err(|_| Error::InvalidArgument)?;
        if len > 2 {
            let mut bytes = core::iter::once(command).chain(parameters.iter().copied());
            loop {
                let mut word = [0; 4];
                let mut n = 0;
                for (slot, byte) in word.iter_mut().zip(&mut bytes) {
                    *slot = byte;
                    n += 1;
                }
                if n == 0 {
                    break;
                }
                spin(FIFO, || !HOST.cmd_pkt_status().read().gen_pld_w_full())?;
                HOST.gen_pld_data().write(|w| w.0 = u32::from_le_bytes(word));
            }
            header(DCS_LONG_WRITE, u32::from(len16))?;
        } else if let [parameter] = parameters {
            header(DCS_SHORT_WRITE_1, u32::from(command) | u32::from(*parameter) << 8)?;
        } else {
            header(DCS_SHORT_WRITE_0, u32::from(command))?;
        }
        poll(FIFO, || {
            let status = HOST.cmd_pkt_status().read();
            status.gen_cmd_empty() && status.gen_pld_w_empty()
        })
        .await
    }

    /// `Unsupported` while video streams.
    async fn read_dcs(&mut self, command: u8, data: &mut [u8]) -> hal::Result<()> {
        self.opened();
        if self.video.is_some() {
            return Err(Error::Unsupported);
        }
        let len = u16::try_from(data.len()).map_err(|_| Error::InvalidArgument)?;
        header(SET_MAXIMUM_RETURN_SIZE, u32::from(len))?;
        HOST.pckhdl_cfg().modify(|w| w.set_bta_en(true));
        HOST.gen_vcid().modify(|w| w.set_gen_vcid_rx(0));
        header(DCS_READ_0, u32::from(command))?;
        poll(FIFO, || !HOST.cmd_pkt_status().read().gen_rd_cmd_busy()).await?;
        poll(FIFO, || !HOST.cmd_pkt_status().read().gen_pld_r_empty()).await?;
        let mut at = 0;
        while !HOST.cmd_pkt_status().read().gen_pld_r_empty() {
            for byte in HOST.gen_pld_data().read().0.to_le_bytes() {
                if let Some(slot) = data.get_mut(at) {
                    *slot = byte;
                }
                at += 1;
            }
        }
        Ok(())
    }

    /// `Unsupported` for a pixel clock that 240 MHz cannot be divided to, or a
    /// lane rate too low for it.
    async fn start_video(&mut self, video: &Video, address: usize) -> hal::Result<Scanout> {
        let Opened { lanes, lane_rate_hz } = self.opened();
        self.stop_video();
        let timing = &video.timing;
        let (bits, raw_type, color_coding) = match video.format {
            Format::Rgb565 => (16, 2, COLOR_16BIT),
            Format::Rgb888 => (24, 0, COLOR_24BIT),
        };
        let source_hz = SPLL_HZ / u64::from(HP_SYS_CLKRST.ref_clk_ctrl0().read().reg_ref_240m_clk_div_num() + 1);
        let pixel_clock = u64::from(timing.pixel_clock_hz);
        if pixel_clock == 0 || timing.width == 0 || timing.height == 0 {
            return Err(Error::InvalidArgument);
        }
        let divider = (source_hz + pixel_clock / 2) / pixel_clock;
        let line_bits = u64::from(timing.width) * bits * pixel_clock;
        if !(1..=256).contains(&divider) || line_bits > lane_rate_hz * u64::from(lanes) * u64::from(htotal(timing)) {
            return Err(Error::Unsupported);
        }
        let real_clock = source_hz / divider;

        HP_SYS_CLKRST.ref_clk_ctrl1().modify(|w| w.set_reg_ref_240m_clk_en(true));
        HP_SYS_CLKRST.peri_clk_ctrl03().modify(|w| {
            w.set_reg_mipi_dsi_dpiclk_src_sel(DPI_SOURCE_F240M);
            w.set_reg_mipi_dsi_dpiclk_div_num(divider as u32 - 1);
            w.set_reg_mipi_dsi_dpiclk_en(true);
        });

        HOST.dpi_vcid().write(|w| w.set_dpi_vcid(0));
        HOST.dpi_color_coding().write(|w| w.set_dpi_color_coding(color_coding));
        HOST.dpi_cfg_pol().write_value(Default::default());
        HOST.vid_mode_cfg().write(|w| {
            w.set_lp_hbp_en(true);
            w.set_lp_hfp_en(true);
            w.set_lp_vsa_en(true);
            w.set_lp_vbp_en(true);
            w.set_lp_vfp_en(true);
            w.set_lp_vact_en(true);
            w.set_lp_cmd_en(true);
            w.set_frame_bta_ack_en(true);
            w.set_vid_mode_type(BURST_WITH_SYNC_PULSES);
        });
        HOST.vid_pkt_size().write(|w| w.set_vid_pkt_size(u32::from(timing.width)));
        HOST.vid_num_chunks().write(|w| w.set_vid_num_chunks(0));
        HOST.vid_null_size().write(|w| w.set_vid_null_size(0));
        set_horizontal(timing, lane_rate_hz, real_clock);
        let v_total = u32::from(timing.v_sync) + u32::from(timing.v_back_porch) + u32::from(timing.height) + u32::from(timing.v_front_porch);
        HOST.vid_vsa_lines().write(|w| w.set_vsa_lines(u32::from(timing.v_sync)));
        HOST.vid_vbp_lines().write(|w| w.set_vbp_lines(u32::from(timing.v_back_porch)));
        HOST.vid_vactive_lines().write(|w| w.set_v_active_lines(u32::from(timing.height)));
        HOST.vid_vfp_lines().write(|w| w.set_vfp_lines(u32::from(timing.v_front_porch)));
        BRIDGE.dpi_v_cfg0().write(|w| {
            w.set_vdisp(u32::from(timing.height));
            w.set_vtotal(v_total);
        });
        BRIDGE.dpi_v_cfg1().write(|w| {
            w.set_vsync(u32::from(timing.v_sync));
            w.set_vbank(u32::from(timing.v_back_porch));
        });

        let frame_bits = usize::from(timing.width) * usize::from(timing.height) * bits as usize;
        BRIDGE.raw_num_cfg().write(|w| {
            w.set_raw_num_total(frame_bits.div_ceil(64) as u32);
            w.set_unalign_64bit_en(!frame_bits.is_multiple_of(64));
            w.set_raw_num_total_set(true);
        });
        BRIDGE.dpi_misc_config().write(|w| w.set_fifo_underrun_discard_vcnt(u32::from(timing.width)));
        BRIDGE.pixel_type().write(|w| w.set_raw_type(raw_type));
        BRIDGE.dma_flow_ctrl().write(|w| {
            w.set_dsi_dma_flow_controller(false);
            w.set_dma_flow_multiblk_num(1);
        });
        BRIDGE.dma_frame_interval().modify(|w| w.set_dma_multiblk_en(false));
        BRIDGE.dma_req_cfg().write(|w| w.set_dma_burst_len(BURST_LEN));
        BRIDGE.raw_buf_almost_empty_thrd().write(|w| w.set_dsi_raw_buf_almost_empty_thrd(BRIDGE_FIFO_DEPTH - BURST_LEN));
        BRIDGE.en().write(|w| w.set_dsi_en(true));
        BRIDGE.dpi_config_update().write(|w| w.set_dpi_config_update(true));

        let frame_us = u64::from(htotal(timing)) * u64::from(v_total) * 1_000_000 / real_clock;
        let timeout = MIN_FRAME_TIMEOUT.max(Duration::from_micros(4 * frame_us));
        FRAME_TIMEOUT_US.store(timeout.as_micros() as u32, Ordering::Relaxed);
        let transfer = Transfer { destination: BRIDGE_FIFO, handshake: HANDSHAKE_DSI, len: frame_bits / 8 };
        TRANSFER_LEN.store(transfer.len, Ordering::Relaxed);
        PENDING.store(address, Ordering::Relaxed);
        FRAME.try_take();
        dw_gdma::init();
        dw_gdma::configure(&transfer);
        let frames = unsafe { Interrupt::new(Source::DwGdma, None, frame_done, null_mut()) }?;
        let underrun = unsafe { Interrupt::new(Source::DsiBridge, None, underrun, null_mut()) }?;
        frames.enable();
        underrun.enable();
        dw_gdma::start(&transfer, address);

        HOST.mode_cfg().write(|w| w.set_cmd_video_mode(!CMD_MODE));
        BRIDGE.dpi_misc_config().modify(|w| w.set_dpi_en(true));
        BRIDGE.dpi_config_update().write(|w| w.set_dpi_config_update(true));
        BRIDGE.int_clr().write(|w| w.set_underrun_int_clr(true));
        BRIDGE.int_ena().write(|w| w.set_underrun_int_ena(true));
        self.video = Some(Streaming { _frames: frames, _underrun: underrun });
        Ok(Scanout(()))
    }

    fn close(&mut self) {
        self.stop_video();
        if self.link.take().is_some() {
            HOST.phy_rstz().modify(|w| w.set_phy_shutdownz(false));
            HOST.pwr_up().write(|w| w.set_shutdownz(false));
            HP_SYS_CLKRST.peri_clk_ctrl03().modify(|w| {
                w.set_reg_mipi_dsi_dphy_pll_refclk_en(false);
                w.set_reg_mipi_dsi_dphy_cfg_clk_en(false);
            });
            HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_dsi_sys_clk_en(false));
        }
    }
}

impl Dsi {
    fn stop_video(&mut self) {
        if self.video.take().is_none() {
            return;
        }
        BRIDGE.int_ena().write(|w| w.set_underrun_int_ena(false));
        dw_gdma::deinit();
        BRIDGE.dpi_misc_config().modify(|w| w.set_dpi_en(false));
        BRIDGE.dpi_config_update().write(|w| w.set_dpi_config_update(true));
        BRIDGE.en().write(|w| w.set_dsi_en(false));
        HOST.mode_cfg().write(|w| w.set_cmd_video_mode(CMD_MODE));
        HP_SYS_CLKRST.peri_clk_ctrl03().modify(|w| w.set_reg_mipi_dsi_dpiclk_en(false));
    }
}

/// The video of `start_video`, which ends with `close`.
#[derive(Clone)]
pub struct Scanout(());

impl mipi_dsi::Scanout for Scanout {
    fn set_address(&self, address: usize) {
        PENDING.store(address, Ordering::Relaxed);
    }

    async fn wait_frame(&self) -> hal::Result<()> {
        FRAME.try_take();
        let timeout = Duration::from_micros(u64::from(FRAME_TIMEOUT_US.load(Ordering::Relaxed)));
        executor::timeout(timeout, FRAME.wait_async()).await.map_err(|_| Error::Timeout)
    }
}

/// The channel has read the whole frame into the bridge: it starts on the
/// next, from the address set last.
unsafe fn frame_done(_: *mut ()) {
    if !dw_gdma::take_done() {
        return;
    }
    let len = TRANSFER_LEN.load(Ordering::Relaxed);
    let transfer = Transfer { destination: BRIDGE_FIFO, handshake: HANDSHAKE_DSI, len };
    dw_gdma::start(&transfer, PENDING.load(Ordering::Relaxed));
    FRAME.signal(());
}

/// Reported once for each video: by then the panel shows wrong pixels.
unsafe fn underrun(_: *mut ()) {
    BRIDGE.int_ena().write(|w| w.set_underrun_int_ena(false));
    BRIDGE.int_clr().write(|w| w.set_underrun_int_clr(true));
    devkit_log::error!("DSI: the bridge ran out of pixels");
}

fn header(data_type: u32, data: u32) -> hal::Result<()> {
    spin(FIFO, || !HOST.cmd_pkt_status().read().gen_cmd_full())?;
    HOST.gen_hdr().write(|w| {
        w.set_gen_dt(data_type);
        w.set_gen_vc(0);
        w.set_gen_wc_lsbyte(data & 0xff);
        w.set_gen_wc_msbyte(data >> 8 & 0xff);
    });
    Ok(())
}

/// The closest rate that the PLL makes from `reference_hz`, which it is set
/// to: `reference * m / n`, with an even `m` and 5 to 40 MHz after `n`.
fn set_pll(reference_hz: u64, lane_rate_hz: u64) -> u64 {
    let (min_n, max_n) = ((reference_hz / 40_000_000).max(1), reference_hz / 5_000_000);
    let mut best = (u64::MAX, 0, 1);
    for n in min_n..=max_n {
        let m = lane_rate_hz * n / reference_hz;
        if m.is_multiple_of(2) {
            let delta = lane_rate_hz.abs_diff(reference_hz * m / n);
            if delta < best.0 {
                best = (delta, m, n);
            }
        }
    }
    let (_, m, n) = best;
    let mbps = (lane_rate_hz / 1_000_000) as u32;
    let range = PLL_RANGES.iter().find(|(end, _)| mbps <= *end).map_or(0, |(_, range)| *range);
    write_phy(0x44, (range << 1) as u8);
    write_phy(0x19, 0x30);
    write_phy(0x17, (n - 1) as u8);
    write_phy(0x18, ((m - 1) & 0x1f) as u8);
    write_phy(0x18, 0x80 | ((m - 1) >> 5 & 0x0f) as u8);
    reference_hz * m / n
}

/// Through the PHY's test interface: the address on a falling edge of its
/// clock, the value on a rising one.
fn write_phy(address: u8, value: u8) {
    HOST.phy_tst_ctrl0().write(|w| w.0 = 0);
    HOST.phy_tst_ctrl1().write(|w| w.0 = 1 << 16 | u32::from(address));
    HOST.phy_tst_ctrl0().write(|w| w.0 = 1 << 1);
    HOST.phy_tst_ctrl0().write(|w| w.0 = 0);
    HOST.phy_tst_ctrl1().write(|w| w.0 = u32::from(value));
    HOST.phy_tst_ctrl0().write(|w| w.0 = 1 << 1);
    HOST.phy_tst_ctrl0().write(|w| w.0 = 0);
}

fn htotal(timing: &Timing) -> u32 {
    u32::from(timing.h_sync) + u32::from(timing.h_back_porch) + u32::from(timing.width) + u32::from(timing.h_front_porch)
}

/// The host counts in cycles of the lanes' byte clock, the bridge in pixels.
/// The bridge's front porch makes up for the pixel clock that the divider
/// gives, so that frames come at the rate of the clock asked for.
fn set_horizontal(timing: &Timing, lane_rate_hz: u64, real_clock: u64) {
    let wanted = u64::from(timing.pixel_clock_hz);
    let to_host = |pixels: u32| ((u64::from(pixels) * lane_rate_hz + wanted * 4) / (wanted * 8)) as u32;
    let total = htotal(timing);
    HOST.vid_hsa_time().write(|w| w.set_vid_hsa_time(to_host(timing.h_sync.into())));
    HOST.vid_hbp_time().write(|w| w.set_vid_hbp_time(to_host(timing.h_back_porch.into())));
    HOST.vid_hline_time().write(|w| w.set_vid_hline_time(to_host(total)));
    let bridge_total = ((u64::from(total) * real_clock + wanted / 2) / wanted) as u32;
    BRIDGE.dpi_h_cfg0().write(|w| {
        w.set_hdisp(u32::from(timing.width));
        w.set_htotal(bridge_total);
    });
    BRIDGE.dpi_h_cfg1().write(|w| {
        w.set_hsync(u32::from(timing.h_sync));
        w.set_hbank(u32::from(timing.h_back_porch));
    });
}

fn spin(limit: Duration, ready: impl Fn() -> bool) -> hal::Result<()> {
    let start = Instant::now();
    while !ready() {
        if start.elapsed() > limit {
            return Err(Error::Timeout);
        }
    }
    Ok(())
}

async fn poll(limit: Duration, ready: impl Fn() -> bool) -> hal::Result<()> {
    let start = Instant::now();
    while !ready() {
        if start.elapsed() > limit {
            return Err(Error::Timeout);
        }
        sleep(Duration::from_millis(1)).await;
    }
    Ok(())
}
