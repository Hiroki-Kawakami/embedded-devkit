/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The MIPI DSI host as one of the HAL, with its bridge, which the DW_GDMA
 * feeds from memory.
 */

use core::ptr::null_mut;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use devkit::claim::{Claim, Claims};
use devkit::executor;
use devkit::hal::mipi_dsi::{self, Format, Link, Timing, Video};
use devkit::hal::{self, Error};
use devkit::sync::{Mutex, Signal, Spinlock};
use devkit::time::Duration;
use driver_synopsys::dw_mipi_dsi::Host;

use crate::dw_gdma::{self, Transfer};
use crate::interrupt::{Interrupt, Source};
use crate::ldo::Ldo;
use crate::regs::{HP_SYS_CLKRST, MIPI_DSI_BRIDGE as BRIDGE};

const HOST: Host = unsafe { Host::new(0x500a_0000) };
const BRIDGE_FIFO: usize = 0x5010_5000;
const HANDSHAKE_DSI: u32 = 0;
const SPLL_HZ: u64 = 480_000_000;
const PHY_CONFIG_SOURCE_F20M: u32 = 0;
const DPI_SOURCE_F240M: u32 = 1;
const LANE_RATES: core::ops::RangeInclusive<u32> = 80_000_000..=1_500_000_000;
const MAX_LANES: u8 = 2;
const MIN_FRAME_TIMEOUT: Duration = Duration::from_millis(50);
const BURST_LEN: u32 = 256;
const BRIDGE_FIFO_DEPTH: u32 = 1024;

static CLAIMS: Claims = Claims::new();
static FRAMES: Spinlock<Frames> = Spinlock::new(Frames { next: 0, address: 0, count: 0 });
static FRAME: Signal<()> = Signal::new();
static WAITERS: Mutex<()> = Mutex::new(());
static FRAME_TIMEOUT_US: AtomicU32 = AtomicU32::new(0);
static TRANSFER_LEN: AtomicUsize = AtomicUsize::new(0);

struct Frames {
    next: usize,
    address: usize,
    count: u32,
}

impl Frames {
    fn advance(&mut self) -> usize {
        self.address = self.next;
        self.count = self.count.wrapping_add(1);
        self.address
    }
}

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

        let reference_hz = SPLL_HZ / u64::from(HP_SYS_CLKRST.ref_clk_ctrl1().read().reg_ref_20m_clk_div_num() + 1);
        let lane_rate_hz = HOST.power_up(link.lanes, reference_hz, u64::from(link.lane_rate_hz));
        self.link = Some(Opened { lanes: link.lanes, lane_rate_hz });
        HOST.start(link.lanes, lane_rate_hz).await
    }

    async fn write_dcs(&mut self, command: u8, parameters: &[u8]) -> hal::Result<()> {
        self.opened();
        HOST.write_dcs(command, parameters).await
    }

    /// `Unsupported` while video streams.
    async fn read_dcs(&mut self, command: u8, data: &mut [u8]) -> hal::Result<()> {
        self.opened();
        if self.video.is_some() {
            return Err(Error::Unsupported);
        }
        HOST.read_dcs(command, data).await
    }

    /// `Unsupported` for a pixel clock that 240 MHz cannot be divided to, or a
    /// lane rate too low for it.
    async fn start_video(&mut self, video: &Video, address: usize) -> hal::Result<Scanout> {
        let Opened { lanes, lane_rate_hz } = self.opened();
        self.stop_video();
        let timing = &video.timing;
        let (bits, raw_type) = match video.format {
            Format::Rgb565 => (16, 2),
            Format::Rgb888 => (24, 0),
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

        HOST.configure_video(timing, video.format, lane_rate_hz);
        set_bridge_timing(timing, real_clock);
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

        let frame_us = u64::from(htotal(timing)) * u64::from(vtotal(timing)) * 1_000_000 / real_clock;
        let timeout = MIN_FRAME_TIMEOUT.max(Duration::from_micros(4 * frame_us));
        FRAME_TIMEOUT_US.store(timeout.as_micros() as u32, Ordering::Relaxed);
        let transfer = Transfer { destination: BRIDGE_FIFO, handshake: HANDSHAKE_DSI, len: frame_bits / 8 };
        TRANSFER_LEN.store(transfer.len, Ordering::Relaxed);
        FRAMES.with(|frames| {
            frames.next = address;
            frames.advance();
        });
        dw_gdma::init();
        dw_gdma::configure(&transfer);
        let frames = unsafe { Interrupt::new(Source::DwGdma, None, frame_done, null_mut()) }?;
        let underrun = unsafe { Interrupt::new(Source::DsiBridge, None, underrun, null_mut()) }?;
        frames.enable();
        underrun.enable();
        dw_gdma::start(&transfer, address);

        HOST.set_video(true);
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
            HOST.power_down();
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
        HOST.set_video(false);
        HP_SYS_CLKRST.peri_clk_ctrl03().modify(|w| w.set_reg_mipi_dsi_dpiclk_en(false));
    }
}

