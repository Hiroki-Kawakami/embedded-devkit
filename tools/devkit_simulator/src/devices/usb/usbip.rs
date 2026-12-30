/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The messages of USB/IP, which are big-endian:
 * https://docs.kernel.org/usb/usbip_protocol.html
 */

use std::io::{self, Read, Write};

const VERSION: u16 = 0x0111;
const REQUEST_LIST: u16 = 0x8005;
const REPLY_LIST: u16 = 0x0005;
const REQUEST_IMPORT: u16 = 0x8003;
const REPLY_IMPORT: u16 = 0x0003;

const SUBMIT: u32 = 1;
const UNLINK: u32 = 2;
const RET_SUBMIT: u32 = 3;
const RET_UNLINK: u32 = 4;

const DIRECTION_IN: u32 = 1;
const ZERO_PACKET: u32 = 0x40;
const NOT_ISOCHRONOUS: u32 = u32::MAX;
const ISOCHRONOUS_PACKET: usize = 16;

const HEADER: usize = 48;
const PATH: usize = 256;
const BUS_ID: usize = 32;
/// What there is about a device, from its path on.
const RECORD: usize = 312;

/// Before there is a buffer of a size that may be wrong.
const MAX_LENGTH: usize = 16 << 20;

pub const SPEED_LOW: u32 = 1;
pub const SPEED_FULL: u32 = 2;
pub const SPEED_HIGH: u32 = 3;

/// Of Linux, negative in `Reply::Submit`.
pub const ENOENT: i32 = 2;
pub const ENODEV: i32 = 19;
pub const EPIPE: i32 = 32;
pub const EPROTO: i32 = 71;
pub const EOVERFLOW: i32 = 75;
pub const ECONNRESET: i32 = 104;
pub const ESHUTDOWN: i32 = 108;

/// What the client asks for at the start of a connection.
pub enum Request {
    List,
    Import(String),
}

/// A device that can be imported, as its descriptors tell.
pub struct Exported<'a> {
    pub bus_id: &'a str,
    pub high_speed: bool,
    pub device: &'a [u8],
    pub config: &'a [u8],
}

pub struct Submit {
    pub sequence: u32,
    pub endpoint: u8,
    pub is_in: bool,
    pub length: usize,
    pub zero_packet: bool,
    pub is_isochronous: bool,
    pub setup: [u8; 8],
    /// Only to the device.
    pub data: Vec<u8>,
}

pub enum Command {
    Submit(Submit),
    Unlink { sequence: u32, target: u32 },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    /// `length` is how much was moved, and `data` what of it goes to the host.
    Submit { sequence: u32, status: i32, length: usize, data: Vec<u8> },
    Unlink { sequence: u32, status: i32 },
}

