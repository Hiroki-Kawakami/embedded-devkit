/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Uses the USB controller from both sides: as a USB/IP client, and as a program
 * by its registers. With $DEVKIT_USB_ECHO, the `app.sim` of examples/usb, also
 * that program as a whole.
 */

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use devkit_simulator::bus::{Device, Line};
use devkit_simulator::devices::usb::device_protocol::*;
use devkit_simulator::devices::{Files, UsbDevice};
use devkit_simulator::memory::Memory;
use devkit_simulator::part::{Board, Part};
use devkit_simulator::session::Session;

const EPIPE: i32 = -32;
const EPROTO: i32 = -71;
const EOVERFLOW: i32 = -75;
const ECONNRESET: i32 = -104;
const ZERO_PACKET: u32 = 0x40;
const TIMEOUT: Duration = Duration::from_secs(10);

struct Client {
    stream: TcpStream,
    sequence: u32,
}

#[derive(Debug, PartialEq, Eq)]
struct Done {
    command: u32,
    sequence: u32,
    status: i32,
    length: usize,
    data: Vec<u8>,
}

impl Client {
    fn connect(address: SocketAddr) -> Self {
        let stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        Self { stream, sequence: 0 }
    }

    fn receive(&mut self, len: usize) -> Vec<u8> {
        let mut bytes = vec![0; len];
        self.stream.read_exact(&mut bytes).unwrap();
        bytes
    }

    /// What `usbip list` gets: how many devices there are, and the interfaces of
    /// the one there is.
    fn list(address: SocketAddr) -> (u32, Vec<[u8; 3]>) {
        let mut client = Self::connect(address);
        client.stream.write_all(&[1, 0x11, 0x80, 5, 0, 0, 0, 0]).unwrap();
        assert_eq!(client.receive(8), [1, 0x11, 0, 5, 0, 0, 0, 0]);
        let count = u32::from_be_bytes(client.receive(4).try_into().unwrap());
        let mut interfaces = Vec::new();
        for _ in 0..count {
            let record = client.receive(312);
            for _ in 0..record[311] {
                interfaces.push(client.receive(4)[..3].try_into().unwrap());
            }
        }
        (count, interfaces)
    }

    /// With what the server tells of the device from its speed on.
    fn import(address: SocketAddr, name: &str) -> Option<(Self, Vec<u8>)> {
        let mut client = Self::connect(address);
        let mut request = vec![1, 0x11, 0x80, 3, 0, 0, 0, 0];
        request.extend(name.as_bytes());
        request.resize(40, 0);
        client.stream.write_all(&request).unwrap();
        let reply = client.receive(8);
        assert_eq!(reply[..4], [1, 0x11, 0, 3]);
        if reply[7] != 0 {
            return None;
        }
        let record = client.receive(312);
        assert_eq!(record[256..260], *b"1-1\0");
        Some((client, record[296..].to_vec()))
    }

    fn command(&mut self, words: [u32; 9], setup: [u8; 8], data: &[u8]) -> u32 {
        self.sequence += 1;
        let [command, rest @ ..] = words;
        let mut bytes = [command, self.sequence].map(u32::to_be_bytes).concat();
        bytes.extend(rest.map(u32::to_be_bytes).concat());
        bytes.extend(setup);
        bytes.resize(48, 0);
        bytes.extend(data);
        self.stream.write_all(&bytes).unwrap();
        self.sequence
    }

    fn submit_in(&mut self, endpoint: u32, length: usize, setup: [u8; 8]) -> u32 {
        self.command([1, 0x1_0002, 1, endpoint, 0, length as u32, 0, u32::MAX, 0], setup, &[])
    }

    fn submit_out(&mut self, endpoint: u32, flags: u32, setup: [u8; 8], data: &[u8]) -> u32 {
        self.command([1, 0x1_0002, 0, endpoint, flags, data.len() as u32, 0, u32::MAX, 0], setup, data)
    }

    fn unlink(&mut self, target: u32) -> u32 {
        self.command([2, 0x1_0002, 0, 0, target, 0, 0, 0, 0], [0; 8], &[])
    }

