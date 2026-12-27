/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What a hub and its clients send through a Unix socket: a length of 4 bytes,
 * a kind and its content.
 */

use std::io::{self, Read, Write};

use crate::call::Call;

/// Of all that is here. A process that shares a port may be older than its
/// clients, as it goes on while the tools are updated.
const VERSION: u8 = 4;
const MAX: usize = 16 << 20;
/// Of the text and the data together.
pub(crate) const MAX_ANSWER: usize = MAX - 16;

/// What nobody else may do in the meantime.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lock {
    /// Commands and input.
    Script,
    /// As `Script`, and with `close`, the use of the port.
    Flash { close: bool },
}

/// From a client. `id`s are those of the answers.
#[derive(Clone, PartialEq, Debug)]
pub enum Request {
    /// Everything from now on, after what the program and its port are. The
    /// answer comes once nothing is missed any more.
    Subscribe { id: u32 },
    Input(Vec<u8>),
    Command { id: u32, call: Call },
    /// With `wait`, once nobody else has a lock, instead of an error.
    Lock { id: u32, lock: Lock, wait: bool },
    Unlock,
    /// Starts the program, if it waits for its clients.
    Start,
    Quit,
}

/// The text is for a person to read. The data is of the type that the schema of
/// the command has.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Answer {
    pub text: String,
    pub data: Vec<u8>,
}

impl From<String> for Answer {
    fn from(text: String) -> Self {
        Self { text, data: Vec::new() }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Event {
    /// The first one: what the hub is of, for a person to read.
    Hello(String),
    Packet { kind: u8, content: Vec<u8> },
    Raw(Vec<u8>),
    Damaged(u32),
    Port(Port),
    /// The program is over.
    Ended { status: u8, text: String },
    /// So many events before this were lost, as they were not read in time.
    Lost(u32),
    Answer { id: u32, result: Result<Answer, String> },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Port {
    Open,
    /// It is waited for.
    Gone,
    Flashing,
}

fn write(out: &mut impl Write, kind: u8, parts: &[&[u8]]) -> io::Result<()> {
    let len = 1 + parts.iter().map(|part| part.len()).sum::<usize>();
    let mut bytes = Vec::with_capacity(4 + len);
    bytes.extend((len as u32).to_le_bytes());
    bytes.push(kind);
    parts.iter().for_each(|part| bytes.extend(*part));
    out.write_all(&bytes)
}

fn read(from: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut len = [0; 4];
    from.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if !(1..=MAX).contains(&len) {
        return Err(damaged());
    }
    let mut content = vec![0; len];
    from.read_exact(&mut content)?;
    Ok((content.remove(0), content))
}

fn damaged() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "the other side speaks another version of the protocol")
}

fn number(content: &[u8]) -> io::Result<(u32, &[u8])> {
    let (number, rest) = content.split_first_chunk().ok_or_else(damaged)?;
    Ok((u32::from_le_bytes(*number), rest))
}

fn text(content: &[u8]) -> String {
    String::from_utf8_lossy(content).into_owned()
}

impl Request {
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Subscribe { id } => write(out, 0, &[&id.to_le_bytes()]),
            Self::Input(bytes) => write(out, 1, &[bytes]),
            Self::Command { id, call } => write(out, 2, &[&id.to_le_bytes(), &call.encode()]),
            Self::Lock { id, lock, wait } => {
                let lock = match lock {
                    Lock::Script => 0,
                    Lock::Flash { close: false } => 1,
                    Lock::Flash { close: true } => 2,
                };
                write(out, 3, &[&id.to_le_bytes(), &[lock, u8::from(*wait)]])
            }
            Self::Unlock => write(out, 4, &[]),
            Self::Start => write(out, 5, &[]),
            Self::Quit => write(out, 6, &[]),
        }
    }

    pub fn read(from: &mut impl Read) -> io::Result<Self> {
        let (kind, content) = read(from)?;
        Ok(match (kind, &content[..]) {
            (0, content) => Self::Subscribe { id: number(content)?.0 },
            (1, _) => Self::Input(content),
            (2, content) => {
                let (id, call) = number(content)?;
                Self::Command { id, call: Call::decode(call).ok_or_else(damaged)? }
            }
            (3, content) => {
                let (id, rest) = number(content)?;
                let &[lock @ 0..=2, wait] = rest else { return Err(damaged()) };
                let lock = if lock == 0 { Lock::Script } else { Lock::Flash { close: lock == 2 } };
                Self::Lock { id, lock, wait: wait != 0 }
            }
            (4, []) => Self::Unlock,
            (5, []) => Self::Start,
            (6, []) => Self::Quit,
            _ => return Err(damaged()),
        })
    }
}

