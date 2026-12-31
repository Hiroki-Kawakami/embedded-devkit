/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands that touch the first touch panel, in the coordinates of its chip.
 */

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use devkit::console;
use devkit::device::input::{Change, Contact, Input, Surface, on_display};
use devkit::executor::{sleep, timeout};
use devkit::sync::{Mutex, Signal};
use devkit::time::{Duration, Instant};

use crate::PATIENCE;

const TAP: Duration = Duration::from_millis(80);

static FINGERS: Mutex<Vec<Contact>> = Mutex::new(Vec::new());

/// Touches the panel for a moment.
#[console::command]
pub async fn tap(x: u16, y: u16, id: Option<u8>) -> Result<String, String> {
    down(x, y, id).await?;
    sleep(TAP).await;
    up(id).await
}

/// A finger touches the panel here. ID tells it from others.
#[console::command]
pub async fn down(x: u16, y: u16, id: Option<u8>) -> Result<String, String> {
    let finger = Contact { x, y, id: id.unwrap_or(0) };
    let (panel, surface) = panel().await?;
    let (width, height) = (surface.size.width, surface.size.height);
    if x >= width || y >= height {
        return Err(format!("{x},{y} is not on the touch panel of {width}x{height}"));
    }
    let mut fingers = FINGERS.lock();
    match fingers.iter().position(|f| f.id == finger.id) {
        Some(at) => fingers[at] = finger,
        None if fingers.len() == usize::from(surface.max_contacts) => {
            return Err(format!("the touch panel takes {} fingers", surface.max_contacts));
        }
        None => fingers.push(finger),
    }
    panel.pretend(Change::Contacts(&fingers));
    Ok(String::new())
}

/// The finger is here now.
#[console::command]
pub async fn r#move(x: u16, y: u16, id: Option<u8>) -> Result<String, String> {
    down(x, y, id).await
}

/// The finger does not touch the panel any more.
#[console::command]
pub async fn up(id: Option<u8>) -> Result<String, String> {
    let id = id.unwrap_or(0);
    let (panel, _) = panel().await?;
    let mut fingers = FINGERS.lock();
    let at = fingers.iter().position(|f| f.id == id).ok_or_else(|| format!("finger {id} does not touch"))?;
    fingers.remove(at);
    panel.pretend(Change::Contacts(&fingers));
    Ok(String::new())
}

async fn panel() -> Result<(Input, Surface), String> {
    static ADDED: Signal<()> = Signal::new();
    let _watch = Input::watch(|_, _| ADDED.signal(()));
    loop {
        let left = PATIENCE.saturating_sub(Instant::now().since_boot());
        if let Some(panel) = Input::find(on_display()).next()
            && let Some(surface) = panel.info().surface
        {
            return Ok((panel, surface));
        }
        if left.is_zero() {
            return Err("there is no touch panel".into());
        }
        // Looks once more after the time is up.
        let _ = timeout(left, ADDED.wait_async()).await;
    }
}

#[cfg(test)]
mod tests;
