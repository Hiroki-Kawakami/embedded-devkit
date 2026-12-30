/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A connection to a USB/IP server, which gives a device of its.
 */

use std::io;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use super::usbip::{self, Imported};

/// That of USB/IP.
const PORT: u16 = 3240;
const BUS_ID: &str = "1-1";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
/// The server may have to ask the device first.
const IMPORT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Target {
    address: String,
    bus_id: String,
}

impl Target {
    /// The port of `address` and the bus id have defaults.
    pub fn new(address: &str, bus_id: Option<&str>) -> Self {
        let has_port = address.rsplit_once(':').is_some_and(|(_, port)| port.parse::<u16>().is_ok());
        let address = if has_port { address.into() } else { format!("{address}:{PORT}") };
        Self { address, bus_id: bus_id.unwrap_or(BUS_ID).into() }
    }

    fn error(&self, error: impl std::fmt::Display) -> String {
        format!("{}: {error}", self.address)
    }

    fn connect(&self) -> io::Result<TcpStream> {
        let mut result = Err(io::Error::new(io::ErrorKind::NotFound, "there is no such host"));
        for address in self.address.to_socket_addrs()? {
            result = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT);
            if result.is_ok() {
                break;
            }
        }
        result
    }

    /// `Ok(None)` if the server does not have the device, or not for us.
    pub fn import(&self) -> Result<Option<Connection>, String> {
        let error = |e: io::Error| self.error(e);
        let mut stream = self.connect().map_err(error)?;
        stream.set_nodelay(true).map_err(error)?;
        stream.set_read_timeout(Some(IMPORT_TIMEOUT)).map_err(error)?;
        let device = usbip::import(&mut stream, &self.bus_id).map_err(error)?;
        stream.set_read_timeout(None).map_err(error)?;
        let Some(device) = device else { return Ok(None) };
        let mut output = stream.try_clone().map_err(error)?;
        let (commands, receiver) = channel::<Vec<u8>>();
        thread::spawn(move || {
            for command in receiver {
                if io::Write::write_all(&mut output, &command).is_err() {
                    break;
                }
            }
            let _ = output.shutdown(Shutdown::Both);
        });
        Ok(Some(Connection { device, commands, replies: stream }))
    }

    pub fn refused(&self) -> String {
        self.error(format!("the device {} cannot be used", self.bus_id))
    }
}

/// The device is let go of once `commands` is dropped, and `replies` ends then.
pub struct Connection {
    pub device: Imported,
    pub commands: Sender<Vec<u8>>,
    pub replies: TcpStream,
}
