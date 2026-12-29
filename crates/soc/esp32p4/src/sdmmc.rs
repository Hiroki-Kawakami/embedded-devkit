/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The SD/MMC host controller as a host of the HAL: slot 0 on its pins of the
 * IO MUX, slot 1 on any pins through the GPIO matrix, from the 160 MHz PLL.
 */

use alloc::sync::Arc;
use core::cell::UnsafeCell;
use core::ptr;

use devkit::IoBuffer;
use devkit::cache;
use devkit::claim::{Claim, Claims};
use devkit::executor::sleep;
use devkit::hal::sdmmc::{self, Bytes, Command, Config as SlotConfig, Data, Host, Response, SharedHost, Width};
use devkit::hal::{self, Error};
use devkit::time::{Duration, Instant};
use driver_synopsys::dw_mshc::{self, Controller, Descriptor, Descriptors, handler};

use crate::gpio::{GPIO, Pin, Pull};
use crate::interrupt::{Interrupt, Source};
use crate::ldo::Ldo;
use crate::regs::{HP_SYS_CLKRST, LP_AON_CLKRST};

const SLOTS: usize = 2;
const PLL_HZ: u32 = 160_000_000;
/// The controller runs at 40 MHz, from which the slots divide their clocks, so
/// that no slot changes the clock of the other.
const HOST_DIVIDER: u32 = 4;
const CONTROLLER_HZ: u32 = PLL_HZ / HOST_DIVIDER;
const DESCRIPTOR_COUNT: usize = 16;
const NON_CACHEABLE: usize = 0x4000_0000;
/// Transfers of this length and more wait for the interrupt; shorter ones end
/// sooner than it would wake a thread.
const INTERRUPT_LEN: usize = 4096;
const GO_IDLE_STATE: u8 = 0;
const STOP_TRANSMISSION: u8 = 12;
const DATA_TIMEOUT_MS: u32 = 100;
const BUSY_TIMEOUT: Duration = Duration::from_secs(1);
const BUSY_POLL: Duration = Duration::from_micros(100);

/// The pins of slot 0 in the IO MUX: CLK, CMD and DAT0 to DAT3.
const SLOT0_PINS: Pins = Pins { clk: 43, cmd: 44, data: [39, 40, 41, 42] };
const SLOT0_FUNCTION: u32 = 0;
const SLOT0_DRIVE: u32 = 3;
/// Of the GPIO matrix, slot 1's outputs are CLK, then CMD and DAT0 to DAT3,
/// which are also the inputs of the same numbers.
const SLOT1_CLK_SIGNAL: u32 = 0;
const SLOT1_CMD_SIGNAL: u32 = 1;
const CARD_DETECT_SIGNAL: [usize; SLOTS] = [126, 127];
const CARD_INT_SIGNAL: [usize; SLOTS] = [128, 129];
const WRITE_PROTECT_SIGNAL: [usize; SLOTS] = [130, 131];
const CONSTANT_LOW: usize = 0x3e;
const CONSTANT_HIGH: usize = 0x3f;

static CLAIMS: Claims = Claims::new();
static CONTROLLER: Controller<SLOTS> = unsafe { Controller::new(0x5008_3000) };

#[repr(C, align(64))]
struct Table(UnsafeCell<[Descriptor; DESCRIPTOR_COUNT]>);

unsafe impl Sync for Table {}

/// Only written while the controller does not read it, under the claim.
static TABLE: Table = Table(UnsafeCell::new([const { Descriptor::EMPTY }; DESCRIPTOR_COUNT]));

/// The pins of a slot of four data lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pins {
    pub clk: usize,
    pub cmd: usize,
    pub data: [usize; 4],
}

/// Slot 0, on GPIO43 (CLK), GPIO44 (CMD) and GPIO39 to GPIO42 (DAT0 to DAT3).
pub struct Slot0 {
    /// What powers these pins, if an LDO of the chip does.
    pub supply: Option<Ldo>,
}

pub struct Config {
    pub slot0: Option<Slot0>,
    pub slot1: Option<Pins>,
    /// The internal pull-ups of CMD and the data lines, which are weak: for
    /// boards without resistors of their own.
    pub pull_up: bool,
}

struct Slot {
    pins: Pins,
    _owned: [Pin; 6],
    /// The clock divider and width it runs with, once set.
    applied: Option<(u8, Width)>,
    started: bool,
}

/// The controller and the pins of its slots. It stops when dropped, which
/// must be done in a thread.
///
/// Slots run up to 40 MHz, with one or four data lines.
pub struct Sdmmc {
    slots: [Option<Slot>; SLOTS],
    _supply: Option<Ldo>,
    descriptors: Descriptors,
    _interrupt: Interrupt,
    _claim: Claim,
}

