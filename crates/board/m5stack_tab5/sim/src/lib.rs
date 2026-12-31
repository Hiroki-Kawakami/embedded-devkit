/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * M5Stack Tab5 in the simulator: its memories, its display, its touch
 * panel, its IMU, its slot for SD cards and its audio output.
 */

#![no_std]

mod audio;

pub use board_generic_sim::init_early;
use devkit::device::block::BlockDevice;
use devkit::device::display::{Display, Size};
use devkit::device::input::{ChipAxis, Input, Mapping, MappingAxis};
use devkit::device::sensor::Sensor;
use devkit::device::{self, Direction, Mount};
use driver_sim_directory_fs::HostDirectory;
use driver_sim_display::SimDisplay;
use driver_sim_imu::SimImu;
use driver_sim_sd_card::SimSdCard;
use driver_sim_touch::SimTouch;

const SCREEN: Size = Size::new(720, 1280);
const PPI: u16 = 294;
const SCREEN_MOUNT: Mount = Mount::new(Direction::Right, Direction::Down, Direction::Back);

/// Awaited by `devkit::entry!` before the application's `main`.
pub async fn init() {
    board_generic_sim::init().await;
    if let Err(error) = display_and_touch() {
        devkit::error!("display and touch: {error:?}");
    }
    if let Err(error) = imu() {
        devkit::error!("IMU: {error:?}");
    }
    if let Err(error) = sd_card() {
        devkit::error!("SD card: {error:?}");
    }
    if let Err(error) = audio::init() {
        devkit::error!("audio: {error:?}");
    }
}

fn sd_card() -> device::Result<()> {
    devkit_fs::block::add_format(&HostDirectory);
    BlockDevice::register(SimSdCard::new()?);
    Ok(())
}

fn imu() -> device::Result<()> {
    Sensor::register(SimImu::new()?)?;
    Ok(())
}

fn display_and_touch() -> device::Result<()> {
    let display = Display::register(SimDisplay::new(SCREEN, PPI)?.with_mount(SCREEN_MOUNT));
    let mapping = Mapping {
        display: display.id(),
        x: MappingAxis { from: ChipAxis::X, edges: (0, SCREEN.width) },
        y: MappingAxis { from: ChipAxis::Y, edges: (0, SCREEN.height) },
    };
    Input::register(SimTouch::new(SCREEN, Some(mapping))?)?;
    Ok(())
}