/// The video of `start_video`, which ends with `close`.
#[derive(Clone)]
pub struct Scanout(());

impl mipi_dsi::Scanout for Scanout {
    fn set_address(&self, address: usize) {
        FRAMES.with(|frames| frames.next = address);
    }

    fn address(&self) -> usize {
        FRAMES.with(|frames| frames.address)
    }

    async fn wait_frame(&self) -> hal::Result<()> {
        let count = || FRAMES.with(|frames| frames.count);
        let last = count();
        let timeout = Duration::from_micros(u64::from(FRAME_TIMEOUT_US.load(Ordering::Relaxed)));
        let started = async {
            // `FRAME` wakes one waiter, which lets the next one look.
            let _waiting = WAITERS.lock_async().await;
            while count() == last {
                FRAME.wait_async().await;
            }
        };
        executor::timeout(timeout, started).await.map_err(|_| Error::Timeout)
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
    dw_gdma::start(&transfer, FRAMES.with(Frames::advance));
    FRAME.signal(());
}

/// Reported once for each video: by then the panel shows wrong pixels.
unsafe fn underrun(_: *mut ()) {
    BRIDGE.int_ena().write(|w| w.set_underrun_int_ena(false));
    BRIDGE.int_clr().write(|w| w.set_underrun_int_clr(true));
    devkit::error!("DSI: the bridge ran out of pixels");
}

fn htotal(timing: &Timing) -> u32 {
    u32::from(timing.h_sync) + u32::from(timing.h_back_porch) + u32::from(timing.width) + u32::from(timing.h_front_porch)
}

fn vtotal(timing: &Timing) -> u32 {
    u32::from(timing.v_sync) + u32::from(timing.v_back_porch) + u32::from(timing.height) + u32::from(timing.v_front_porch)
}

/// In pixels and lines. The front porch makes up for the pixel clock that the
/// divider gives, so that frames come at the rate of the clock asked for.
fn set_bridge_timing(timing: &Timing, real_clock: u64) {
    let wanted = u64::from(timing.pixel_clock_hz);
    let total = ((u64::from(htotal(timing)) * real_clock + wanted / 2) / wanted) as u32;
    BRIDGE.dpi_h_cfg0().write(|w| {
        w.set_hdisp(u32::from(timing.width));
        w.set_htotal(total);
    });
    BRIDGE.dpi_h_cfg1().write(|w| {
        w.set_hsync(u32::from(timing.h_sync));
        w.set_hbank(u32::from(timing.h_back_porch));
    });
    BRIDGE.dpi_v_cfg0().write(|w| {
        w.set_vdisp(u32::from(timing.height));
        w.set_vtotal(vtotal(timing));
    });
    BRIDGE.dpi_v_cfg1().write(|w| {
        w.set_vsync(u32::from(timing.v_sync));
        w.set_vbank(u32::from(timing.v_back_porch));
    });
}
