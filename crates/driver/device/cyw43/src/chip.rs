/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Bringing the CYW43439 up: its bus, its cores, and its firmware with the
 * board's NVRAM in its RAM.
 */

use devkit::executor::sleep;
use devkit::hal::gpio::{OutputPin, SyncOutputPin};
use devkit::hal::spi;
use devkit::hal::{Error, Result};
use devkit::time::{Duration, Instant};
use devkit::{error, info};

use crate::Firmware;
use crate::bus::*;

const FEEDBEAD: u32 = 0xfeed_bead;
const TEST_PATTERN: u32 = 0x1234_5678;

const WORD_LENGTH_32: u32 = 1 << 0;
const HIGH_SPEED: u32 = 1 << 4;
const INTERRUPT_POLARITY_HIGH: u32 = 1 << 5;
const WAKE_UP: u32 = 1 << 7;
const RESPONSE_DELAY: u32 = 4 << 8;
const STATUS_ENABLE: u32 = 1 << 16;
const INTERRUPT_WITH_STATUS: u32 = 1 << 17;

pub const IRQ_DATA_UNAVAILABLE: u16 = 1 << 0;
const IRQ_F2_F3_FIFO_RD_UNDERFLOW: u16 = 1 << 1;
const IRQ_F2_F3_FIFO_WR_OVERFLOW: u16 = 1 << 2;
pub const IRQ_COMMAND_ERROR: u16 = 1 << 3;
pub const IRQ_DATA_ERROR: u16 = 1 << 4;
pub const IRQ_F2_PACKET_AVAILABLE: u16 = 1 << 5;
pub const IRQ_F1_OVERFLOW: u16 = 1 << 7;

const REG_BACKPLANE_FUNCTION2_WATERMARK: u32 = 0x10008;
const REG_BACKPLANE_CHIP_CLOCK_CSR: u32 = 0x1000e;
const REG_BACKPLANE_PULL_UP: u32 = 0x1000f;
const ALP_AVAIL_REQ: u8 = 0x08;
const ALP_AVAIL: u8 = 0x40;
const HT_AVAIL_REQ: u8 = 0x10;
const HT_AVAIL: u8 = 0x80;
const F2_WATERMARK: u8 = 0x20;

const CHIPCOMMON: u32 = 0x1800_0000;
const WRAPPER_OFFSET: u32 = 0x10_0000;
const WLAN_CORE: u32 = 0x1800_3000 + WRAPPER_OFFSET;
const SOCSRAM: u32 = 0x1800_4000;
const SOCSRAM_CORE: u32 = SOCSRAM + WRAPPER_OFFSET;
const SDIOD: u32 = 0x1800_2000;
const SDIO_INT_HOST_MASK: u32 = 0x24;
const I_HMB_SW_MASK: u32 = 0xf0;
const RAM_SIZE: u32 = 512 * 1024;
const CHIP_ID: u16 = 43439;

const AI_IOCTRL: u32 = 0x408;
const AI_RESETCTRL: u32 = 0x800;
const IOCTRL_CLOCK_EN: u8 = 1 << 0;
const IOCTRL_FGC: u8 = 1 << 1;
const RESETCTRL_RESET: u8 = 1 << 0;

const POWER_OFF: Duration = Duration::from_millis(20);
const POWER_ON: Duration = Duration::from_millis(250);
const BUS_TIMEOUT: Duration = Duration::from_millis(500);
const CLOCK_TIMEOUT: Duration = Duration::from_millis(500);
const F2_TIMEOUT: Duration = Duration::from_millis(1000);

/// Polls `ready` until it is true, or fails with `Timeout`, logging `what`.
macro_rules! until {
    ($timeout:expr, $what:literal, $ready:expr) => {{
        let deadline = Instant::now() + $timeout;
        loop {
            if $ready {
                break;
            }
            if Instant::now() >= deadline {
                error!(concat!("cyw43: no ", $what));
                return Err(Error::Timeout);
            }
            sleep(Duration::from_millis(1)).await;
        }
    }};
}

