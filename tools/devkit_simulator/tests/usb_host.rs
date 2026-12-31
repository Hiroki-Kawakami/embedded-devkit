/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Uses the USB host controller by its registers, with a USB/IP server that does
 * what it is told. With $DEVKIT_USB_ECHO, $DEVKIT_USB_HID, $DEVKIT_USB_MSC and
 * $DEVKIT_USB_HOST, the `app.sim` of examples/usb, examples/usb_hid,
 * examples/usb_msc and examples/usb_host, also these programs with each other.
 */

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use devkit_console_protocol::decoder::{Decoder, Program};
use devkit_console_protocol::printer::Printer;
use devkit_console_protocol::reader::Reader;
use devkit_simulator::bus::{Device, Line};
use devkit_simulator::devices::usb::host_protocol::*;
use devkit_simulator::devices::{Files, UsbHost};
use devkit_simulator::image::Image;
use devkit_simulator::memory::Memory;
use devkit_simulator::part::{Board, Call, Part, Value};
use devkit_simulator::session::Session;

const EPIPE: i32 = -32;
const EPROTO: i32 = -71;
const EOVERFLOW: i32 = -75;
const ECONNRESET: i32 = -104;
const SUBMIT: u32 = 1;
const UNLINK: u32 = 2;
const TIMEOUT: Duration = Duration::from_secs(10);

const RAM: u32 = 0x8000_0000;

/// Waits for what another thread does.
fn wait_for<T>(what: &str, mut ready: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + TIMEOUT;
    loop {
        if let Some(result) = ready() {
            return result;
        }
        assert!(Instant::now() < end, "{what}");
        thread::sleep(Duration::from_millis(1));
    }
}

struct Server(TcpListener);

/// What the simulator asks for. The words are those of the header.
struct Command {
    words: [u32; 10],
    setup: [u8; 8],
    data: Vec<u8>,
}

struct Client(TcpStream);

impl Server {
    fn new() -> (Self, SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        (Self(listener), address)
    }

    /// The next client that imports a device, which it gets if there is a speed.
    fn accept(&self, bus_id: &str, speed: Option<u32>) -> Client {
        let mut stream = wait_for("nobody connects", || self.0.accept().ok()).0;
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        let mut request = [0; 40];
        stream.read_exact(&mut request).unwrap();
        assert_eq!(request[..8], [1, 0x11, 0x80, 3, 0, 0, 0, 0]);
        assert_eq!(request[8..].split(|&byte| byte == 0).next().unwrap(), bus_id.as_bytes());
        let mut reply = vec![1, 0x11, 0, 3, 0, 0, 0, speed.is_none().into()];
        if let Some(speed) = speed {
            reply.resize(8 + 288, 0);
            reply.extend([3, 7, speed].map(u32::to_be_bytes).concat());
            reply.resize(8 + 312, 0);
        }
        stream.write_all(&reply).unwrap();
        Client(stream)
    }
}

impl Client {
    fn command(&mut self) -> Command {
        let mut header = [0; 48];
        self.0.read_exact(&mut header).unwrap();
        let words = std::array::from_fn(|at| u32::from_be_bytes(header[at * 4..at * 4 + 4].try_into().unwrap()));
        assert_eq!(words[2], 3 << 16 | 7);
        let has_data = words[0] == SUBMIT && words[3] == 0;
        let mut data = vec![0; if has_data { words[6] as usize } else { 0 }];
        self.0.read_exact(&mut data).unwrap();
        Command { words, setup: header[40..].try_into().unwrap(), data }
    }

    fn answer(&mut self, command: &Command, status: i32, length: usize, data: &[u8]) {
        let words = [command.words[0] + 2, command.words[1], 0, 0, 0, status as u32, length as u32];
        let mut out = words.map(u32::to_be_bytes).concat();
        out.resize(48, 0);
        out.extend(data);
        self.0.write_all(&out).unwrap();
    }

    fn is_gone(&mut self) -> bool {
        match self.0.read(&mut [0]) {
            Ok(len) => len == 0,
            Err(error) => error.kind() == io::ErrorKind::ConnectionReset,
        }
    }
}

struct TestLine(Arc<AtomicBool>);

impl Line for TestLine {
    fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}

