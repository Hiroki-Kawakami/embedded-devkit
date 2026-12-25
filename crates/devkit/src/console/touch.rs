/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands that touch the first touch panel, in the coordinates of its chip.
 */

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::command::{Answer, when_set_up};
use crate::device::touch::{Contact, Touch, on_display};
use crate::executor::sleep;
use crate::sync::{Mutex, Signal};
use crate::time::Duration;

const TAP: Duration = Duration::from_millis(80);

static FINGERS: Mutex<Vec<Contact>> = Mutex::new(Vec::new());

/// `None` if it is another command.
pub(super) async fn execute(name: &str, args: &[&str]) -> Option<Answer> {
    if !["tap", "down", "move", "up"].contains(&name) {
        return None;
    }
    let numbers = args.iter().map(|arg| arg.parse::<u16>().map_err(|_| format!("`{arg}` is not a coordinate or an ID")));
    let numbers = match numbers.collect::<Result<Vec<_>, _>>() {
        Ok(numbers) => numbers,
        Err(error) => return Some(Err(error)),
    };
    let finger = |id: Option<&u16>| {
        let id = id.copied().unwrap_or(0);
        u8::try_from(id).map_err(|_| format!("there is no finger {id}"))
    };
    let result = match (name, &numbers[..]) {
        ("up", [] | [_]) => match finger(numbers.first()) {
            Ok(id) => up(id).await,
            Err(error) => Err(error),
        },
        ("tap" | "down" | "move", &[x, y] | &[x, y, _]) => match finger(numbers.get(2)) {
            Ok(id) if name == "tap" => tap(Contact { x, y, id }).await,
            Ok(id) => down(Contact { x, y, id }).await,
            Err(error) => Err(error),
        },
        _ => Err(format!("{name} does not take {} numbers", numbers.len())),
    };
    Some(result.map(|()| String::new()))
}

async fn tap(finger: Contact) -> Result<(), String> {
    down(finger).await?;
    sleep(TAP).await;
    up(finger.id).await
}

async fn panel() -> Result<Touch, String> {
    static ADDED: Signal<()> = Signal::new();
    let _watch = Touch::watch(|_| ADDED.signal(()));
    when_set_up(&ADDED, || Touch::find(on_display()).next()).await.ok_or_else(|| "there is no touch panel".into())
}

async fn down(finger: Contact) -> Result<(), String> {
    let panel = panel().await?;
    let info = panel.info();
    if finger.x >= info.size.width || finger.y >= info.size.height {
        let (width, height) = (info.size.width, info.size.height);
        return Err(format!("{},{} is not on the touch panel of {width}x{height}", finger.x, finger.y));
    }
    let mut fingers = FINGERS.lock();
    match fingers.iter().position(|f| f.id == finger.id) {
        Some(at) => fingers[at] = finger,
        None if fingers.len() == usize::from(info.max_contacts) => {
            return Err(format!("the touch panel takes {} fingers", info.max_contacts));
        }
        None => fingers.push(finger),
    }
    panel.pretend(&fingers);
    Ok(())
}

async fn up(id: u8) -> Result<(), String> {
    let panel = panel().await?;
    let mut fingers = FINGERS.lock();
    let at = fingers.iter().position(|f| f.id == id).ok_or_else(|| format!("finger {id} does not touch"))?;
    fingers.remove(at);
    panel.pretend(&fingers);
    Ok(())
}