pub fn invalid(what: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn half(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes(bytes[at..at + 2].try_into().unwrap())
}

pub fn read_request(stream: &mut impl Read) -> io::Result<Request> {
    let mut header = [0; 8];
    stream.read_exact(&mut header)?;
    match half(&header, 2) {
        REQUEST_LIST => Ok(Request::List),
        REQUEST_IMPORT => {
            let mut name = [0; BUS_ID];
            stream.read_exact(&mut name)?;
            let len = name.iter().position(|&byte| byte == 0).unwrap_or(BUS_ID);
            Ok(Request::Import(String::from_utf8_lossy(&name[..len]).into_owned()))
        }
        code => Err(invalid(format!("there is no request {code:#06x}"))),
    }
}

fn header(code: u16, is_ok: bool) -> Vec<u8> {
    [&VERSION.to_be_bytes()[..], &code.to_be_bytes(), &u32::from(!is_ok).to_be_bytes()].concat()
}

fn padded(text: &str, len: usize) -> Vec<u8> {
    let mut bytes = text.as_bytes().to_vec();
    bytes.resize(len, 0);
    bytes
}

fn record(exported: &Exported) -> Vec<u8> {
    let Exported { bus_id, high_speed, device, config } = exported;
    let mut out = padded(&format!("/sys/devices/simulator/usb1/{bus_id}"), PATH);
    out.extend(padded(bus_id, BUS_ID));
    for value in [1, 2, if *high_speed { SPEED_HIGH } else { SPEED_FULL }] {
        out.extend(value.to_be_bytes());
    }
    for at in [8, 10, 12] {
        out.extend([device[at + 1], device[at]]);
    }
    // Class, subclass and protocol, no configuration yet, and how many
    // configurations and interfaces there are.
    out.extend([device[4], device[5], device[6], 0, device[17], config[4]]);
    out
}

/// The class, subclass and protocol of each interface.
fn interfaces(config: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = config;
    while let [len, kind, ..] = *rest
        && len >= 2
        && let Some((descriptor, next)) = rest.split_at_checked(len.into())
    {
        if let (4, [_, _, _, 0, _, class, subclass, protocol, ..]) = (kind, descriptor) {
            out.extend([*class, *subclass, *protocol, 0]);
        }
        rest = next;
    }
    out
}

pub fn write_list(stream: &mut impl Write, exported: Option<&Exported>) -> io::Result<()> {
    let mut out = header(REPLY_LIST, true);
    out.extend(u32::from(exported.is_some()).to_be_bytes());
    if let Some(exported) = exported {
        out.extend(record(exported));
        out.extend(interfaces(exported.config));
    }
    stream.write_all(&out)
}

/// Without a device, it cannot be imported.
pub fn write_import(stream: &mut impl Write, exported: Option<&Exported>) -> io::Result<()> {
    let mut out = header(REPLY_IMPORT, exported.is_some());
    if let Some(exported) = exported {
        out.extend(record(exported));
    }
    stream.write_all(&out)
}

/// `None` once the other side is gone.
fn read_header(stream: &mut impl Read) -> io::Result<Option<[u8; HEADER]>> {
    let mut header = [0; HEADER];
    match stream.read_exact(&mut header) {
        Ok(()) => Ok(Some(header)),
        Err(error) if matches!(error.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset) => Ok(None),
        Err(error) => Err(error),
    }
}

/// `None` once the client is gone.
pub fn read_command(stream: &mut impl Read) -> io::Result<Option<Command>> {
    let Some(header) = read_header(stream)? else { return Ok(None) };
    let sequence = word(&header, 4);
    match word(&header, 0) {
        SUBMIT => {
            let is_in = word(&header, 12) == DIRECTION_IN;
            let endpoint = word(&header, 16);
            let length = word(&header, 24) as usize;
            let packets = match word(&header, 32) {
                NOT_ISOCHRONOUS => 0,
                packets => packets as usize,
            };
            if endpoint > 15 || length > MAX_LENGTH || packets > MAX_LENGTH / ISOCHRONOUS_PACKET {
                return Err(invalid(format!("a transfer of {length} bytes on the endpoint {endpoint}")));
            }
            let mut data = vec![0; if is_in { 0 } else { length }];
            stream.read_exact(&mut data)?;
            stream.read_exact(&mut vec![0; packets * ISOCHRONOUS_PACKET])?;
            Ok(Some(Command::Submit(Submit {
                sequence,
                endpoint: endpoint as u8,
                is_in,
                length,
                zero_packet: word(&header, 20) & ZERO_PACKET != 0,
                is_isochronous: packets != 0,
                setup: header[40..48].try_into().unwrap(),
                data,
            })))
        }
        UNLINK => Ok(Some(Command::Unlink { sequence, target: word(&header, 20) })),
        command => Err(invalid(format!("there is no command {command}"))),
    }
}

pub fn write_reply(stream: &mut impl Write, reply: &Reply) -> io::Result<()> {
    let (command, sequence, status, length, data) = match reply {
        Reply::Submit { sequence, status, length, data } => (RET_SUBMIT, sequence, status, *length, &data[..]),
        Reply::Unlink { sequence, status } => (RET_UNLINK, sequence, status, 0, &[][..]),
    };
    let mut out = Vec::with_capacity(HEADER + data.len());
    for value in [command, *sequence, 0, 0, 0, *status as u32, length as u32] {
        out.extend(value.to_be_bytes());
    }
    out.resize(HEADER, 0);
    out.extend(data);
    stream.write_all(&out)
}

/// A device that was imported, as the server tells.
pub struct Imported {
    /// What commands are for.
    pub id: u32,
    pub speed: u32,
}

/// The import of a device by a client. `None` if the server refuses it.
pub fn import(stream: &mut (impl Read + Write), bus_id: &str) -> io::Result<Option<Imported>> {
    if bus_id.len() >= BUS_ID {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("there is no bus id `{bus_id}`")));
    }
    let mut out = header(REQUEST_IMPORT, true);
    out.extend(padded(bus_id, BUS_ID));
    stream.write_all(&out)?;
    let mut reply = [0; 8];
    stream.read_exact(&mut reply)?;
    if (half(&reply, 0), half(&reply, 2)) != (VERSION, REPLY_IMPORT) {
        return Err(invalid(format!("not a server of USB/IP: {reply:02x?}")));
    }
    if word(&reply, 4) != 0 {
        return Ok(None);
    }
    let mut record = [0; RECORD];
    stream.read_exact(&mut record)?;
    let [bus, device, speed] = [0, 4, 8].map(|at| word(&record, PATH + BUS_ID + at));
    Ok(Some(Imported { id: bus << 16 | device, speed }))
}

fn command(words: [u32; 9], setup: [u8; 8]) -> Vec<u8> {
    [&words.map(u32::to_be_bytes).concat()[..], &[0; 4], &setup].concat()
}

pub fn submit(id: u32, submit: &Submit) -> Vec<u8> {
    let &Submit { sequence, endpoint, is_in, length, zero_packet, setup, ref data, .. } = submit;
    let direction = if is_in { DIRECTION_IN } else { 0 };
    let flags = if zero_packet { ZERO_PACKET } else { 0 };
    let start_frame = 0;
    let words = [SUBMIT, sequence, id, direction, endpoint.into(), flags, length as u32, start_frame, NOT_ISOCHRONOUS];
    let mut out = command(words, setup);
    out.extend(data);
    out
}

pub fn unlink(id: u32, sequence: u32, target: u32) -> Vec<u8> {
    command([UNLINK, sequence, id, 0, 0, target, 0, 0, 0], [0; 8])
}

pub struct ReplyHeader {
    pub is_unlink: bool,
    pub sequence: u32,
    pub status: i32,
    /// The data follows if the transfer was to the host.
    pub length: usize,
}

/// `None` once the server is gone.
pub fn read_reply_header(stream: &mut impl Read) -> io::Result<Option<ReplyHeader>> {
    let Some(header) = read_header(stream)? else { return Ok(None) };
    let is_unlink = match word(&header, 0) {
        RET_SUBMIT => false,
        RET_UNLINK => true,
        command => return Err(invalid(format!("there is no answer {command}"))),
    };
    let length = if is_unlink { 0 } else { word(&header, 24) as usize };
    if length > MAX_LENGTH {
        return Err(invalid(format!("a transfer of {length} bytes")));
    }
    Ok(Some(ReplyHeader { is_unlink, sequence: word(&header, 4), status: word(&header, 20) as i32, length }))
}

pub fn read_data(stream: &mut impl Read, length: usize) -> io::Result<Vec<u8>> {
    let mut data = vec![0; length];
    stream.read_exact(&mut data)?;
    Ok(data)
}