/// A program that has the controller for itself.
struct Guest {
    device: Arc<dyn Device>,
    memory: Arc<Memory>,
    line: Arc<AtomicBool>,
}

fn register(slot: usize, offset: usize) -> usize {
    SLOTS + slot * SLOT_STRIDE + offset
}

fn buffer(slot: usize) -> u32 {
    RAM + slot as u32 * 0x100
}

impl Guest {
    fn start(usb: &UsbHost) -> Self {
        let mut memory = Memory::new();
        memory.add(RAM, 0x1000, true).unwrap();
        let (memory, line) = (Arc::new(memory), Arc::new(AtomicBool::new(false)));
        let board =
            Board { memory: memory.clone(), clock: Arc::default(), line: Box::new(TestLine(line.clone())) };
        Self { device: usb.start(board).unwrap(), memory, line }
    }

    fn read(&self, offset: usize) -> u32 {
        self.device.read(offset as u32).unwrap()
    }

    fn write(&self, offset: usize, value: u32) {
        self.device.write(offset as u32, value).unwrap();
    }

    fn next_event(&self) -> u32 {
        wait_for("nothing happens at the port", || Some(self.read(PORT)).filter(|&event| event != PORT_NONE))
    }

    fn reset(&self) -> u32 {
        self.write(RESET, 1);
        assert_eq!(self.read(RESET), RESET_OK);
        self.read(SPEED)
    }

    fn begin(&self, slot: usize, endpoint: u32, length: usize, command: u32) {
        self.write(register(slot, SLOT_ENDPOINT), endpoint);
        self.write(register(slot, SLOT_BUFFER), buffer(slot));
        self.write(register(slot, SLOT_LENGTH), length as u32);
        self.write(register(slot, SLOT_COMMAND), command);
    }

    fn control(&self, slot: usize, setup: [u8; 8], data: &[u8]) {
        self.memory.write(buffer(slot), data).unwrap();
        self.write(register(slot, SLOT_SETUP_LOW), u32::from_le_bytes(setup[..4].try_into().unwrap()));
        self.write(register(slot, SLOT_SETUP_HIGH), u32::from_le_bytes(setup[4..].try_into().unwrap()));
        self.begin(slot, (setup[0] & 0x80).into(), u16::from_le_bytes([setup[6], setup[7]]).into(), COMMAND_START);
    }

    fn status(&self, slot: usize) -> u32 {
        self.read(register(slot, SLOT_STATUS))
    }

    /// The status, and what is in the buffer now.
    fn end(&self, slot: usize) -> (u32, Vec<u8>) {
        let status =
            wait_for("the transfer does not end", || Some(self.status(slot)).filter(|&s| s != STATUS_RUNNING));
        let mut data = vec![0; self.read(register(slot, SLOT_MOVED)) as usize];
        if !data.is_empty() {
            self.memory.read(buffer(slot), &mut data).unwrap();
        }
        (status, data)
    }
}

