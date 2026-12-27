/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The serial ports, and those that a process shares.
 */

use std::fmt;
use std::fs::{self, DirBuilder, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

use serialport::SerialPortType;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UsbId(u16, u16);

impl UsbId {
    fn parse(text: &str) -> Option<Self> {
        let hex = |text| u16::from_str_radix(text, 16).ok();
        text.split_once(':').and_then(|(vendor, product)| Some(Self(hex(vendor)?, hex(product)?)))
    }
}

impl fmt::Display for UsbId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04x}:{:04x}", self.0, self.1)
    }
}

/// The port of a device, by what stays the same while it is gone.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Port {
    pub path: String,
    pub usb: Option<UsbId>,
    /// Empty if the device has none.
    pub serial: String,
}

impl Port {
    fn list() -> Vec<Self> {
        let ports = serialport::available_ports().unwrap_or_default().into_iter();
        ports.map(|port| match port.port_type {
            SerialPortType::UsbPort(usb) => Self {
                path: port.port_name,
                usb: Some(UsbId(usb.vid, usb.pid)),
                serial: usb.serial_number.unwrap_or_default(),
            },
            _ => Self { path: port.port_name, usb: None, serial: String::new() },
        }).collect()
    }

    pub fn at(path: &str) -> Self {
        let other = || Self { path: path.into(), usb: None, serial: String::new() };
        Self::list().into_iter().find(|port| port.path == path).unwrap_or_else(other)
    }

    /// Where it is now, which may be another path than before.
    pub fn find(&self) -> Option<String> {
        if self.usb.is_none() {
            return Path::new(&self.path).exists().then(|| self.path.clone());
        }
        let ports = Self::list();
        let same = |port: &&Self| port.usb == self.usb && port.serial == self.serial;
        let here = ports.iter().filter(same).find(|port| port.path == self.path);
        // On macOS, each has another name that waits for a carrier.
        let can_be = |port: &&Self| !self.serial.is_empty() && !port.path.starts_with("/dev/tty.");
        here.or_else(|| ports.iter().filter(same).find(can_be)).map(|port| port.path.clone())
    }

    /// Of the files of the process that shares it.
    fn file(&self, extension: &str) -> Result<PathBuf, String> {
        let mut hasher = DefaultHasher::new();
        if self.serial.is_empty() { &self.path } else { &self.serial }.hash(&mut hasher);
        Ok(directory()?.join(format!("{:016x}.{extension}", hasher.finish())))
    }

    pub fn socket(&self) -> Result<PathBuf, String> {
        self.file("sock")
    }

    /// Locked by the process that shares it, for as long as it runs. `None` if
    /// another does.
    pub fn lock(&self) -> Result<Option<File>, String> {
        let path = self.file("lock")?;
        let file = File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(file.try_lock().is_ok().then_some(file))
    }

    pub fn note(&self) -> Result<(), String> {
        let path = self.file("port")?;
        let usb = self.usb.map_or(String::new(), |usb| usb.to_string());
        let text = format!("{}\n{usb}\n{}\n", self.path, self.serial);
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn remove_note(&self) {
        if let Ok(path) = self.file("port") {
            let _ = fs::remove_file(path);
        }
    }

    /// Those that a process shares now, also if they are gone for a while.
    pub fn shared() -> Result<Vec<Self>, String> {
        let read = |path: PathBuf| {
            let text = fs::read_to_string(path).ok()?;
            let mut lines = text.lines();
            let (path, usb, serial) = (lines.next()?.into(), UsbId::parse(lines.next()?), lines.next()?.into());
            let port = Self { path, usb, serial };
            // Not locked by anybody if the process did not end properly.
            matches!(port.lock(), Ok(None)).then_some(port)
        };
        let dir = directory()?;
        let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let paths = entries.flatten().map(|entry| entry.path());
        Ok(paths.filter(|path| path.extension().is_some_and(|e| e == "port")).filter_map(read).collect())
    }
}

/// Only for the user, as whoever connects controls the devices. Short, as the
/// paths of sockets are limited.
fn directory() -> Result<PathBuf, String> {
    let user = unsafe { libc::getuid() };
    let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) => PathBuf::from(dir).join("devkit"),
        None => format!("/tmp/devkit-{user}").into(),
    };
    let error = |e: std::io::Error| format!("{}: {e}", dir.display());
    DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(error)?;
    let found = fs::symlink_metadata(&dir).map_err(error)?;
    if !found.is_dir() || found.uid() != user || found.mode() & 0o077 != 0 {
        return Err(format!("{} is not a directory that only the user can use", dir.display()));
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usb_ids_are_hexadecimal() {
        assert_eq!(UsbId::parse("303a:1001"), Some(UsbId(0x303a, 0x1001)));
        assert_eq!(UsbId(0x303a, 1).to_string(), "303a:0001");
        assert!(UsbId::parse("303a").is_none() && UsbId::parse("x:1").is_none());
    }

    #[test]
    fn files_are_those_of_the_device() {
        let port = |path: &str, serial: &str| Port { path: path.into(), usb: None, serial: serial.into() };
        let socket = |path, serial| port(path, serial).socket().unwrap();
        assert_eq!(socket("/dev/a", "1"), socket("/dev/b", "1"));
        assert_ne!(socket("/dev/a", "1"), socket("/dev/a", "2"));
        assert_ne!(socket("/dev/a", ""), socket("/dev/b", ""));
        // What sockets can have on macOS.
        assert!(socket("/dev/a", "").as_os_str().len() < 104);
    }

    #[test]
    fn a_shared_port_is_known_while_it_is_gone() {
        let usb = Some(UsbId(1, 2));
        let port = Port { path: format!("/dev/test-{}", std::process::id()), usb, serial: String::new() };
        port.note().unwrap();
        assert!(!Port::shared().unwrap().contains(&port));
        let lock = port.lock().unwrap().unwrap();
        assert!(port.lock().unwrap().is_none());
        assert!(Port::shared().unwrap().contains(&port));
        drop(lock);
        port.remove_note();
        fs::remove_file(port.file("lock").unwrap()).unwrap();
    }
}
