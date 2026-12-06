/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::sync::Mutex as StdMutex;

use crate::executor::block_on;

use super::*;

#[derive(Clone, PartialEq, Debug)]
enum Written {
    Level(u16, Vec<u8>),
    Rgb(u16, Vec<Rgb>),
}

struct Fake {
    info: Info,
    written: Arc<StdMutex<Vec<Written>>>,
}

impl Driver for Fake {
    fn info(&self) -> &Info {
        &self.info
    }

    async fn write(&self, start: u16, values: Values<'_>) -> Result<()> {
        let written = match values {
            Values::Level(levels) => Written::Level(start, levels.to_vec()),
            Values::Rgb(colors) => Written::Rgb(start, colors.to_vec()),
        };
        self.written.lock().unwrap().push(written);
        Ok(())
    }
}

fn led(count: u16, color: Color, grid: Option<Grid>) -> (Led, Arc<StdMutex<Vec<Written>>>) {
    crate::device::started();
    let written = Arc::default();
    let led = Led::register(Fake { info: Info { count, color, grid }, written: Arc::clone(&written) });
    (led, written)
}

fn taken(written: &StdMutex<Vec<Written>>) -> Vec<Written> {
    core::mem::take(&mut *written.lock().unwrap())
}

#[test]
fn on_is_the_brightest_or_white() {
    let (mono, written) = led(1, Color::OnOff, None);
    block_on(mono.set_on(0, true)).unwrap();
    block_on(mono.set_on(0, false)).unwrap();
    assert_eq!(taken(&written), [Written::Level(0, vec![255]), Written::Level(0, vec![0])]);
    let (color, written) = led(2, Color::Rgb, None);
    block_on(color.set_on(1, true)).unwrap();
    assert_eq!(taken(&written), [Written::Rgb(1, vec![Rgb::WHITE])]);
}

#[test]
fn levels_are_white_on_colors_and_colors_need_them() {
    let (color, written) = led(3, Color::Rgb, None);
    block_on(color.write_levels(1, &[10, 20])).unwrap();
    assert_eq!(taken(&written), [Written::Rgb(1, vec![Rgb::new(10, 10, 10), Rgb::new(20, 20, 20)])]);
    let (level, written) = led(3, Color::Level, None);
    assert_eq!(block_on(level.write_rgb(0, &[Rgb::WHITE])), Err(Error::Unsupported));
    assert!(taken(&written).is_empty());
}

#[test]
fn writes_stay_within_the_count() {
    let (led, written) = led(4, Color::Level, None);
    assert_eq!(block_on(led.write_levels(3, &[1, 2])), Err(Error::InvalidArgument));
    assert_eq!(block_on(led.set_on(4, true)), Err(Error::InvalidArgument));
    block_on(led.write_levels(4, &[])).unwrap();
    block_on(led.clear()).unwrap();
    assert_eq!(taken(&written), [Written::Level(0, vec![0; 4])]);
}

#[test]
fn grids_go_row_by_row() {
    let grid = Grid { rows: 2, cols: 3 };
    assert_eq!(grid.index(1, 2), Ok(5));
    assert_eq!(grid.index(2, 0), Err(Error::InvalidArgument));
    assert_eq!(grid.index(0, 3), Err(Error::InvalidArgument));
    let (led, _) = led(6, Color::Rgb, Some(grid));
    assert!(Led::find(super::grid()).any(|found| found.id() == led.id()));
    assert!(Led::find(rgb()).any(|found| found.id() == led.id()));
    assert!(!Led::find(|info| info.color == Color::OnOff).any(|found| found.id() == led.id()));
}
