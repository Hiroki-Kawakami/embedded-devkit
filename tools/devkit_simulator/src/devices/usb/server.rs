/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB/IP server. It does what the kernel of a real one has done before a
 * client asks for a device: resetting it, and reading its descriptors.
 */

use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::device::Port;
use super::usbip::{self, Command, Exported, Reply, Request, Submit};

/// Of the only device.
const BUS_ID: &str = "1-1";
/// For the program to answer a request, in real time.
const TIMEOUT: Duration = Duration::from_secs(5);

const GET_DESCRIPTOR: u8 = 0x06;
const SET_ADDRESS: u8 = 0x05;
const DESCRIPTOR_DEVICE: u8 = 1;
const DESCRIPTOR_CONFIG: u8 = 2;
const DEVICE_LEN: u16 = 18;
const CONFIG_LEN: u16 = 9;

type Current = Arc<Mutex<Option<Arc<Port>>>>;

pub fn listen(address: &str, current: Current) -> Result<SocketAddr, String> {
    let error = |e: std::io::Error| format!("{address}: {e}");
    let listener = TcpListener::bind(address).map_err(error)?;
    let bound = listener.local_addr().map_err(error)?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let current = current.clone();
            thread::spawn(move || {
                if let Err(error) = serve(stream, &current) {
                    eprintln!("simulator: USB/IP: {error}");
                }
            });
        }
    });
    Ok(bound)
}

/// The host of a port, until this is dropped.
struct Host {
    port: Arc<Port>,
    id: u32,
    device: Vec<u8>,
    config: Vec<u8>,
}

impl Host {
    /// `None` if there is no device, or if it has a host.
    fn attach(current: &Current) -> Result<Option<(Self, Receiver<Reply>)>, String> {
        let Some(port) = current.lock().unwrap().clone() else { return Ok(None) };
        let Some((id, replies)) = port.attach() else { return Ok(None) };
        let mut host = Self { port, id, device: Vec::new(), config: Vec::new() };
        host.device = host.descriptor(&replies, DESCRIPTOR_DEVICE, DEVICE_LEN)?;
        host.control(&replies, [0x00, SET_ADDRESS, 1, 0, 0, 0, 0, 0])?;
        let start = host.descriptor(&replies, DESCRIPTOR_CONFIG, CONFIG_LEN)?;
        host.config = host.descriptor(&replies, DESCRIPTOR_CONFIG, u16::from_le_bytes([start[2], start[3]]))?;
        Ok(Some((host, replies)))
    }

    fn descriptor(&self, replies: &Receiver<Reply>, kind: u8, len: u16) -> Result<Vec<u8>, String> {
        let [low, high] = len.to_le_bytes();
        let data = self.control(replies, [0x80, GET_DESCRIPTOR, 0, kind, 0, 0, low, high])?;
        if data.len() != usize::from(len) || len < CONFIG_LEN {
            return Err(format!("the descriptor {kind} of the device has {} bytes rather than {len}", data.len()));
        }
        Ok(data)
    }

    fn control(&self, replies: &Receiver<Reply>, setup: [u8; 8]) -> Result<Vec<u8>, String> {
        let submit = Submit {
            sequence: 0,
            endpoint: 0,
            is_in: setup[0] & 0x80 != 0,
            length: u16::from_le_bytes([setup[6], setup[7]]).into(),
            zero_packet: false,
            is_isochronous: false,
            setup,
            data: Vec::new(),
        };
        self.port.submit(self.id, submit);
        match replies.recv_timeout(TIMEOUT) {
            Ok(Reply::Submit { status: 0, data, .. }) => Ok(data),
            Ok(_) => Err(format!("the device refuses {setup:02x?}")),
            Err(_) => Err(format!("the device does not answer {setup:02x?}")),
        }
    }

    fn exported(&self) -> Exported<'_> {
        let high_speed = self.port.is_high_speed();
        Exported { bus_id: BUS_ID, high_speed, device: &self.device, config: &self.config }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.port.detach(self.id);
    }
}

fn serve(mut stream: TcpStream, current: &Current) -> Result<(), String> {
    let gone = |e: std::io::Error| e.to_string();
    stream.set_nodelay(true).map_err(gone)?;
    match usbip::read_request(&mut stream).map_err(gone)? {
        Request::List => {
            let host = Host::attach(current);
            let exported = host.as_ref().ok().and_then(|host| host.as_ref()).map(|(host, _)| host.exported());
            usbip::write_list(&mut stream, exported.as_ref()).map_err(gone)?;
            host.map(|_| ())
        }
        Request::Import(bus_id) => {
            let host = if bus_id == BUS_ID { Host::attach(current) } else { Ok(None) };
            let exported = host.as_ref().ok().and_then(|host| host.as_ref()).map(|(host, _)| host.exported());
            usbip::write_import(&mut stream, exported.as_ref()).map_err(gone)?;
            let Some((host, replies)) = host? else { return Ok(()) };
            relay(stream, host, replies).map_err(gone)
        }
    }
}

/// Until the client or the device is gone.
fn relay(mut stream: TcpStream, host: Host, replies: Receiver<Reply>) -> std::io::Result<()> {
    let mut output = stream.try_clone()?;
    thread::spawn(move || {
        for reply in replies {
            if usbip::write_reply(&mut output, &reply).is_err() {
                break;
            }
        }
        let _ = output.shutdown(Shutdown::Both);
    });
    while let Some(command) = usbip::read_command(&mut stream)? {
        match command {
            Command::Submit(submit) => host.port.submit(host.id, submit),
            Command::Unlink { sequence, target } => host.port.unlink(host.id, sequence, target),
        }
    }
    Ok(())
}