#[test]
fn a_device_stays_plugged_in() {
    let (server, address) = Server::new();
    let address = address.to_string();
    let usb = UsbHost::default();
    assert!(!usb.is_ready());
    assert!(usb.detach().is_err());
    let guest = Guest::start(&usb);
    usb.attach_later(&address, Some("2-1.4"));
    assert_eq!((usb.is_ready(), guest.read(CONNECTED), guest.read(PORT)), (false, 0, PORT_NONE));
    guest.write(RESET, 1);
    assert_eq!(guest.read(RESET), RESET_CLOSED);
    guest.write(ENABLE, 1);
    assert!(usb.is_ready());

    // It is asked for until it is there.
    server.accept("2-1.4", None);
    drop(server.accept("2-1.4", None));
    let mut client = server.accept("2-1.4", Some(3));
    assert_eq!((guest.next_event(), guest.read(CONNECTED)), (PORT_CONNECTED, 1));
    assert!(guest.line.load(Ordering::Relaxed));
    guest.write(EVENTS, EVENT_PORT);
    assert!(!guest.line.load(Ordering::Relaxed));
    // Nothing reaches it before a reset.
    guest.begin(0, 0x81, 64, COMMAND_START);
    assert_eq!(guest.status(0), STATUS_CLOSED);
    assert_eq!(guest.reset(), SPEED_HIGH);
    guest.begin(0, 0x81, 64, COMMAND_START);
    assert_eq!(client.command().words[1], 1);

    // The server is gone for a while.
    drop(client);
    assert_eq!((guest.next_event(), guest.status(0)), (PORT_DISCONNECTED, STATUS_CLOSED));
    let mut client = server.accept("2-1.4", Some(1));
    assert_eq!((guest.next_event(), guest.reset()), (PORT_CONNECTED, SPEED_LOW));

    // The program is started again, and does not look for a device at first.
    guest.device.stop();
    assert!(client.is_gone());
    let guest = Guest::start(&usb);
    guest.write(ENABLE, 1);
    let mut client = server.accept("2-1.4", Some(2));
    assert_eq!((guest.next_event(), guest.reset()), (PORT_CONNECTED, SPEED_FULL));
    guest.write(ENABLE, 0);
    assert!(client.is_gone());
    assert_eq!((guest.read(CONNECTED), guest.read(PORT)), (0, PORT_NONE));
    guest.write(ENABLE, 1);
    let mut client = server.accept("2-1.4", Some(2));
    assert_eq!(guest.next_event(), PORT_CONNECTED);

    usb.detach().unwrap();
    assert!(client.is_gone());
    assert_eq!(guest.next_event(), PORT_DISCONNECTED);
    thread::sleep(Duration::from_millis(200));
    assert!(server.0.accept().is_err());
}

#[test]
fn commands_plug_in_what_is_there() {
    let (server, address) = Server::new();
    let usb = UsbHost::default();
    let guest = Guest::start(&usb);
    guest.write(ENABLE, 1);
    let text = |text: &str| Value::Str(text.into());
    let attach = Call::new("usb_attach", vec![text(&address.to_string())]);
    thread::scope(|scope| {
        let attached = scope.spawn(|| usb.execute(&attach));
        let _client = server.accept("1-1", Some(2));
        attached.join().unwrap().unwrap();
        assert_eq!(guest.next_event(), PORT_CONNECTED);
        // In place of the first one, but the server does not give it.
        let attached = scope.spawn(|| usb.execute(&attach));
        assert_eq!(guest.next_event(), PORT_DISCONNECTED);
        while !attached.is_finished() {
            if let Ok((stream, _)) = server.0.accept() {
                stream.set_nonblocking(false).unwrap();
                (&stream).read_exact(&mut [0; 40]).unwrap();
                (&stream).write_all(&[1, 0x11, 0, 3, 0, 0, 0, 1]).unwrap();
            }
        }
        let error = attached.join().unwrap().err().unwrap();
        assert_eq!(error, format!("{address}: the device 1-1 cannot be used"));
    });
    assert!(usb.execute(&Call::new("usb_detach", vec![])).is_err());
    drop(server);
    assert!(usb.execute(&attach).is_err());
}