/// Powers the chip up with the data line low, which selects gSPI, sets the
/// bus up, and starts the firmware.
pub async fn bring_up<B: spi::Bus, S: SyncOutputPin, P: OutputPin>(
    bus: &mut Gspi<B, S>,
    power: &mut P,
    firmware: &Firmware,
) -> Result<()> {
    bus.reset();
    power.set(false).await?;
    sleep(POWER_OFF).await;
    power.set(true).await?;
    sleep(POWER_ON).await;

    until!(BUS_TIMEOUT, "response on gSPI", bus.read32_swapped(REG_BUS_TEST_RO).await? == FEEDBEAD);
    bus.write32_swapped(REG_BUS_TEST_RW, TEST_PATTERN).await?;
    if bus.read32_swapped(REG_BUS_TEST_RW).await? != TEST_PATTERN {
        error!("cyw43: the test register does not hold what was written");
        return Err(Error::Bus);
    }
    // Not the normal mode, in which reads start a bit late.
    bus.write32_swapped(
        REG_BUS_CTRL,
        WORD_LENGTH_32
            | HIGH_SPEED
            | INTERRUPT_POLARITY_HIGH
            | WAKE_UP
            | RESPONSE_DELAY
            | STATUS_ENABLE
            | INTERRUPT_WITH_STATUS,
    )
    .await?;
    let test = bus.read32(FUNC_BUS, REG_BUS_TEST_RO).await?;
    if test != FEEDBEAD {
        error!("cyw43: 32-bit words read {test:#010x}");
        return Err(Error::Bus);
    }
    bus.write8(FUNC_BUS, REG_BUS_RESP_DELAY_F1, F1_RESPONSE_DELAY as u8).await?;
    bus.write8(
        FUNC_BUS,
        REG_BUS_INTERRUPT,
        (IRQ_DATA_UNAVAILABLE | IRQ_COMMAND_ERROR | IRQ_DATA_ERROR | IRQ_F1_OVERFLOW) as u8,
    )
    .await?;
    bus.write16(
        FUNC_BUS,
        REG_BUS_INTERRUPT_ENABLE,
        IRQ_F2_F3_FIFO_RD_UNDERFLOW
            | IRQ_F2_F3_FIFO_WR_OVERFLOW
            | IRQ_COMMAND_ERROR
            | IRQ_DATA_ERROR
            | IRQ_F2_PACKET_AVAILABLE
            | IRQ_F1_OVERFLOW,
    )
    .await?;

    bus.write8(FUNC_BACKPLANE, REG_BACKPLANE_CHIP_CLOCK_CSR, ALP_AVAIL_REQ).await?;
    until!(
        CLOCK_TIMEOUT,
        "ALP clock",
        bus.read8(FUNC_BACKPLANE, REG_BACKPLANE_CHIP_CLOCK_CSR).await? & ALP_AVAIL != 0
    );
    bus.write8(FUNC_BACKPLANE, REG_BACKPLANE_CHIP_CLOCK_CSR, 0).await?;
    let id = bus.bp_read16(CHIPCOMMON).await?;
    if id != CHIP_ID {
        error!("cyw43: chip {id}, not {CHIP_ID}");
        return Err(Error::Unsupported);
    }

    disable_core(bus, WLAN_CORE).await?;
    disable_core(bus, SOCSRAM_CORE).await?;
    reset_core(bus, SOCSRAM_CORE).await?;
    // Remap of SRAM bank 3 off, as the 4343x need.
    bus.bp_write32(SOCSRAM + 0x10, 3).await?;
    bus.bp_write32(SOCSRAM + 0x44, 0).await?;

    let started = Instant::now();
    bus.bp_write(0, firmware.wifi).await?;
    verify(bus, 0, firmware.wifi).await?;
    let nvram_len = firmware.nvram.len().next_multiple_of(4);
    let nvram_address = RAM_SIZE - 4 - nvram_len as u32;
    bus.bp_write(nvram_address, firmware.nvram).await?;
    let words = nvram_len as u32 / 4;
    bus.bp_write32(RAM_SIZE - 4, (!words << 16) | words).await?;
    info!("cyw43: firmware loaded in {} ms", (Instant::now() - started).as_millis());

    reset_core(bus, WLAN_CORE).await?;
    let io = bus.bp_read8(WLAN_CORE + AI_IOCTRL).await?;
    let reset = bus.bp_read8(WLAN_CORE + AI_RESETCTRL).await?;
    if io & (IOCTRL_FGC | IOCTRL_CLOCK_EN) != IOCTRL_CLOCK_EN || reset & RESETCTRL_RESET != 0 {
        error!("cyw43: the WLAN core is not up: ioctrl {io:#04x}, resetctrl {reset:#04x}");
        return Err(Error::Bus);
    }
    until!(
        CLOCK_TIMEOUT,
        "HT clock",
        bus.read8(FUNC_BACKPLANE, REG_BACKPLANE_CHIP_CLOCK_CSR).await? & HT_AVAIL != 0
    );

    bus.bp_write32(SDIOD + SDIO_INT_HOST_MASK, I_HMB_SW_MASK).await?;
    bus.write16(FUNC_BUS, REG_BUS_INTERRUPT_ENABLE, IRQ_F2_PACKET_AVAILABLE).await?;
    // A lower watermark of F2 avoids a DMA hang in F2 when the clock stops.
    bus.write8(FUNC_BACKPLANE, REG_BACKPLANE_FUNCTION2_WATERMARK, F2_WATERMARK).await?;
    until!(F2_TIMEOUT, "WLAN function", bus.read32(FUNC_BUS, REG_BUS_STATUS).await? & STATUS_F2_RX_READY != 0);

    bus.write8(FUNC_BACKPLANE, REG_BACKPLANE_PULL_UP, 0).await?;
    bus.read8(FUNC_BACKPLANE, REG_BACKPLANE_PULL_UP).await?;
    bus.write8(FUNC_BACKPLANE, REG_BACKPLANE_CHIP_CLOCK_CSR, HT_AVAIL_REQ).await?;
    until!(
        CLOCK_TIMEOUT,
        "HT clock",
        bus.read8(FUNC_BACKPLANE, REG_BACKPLANE_CHIP_CLOCK_CSR).await? & HT_AVAIL != 0
    );
    Ok(())
}