impl Sdmmc {
    /// `InvalidArgument` if there are no such pins.
    pub fn new(config: Config) -> hal::Result<Arc<SharedHost<Self>>> {
        let claim = CLAIMS.claim(0)?;
        let slot0 = config.slot0.is_some().then(|| slot(0, &SLOT0_PINS, config.pull_up)).transpose()?;
        let slot1 = config.slot1.as_ref().map(|pins| slot(1, pins, config.pull_up)).transpose()?;
        let arg = ptr::from_ref(&CONTROLLER).cast_mut().cast();
        let interrupt = unsafe { Interrupt::new(Source::SdioHost, None, handler::<SLOTS>, arg) }?;

        HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_sdmmc_sys_clk_en(true));
        LP_AON_CLKRST.hp_sdmmc_emac_rst_ctrl().modify(|w| w.set_rst_en_sdmmc(true));
        LP_AON_CLKRST.hp_sdmmc_emac_rst_ctrl().modify(|w| w.set_rst_en_sdmmc(false));
        HP_SYS_CLKRST.ref_clk_ctrl2().modify(|w| w.set_reg_ref_160m_clk_en(true));
        HP_SYS_CLKRST.peri_clk_ctrl02().modify(|w| {
            w.set_reg_sdio_ls_clk_edge_h(HOST_DIVIDER / 2 - 1);
            w.set_reg_sdio_ls_clk_edge_n(HOST_DIVIDER - 1);
            w.set_reg_sdio_ls_clk_edge_l(HOST_DIVIDER - 1);
            w.set_reg_sdio_ls_drv_clk_en(true);
            w.set_reg_sdio_ls_sam_clk_en(true);
            w.set_reg_sdio_ls_slf_clk_en(true);
            w.set_reg_sdio_ls_drv_clk_edge_sel(1);
            w.set_reg_sdio_ls_sam_clk_edge_sel(0);
            w.set_reg_sdio_ls_slf_clk_edge_sel(0);
        });
        HP_SYS_CLKRST.peri_clk_ctrl02().modify(|w| w.set_reg_sdio_ls_clk_edge_cfg_update(true));
        HP_SYS_CLKRST.peri_clk_ctrl02().modify(|w| w.set_reg_sdio_ls_clk_edge_cfg_update(false));
        HP_SYS_CLKRST.peri_clk_ctrl01().modify(|w| {
            w.set_reg_sdio_hs_mode(false);
            w.set_reg_sdio_ls_clk_src_sel(false);
            w.set_reg_sdio_ls_clk_en(true);
        });
        devkit::time::spin(Duration::from_micros(10));
        if let Err(error) = CONTROLLER.init() {
            stop_clocks();
            return Err(error);
        }

        let table = TABLE.0.get().cast::<u8>();
        cache::writeback(table, size_of::<Table>());
        unsafe { cache::invalidate(table, size_of::<Table>()) };
        let descriptors =
            Descriptors { cpu: (table.addr() + NON_CACHEABLE) as *mut Descriptor, dma: table.addr() as u32, count: DESCRIPTOR_COUNT };
        interrupt.enable();
        let supply = config.slot0.and_then(|slot0| slot0.supply);
        let slots = [slot0, slot1];
        Ok(SharedHost::new(Self { slots, _supply: supply, descriptors, _interrupt: interrupt, _claim: claim }))
    }

    fn slot(&mut self, config: &SlotConfig) -> hal::Result<(usize, bool)> {
        let index = usize::from(config.slot);
        let Some(slot) = self.slots.get_mut(index).and_then(Option::as_mut) else {
            return Err(Error::InvalidArgument);
        };
        if config.frequency_hz == 0 || config.width == Width::Eight {
            return Err(Error::Unsupported);
        }
        let divider = if config.frequency_hz >= CONTROLLER_HZ {
            0
        } else {
            CONTROLLER_HZ.div_ceil(2 * config.frequency_hz)
        };
        let divider = u8::try_from(divider).map_err(|_| Error::Unsupported)?;
        let hz = if divider == 0 { CONTROLLER_HZ } else { CONTROLLER_HZ / (2 * u32::from(divider)) };
        CONTROLLER.set_data_timeout(DATA_TIMEOUT_MS * (hz / 1000));
        if slot.applied != Some((divider, config.width)) {
            CONTROLLER.set_clock(index, divider)?;
            CONTROLLER.set_width(index, if config.width == Width::One { dw_mshc::Width::One } else { dw_mshc::Width::Four });
            slot.applied = Some((divider, config.width));
        }
        let first = !slot.started;
        slot.started = true;
        Ok((index, first))
    }

    async fn run(&mut self, config: &SlotConfig, command: &Command, data: Option<&dw_mshc::Data>) -> hal::Result<[u32; 4]> {
        let (slot, first) = self.slot(config)?;
        let response = match command.response {
            Response::None => dw_mshc::Response::None,
            Response::R2 => dw_mshc::Response::Long,
            Response::R3 | Response::R4 => dw_mshc::Response::Short { crc: false },
            _ => dw_mshc::Response::Short { crc: true },
        };
        let hardware = dw_mshc::Command {
            index: command.index,
            argument: command.argument,
            response,
            init: first || command.index == GO_IDLE_STATE,
            stop: command.index == STOP_TRANSMISSION,
        };
        let result = unsafe { CONTROLLER.command(slot, &hardware, data, &self.descriptors) }.await;
        if result.is_ok() && command.response == Response::R1b {
            let start = Instant::now();
            while CONTROLLER.data_busy() {
                if start.elapsed() > BUSY_TIMEOUT {
                    return Err(Error::Timeout);
                }
                sleep(BUSY_POLL).await;
            }
        }
        result
    }
}