    fn done(&mut self, is_in: bool) -> Done {
        let header = self.receive(48);
        let word = |at: usize| u32::from_be_bytes(header[at..at + 4].try_into().unwrap());
        let length = word(24) as usize;
        let data = if is_in { self.receive(length) } else { Vec::new() };
        Done { command: word(0), sequence: word(4), status: word(20) as i32, length, data }
    }

    fn control_in(&mut self, setup: [u8; 8]) -> Result<Vec<u8>, i32> {
        self.submit_in(0, u16::from_le_bytes([setup[6], setup[7]]).into(), setup);
        let done = self.done(true);
        if done.status == 0 { Ok(done.data) } else { Err(done.status) }
    }

    fn control_out(&mut self, setup: [u8; 8], data: &[u8]) -> i32 {
        self.submit_out(0, 0, setup, data);
        self.done(false).status
    }

    fn is_gone(&mut self) -> bool {
        self.stream.read(&mut [0]).is_ok_and(|len| len == 0)
    }
}

const RAM: u32 = 0x8000_0000;
const BUFFER: u32 = RAM + 0x100;

const DEVICE: [u8; 18] = [18, 1, 0, 2, 0, 0, 0, 64, 0x09, 0x12, 1, 0, 0, 1, 0, 0, 0, 1];
const CONFIG: [u8; 18] = [9, 2, 18, 0, 1, 1, 0, 0x80, 50, 9, 4, 0, 0, 2, 0xff, 1, 2, 0];

struct TestLine(Arc<AtomicBool>);

impl Line for TestLine {
    fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}

/// A program that has the controller for itself.
struct Program {
    usb: UsbDevice,
    device: Arc<dyn Device>,
    memory: Arc<Memory>,
    line: Arc<AtomicBool>,
}

fn register(slot: usize, offset: usize) -> usize {
    ENDPOINTS + slot * ENDPOINT_STRIDE + offset
}

impl Program {
    fn start() -> (Self, SocketAddr) {
        let usb = UsbDevice::default();
        let address = usb.listen("127.0.0.1:0").unwrap();
        let mut memory = Memory::new();
        memory.add(RAM, 0x1000, true).unwrap();
        let (memory, line) = (Arc::new(memory), Arc::new(AtomicBool::new(false)));
        let board =
            Board { memory: memory.clone(), clock: Arc::default(), line: Box::new(TestLine(line.clone())) };
        let device = usb.start(board).unwrap();
        (Self { usb, device, memory, line }, address)
    }

    fn read(&self, offset: usize) -> u32 {
        self.device.read(offset as u32).unwrap()
    }

    fn write(&self, offset: usize, value: u32) {
        self.device.write(offset as u32, value).unwrap();
    }

    fn next_event(&self) -> u32 {
        let end = Instant::now() + TIMEOUT;
        loop {
            match self.read(BUS) {
                BUS_NONE => assert!(Instant::now() < end, "nothing happens on the bus"),
                event => return event,
            }
            thread::yield_now();
        }
    }

    fn setup(&self) -> [u8; 8] {
        assert_eq!(self.next_event(), BUS_SETUP);
        let words = u64::from(self.read(SETUP_HIGH)) << 32 | u64::from(self.read(SETUP_LOW));
        words.to_le_bytes()
    }

    fn begin(&self, slot: usize, length: usize, command: u32) {
        self.write(register(slot, ENDPOINT_BUFFER), BUFFER);
        self.write(register(slot, ENDPOINT_LENGTH), length as u32);
        self.write(register(slot, ENDPOINT_COMMAND), command);
    }

    fn send(&self, slot: usize, data: &[u8], command: u32) {
        self.memory.write(BUFFER, data).unwrap();
        self.begin(slot, data.len(), command);
    }

    fn end(&self, slot: usize) -> u32 {
        let end = Instant::now() + TIMEOUT;
        while self.read(register(slot, ENDPOINT_STATUS)) == STATUS_RUNNING {
            assert!(Instant::now() < end, "the transfer does not end");
            thread::yield_now();
        }
        self.read(register(slot, ENDPOINT_STATUS))
    }

    fn received(&self, slot: usize) -> Vec<u8> {
        assert_eq!(self.end(slot), STATUS_OK);
        let mut data = vec![0; self.read(register(slot, ENDPOINT_RECEIVED)) as usize];
        self.memory.read(BUFFER, &mut data).unwrap();
        data
    }

