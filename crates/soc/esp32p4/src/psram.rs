/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * PSRAM with 16 data lines (AP Memory's or compatible), on its own controller:
 * MSPI2 for what the cache reads and writes, MSPI3 for commands.
 */

use core::ops::Range;
use core::ptr::with_exposed_provenance_mut;

use devkit_core::heap::{self, Caps, HeapRegion};
use devkit_core::reg::{RW, Reg, get, set};
use devkit_core::time::{Duration, Instant};

use crate::config;
use crate::flash::MMU_PAGE_SIZE;
use crate::mpll;
use crate::regs::iomux_mspi_pin::PsramDPin0;
use crate::regs::{EFUSE, HP_SYS_CLKRST, MSPI_IOMUX, PMU, SPIMEM2, SPIMEM3};
use crate::rom;

/// Where the MMU maps it.
const BASE: usize = 0x4800_0000;
/// Of the PSRAM's MMU, which maps `BASE` on.
const MMU_ENTRIES: usize = 1024;
const MMU_VALID: u32 = 1 << 11;
/// Of the PMU's registers of the LDOs, those of VO2.
const VO2: usize = 1;
const LDO_STABLE: Duration = Duration::from_micros(200);
/// The PSRAM goes through the L1 data cache, of lines of 64 bytes.
const CACHE_LINE: usize = 64;

const MPLL_HZ: u32 = 400_000_000;
/// What bootloaders set up, whatever `psram-clock-hz` is.
const DEFAULT_HZ: u32 = 200_000_000;
/// Needs no tuning.
const LOW_HZ: u32 = 20_000_000;
const _: () = assert!(MPLL_HZ / config::PSRAM_CLOCK_HZ >= 2 && MPLL_HZ.is_multiple_of(config::PSRAM_CLOCK_HZ));

struct Timing {
    hz: u32,
    read_latency: u32,
    write_latency: u32,
    read_dummy_bits: u32,
    register_dummy_bits: u32,
    write_dummy_bits: u32,
}

impl Timing {
    const fn of(hz: u32) -> Self {
        match hz {
            200_000_000 => Self { hz, read_latency: 4, write_latency: 1, read_dummy_bits: 26, register_dummy_bits: 12, write_dummy_bits: 12 },
            _ => Self { hz, read_latency: 2, write_latency: 2, read_dummy_bits: 18, register_dummy_bits: 8, write_dummy_bits: 8 },
        }
    }

    const fn div(&self) -> u32 {
        MPLL_HZ / self.hz
    }
}

const SYNC_READ: u16 = 0x0000;
const SYNC_WRITE: u16 = 0x8080;
const REGISTER_READ: u16 = 0x4040;
const REGISTER_WRITE: u16 = 0xc0c0;
const COMMAND_BITS: u16 = 16;
const ADDRESS_BITS: u32 = 32;

/// The PSRAM is on CS1 of MSPI3.
const MSPI3: i32 = 3;
const CS1: u8 = 1 << 1;
/// The most a command through MSPI3 transfers.
const FIFO_BYTES: usize = 64;
const PAGE_SIZE_2K: u32 = 3;

/// A field of a mode register: its lowest bit and width.
#[derive(Clone, Copy)]
struct Field(u32, u32);

const MR0: u32 = 0;
const MR2: u32 = 2;
const MR4: u32 = 4;
const MR8: u32 = 8;
const DRIVE_STRENGTH: Field = Field(0, 2);
const READ_LATENCY: Field = Field(2, 3);
const FIXED_LATENCY: Field = Field(5, 1);
const DENSITY: Field = Field(0, 3);
const WRITE_LATENCY: Field = Field(5, 3);
const BURST_LENGTH: Field = Field(0, 2);
const BURST_TYPE: Field = Field(2, 1);
const ROW_BOUNDARY_CROSSING: Field = Field(3, 1);
const X16: Field = Field(6, 1);
const FULL_DRIVE: u32 = 0;
const WRAP_2K: u32 = 3;
const WRAPPED: u32 = 0;

const CHECK_PATTERN: u32 = 0x5a6b_7c8d;

/// What tuning writes to the PSRAM, at `PATTERN_ADDRESS`, and reads back.
static PATTERN: [u32; 32] = [
    0x7f78_6655, 0xa5ff_005a, 0x3f3c_33aa, 0xa5ff_5a00, 0x1f1e_9955, 0xa500_5aff, 0x0f0f_ccaa, 0xa55a_00ff,
    0x0787_6655, 0xffa5_5a00, 0x03c3_33aa, 0xff00_a55a, 0x01e1_9955, 0xff00_5aa5, 0x00f0_ccaa, 0xff5a_00a5,
    0x8078_6655, 0x00a5_ff5a, 0xc03c_33aa, 0x00a5_5aff, 0xe01e_9355, 0x00ff_5aa5, 0xf00f_ccaa, 0x005a_ffa5,
    0xf887_6655, 0x5aa5_ff00, 0xfcc3_33aa, 0x5aff_a500, 0xfee1_9955, 0x5a00_a5ff, 0x11f0_ccaa, 0x5a00_ffa5,
];
const PATTERN_ADDRESS: u32 = 0x80;
/// Of the DQS inputs: 67.5°, 78.75°, 90° and 101.25°.
const PHASES: u32 = 4;
/// Settings of the delay lines: those of DQS from the longest down to none,
/// then those of the other pins up to the longest.
const DELAY_LINES: u32 = 31;
const DELAY_LINE_TRIES: u32 = 100;

/// For bootloaders: sets up the PSRAM at `DEFAULT_HZ`, and maps it at `BASE`.
pub(crate) fn init_bootloader() {
    set_up(&Timing::of(DEFAULT_HZ));
}

/// Changes the PSRAM to `psram-clock-hz` if it is not already, and adds it to
/// the heap. Sets it up if the bootloader did not.
pub(crate) fn init() {
    let timing = Timing::of(config::PSRAM_CLOCK_HZ);
    let size = if !is_set_up() {
        set_up(&timing)
    } else {
        let current = Timing::of(MPLL_HZ / (SPIMEM2.sram_clk().read().sclkcnt_n() + 1));
        if current.hz == timing.hz { mapped_size() } else { change_clock(&current, &timing) }
    };
    let region = HeapRegion {
        start: with_exposed_provenance_mut(BASE),
        len: size,
        caps: Caps::DEFAULT | Caps::EXTERNAL,
        cache_line: CACHE_LINE,
    };
    unsafe { heap::add_region(region) }.unwrap();
}

/// The controller's registers are only read once MPLL runs: reading them
/// before stops the CPU. Its clocks are on after a reset.
fn is_set_up() -> bool {
    mpll::is_started() && SPIMEM2.cache_sctrl().read().cache_sram_usr_rcmd()
}

/// Returns its size.
fn set_up(timing: &Timing) -> usize {
    power_on();
    mpll::start(MPLL_HZ / 1_000_000);
    start_controller(timing.div());
    set_mode_registers(timing, timing);
    finish_set_up(timing)
}

/// While nothing uses it. The mode registers change at the current clock,
/// which may be too fast for the latencies of `to`. Returns its size.
fn change_clock(current: &Timing, to: &Timing) -> usize {
    start_controller(current.div());
    set_mode_registers(current, to);
    set_bus_clock(to.div());
    finish_set_up(to)
}

/// Turns on LDO VO2 at 1.8 V, which powers the PSRAM and the MPLL. It is off
/// after power-on, and stays as it is over other resets.
fn power_on() {
    let control = PMU.ext_ldo_p1_0pa(VO2);
    let analog = PMU.ext_ldo_p1_0pa_ana(VO2);
    if control.read()._0pa_xpd_1() {
        return;
    }
    let (dref, mul) = vo2_dref_mul();
    analog.modify(|w| w.set_ana_0pa_en_cur_lim_1(true));
    control.modify(|w| w.set_0pa_tieh_1(false));
    analog.modify(|w| {
        w.set_ana_0pa_dref_1(dref);
        w.set_ana_0pa_mul_1(mul);
    });
    // Software, not the eFuse, chooses the output, which is dref and mul.
    control.modify(|w| {
        w.set_0pa_force_tieh_sel_1(true);
        w.set_0pa_tieh_sel_1(0);
    });
    analog.modify(|w| w.set_ana_0pa_en_vdet_1(true));
    control.modify(|w| w.set_0pa_xpd_1(true));
    analog.modify(|w| w.set_ana_0pa_en_cur_lim_1(false));
    let start = Instant::now();
    while start.elapsed() < LDO_STABLE {}
}

/// Those of 1.8 V that the eFuse has, or else 0.9 V * (1 + 0.25 * 4).
fn vo2_dref_mul() -> (u32, u32) {
    let (sys2, sys3) = (EFUSE.rd_mac_sys_2().read(), EFUSE.rd_mac_sys_3().read());
    let calibrated = sys2.blk_version_major() > 0 || sys2.blk_version_minor() > 0;
    if calibrated && sys2.ldo_vo2_dref() != 0 && sys3.ldo_vo2_mul() != 0 {
        (sys2.ldo_vo2_dref(), sys3.ldo_vo2_mul())
    } else {
        (8, 4)
    }
}

fn finish_set_up(timing: &Timing) -> usize {
    set_timing(0, 0, 0);
    send(SYNC_WRITE, 0, timing.write_dummy_bits, &[CHECK_PATTERN], 4);
    let mut check = [0];
    receive(SYNC_READ, 0, timing.read_dummy_bits, &mut check, 4);
    if check[0] != CHECK_PATTERN {
        panic!("the PSRAM does not respond");
    }
    let size = size(timing);
    set_up_cache_access(timing);
    if timing.hz != LOW_HZ {
        tune(timing);
    }
    SPIMEM2.smem_ddr().modify(|w| w.set_smem_var_dummy(true));
    SPIMEM3.ddr().modify(|w| w.set_fmem_var_dummy(true));
    map(size);
    size
}

/// What the MMU maps from `BASE`. The mode registers do not read right once
/// the PSRAM is set up for the cache.
fn mapped_size() -> usize {
    let mut pages = 0;
    while pages < MMU_ENTRIES {
        SPIMEM2.mmu_item_index().write(|w| w.set_mmu_item_index(pages as u32));
        if SPIMEM2.mmu_item_content().read().0 & MMU_VALID == 0 {
            break;
        }
        pages += 1;
    }
    pages * MMU_PAGE_SIZE
}

fn size(timing: &Timing) -> usize {
    match get(read_mode_register(MR2, timing), DENSITY.0, DENSITY.1) {
        0x1 => 4 << 20,
        0x3 => 8 << 20,
        0x5 => 16 << 20,
        0x7 => 32 << 20,
        0x6 => 64 << 20,
        density => panic!("the PSRAM has an unknown density {density:#x}"),
    }
}

fn start_controller(div: u32) {
    HP_SYS_CLKRST.soc_clk_ctrl0().modify(|w| w.set_reg_psram_sys_clk_en(true));
    HP_SYS_CLKRST.peri_clk_ctrl00().modify(|w| {
        w.set_reg_psram_pll_clk_en(true);
        w.set_reg_psram_core_clk_en(true);
    });
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| {
        w.set_reg_rst_en_dual_mspi_axi(true);
        w.set_reg_rst_en_dual_mspi_apb(true);
    });
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_dual_mspi_apb(false));
    HP_SYS_CLKRST.hp_rst_en0().modify(|w| w.set_reg_rst_en_dual_mspi_axi(false));
    HP_SYS_CLKRST.peri_clk_ctrl00().modify(|w| {
        w.set_reg_psram_clk_src_sel(1);
        w.set_reg_psram_core_clk_div_num(0);
    });

    for pin in pins() {
        pin.modify(|w| w.set_reg_psram_d_drv(2));
    }
    for n in 0..2 {
        MSPI_IOMUX.psram_dqs_pin0(n).modify(|w| {
            w.set_reg_psram_dqs_drv(2);
            w.set_reg_psram_dqs_xpd(true);
        });
    }

    SPIMEM2.smem_ac().modify(|w| {
        w.set_smem_cs_setup(true);
        w.set_smem_cs_setup_time(4 - 1);
        w.set_smem_cs_hold(true);
        w.set_smem_cs_hold_time(4 - 1);
        w.set_smem_cs_hold_delay(3 - 1);
        w.set_smem_split_trans_en(true);
    });
    SPIMEM2.smem_ecc_ctrl().modify(|w| w.set_smem_page_size(PAGE_SIZE_2K));
    set_bus_clock(div);
    SPIMEM2.smem_timing_cali().modify(|w| w.set_smem_dll_timing_cali(true));
    SPIMEM2.timing_cali().modify(|w| w.set_dll_timing_cali(true));
}