#[test]
fn transfers_are_passed_on() {
    let (server, address) = Server::new();
    let usb = UsbHost::default();
    let guest = Guest::start(&usb);
    usb.attach_later(&address.to_string(), None);
    guest.write(ENABLE, 1);
    let mut client = server.accept("1-1", Some(3));
    assert_eq!((guest.next_event(), guest.reset()), (PORT_CONNECTED, SPEED_HIGH));
    guest.read(DONE);
    guest.write(EVENTS, EVENT_PORT | EVENT_DONE);

    // The address is not for the server.
    guest.control(3, [0x00, 5, 9, 0, 0, 0, 0, 0], &[]);
    assert_eq!((guest.status(3), guest.read(EVENTS), guest.read(DONE)), (STATUS_OK, EVENT_DONE, 1 << 3));
    guest.control(3, [0x80, 6, 0, 1, 0, 0, 18, 0], &[]);
    let command = client.command();
    assert_eq!((command.words[3..].to_vec(), command.setup), (vec![1, 0, 0, 18, 0, u32::MAX, 0], [0x80, 6, 0, 1, 0, 0, 18, 0]));
    client.answer(&command, 0, 5, b"short");
    assert_eq!(guest.end(3), (STATUS_OK, b"short".to_vec()));
    guest.control(3, [0x21, 0x20, 0, 0, 0, 0, 3, 0], b"out");
    let command = client.command();
    assert_eq!((command.words[3], command.words[4], &command.data[..]), (0, 0, &b"out"[..]));
    client.answer(&command, 0, 3, &[]);
    assert_eq!(guest.end(3).0, STATUS_OK);

    guest.memory.write(buffer(1), &[7; 64]).unwrap();
    guest.begin(1, 0x02, 64, COMMAND_START_ZERO);
    let command = client.command();
    assert_eq!((command.words[4], command.words[5], command.data.len()), (2, 0x40, 64));
    client.answer(&command, 0, 64, &[]);
    assert_eq!(guest.end(1).0, STATUS_OK);
    for (error, status) in [(EPIPE, STATUS_STALL), (EOVERFLOW, STATUS_OVERFLOW), (EPROTO, STATUS_ERROR)] {
        guest.begin(1, 0x81, 64, COMMAND_START);
        let command = client.command();
        client.answer(&command, error, 0, &[]);
        assert_eq!(guest.end(1).0, status);
    }

    // The answers to transfers that were cancelled have no effect, whether they
    // were done before or not.
    for was_done in [false, true] {
        guest.memory.write(buffer(1), &[0; 4]).unwrap();
        guest.begin(1, 0x81, 64, COMMAND_START);
        let first = client.command();
        guest.write(register(1, SLOT_COMMAND), COMMAND_CANCEL);
        assert_eq!(guest.status(1), STATUS_CLOSED);
        guest.begin(1, 0x81, 64, COMMAND_START);
        let (unlink, second) = (client.command(), client.command());
        assert_eq!((unlink.words[0], unlink.words[5]), (UNLINK, first.words[1]));
        if was_done {
            client.answer(&first, 0, 4, b"late");
        }
        client.answer(&unlink, if was_done { 0 } else { ECONNRESET }, 0, &[]);
        client.answer(&second, 0, 3, b"new");
        assert_eq!(guest.end(1), (STATUS_OK, b"new".to_vec()));
    }

    // Two at a time, which a reset ends.
    guest.begin(1, 0x81, 64, COMMAND_START);
    guest.begin(2, 0x83, 8, COMMAND_START);
    let running = [client.command(), client.command()];
    guest.reset();
    assert_eq!([guest.status(1), guest.status(2)], [STATUS_CLOSED; 2]);
    for command in running {
        let unlink = client.command();
        assert_eq!(unlink.words[5], command.words[1]);
        client.answer(&unlink, ECONNRESET, 0, &[]);
    }

    // More than there is room for is an error of the server.
    guest.begin(1, 0x81, 8, COMMAND_START);
    let command = client.command();
    client.answer(&command, 0, 9, b"too much!");
    assert_eq!((guest.end(1).0, guest.next_event()), (STATUS_CLOSED, PORT_DISCONNECTED));
    assert!(guest.device.write(register(SLOT_COUNT, SLOT_COMMAND) as u32, COMMAND_START).is_none());
}

/// A program, and what it logs.
struct Running {
    session: Arc<Session>,
    log: Arc<Mutex<Printer<Vec<u8>>>>,
}

impl Running {
    fn new(path: &std::ffi::OsStr, skip_idle: bool, set_up: impl FnOnce(&Session)) -> Self {
        let file = std::fs::read(path).unwrap();
        let elf = Image::parse(&file).unwrap().elf;
        let decoder = Decoder::new(Program::parse(&elf).unwrap());
        let log = Arc::new(Mutex::new(Printer::new(Vec::new(), Reader::new(decoder), false)));
        let output = log.clone();
        let output = Arc::new(move |event: &_| output.lock().unwrap().event(event).unwrap());
        let session = Session::new(output, Files::default(), skip_idle).unwrap();
        set_up(&session);
        session.load(&file).unwrap();
        Self { session, log }
    }