    /// Answers what the server asks before the client gets the device.
    fn enumerate(&self) {
        assert_eq!([self.next_event(), self.next_event()], [BUS_ATTACHED, BUS_RESET]);
        assert_eq!(self.read(ATTACHED), 1);
        assert_eq!(self.setup(), [0x80, 6, 0, 1, 0, 0, 18, 0]);
        self.send(IN, &DEVICE, COMMAND_START);
        assert_eq!(self.setup(), [0, 5, 1, 0, 0, 0, 0, 0]);
        self.write(CONTROL, CONTROL_ACK);
        for len in [9, 18] {
            assert_eq!(self.setup(), [0x80, 6, 0, 2, 0, 0, len, 0]);
            self.send(IN, &CONFIG[..len.into()], COMMAND_START);
        }
    }

    fn import(&self, address: SocketAddr) -> Client {
        thread::scope(|scope| {
            let client = scope.spawn(|| Client::import(address, "1-1").unwrap());
            self.enumerate();
            let (client, record) = client.join().unwrap();
            assert_eq!(record, [0, 0, 0, 3, 0x12, 0x09, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1]);
            client
        })
    }
}

#[test]
fn clients_find_the_device_while_it_is_connected() {
    let (program, address) = Program::start();
    assert_eq!(Client::list(address), (0, vec![]));
    assert!(Client::import(address, "1-1").is_none());
    program.write(HIGH_SPEED, 1);
    program.write(CONNECT, 1);
    assert!(Client::import(address, "1-2").is_none());
    assert!(!program.line.load(Ordering::Relaxed));

    let list = thread::scope(|scope| {
        let list = scope.spawn(|| Client::list(address));
        program.enumerate();
        list.join().unwrap()
    });
    assert_eq!(list, (1, vec![[0xff, 1, 2]]));
    assert_eq!(program.next_event(), BUS_DETACHED);

    let client = program.import(address);
    assert!(program.line.load(Ordering::Relaxed));
    program.write(EVENTS, EVENT_BUS | EVENT_DONE);
    assert!(!program.line.load(Ordering::Relaxed));
    // Only one at a time.
    assert_eq!(Client::list(address), (0, vec![]));
    assert!(Client::import(address, "1-1").is_none());
    drop(client);
    assert_eq!((program.next_event(), program.read(ATTACHED)), (BUS_DETACHED, 0));

    let mut client = program.import(address);
    program.write(CONNECT, 0);
    assert!(client.is_gone());
    assert_eq!(program.read(BUS), BUS_NONE);

    program.write(CONNECT, 1);
    let mut client = program.import(address);
    program.device.stop();
    assert!(client.is_gone());
    assert!(Client::import(address, "1-1").is_none());
    assert!(program.usb.listen(&address.to_string()).is_err());
}

#[test]
fn control_transfers_are_answered_or_refused() {
    let (program, address) = Program::start();
    program.write(HIGH_SPEED, 1);
    program.write(CONNECT, 1);
    let mut client = program.import(address);

    let setup = [0x21, 9, 0, 0, 0, 0, 5, 0];
    client.submit_out(0, 0, setup, b"hello");
    assert_eq!(program.setup(), setup);
    program.begin(0, 5, COMMAND_START);
    assert_eq!(program.received(0), b"hello");
    program.write(CONTROL, CONTROL_ACK);
    assert_eq!(client.done(false), Done { command: 3, sequence: 1, status: 0, length: 5, data: vec![] });

    client.submit_in(0, 4, [0xa1, 1, 0, 0, 0, 0, 4, 0]);
    program.setup();
    program.write(CONTROL, CONTROL_STALL);
    assert_eq!(client.done(true).status, EPIPE);

    // One that the host gives up is not answered in place of the next.
    let first = client.submit_in(0, 4, [0xa1, 1, 0, 0, 0, 0, 4, 0]);
    program.setup();
    let unlink = client.unlink(first);
    assert_eq!(client.done(false), Done { command: 4, sequence: unlink, status: ECONNRESET, length: 0, data: vec![] });
    let next = client.submit_in(0, 4, [0xa1, 2, 0, 0, 0, 0, 4, 0]);
    let end = Instant::now() + TIMEOUT;
    while program.read(EVENTS) & EVENT_BUS == 0 && Instant::now() < end {}
    program.send(IN, b"old", COMMAND_START);
    program.write(CONTROL, CONTROL_ACK);
    assert_eq!(program.end(IN), STATUS_CLOSED);
    assert_eq!(program.setup()[1], 2);
    program.send(IN, b"new", COMMAND_START);
    let done = client.done(true);
    assert_eq!((done.sequence, &done.data[..]), (next, &b"new"[..]));
    let late = client.unlink(next);
    assert_eq!(client.done(false), Done { command: 4, sequence: late, status: 0, length: 0, data: vec![] });
}