/// Reads back the start, the middle and the end of what was written.
async fn verify<B: spi::Bus, S: SyncOutputPin>(bus: &mut Gspi<B, S>, address: u32, data: &[u8]) -> Result<()> {
    const SPAN: usize = 64;
    let mut read = [0; SPAN];
    for offset in [0, (data.len() / 2) & !3, data.len().saturating_sub(SPAN) & !3] {
        let len = SPAN.min(data.len() - offset);
        bus.bp_read(address + offset as u32, &mut read[..len]).await?;
        if read[..len] != data[offset..offset + len] {
            error!("cyw43: the firmware reads back wrong at {offset:#x}");
            return Err(Error::Bus);
        }
    }
    Ok(())
}

async fn disable_core<B: spi::Bus, S: SyncOutputPin>(bus: &mut Gspi<B, S>, base: u32) -> Result<()> {
    bus.bp_read8(base + AI_RESETCTRL).await?;
    if bus.bp_read8(base + AI_RESETCTRL).await? & RESETCTRL_RESET != 0 {
        return Ok(());
    }
    bus.bp_write8(base + AI_IOCTRL, 0).await?;
    bus.bp_read8(base + AI_IOCTRL).await?;
    sleep(Duration::from_millis(1)).await;
    bus.bp_write8(base + AI_RESETCTRL, RESETCTRL_RESET).await?;
    bus.bp_read8(base + AI_RESETCTRL).await?;
    Ok(())
}

async fn reset_core<B: spi::Bus, S: SyncOutputPin>(bus: &mut Gspi<B, S>, base: u32) -> Result<()> {
    disable_core(bus, base).await?;
    bus.bp_write8(base + AI_IOCTRL, IOCTRL_FGC | IOCTRL_CLOCK_EN).await?;
    bus.bp_read8(base + AI_IOCTRL).await?;
    bus.bp_write8(base + AI_RESETCTRL, 0).await?;
    sleep(Duration::from_millis(1)).await;
    bus.bp_write8(base + AI_IOCTRL, IOCTRL_CLOCK_EN).await?;
    bus.bp_read8(base + AI_IOCTRL).await?;
    sleep(Duration::from_millis(1)).await;
    Ok(())
}