/// D, Q, WP, HOLD, DQ4 to DQ7, then CK, CS, DQ8 to DQ15. All have the fields
/// of D.
fn pins() -> impl Iterator<Item = Reg<PsramDPin0, RW>> {
    let low = MSPI_IOMUX.psram_d_pin0().address();
    let high = MSPI_IOMUX.psram_ck_pin0().address();
    (0..8).map(move |i| low + 4 * i).chain((0..10).map(move |i| high + 4 * i)).map(|address| unsafe { Reg::new(address) })
}

fn set_bus_clock(div: u32) {
    SPIMEM2.sram_clk().write(|w| {
        w.set_sclkcnt_n(div - 1);
        w.set_sclkcnt_h(div / 2 - 1);
        w.set_sclkcnt_l(div - 1);
    });
    SPIMEM3.clock().write(|w| {
        w.set_clkcnt_n(div - 1);
        w.set_clkcnt_h(div / 2 - 1);
        w.set_clkcnt_l(div - 1);
    });
}

fn command(cmd: u16, address: u32, dummy_bits: u32, tx: *const u32, tx_bytes: usize, rx: *mut u32, rx_bytes: usize) {
    debug_assert!(tx_bytes <= FIFO_BYTES && rx_bytes <= FIFO_BYTES);
    let mut address = address;
    let mut command = rom::SpiCommand {
        cmd,
        cmd_bits: COMMAND_BITS,
        addr: &mut address,
        addr_bits: ADDRESS_BITS,
        tx: tx.cast_mut(),
        tx_bits: tx_bytes as u32 * 8,
        rx,
        rx_bits: rx_bytes as u32 * 8,
        dummy_bits,
    };
    unsafe {
        rom::esp_rom_spi_set_op_mode(MSPI3, rom::SPI_MODE_OPI_DTR);
        rom::esp_rom_spi_cmd_config(MSPI3, &mut command);
        rom::esp_rom_spi_cmd_start(MSPI3, rx.cast(), rx_bytes as u16, CS1, false);
    }
}