fn slot(index: usize, pins: &Pins, pull_up: bool) -> hal::Result<Slot> {
    let [d0, d1, d2, d3] = pins.data;
    let owned = [Pin::new(pins.clk)?, Pin::new(pins.cmd)?, Pin::new(d0)?, Pin::new(d1)?, Pin::new(d2)?, Pin::new(d3)?];
    let lines = [pins.cmd, d0, d1, d2, d3];
    let pull = if pull_up { Pull::Up } else { Pull::None };
    for pin in lines {
        GPIO.set_pull(pin, pull);
    }
    if index == 0 {
        for pin in [pins.clk].into_iter().chain(lines) {
            GPIO.use_io_mux(pin, SLOT0_FUNCTION, true);
            GPIO.set_drive_strength(pin, SLOT0_DRIVE);
        }
    } else {
        GPIO.connect_output(pins.clk, SLOT1_CLK_SIGNAL);
        GPIO.set_output_enable(pins.clk, true);
        for (signal, pin) in (SLOT1_CMD_SIGNAL..).zip(lines) {
            GPIO.connect_output(pin, signal);
            GPIO.connect_input(signal as usize, pin);
            GPIO.set_output_enable(pin, true);
        }
    }
    GPIO.connect_input(CARD_DETECT_SIGNAL[index], CONSTANT_LOW);
    GPIO.connect_input(WRITE_PROTECT_SIGNAL[index], CONSTANT_LOW);
    GPIO.connect_input(CARD_INT_SIGNAL[index], CONSTANT_HIGH);
    Ok(Slot { pins: *pins, _owned: owned, applied: None, started: false })
}

fn stop_clocks() {
    HP_SYS_CLKRST.peri_clk_ctrl01().modify(|w| w.set_reg_sdio_ls_clk_en(false));
    HP_SYS_CLKRST.soc_clk_ctrl1().modify(|w| w.set_reg_sdmmc_sys_clk_en(false));
}

impl Drop for Sdmmc {
    fn drop(&mut self) {
        LP_AON_CLKRST.hp_sdmmc_emac_rst_ctrl().modify(|w| w.set_rst_en_sdmmc(true));
        stop_clocks();
    }
}

impl Host for Sdmmc {
    type CardInterrupt = CardInterrupt;

    fn max_len(&self) -> usize {
        DESCRIPTOR_COUNT * dw_mshc::DESCRIPTOR_MAX
    }

    async fn command(&mut self, config: &SlotConfig, command: &Command) -> hal::Result<[u32; 4]> {
        self.run(config, command, None).await
    }

    async fn transfer(&mut self, config: &SlotConfig, command: &Command, data: Data<'_>) -> hal::Result<[u32; 4]> {
        let (address, len, write) = match &data.bytes {
            Bytes::Read(slice) => (slice.as_ptr().addr(), slice.len(), false),
            Bytes::Write(slice) => (slice.as_ptr().addr(), slice.len(), true),
        };
        if !address.is_multiple_of(IoBuffer::ALIGN) {
            return Err(Error::InvalidArgument);
        }
        let hardware =
            dw_mshc::Data { address, len, block_size: data.block_size, write, interrupt: len >= INTERRUPT_LEN };
        self.run(config, command, Some(&hardware)).await
    }

    fn card_interrupt(&mut self, slot: u8) -> hal::Result<CardInterrupt> {
        let index = usize::from(slot);
        let slot = self.slots.get(index).and_then(Option::as_ref).ok_or(Error::InvalidArgument)?;
        Ok(CardInterrupt { slot: index, dat1: slot.pins.data[1] })
    }
}

/// The SDIO interrupt of a slot, which a card signals on DAT1.
#[derive(Clone, Copy)]
pub struct CardInterrupt {
    slot: usize,
    dat1: usize,
}

impl sdmmc::CardInterrupt for CardInterrupt {
    async fn wait(&self) -> hal::Result<()> {
        CONTROLLER.clear_card_interrupt(self.slot);
        // The controller sees the falling edge only, which a card that holds
        // DAT1 low already does not make.
        if !GPIO.level(self.dat1) {
            return Ok(());
        }
        CONTROLLER.wait_card_interrupt(self.slot).await;
        Ok(())
    }
}