#[test]
fn transfers_end_with_short_packets() {
    let (program, address) = Program::start();
    program.write(HIGH_SPEED, 1);
    program.write(CONNECT, 1);
    let mut client = program.import(address);
    let (out, input) = (1, IN + 1);
    program.begin(out, 64, COMMAND_START);
    assert_eq!(program.end(out), STATUS_CLOSED);
    client.submit_in(1, 64, [0; 8]);
    assert_eq!(client.done(true).status, EPROTO);
    [out, input].into_iter().for_each(|slot| program.write(register(slot, ENDPOINT_MAX_PACKET), 64));

    // From the host: a full buffer, the rest of it, one that ends full, and one
    // whose end is a packet of its own.
    let bytes: Vec<u8> = (0..200).collect();
    client.submit_out(1, 0, [0; 8], &bytes);
    for part in [&bytes[..128], &bytes[128..]] {
        program.begin(out, 128, COMMAND_START);
        assert_eq!(program.received(out), part);
    }
    assert_eq!(client.done(false).length, 200);
    program.begin(out, 256, COMMAND_START);
    client.submit_out(1, 0, [0; 8], &bytes[..128]);
    assert_eq!((client.done(false).status, program.read(register(out, ENDPOINT_STATUS))), (0, STATUS_RUNNING));
    client.submit_out(1, ZERO_PACKET, [0; 8], &bytes[..64]);
    assert_eq!(program.received(out).len(), 192);
    assert_eq!(client.done(false).status, 0);

    // To the host: a transfer in two requests, and two in one.
    client.submit_in(1, 64, [0; 8]);
    client.submit_in(1, 512, [0; 8]);
    program.send(input, &bytes[..100], COMMAND_START);
    assert_eq!([client.done(true).data, client.done(true).data], [&bytes[..64], &bytes[64..100]]);
    client.submit_in(1, 512, [0; 8]);
    program.send(input, &bytes[..64], COMMAND_START);
    assert_eq!(program.end(input), STATUS_OK);
    program.send(input, &bytes[64..128], COMMAND_START_ZERO);
    assert_eq!(client.done(true).data, bytes[..128]);
    // The empty packet waits for a request after one that is full.
    program.send(input, &bytes[..64], COMMAND_START_ZERO);
    client.submit_in(1, 64, [0; 8]);
    assert_eq!(client.done(true).length, 64);
    assert_eq!(program.read(register(input, ENDPOINT_STATUS)), STATUS_RUNNING);
    client.submit_in(1, 64, [0; 8]);
    assert_eq!(client.done(true).length, 0);
    assert_eq!(program.end(input), STATUS_OK);
    client.submit_in(1, 10, [0; 8]);
    program.send(input, &bytes[..64], COMMAND_START);
    assert_eq!(client.done(true).status, EOVERFLOW);

    let waiting = client.submit_in(1, 64, [0; 8]);
    client.unlink(waiting);
    assert_eq!(client.done(false).status, ECONNRESET);
    client.submit_in(1, 64, [0; 8]);
    let end = Instant::now() + Duration::from_millis(50);
    while Instant::now() < end {}
    program.write(register(input, ENDPOINT_STALL), 1);
    assert_eq!(client.done(true).status, EPIPE);
    client.submit_in(1, 64, [0; 8]);
    assert_eq!(client.done(true).status, EPIPE);
    program.write(register(input, ENDPOINT_STALL), 0);

    program.begin(out, 64, COMMAND_START);
    program.write(register(out, ENDPOINT_COMMAND), COMMAND_CANCEL);
    client.submit_out(1, 0, [0; 8], b"later");
    program.begin(out, 64, COMMAND_START);
    assert_eq!(program.received(out), b"later");
    // It goes on without a host, until there is another one.
    program.begin(out, 64, COMMAND_START);
    drop(client);
    assert_eq!(program.next_event(), BUS_DETACHED);
    assert_eq!(program.read(register(out, ENDPOINT_STATUS)), STATUS_RUNNING);
    program.import(address);
    assert_eq!(program.end(out), STATUS_CLOSED);
}