fn send(cmd: u16, address: u32, dummy_bits: u32, data: &[u32], bytes: usize) {
    assert!(bytes <= size_of_val(data));
    command(cmd, address, dummy_bits, data.as_ptr(), bytes, core::ptr::null_mut(), 0);
}

fn receive(cmd: u16, address: u32, dummy_bits: u32, data: &mut [u32], bytes: usize) {
    assert!(bytes <= size_of_val(data));
    command(cmd, address, dummy_bits, core::ptr::null(), 0, data.as_mut_ptr(), bytes);
}

/// The register at `address` in the low byte, and the next above it, as the
/// PSRAM transfers two at once.
fn read_mode_register(address: u32, timing: &Timing) -> u32 {
    let mut value = [0];
    receive(REGISTER_READ, address, timing.register_dummy_bits, &mut value, 2);
    value[0]
}

/// `timing` is what the PSRAM has, for reading the register.
fn modify_mode_register(address: u32, timing: &Timing, fields: &[(Field, u32)]) {
    let mut value = read_mode_register(address, timing);
    for &(Field(lsb, width), field) in fields {
        set(&mut value, lsb, width, field);
    }
    send(REGISTER_WRITE, address, 0, &[value], 2);
}

/// From the latencies of `current` to those of `to`. MR0 has that of reads.
fn set_mode_registers(current: &Timing, to: &Timing) {
    modify_mode_register(MR0, current, &[(DRIVE_STRENGTH, FULL_DRIVE), (READ_LATENCY, to.read_latency), (FIXED_LATENCY, 1)]);
    modify_mode_register(MR4, to, &[(WRITE_LATENCY, to.write_latency)]);
    modify_mode_register(MR8, to, &[(BURST_LENGTH, WRAP_2K), (BURST_TYPE, WRAPPED), (ROW_BOUNDARY_CROSSING, 1), (X16, 1)]);
}

