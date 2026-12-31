/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::any::Any;
use core::future::Future;
use core::pin::Pin;

use super::registry::{self, Cast, Entry, Task};
use super::{Device, DeviceClass, Error, Grid, Result};

/// What each LED of a device can show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    OnOff,
    Level,
    Rgb,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const WHITE: Self = Self::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Info {
    pub count: u16,
    pub color: Color,
    /// If the LEDs are laid out so, their indices go row by row.
    pub grid: Option<Grid>,
}

/// For an `OnOff` LED, a level other than 0 is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Values<'a> {
    Level(&'a [u8]),
    Rgb(&'a [Rgb]),
}

impl Values<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Level(levels) => levels.len(),
            Self::Rgb(colors) => colors.len(),
        }
    }
}

/// Handles check the range, and only give `Rgb` to an `Rgb` device.
pub trait Driver: Send + Sync + 'static {
    fn info(&self) -> &Info;

    /// Returns once the LEDs from `start` show `values`.
    fn write(&self, start: u16, values: Values<'_>) -> impl Future<Output = Result<()>> + Send;

    /// Runs on the drivers' thread while the device is registered.
    fn run(&self) -> impl Future<Output = ()> + Send {
        async {}
    }
}

pub trait DynDriver: Send + Sync {
    fn info(&self) -> &Info;

    fn as_any(&self) -> &dyn Any;

    fn write<'a>(&'a self, start: u16, values: Values<'a>) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
}

impl<T: Driver> DynDriver for T {
    fn info(&self) -> &Info {
        Driver::info(self)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn write<'a>(&'a self, start: u16, values: Values<'a>) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>> {
        Box::pin(Driver::write(self, start, values))
    }

    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(Driver::run(self))
    }
}

pub enum LedClass {}

impl DeviceClass for LedClass {
    type Dyn = dyn DynDriver;
    type Info<'a> = &'a Info;

    fn info(driver: &Self::Dyn) -> &Info {
        driver.info()
    }

    fn as_any(driver: &Self::Dyn) -> &dyn Any {
        driver.as_any()
    }
}

impl<T: Driver> Cast<T> for LedClass {
    fn cast(entry: Arc<Entry<Self, T>>) -> Arc<Entry<Self, Self::Dyn>> {
        entry
    }

    fn run(entry: Arc<Entry<Self, Self::Dyn>>) -> Task {
        Box::pin(async move { entry.driver.run().await })
    }
}

pub type Led = Device<LedClass>;

/// Those that can show colors.
pub fn rgb() -> impl Fn(&Info) -> bool {
    |info| info.color == Color::Rgb
}

/// Those laid out in a grid.
pub fn grid() -> impl Fn(&Info) -> bool {
    |info| info.grid.is_some()
}

impl Led {
    pub fn register<T: Driver>(driver: T) -> Self {
        registry::register(driver, |_| {})
    }

    /// On is the brightest the LED can be, and white if it has colors.
    pub async fn set_on(&self, index: u16, on: bool) -> Result<()> {
        if self.info().color == Color::Rgb {
            self.write(index, Values::Rgb(&[if on { Rgb::WHITE } else { Rgb::BLACK }])).await
        } else {
            self.write(index, Values::Level(&[if on { 255 } else { 0 }])).await
        }
    }

    /// Levels of white on a device with colors.
    pub async fn write_levels(&self, start: u16, levels: &[u8]) -> Result<()> {
        if self.info().color == Color::Rgb {
            let colors: Vec<Rgb> = levels.iter().map(|&l| Rgb::new(l, l, l)).collect();
            self.write(start, Values::Rgb(&colors)).await
        } else {
            self.write(start, Values::Level(levels)).await
        }
    }

    /// `Unsupported` on a device without colors.
    pub async fn write_rgb(&self, start: u16, colors: &[Rgb]) -> Result<()> {
        if self.info().color != Color::Rgb {
            return Err(Error::Unsupported);
        }
        self.write(start, Values::Rgb(colors)).await
    }

    pub async fn clear(&self) -> Result<()> {
        let count = usize::from(self.info().count);
        if self.info().color == Color::Rgb {
            self.write(0, Values::Rgb(&vec![Rgb::BLACK; count])).await
        } else {
            self.write(0, Values::Level(&vec![0; count])).await
        }
    }

    async fn write(&self, start: u16, values: Values<'_>) -> Result<()> {
        let end = usize::from(start) + values.len();
        if end > usize::from(self.info().count) {
            return Err(Error::InvalidArgument);
        }
        if values.len() == 0 {
            return Ok(());
        }
        self.driver().write(start, values).await
    }
}

#[cfg(test)]
mod tests;
