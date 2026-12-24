/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Operating the machine from another process, through a Unix socket: commands
 * are lines, each answered by one. See docs/simulator.md.
 */

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::devices::{Exit, Finger};
use crate::machine::Panel;
use crate::png;

/// Listens until it is dropped, across resets of the machine.
pub struct Remote {
    path: PathBuf,
    panel: Arc<Mutex<Option<Panel>>>,
}

impl Remote {
    /// Takes the place of a socket that nobody listens to any more.
    pub fn listen(path: &Path) -> Result<Self, String> {
        let error = |e: std::io::Error| format!("{}: {e}", path.display());
        if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket()) {
            if UnixStream::connect(path).is_ok() {
                return Err(format!("{}: another simulator listens there", path.display()));
            }
            fs::remove_file(path).map_err(error)?;
        }
        let listener = UnixListener::bind(path).map_err(error)?;
        let panel = Arc::new(Mutex::new(None));
        let remote = Self { path: path.into(), panel: panel.clone() };
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let panel = panel.clone();
                thread::spawn(move || serve(&stream, &panel));
            }
        });
        Ok(remote)
    }

    /// Commands are for the machine of `panel` from now on.
    pub fn attach(&self, panel: Panel) {
        *self.panel.lock().unwrap() = Some(panel);
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Until the other side closes the connection.
fn serve(mut stream: &UnixStream, panel: &Mutex<Option<Panel>>) {
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let panel = panel.lock().unwrap().clone();
        let result = panel.ok_or_else(|| "no program runs yet".into()).and_then(|panel| execute(&line, &panel));
        let answer = match result {
            Ok(answer) if answer.is_empty() => "ok\n".into(),
            Ok(answer) => format!("ok {answer}\n"),
            Err(error) => format!("error: {error}\n"),
        };
        if stream.write_all(answer.as_bytes()).is_err() {
            return;
        }
    }
}

fn execute(line: &str, panel: &Panel) -> Result<String, String> {
    let (command, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
    match (command, rest) {
        ("touch", _) => panel.touch.set(&fingers(rest)?)?,
        ("release", "") => panel.touch.set(&[])?,
        ("screenshot", path) if !path.is_empty() => {
            let screen = panel.display.screen().ok_or("the screen is off")?;
            let file = png::encode(screen.width, screen.height, &screen.pixels);
            fs::write(path, file).map_err(|e| format!("{path}: {e}"))?;
            return Ok(format!("{}x{}, brightness {}", screen.width, screen.height, screen.brightness));
        }
        ("reset", "") => panel.control.end(Exit::Reset),
        ("quit", "") => panel.control.end(Exit::Status(0)),
        _ => return Err(format!("`{line}` is none of: touch X Y [X Y]..., release, screenshot PATH, reset, quit")),
    }
    Ok(String::new())
}

fn fingers(text: &str) -> Result<Vec<Finger>, String> {
    let numbers: Result<Vec<u32>, _> = text.split_whitespace().map(str::parse).collect();
    let numbers = numbers.map_err(|_| format!("`{text}` is not made of positions"))?;
    if numbers.is_empty() || !numbers.len().is_multiple_of(2) {
        return Err("expected X and Y of each finger".into());
    }
    Ok(numbers.as_chunks().0.iter().enumerate().map(|(id, &[x, y])| Finger { id: id as u8, x, y }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingers_are_pairs_of_numbers() {
        let expected = [Finger { id: 0, x: 1, y: 2 }, Finger { id: 1, x: 30, y: 40 }];
        assert_eq!(fingers("1 2  30 40").unwrap(), expected);
        assert!(fingers("").is_err() && fingers("1 2 3").is_err() && fingers("1 -2").is_err());
    }
}