/// Enumerates the program as a host does, and has data echoed.
fn use_echo(address: SocketAddr) -> u32 {
    let end = Instant::now() + TIMEOUT;
    let (mut client, record) = loop {
        match Client::import(address, "1-1") {
            Some(imported) => break imported,
            None => assert!(Instant::now() < end, "the program has no device"),
        }
        thread::sleep(Duration::from_millis(10));
    };
    let device = client.control_in([0x80, 6, 0, 1, 0, 0, 18, 0]).unwrap();
    assert_eq!((device.len(), device[4..7].to_vec()), (18, record[10..13].to_vec()));
    let product = client.control_in([0x80, 6, device[15], 3, 9, 4, 255, 0]).unwrap();
    let units: Vec<_> = product[2..].chunks(2).map(|unit| u16::from_le_bytes([unit[0], unit[1]])).collect();
    assert_eq!(String::from_utf16(&units).unwrap(), "Echo");
    assert_eq!(client.control_in([0x80, 6, 9, 9, 0, 0, 8, 0]), Err(EPIPE));
    assert_eq!(client.control_out([0, 9, 1, 0, 0, 0, 0, 0], &[]), 0);
    let coding = [0x00, 0xc2, 0x01, 0, 0, 0, 8];
    assert_eq!(client.control_out([0x21, 0x20, 0, 0, 0, 0, 7, 0], &coding), 0);
    assert_eq!(client.control_in([0xa1, 0x21, 0, 0, 0, 0, 7, 0]).unwrap(), coding);

    // The data endpoints, as `Cdc` numbers them.
    for len in [1, 64, 511, 512, 513, 4096, 100_000] {
        let data: Vec<u8> = (0..len).map(|i| (i * 7 + i / 256) as u8).collect();
        let mut echo = Vec::new();
        for part in data.chunks(2048) {
            client.submit_out(1, 0, [0; 8], part);
            assert_eq!(client.done(false).length, part.len());
            let expected = echo.len() + part.len();
            while echo.len() < expected {
                client.submit_in(2, 16384, [0; 8]);
                echo.extend(client.done(true).data);
            }
        }
        assert!(echo == data, "{len} bytes are echoed as {}", echo.len());
    }

    // Its endpoints are opened anew.
    assert_eq!(client.control_out([1, 11, 0, 0, 1, 0, 0, 0], &[]), 0);
    client.submit_out(1, 0, [0; 8], b"again");
    assert_eq!(client.done(false).status, 0);
    client.submit_in(2, 512, [0; 8]);
    assert_eq!(client.done(true).data, b"again");
    u32::from_be_bytes(record[..4].try_into().unwrap())
}

#[test]
fn a_program_with_a_serial_port_echoes() {
    let Some(path) = std::env::var_os("DEVKIT_USB_ECHO") else {
        eprintln!("DEVKIT_USB_ECHO is not set");
        return;
    };
    let program = std::fs::read(path).unwrap();
    for skip_idle in [false, true] {
        let log = Arc::new(Mutex::new(Vec::new()));
        let output = log.clone();
        let output = Arc::new(move |event: &_| output.lock().unwrap().push(format!("{event:?}")));
        let session = Session::new(output, Files::default(), skip_idle).unwrap();
        let address = session.devices().usb_device.listen("127.0.0.1:0").unwrap();
        session.load(&program).unwrap();
        // Again after the host is gone, and after a reset.
        let speeds = [(); 2].map(|()| use_echo(address));
        session.reset();
        assert_eq!([speeds[0], speeds[1], use_echo(address)], [speeds[0]; 3]);
        assert!(!log.lock().unwrap().is_empty());
        session.quit();
    }
}
