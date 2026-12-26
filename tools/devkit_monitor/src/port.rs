/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The serial ports, and the processes that share them.
 */

use std::fs::{self, DirBuilder, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use devkit_console::client::Client;
use serialport::SerialPortType;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECT_INTERVAL: Duration = Duration::from_millis(20);
const FIND_INTERVAL: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UsbId(pub u16, pub u16);

impl std::str::FromStr for UsbId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let hex = |text| u16::from_str_radix(text, 16).ok();
        text.split_once(':')
            .and_then(|(vendor, product)| Some(Self(hex(vendor)?, hex(product)?)))
            .ok_or_else(|| format!("`{text}` is not VID:PID"))
    }
}

/// The port of a device, by what stays the same while it is gone.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Port {
    pub path: String,
    pub usb: Option<UsbId>,
    /// Empty if the device has none.
    serial: String,
}

impl Port {
    pub fn list() -> Vec<Self> {
        let ports = serialport::available_ports().unwrap_or_default().into_iter();
        // On macOS, each has another name that waits for a carrier.
        ports.filter(|port| !port.port_name.starts_with("/dev/tty.")).map(|port| match port.port_type {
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
        let moved = || ports.iter().filter(same).find(|_| !self.serial.is_empty());
        here.or_else(moved).map(|port| port.path.clone())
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
        let usb = self.usb.map_or(String::new(), |UsbId(vendor, product)| format!("{vendor:04x}:{product:04x}"));
        let text = format!("{}\n{usb}\n{}\n", self.path, self.serial);
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn remove_note(&self) {
        if let Ok(path) = self.file("port") {
            let _ = fs::remove_file(path);
        }
    }

    /// Those that a process shares now, also if they are gone for a while.
    fn shared() -> Result<Vec<Self>, String> {
        let read = |path: PathBuf| {
            let text = fs::read_to_string(path).ok()?;
            let mut lines = text.lines();
            let (path, usb, serial) = (lines.next()?.into(), lines.next()?.parse().ok(), lines.next()?.into());
            let port = Self { path, usb, serial };
            // Not locked by anybody if the process did not end properly.
            matches!(port.lock(), Ok(None)).then_some(port)
        };
        let dir = directory()?;
        let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let paths = entries.flatten().map(|entry| entry.path());
        Ok(paths.filter(|path| path.extension().is_some_and(|e| e == "port")).filter_map(read).collect())
    }

    /// Those that `wanted` is about, connected or shared.
    pub fn wanted(wanted: &Wanted) -> Result<Vec<Self>, String> {
        let mut ports = Self::list();
        for port in Self::shared()? {
            if !ports.iter().any(|p| p.path == port.path || p.serial == port.serial && !p.serial.is_empty()) {
                ports.push(port);
            }
        }
        ports.retain(|port| wanted.matches(port));
        if ports.is_empty()
            && let Some(path) = wanted.name.as_ref().filter(|path| Path::new(path).exists())
        {
            ports.push(Self::at(path));
        }
        Ok(ports)
    }

    /// The only one that `wanted` is about, or `None` if there is none.
    pub fn choose(wanted: &Wanted) -> Result<Option<Self>, String> {
        let mut ports = Self::wanted(wanted)?;
        if ports.len() > 1 {
            let names = ports.iter().map(|port| match port.serial.as_str() {
                "" => format!("\n  {}", port.path),
                serial => format!("\n  {} (serial number {serial})", port.path),
            });
            return Err(format!("there are several serial ports; choose one with --port:{}", names.collect::<String>()));
        }
        Ok(ports.pop())
    }

    /// As `choose`, but waits for it.
    pub fn wait_for(wanted: &Wanted, timeout: Option<Duration>) -> Result<Self, String> {
        let start = Instant::now();
        loop {
            if let Some(port) = Self::choose(wanted)? {
                return Ok(port);
            }
            if timeout.is_some_and(|timeout| start.elapsed() >= timeout) {
                return Err(match &wanted.name {
                    Some(name) => format!("there is no serial port {name}"),
                    None => "there is no serial port of the board".into(),
                });
            }
            thread::sleep(FIND_INTERVAL);
        }
    }

    /// Connects to the process that shares it, which this starts if there is
    /// none; with `is_idle`, as one that does not open the port yet.
    pub fn connect(&self, is_idle: bool) -> Result<Client, String> {
        let socket = self.socket()?;
        let start = Instant::now();
        loop {
            if let Ok(client) = Client::connect(&socket) {
                return Ok(client);
            }
            if start.elapsed() > CONNECT_TIMEOUT {
                return Err(format!("{}: the process that shares it does not answer", self.path));
            }
            if !self.start_sharing(is_idle)? {
                thread::sleep(CONNECT_INTERVAL);
            }
        }
    }

    /// False if another process does it, or just ends.
    fn start_sharing(&self, is_idle: bool) -> Result<bool, String> {
        let error = |e: std::io::Error| format!("cannot share {}: {e}", self.path);
        let mut child = Command::new(std::env::current_exe().map_err(error)?)
            .args(["serve", "--port", &self.path])
            .args(is_idle.then_some("--idle"))
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            // Not to end with what the terminal ends.
            .process_group(0)
            .spawn()
            .map_err(error)?;
        let mut line = String::new();
        BufReader::new(child.stdout.take().unwrap()).read_line(&mut line).map_err(error)?;
        match line.trim_end() {
            READY => Ok(true),
            BUSY => {
                let _ = child.wait();
                Ok(false)
            }
            "" => Err(format!("cannot share {}", self.path)),
            text => Err(text.into()),
        }
    }
}

/// What a process that is to share a port says first, or else an error.
pub const READY: &str = "ready";
pub const BUSY: &str = "busy";

/// Which port is meant: the one with the name, its path or the serial number of
/// its device, or one with one of the IDs, or any USB device if there are none.
#[derive(Default)]
pub struct Wanted {
    pub name: Option<String>,
    pub usb: Vec<UsbId>,
}

impl Wanted {
    fn matches(&self, port: &Port) -> bool {
        match (&self.name, port.usb) {
            (Some(name), _) => port.path == *name || !name.is_empty() && port.serial == *name,
            (None, Some(usb)) => self.usb.is_empty() || self.usb.contains(&usb),
            (None, None) => false,
        }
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
        assert_eq!("303a:1001".parse(), Ok(UsbId(0x303a, 0x1001)));
        assert!("303a".parse::<UsbId>().is_err() && "x:1".parse::<UsbId>().is_err());
    }

    #[test]
    fn names_are_paths_or_serial_numbers() {
        let port = |usb, serial: &str| Port { path: "/dev/a".into(), usb, serial: serial.into() };
        let named = |name: &str| Wanted { name: Some(name.into()), usb: Vec::new() };
        assert!(named("/dev/a").matches(&port(None, "")) && named("123").matches(&port(None, "123")));
        assert!(!named("12").matches(&port(None, "123")) && !named("").matches(&port(None, "")));
        let id = UsbId(0x303a, 0x1001);
        let of = |usb| Wanted { name: None, usb };
        assert!(of(vec![UsbId(1, 2), id]).matches(&port(Some(id), "")) && of(vec![]).matches(&port(Some(id), "")));
        assert!(!of(vec![UsbId(1, 2)]).matches(&port(Some(id), "")) && !of(vec![]).matches(&port(None, "")));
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
    fn a_shared_port_is_found_while_it_is_gone() {
        let port = Port { path: format!("/dev/test-{}", std::process::id()), usb: None, serial: String::new() };
        let wanted = Wanted { name: Some(port.path.clone()), usb: Vec::new() };
        port.note().unwrap();
        assert_eq!(Port::choose(&wanted), Ok(None));
        let lock = port.lock().unwrap().unwrap();
        assert!(port.lock().unwrap().is_none());
        assert_eq!(Port::choose(&wanted), Ok(Some(port.clone())));
        drop(lock);
        port.remove_note();
        fs::remove_file(port.file("lock").unwrap()).unwrap();
    }
}