fn set_up_cache_access(timing: &Timing) {
    SPIMEM2.sram_dwr_cmd().modify(|w| {
        w.set_cache_sram_usr_wr_cmd_bitlen(COMMAND_BITS as u32 - 1);
        w.set_cache_sram_usr_wr_cmd_value(SYNC_WRITE as u32);
    });
    SPIMEM2.sram_drd_cmd().modify(|w| {
        w.set_cache_sram_usr_rd_cmd_bitlen(COMMAND_BITS as u32 - 1);
        w.set_cache_sram_usr_rd_cmd_value(SYNC_READ as u32);
    });
    SPIMEM2.cache_sctrl().modify(|w| {
        w.set_cache_sram_usr_wcmd(true);
        w.set_cache_sram_usr_rcmd(true);
        w.set_sram_addr_bitlen(ADDRESS_BITS - 1);
        w.set_cache_usr_saddr_4byte(true);
        w.set_usr_wr_sram_dummy(true);
        w.set_sram_wdummy_cyclelen(timing.write_dummy_bits - 1);
        w.set_usr_rd_sram_dummy(true);
        w.set_sram_rdummy_cyclelen(timing.read_dummy_bits - 1);
        w.set_sram_oct(true);
    });
    SPIMEM2.smem_ddr().modify(|w| {
        w.set_smem_var_dummy(true);
        w.set_smem_ddr_wdat_swp(false);
        w.set_smem_ddr_rdat_swp(false);
        w.set_smem_ddr_en(true);
    });
    SPIMEM2.sram_cmd().modify(|w| {
        w.set_sdummy_wout(true);
        w.set_scmd_oct(true);
        w.set_saddr_oct(true);
        w.set_sdout_oct(true);
        w.set_sdin_oct(true);
        w.set_sdin_hex(true);
        w.set_sdout_hex(true);
    });
    SPIMEM2.cache_fctrl().modify(|w| {
        w.set_axi_req_en(true);
        w.set_close_axi_inf_en(false);
    });
    SPIMEM2.ctrl1().modify(|w| {
        w.set_aw_splice_en(true);
        w.set_ar_splice_en(true);
    });
}