    /// Waits until the program has logged this for so many times.
    fn wait_log(&self, text: &str, times: usize) {
        let end = Instant::now() + TIMEOUT;
        loop {
            let log = String::from_utf8_lossy(self.log.lock().unwrap().out()).into_owned();
            if log.matches(text).count() >= times {
                assert_eq!(log.matches(text).count(), times, "`{text}` in:\n{log}");
                return;
            }
            assert!(Instant::now() < end, "no `{text}` for {times} times in:\n{log}");
            thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.session.quit();
    }
}

#[test]
fn a_program_uses_the_device_of_another() {
    let (Some(device), Some(host)) = (std::env::var_os("DEVKIT_USB_ECHO"), std::env::var_os("DEVKIT_USB_HOST"))
    else {
        eprintln!("DEVKIT_USB_ECHO and DEVKIT_USB_HOST are not set");
        return;
    };
    for skip_idle in [false, true] {
        let mut address = String::new();
        let device = Running::new(&device, skip_idle, |session| {
            address = session.devices().usb_device.listen("127.0.0.1:0").unwrap().to_string();
        });
        let host = Running::new(&host, skip_idle, |session| {
            session.devices().usb_host.attach_later(&address, None);
        });
        host.wait_log("1209:0001 Echo at", 1);
        host.wait_log("3712 bytes came back", 1);
        device.wait_log("configured: true", 1);

        // The host lets go of it in the middle of a transfer.
        let usb = &host.session.devices().usb_host;
        usb.detach().unwrap();
        host.wait_log("the echo ended: Err(NoDevice)", 1);
        host.wait_log("Echo left", 1);
        usb.attach(&address, None).unwrap();
        host.wait_log("bytes came back", 2);

        device.session.reset();
        host.wait_log("Echo left", 2);
        host.wait_log("bytes came back", 3);
        host.session.reset();
        host.wait_log("bytes came back", 4);
        host.wait_log("attempt", 0);
    }
}

#[test]
fn a_program_reads_the_drive_of_another() {
    let (Some(device), Some(host)) = (std::env::var_os("DEVKIT_USB_MSC"), std::env::var_os("DEVKIT_USB_HOST")) else {
        eprintln!("DEVKIT_USB_MSC and DEVKIT_USB_HOST are not set");
        return;
    };
    for skip_idle in [false, true] {
        let mut address = String::new();
        let device = Running::new(&device, skip_idle, |session| {
            address = session.devices().usb_device.listen("127.0.0.1:0").unwrap().to_string();
        });
        let host = Running::new(&host, skip_idle, |session| {
            session.devices().usb_host.attach_later(&address, None);
        });
        host.wait_log("README.TXT: 40 bytes", 1);
        device.wait_log("the host has the medium", 1);
        let usb = &host.session.devices().usb_host;
        usb.detach().unwrap();
        host.wait_log("Drive left", 1);
        device.wait_log("the host let go of the medium", 1);
        usb.attach(&address, None).unwrap();
        host.wait_log("README.TXT: 40 bytes", 2);
        device.wait_log("the host has the medium", 2);
        host.wait_log("cannot be read", 0);
    }
}

#[test]
fn a_keyboard_and_mouse_are_the_inputs_of_a_program() {
    let (Some(device), Some(host)) = (std::env::var_os("DEVKIT_USB_HID"), std::env::var_os("DEVKIT_USB_HOST")) else {
        eprintln!("DEVKIT_USB_HID and DEVKIT_USB_HOST are not set");
        return;
    };
    let mut address = String::new();
    let _device = Running::new(&device, true, |session| {
        address = session.devices().usb_device.listen("127.0.0.1:0").unwrap().to_string();
    });
    let host = Running::new(&host, true, |session| {
        session.devices().usb_host.attach_later(&address, None);
    });
    for kind in ["Keyboard", "Mouse"] {
        host.wait_log(&format!("an input: Info {{ kind: {kind}"), 1);
    }
    let log = || String::from_utf8_lossy(host.log.lock().unwrap().out()).into_owned();
    // Twice around: to the right, down, and back.
    let end = Instant::now() + TIMEOUT;
    while log().matches("is released").count() < 8 {
        assert!(Instant::now() < end, "the keys are not told of:\n{}", log());
        thread::sleep(Duration::from_millis(5));
    }
    let log = log();
    assert!(log.matches("key Some(Usage { page: 7, id: e4 }) is held").count() >= 8, "{log}");
    for (id, by) in [(30, 2), (31, 2), (30, -2), (31, -2)] {
        let text = format!("axis Usage {{ page: 1, id: {id} }}: {by}\n");
        assert!(log.matches(&text).count() >= 20, "`{text}` in:\n{log}");
    }
}
