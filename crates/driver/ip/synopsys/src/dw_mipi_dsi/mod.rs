/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DesignWare MIPI DSI host and its D-PHY: DCS commands at low power, and
 * video mode from a DPI that the SoC feeds.
 */

pub mod regs;

use devkit_core::executor::sleep;
use devkit_core::hal::mipi_dsi::{Format, Timing};
use devkit_core::hal::{Error, Result};
use devkit_core::time::{Duration, Instant};

const TIMEOUT_CLOCK_HZ: u64 = 10_000_000;
const ESCAPE_CLOCK_HZ: u64 = 18_000_000;
const PLL_LOCK: Duration = Duration::from_millis(100);
const FIFO: Duration = Duration::from_millis(100);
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

/// Lane rates up to the end of each range of the PHY's PLL, in Mb/s, and the
/// range's number.
const PLL_RANGES: [(u32, u32); 40] = [
    (89, 0x00), (99, 0x10), (109, 0x20), (129, 0x01), (139, 0x11), (149, 0x21), (169, 0x02), (179, 0x12),
    (199, 0x22), (219, 0x03), (239, 0x13), (249, 0x23), (269, 0x04), (299, 0x14), (329, 0x05), (359, 0x15),
    (399, 0x25), (449, 0x06), (499, 0x16), (549, 0x07), (599, 0x17), (649, 0x08), (699, 0x18), (749, 0x09),
    (799, 0x19), (849, 0x29), (899, 0x39), (949, 0x0a), (999, 0x1a), (1049, 0x2a), (1099, 0x3a), (1149, 0x0b),
    (1199, 0x1b), (1249, 0x2b), (1299, 0x3b), (1349, 0x0c), (1399, 0x1c), (1449, 0x2c), (1500, 0x3c), (u32::MAX, 0x3c),
];

/// The host's registers, which its owner has.
#[derive(Clone, Copy)]
pub struct Host {
    regs: regs::Host,
}