fn tune(timing: &Timing) {
    set_bus_clock(MPLL_HZ / LOW_HZ);
    for (i, chunk) in PATTERN.chunks(FIFO_BYTES / 4).enumerate() {
        send(SYNC_WRITE, PATTERN_ADDRESS + (i * FIFO_BYTES) as u32, timing.write_dummy_bits, chunk, FIFO_BYTES);
    }
    SPIMEM3.ddr().modify(|w| w.set_fmem_var_dummy(false));
    set_bus_clock(timing.div());

    let reads_pattern = || reads_pattern(timing);
    let phase = match passing(PHASES, 1, reads_pattern, |phase| set_timing(phase, 0, 0)) {
        Some(run) => run.start,
        None => {
            devkit_log::warn!("no phase of the PSRAM's DQS reads correctly");
            0
        }
    };
    let Some(run) = passing(DELAY_LINES, DELAY_LINE_TRIES, reads_pattern, |i| set_delay_lines(phase, i)) else {
        panic!("no delay lines of the PSRAM read correctly");
    };
    set_delay_lines(phase, run.end - 1 - run.len() as u32 / 2);
}

fn set_delay_lines(phase: u32, i: u32) {
    let (dqs, data) = if i < 16 { (15 - i, 0) } else { (0, i - 15) };
    set_timing(phase, dqs, data);
}

fn set_timing(phase: u32, dqs: u32, data: u32) {
    for n in 0..2 {
        MSPI_IOMUX.psram_dqs_pin0(n).modify(|w| {
            w.set_reg_psram_dqs_phase(phase);
            w.set_reg_psram_dqs_delay_90(dqs);
            w.set_reg_psram_dqs_delay_270(dqs);
        });
    }
    for pin in pins() {
        pin.modify(|w| w.set_reg_psram_d_dlc(data));
    }
}

/// The longest run of settings with which all `tries` reads of the pattern
/// return it.
fn passing(settings: u32, tries: u32, reads_pattern: impl Fn() -> bool, apply: impl Fn(u32)) -> Option<Range<u32>> {
    let mut longest: Option<Range<u32>> = None;
    let mut start = 0;
    for setting in 0..settings {
        apply(setting);
        if !(0..tries).all(|_| reads_pattern()) {
            start = setting + 1;
            continue;
        }
        let run = start..setting + 1;
        if longest.as_ref().is_none_or(|longest| run.len() > longest.len()) {
            longest = Some(run);
        }
    }
    longest
}

fn reads_pattern(timing: &Timing) -> bool {
    let mut read = [0; PATTERN.len()];
    for (i, chunk) in read.chunks_mut(FIFO_BYTES / 4).enumerate() {
        receive(SYNC_READ, PATTERN_ADDRESS + (i * FIFO_BYTES) as u32, timing.read_dummy_bits, chunk, FIFO_BYTES);
    }
    read == PATTERN
}

fn map(size: usize) {
    let pages = size / MMU_PAGE_SIZE;
    let result = unsafe {
        rom::Cache_PSRAM_MMU_Init();
        let result = rom::Cache_PSRAM_MMU_Set(0, BASE as u32, 0, 64, pages as u32, 0);
        rom::Cache_Invalidate_Addr(rom::CACHE_MAP_ALL, BASE as u32, size as u32);
        result
    };
    if result != 0 {
        panic!("cannot map the PSRAM: {result}");
    }
}