impl Event {
    pub fn write(&self, out: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Hello(text) => write(out, 0, &[&[VERSION], text.as_bytes()]),
            Self::Packet { kind, content } => write(out, 1, &[&[*kind], content]),
            Self::Raw(bytes) => write(out, 2, &[bytes]),
            Self::Damaged(count) => write(out, 3, &[&count.to_le_bytes()]),
            Self::Port(port) => write(out, 4, &[&[*port as u8]]),
            Self::Ended { status, text } => write(out, 5, &[&[*status], text.as_bytes()]),
            Self::Lost(count) => write(out, 6, &[&count.to_le_bytes()]),
            Self::Answer { id, result: Ok(Answer { text, data }) } => {
                let len = text.len() as u32;
                write(out, 7, &[&id.to_le_bytes(), &len.to_le_bytes(), text.as_bytes(), data])
            }
            Self::Answer { id, result: Err(text) } => write(out, 8, &[&id.to_le_bytes(), text.as_bytes()]),
        }
    }

    pub fn read(from: &mut impl Read) -> io::Result<Self> {
        let (kind, content) = read(from)?;
        Ok(match (kind, &content[..]) {
            (0, [VERSION, content @ ..]) => Self::Hello(text(content)),
            (1, [kind, content @ ..]) => Self::Packet { kind: *kind, content: content.to_vec() },
            (2, _) => Self::Raw(content),
            (3, content) => Self::Damaged(number(content)?.0),
            (4, [0]) => Self::Port(Port::Open),
            (4, [1]) => Self::Port(Port::Gone),
            (4, [2]) => Self::Port(Port::Flashing),
            (5, [status, content @ ..]) => Self::Ended { status: *status, text: text(content) },
            (6, content) => Self::Lost(number(content)?.0),
            (7, content) => {
                let (id, rest) = number(content)?;
                let (len, rest) = number(rest)?;
                let (start, data) = rest.split_at_checked(len as usize).ok_or_else(damaged)?;
                Self::Answer { id, result: Ok(Answer { text: text(start), data: data.to_vec() }) }
            }
            (8, content) => number(content).map(|(id, error)| Self::Answer { id, result: Err(text(error)) })?,
            _ => return Err(damaged()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::call::Value;

    #[test]
    fn what_is_written_is_read() {
        let requests = [
            Request::Subscribe { id: 6 },
            Request::Input(vec![0, 1]),
            Request::Command { id: 7, call: Call::new("tap", vec![Value::Unsigned(1), Value::Unsigned(2)]) },
            Request::Lock { id: 8, lock: Lock::Script, wait: true },
            Request::Lock { id: 9, lock: Lock::Flash { close: false }, wait: false },
            Request::Lock { id: 9, lock: Lock::Flash { close: true }, wait: false },
            Request::Unlock,
            Request::Start,
            Request::Quit,
        ];
        let mut bytes = Vec::new();
        requests.iter().for_each(|request| request.write(&mut bytes).unwrap());
        let mut from = &bytes[..];
        requests.iter().for_each(|request| assert_eq!(Request::read(&mut from).unwrap(), *request));
        assert!(Request::read(&mut from).is_err());

        let events = [
            Event::Hello("x".into()),
            Event::Packet { kind: 2, content: vec![] },
            Event::Raw(vec![5]),
            Event::Damaged(3),
            Event::Port(Port::Open),
            Event::Port(Port::Gone),
            Event::Port(Port::Flashing),
            Event::Ended { status: 3, text: "over".into() },
            Event::Lost(4),
            Event::Answer { id: 1, result: Ok(Answer::default()) },
            Event::Answer { id: 1, result: Ok(Answer { text: "é".into(), data: vec![0, 1, 2] }) },
            Event::Answer { id: 1, result: Err("no".into()) },
        ];
        let mut bytes = Vec::new();
        events.iter().for_each(|event| event.write(&mut bytes).unwrap());
        let mut from = &bytes[..];
        events.iter().for_each(|event| assert_eq!(Event::read(&mut from).unwrap(), *event));
        // Of another version.
        assert!(Event::read(&mut &[3, 0, 0, 0, 0, VERSION - 1, b'x'][..]).is_err());
        assert!(Event::read(&mut &[1, 0, 0, 0, 99][..]).is_err());
        assert!(Event::read(&mut &[0xff; 9][..]).is_err());
        assert!(Event::read(&mut &[10, 0, 0, 0, 7, 1, 0, 0, 0, 2, 0, 0, 0, b'x'][..]).is_err());
    }
}