impl Host {
    /// # Safety
    /// `address` must be that of a DesignWare MIPI DSI host.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::Host::new(address) } }
    }

    /// Powers up the host and its PHY for `lanes`, once the SoC has clocked
    /// them, with the PHY's PLL at the rate closest to `lane_rate_hz` that it
    /// makes from `reference_hz`, which it returns. `start` follows.
    pub fn power_up(self, lanes: u8, reference_hz: u64, lane_rate_hz: u64) -> u64 {
        let regs = self.regs;
        regs.phy_if_cfg().modify(|w| w.set_n_lanes(u32::from(lanes) - 1));
        regs.pwr_up().write(|w| w.set_shutdownz(true));
        regs.phy_rstz().modify(|w| w.set_phy_shutdownz(true));
        regs.phy_rstz().modify(|w| w.set_phy_rstz(false));
        regs.phy_rstz().modify(|w| w.set_phy_rstz(true));
        regs.phy_rstz().modify(|w| {
            w.set_phy_enableclk(true);
            w.set_phy_forcepll(true);
        });
        self.set_pll(reference_hz, lane_rate_hz)
    }

    /// Waits for the PLL and the lanes, and sets up command mode at
    /// `lane_rate_hz`, which `power_up` returned.
    pub async fn start(self, lanes: u8, lane_rate_hz: u64) -> Result<()> {
        let regs = self.regs;
        poll(PLL_LOCK, || regs.phy_status().read().phy_lock()).await?;
        poll(PLL_LOCK, || {
            let status = regs.phy_status().read();
            status.phy_stopstateclklane() && status.phy_stopstate0lane() && (lanes < 2 || status.phy_stopstate1lane())
        })
        .await?;

        regs.mode_cfg().write(|w| w.set_cmd_video_mode(CMD_MODE));
        regs.lpclk_ctrl().write(|w| {
            w.set_auto_clklane_ctrl(true);
            w.set_phy_txrequestclkhs(true);
        });
        regs.phy_tmr_cfg().write(|w| {
            w.set_phy_hs2lp_time(50);
            w.set_phy_lp2hs_time(104);
        });
        regs.phy_tmr_lpclk_cfg().write(|w| {
            w.set_phy_clkhs2lp_time(46);
            w.set_phy_clklp2hs_time(128);
        });
        regs.pckhdl_cfg().write(|w| {
            w.set_crc_rx_en(true);
            w.set_ecc_rx_en(true);
            w.set_eotp_tx_en(true);
        });
        let byte_clock = lane_rate_hz / 8;
        let divide = |hz: u64| ((byte_clock + hz / 2) / hz) as u32;
        regs.clkmgr_cfg().write(|w| {
            w.set_to_clk_division(divide(TIMEOUT_CLOCK_HZ));
            w.set_tx_esc_clk_division(divide(ESCAPE_CLOCK_HZ));
        });
        regs.to_cnt_cfg().write_value(Default::default());
        regs.hs_rd_to_cnt().write_value(Default::default());
        regs.lp_rd_to_cnt().write_value(Default::default());
        regs.hs_wr_to_cnt().write_value(Default::default());
        regs.lp_wr_to_cnt().write_value(Default::default());
        regs.bta_to_cnt().write_value(Default::default());
        regs.phy_tmr_rd_cfg().write(|w| w.set_max_rd_time(6000));
        regs.phy_if_cfg().modify(|w| w.set_phy_stop_wait_time(0x3f));

        regs.cmd_mode_cfg().write(|w| {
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

    pub fn power_down(self) {
        self.regs.phy_rstz().modify(|w| w.set_phy_shutdownz(false));
        self.regs.pwr_up().write(|w| w.set_shutdownz(false));
    }

    pub async fn write_dcs(self, command: u8, parameters: &[u8]) -> Result<()> {
        let regs = self.regs;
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
                spin(FIFO, || !regs.cmd_pkt_status().read().gen_pld_w_full())?;
                regs.gen_pld_data().write(|w| w.0 = u32::from_le_bytes(word));
            }
            self.header(DCS_LONG_WRITE, u32::from(len16))?;
        } else if let [parameter] = parameters {
            self.header(DCS_SHORT_WRITE_1, u32::from(command) | u32::from(*parameter) << 8)?;
        } else {
            self.header(DCS_SHORT_WRITE_0, u32::from(command))?;
        }
        poll(FIFO, || {
            let status = regs.cmd_pkt_status().read();
            status.gen_cmd_empty() && status.gen_pld_w_empty()
        })
        .await
    }

    /// Not while video streams.
    pub async fn read_dcs(self, command: u8, data: &mut [u8]) -> Result<()> {
        let regs = self.regs;
        let len = u16::try_from(data.len()).map_err(|_| Error::InvalidArgument)?;
        self.header(SET_MAXIMUM_RETURN_SIZE, u32::from(len))?;
        regs.pckhdl_cfg().modify(|w| w.set_bta_en(true));
        regs.gen_vcid().modify(|w| w.set_gen_vcid_rx(0));
        self.header(DCS_READ_0, u32::from(command))?;
        poll(FIFO, || !regs.cmd_pkt_status().read().gen_rd_cmd_busy()).await?;
        poll(FIFO, || !regs.cmd_pkt_status().read().gen_pld_r_empty()).await?;
        let mut at = 0;
        while !regs.cmd_pkt_status().read().gen_pld_r_empty() {
            for byte in regs.gen_pld_data().read().0.to_le_bytes() {
                if let Some(slot) = data.get_mut(at) {
                    *slot = byte;
                }
                at += 1;
            }
        }
        Ok(())
    }

    /// Sets up video mode for `timing` in `format` at `lane_rate_hz`, without
    /// switching to it.
    pub fn configure_video(self, timing: &Timing, format: Format, lane_rate_hz: u64) {
        let regs = self.regs;
        let color_coding = match format {
            Format::Rgb565 => COLOR_16BIT,
            Format::Rgb888 => COLOR_24BIT,
        };
        regs.dpi_vcid().write(|w| w.set_dpi_vcid(0));
        regs.dpi_color_coding().write(|w| w.set_dpi_color_coding(color_coding));
        regs.dpi_cfg_pol().write_value(Default::default());
        regs.vid_mode_cfg().write(|w| {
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
        regs.vid_pkt_size().write(|w| w.set_vid_pkt_size(u32::from(timing.width)));
        regs.vid_num_chunks().write(|w| w.set_vid_num_chunks(0));
        regs.vid_null_size().write(|w| w.set_vid_null_size(0));

        // In cycles of the lanes' byte clock.
        let wanted = u64::from(timing.pixel_clock_hz);
        let to_host = |pixels: u32| ((u64::from(pixels) * lane_rate_hz + wanted * 4) / (wanted * 8)) as u32;
        let total = u32::from(timing.h_sync)
            + u32::from(timing.h_back_porch)
            + u32::from(timing.width)
            + u32::from(timing.h_front_porch);
        regs.vid_hsa_time().write(|w| w.set_vid_hsa_time(to_host(timing.h_sync.into())));
        regs.vid_hbp_time().write(|w| w.set_vid_hbp_time(to_host(timing.h_back_porch.into())));
        regs.vid_hline_time().write(|w| w.set_vid_hline_time(to_host(total)));
        regs.vid_vsa_lines().write(|w| w.set_vsa_lines(u32::from(timing.v_sync)));
        regs.vid_vbp_lines().write(|w| w.set_vbp_lines(u32::from(timing.v_back_porch)));
        regs.vid_vactive_lines().write(|w| w.set_v_active_lines(u32::from(timing.height)));
        regs.vid_vfp_lines().write(|w| w.set_vfp_lines(u32::from(timing.v_front_porch)));
    }

    /// Switches between video mode and command mode.
    pub fn set_video(self, video: bool) {
        self.regs.mode_cfg().write(|w| w.set_cmd_video_mode(!video));
    }

    fn header(self, data_type: u32, data: u32) -> Result<()> {
        let regs = self.regs;
        spin(FIFO, || !regs.cmd_pkt_status().read().gen_cmd_full())?;
        regs.gen_hdr().write(|w| {
            w.set_gen_dt(data_type);
            w.set_gen_vc(0);
            w.set_gen_wc_lsbyte(data & 0xff);
            w.set_gen_wc_msbyte(data >> 8 & 0xff);
        });
        Ok(())
    }

    /// The closest rate that the PLL makes from `reference_hz`, which it is set
    /// to: `reference * m / n`, with an even `m` and 5 to 40 MHz after `n`.
    fn set_pll(self, reference_hz: u64, lane_rate_hz: u64) -> u64 {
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
        self.write_phy(0x44, (range << 1) as u8);
        self.write_phy(0x19, 0x30);
        self.write_phy(0x17, (n - 1) as u8);
        self.write_phy(0x18, ((m - 1) & 0x1f) as u8);
        self.write_phy(0x18, 0x80 | ((m - 1) >> 5 & 0x0f) as u8);
        reference_hz * m / n
    }

    /// Through the PHY's test interface: the address on a falling edge of its
    /// clock, the value on a rising one.
    fn write_phy(self, address: u8, value: u8) {
        let regs = self.regs;
        regs.phy_tst_ctrl0().write(|w| w.0 = 0);
        regs.phy_tst_ctrl1().write(|w| w.0 = 1 << 16 | u32::from(address));
        regs.phy_tst_ctrl0().write(|w| w.0 = 1 << 1);
        regs.phy_tst_ctrl0().write(|w| w.0 = 0);
        regs.phy_tst_ctrl1().write(|w| w.0 = u32::from(value));
        regs.phy_tst_ctrl0().write(|w| w.0 = 1 << 1);
        regs.phy_tst_ctrl0().write(|w| w.0 = 0);
    }
}

fn spin(limit: Duration, ready: impl Fn() -> bool) -> Result<()> {
    let start = Instant::now();
    while !ready() {
        if start.elapsed() > limit {
            return Err(Error::Timeout);
        }
    }
    Ok(())
}

async fn poll(limit: Duration, ready: impl Fn() -> bool) -> Result<()> {
    let start = Instant::now();
    while !ready() {
        if start.elapsed() > limit {
            return Err(Error::Timeout);
        }
        sleep(Duration::from_millis(1)).await;
    }
    Ok(())
}
