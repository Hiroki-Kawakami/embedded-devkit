/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a keyboard and a mouse share: keys that are held, and axes, in the
 * reports of any descriptor.
 */

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use devkit::device::input::{Usage, page};
use devkit::hal::{Error, Result};
use devkit::sync::Mutex;

use super::{BootProtocol, Hid};
use crate::hid::report::compose::Held;

const FIRST_MODIFIER: u16 = 0xe0;
const LAST_MODIFIER: u16 = 0xe7;
const LAST_KEYBOARD_ERROR: u16 = 0x03;
const BOOT_KEYS: usize = 6;
const BOOT_ROLL_OVER: u8 = 0x01;
const BOOT_STEP: i32 = 127;

pub(super) struct Controls {
    pub hid: Hid,
    held: Mutex<Vec<Held>>,
    is_forgotten: AtomicBool,
}

impl Controls {
    /// `None` if the descriptor is malformed, or has an array of keys that
    /// cannot tell that none is held.
    pub fn new(descriptor: Cow<'static, [u8]>) -> Option<Self> {
        let hid = Hid::new(descriptor)?;
        let can_release = hid.reports.can_release();
        can_release.then(|| Self { hid, held: Mutex::new(Vec::new()), is_forgotten: AtomicBool::new(false) })
    }

    pub fn forget(&self) {
        self.is_forgotten.store(true, Ordering::Relaxed);
    }

    pub async fn set(&self, usage: Usage, is_held: bool) -> Result<()> {
        let is_error = usage.id == 0 || usage.page == page::KEYBOARD && usage.id <= LAST_KEYBOARD_ERROR;
        let key = self.hid.reports.key(usage).filter(|_| !is_error).ok_or(Error::InvalidArgument)?;
        self.change(|held| {
            if !is_held {
                held.retain(|k| *k != key);
            } else if !held.contains(&key) {
                held.push(key);
            }
            [self.report_of(&key)].into()
        })
        .await
    }

    pub async fn release_all(&self) -> Result<()> {
        self.change(|held| {
            let mut reports: Vec<_> = held.drain(..).map(|key| self.report_of(&key)).collect();
            reports.sort_unstable();
            reports.dedup();
            reports
        })
        .await
    }

    /// In as many reports as it takes.
    pub async fn move_by(&self, axes: [(Usage, i32); 2]) -> Result<()> {
        let field = |usage| self.hid.reports.relative_axis(usage);
        if axes.iter().any(|(usage, by)| *by != 0 && field(*usage).is_none()) {
            return Err(Error::InvalidArgument);
        }
        let mut held = self.lock().await;
        let mut left = axes;
        loop {
            let is_boot = self.hid.is_boot();
            let steps = left.map(|(usage, by)| match field(usage) {
                Some(_) if is_boot && [Usage::X, Usage::Y].contains(&usage) => (usage, by.clamp(-BOOT_STEP, BOOT_STEP)),
                Some(field) if !is_boot => (usage, by.max(field.min).min(field.max)),
                _ => (usage, 0),
            });
            let mut reports: Vec<_> = axes.iter().filter_map(|(usage, _)| field(*usage)).map(|f| f.report).collect();
            reports.dedup();
            self.send(&mut held, &reports, &steps).await?;
            left.iter_mut().zip(steps).for_each(|((_, by), (_, step))| *by -= step);
            // The rest are axes that the boot protocol does not have.
            if left.iter().all(|(_, by)| *by == 0) || steps.iter().all(|(_, step)| *step == 0) {
                return Ok(());
            }
        }
    }

    fn report_of(&self, key: &Held) -> u8 {
        self.hid.reports.fields()[key.0].report
    }

    async fn lock(&self) -> devkit::sync::MutexGuard<'_, Vec<Held>> {
        let mut held = self.held.lock_async().await;
        if self.is_forgotten.swap(false, Ordering::Relaxed) {
            held.clear();
        }
        held
    }

    /// `change` returns the IDs of the reports that it changes.
    async fn change(&self, change: impl FnOnce(&mut Vec<Held>) -> Vec<u8>) -> Result<()> {
        let mut held = self.lock().await;
        let reports = change(&mut held);
        self.send(&mut held, &reports, &[]).await
    }

    async fn send(&self, held: &mut Vec<Held>, reports: &[u8], axes: &[(Usage, i32)]) -> Result<()> {
        let boot = self.hid.boot_protocol.filter(|_| self.hid.is_boot());
        let count = if boot.is_some() { reports.len().min(1) } else { reports.len() };
        for &id in &reports[..count] {
            let result = match boot {
                Some(protocol) => self.hid.transmit(0, &boot_report(protocol, held, axes), false).await,
                None => self.hid.send(&self.hid.reports.compose(id, held, axes)).await,
            };
            if result.is_err() {
                held.clear();
                return result;
            }
        }
        Ok(())
    }
}

fn boot_report(protocol: BootProtocol, held: &[Held], axes: &[(Usage, i32)]) -> Vec<u8> {
    let ids = |page| held.iter().filter(move |(_, usage)| usage.page == page).map(|(_, usage)| usage.id);
    match protocol {
        BootProtocol::Keyboard => {
            let is_modifier = |id: &u16| (FIRST_MODIFIER..=LAST_MODIFIER).contains(id);
            let modifiers =
                ids(page::KEYBOARD).filter(is_modifier).fold(0, |bits, id| bits | 1 << (id - FIRST_MODIFIER));
            let mut keys: Vec<_> = ids(page::KEYBOARD).filter(|id| !is_modifier(id)).map(|id| id as u8).collect();
            if keys.len() > BOOT_KEYS {
                keys.fill(BOOT_ROLL_OVER);
            }
            keys.resize(BOOT_KEYS, 0);
            [&[modifiers, 0], &keys[..]].concat()
        }
        BootProtocol::Mouse => {
            let buttons = ids(page::BUTTON).filter(|id| (1..=3).contains(id)).fold(0, |bits, id| bits | 1 << (id - 1));
            let by = |usage| axes.iter().find(|(u, _)| *u == usage).map_or(0, |(_, by)| *by as i8 as u8);
            [buttons, by(Usage::X), by(Usage::Y)].into()
        }
    }
}
