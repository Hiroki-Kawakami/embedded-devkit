/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The GDB remote serial protocol over TCP, for one GDB at a time. Harts are
 * threads, from 1 on. See docs/simulator.md.
 */

use std::fmt::Write as _;
use std::io::{self, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use crate::control::Exit;
use crate::debugger::{Cause, Debugger, Go, Halt};
use crate::riscv::{Register, Watchpoint};
use crate::session::Session;

const PACKET_SIZE: usize = 0x4000;
/// For the end of the program to be told.
const END_TIMEOUT: Duration = Duration::from_secs(1);

const SIGINT: u8 = 2;
const SIGTRAP: u8 = 5;
const SIGABRT: u8 = 6;

/// The number of the first one, which is that of GDB's own description.
const FIRST_F: usize = 33;
const FIRST_FLOAT_CSR: usize = 66;
const FIRST_CSR: usize = 69;
const FLOAT_CSRS: [(&str, u32); 3] = [("fflags", 0x001), ("frm", 0x002), ("fcsr", 0x003)];
const CSRS: [(&str, u32); 11] = [
    ("mstatus", 0x300),
    ("misa", 0x301),
    ("mie", 0x304),
    ("mtvec", 0x305),
    ("mscratch", 0x340),
    ("mepc", 0x341),
    ("mcause", 0x342),
    ("mtval", 0x343),
    ("mip", 0x344),
    ("mcycle", 0xb00),
    ("mhartid", 0xf14),
];

/// Listens until the process ends. When it is dropped, GDB has been told how
/// the program ended.
pub struct Gdb {
    port: u16,
    connected: Arc<(Mutex<bool>, Condvar)>,
}

impl Gdb {
    /// At `port` of this computer only, or at any that is free if it is 0. The
    /// program halts at its start until GDB lets it go on.
    pub fn listen(port: u16, session: Arc<Session>) -> Result<Self, String> {
        let error = |e: io::Error| format!("port {port}: {e}");
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(error)?;
        let port = listener.local_addr().map_err(error)?.port();
        let connected = Arc::<(Mutex<bool>, Condvar)>::default();
        session.debugger().stop();
        thread::spawn({
            let connected = connected.clone();
            move || {
                for stream in listener.incoming().flatten() {
                    *connected.0.lock().unwrap() = true;
                    // An error means that GDB is gone.
                    let _ = serve(&stream, &session);
                    session.debugger().leave();
                    let _ = stream.shutdown(Shutdown::Both);
                    *connected.0.lock().unwrap() = false;
                    connected.1.notify_all();
                }
            }
        });
        Ok(Self { port, connected })
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for Gdb {
    fn drop(&mut self) {
        let connected = self.connected.0.lock().unwrap();
        drop(self.connected.1.wait_timeout_while(connected, END_TIMEOUT, |connected| *connected).unwrap());
    }
}

enum Input {
    Packet(Vec<u8>),
    /// Its checksum is wrong.
    Damaged,
    /// Ctrl-C.
    Interrupt,
    Closed,
    /// The debugger has news.
    Halt,
}

fn read(stream: impl Read, inputs: &Sender<Input>) -> io::Result<()> {
    let mut bytes = BufReader::new(stream).bytes();
    let mut next = || bytes.next().unwrap_or_else(|| Err(io::ErrorKind::UnexpectedEof.into()));
    loop {
        let input = match next()? {
            3 => Input::Interrupt,
            b'$' => {
                let (mut packet, mut sum) = (Vec::new(), 0u8);
                loop {
                    let byte = next()?;
                    if byte == b'#' {
                        break;
                    }
                    sum = sum.wrapping_add(byte);
                    packet.push(byte);
                }
                let expected = [next()?, next()?];
                if expected.eq_ignore_ascii_case(format!("{sum:02x}").as_bytes()) {
                    Input::Packet(packet)
                } else {
                    Input::Damaged
                }
            }
            _ => continue,
        };
        if inputs.send(input).is_err() {
            return Ok(());
        }
    }
}

fn serve(stream: &TcpStream, session: &Session) -> io::Result<()> {
    stream.set_nodelay(true)?;
    let (sender, inputs) = channel();
    thread::spawn({
        let (sender, stream) = (sender.clone(), stream.try_clone()?);
        move || {
            let _ = read(stream, &sender);
            let _ = sender.send(Input::Closed);
        }
    });
    let debugger = session.debugger();
    debugger.listen(move || drop(sender.send(Input::Halt)));
    debugger.stop();

    let mut client = Client { stream, session, debugger, acknowledges: true, hart: 0, runs: false };
    for input in inputs {
        let goes_on = match input {
            Input::Packet(packet) => {
                client.acknowledge(b"+")?;
                client.answer(&packet)?
            }
            Input::Damaged => {
                client.acknowledge(b"-")?;
                true
            }
            Input::Interrupt => {
                debugger.stop();
                true
            }
            Input::Halt => match debugger.halt() {
                Some(halt) if client.runs => client.tell(halt, SIGINT)?,
                Some(Err(_)) => false,
                _ => true,
            },
            Input::Closed => false,
        };
        if !goes_on {
            break;
        }
    }
    Ok(())
}

struct Client<'a> {
    stream: &'a TcpStream,
    session: &'a Session,
    debugger: &'a Debugger,
    acknowledges: bool,
    /// What registers are read from, and memory through.
    hart: usize,
    /// GDB waits for the program to halt.
    runs: bool,
}

/// The number of a register is its index.
fn registers(isa_has_f: bool) -> Vec<Option<Register>> {
    let csrs = |csrs: &[(&str, u32)]| csrs.iter().map(|(_, n)| Register::Csr(*n)).collect::<Vec<_>>();
    let mut registers = vec![None; FIRST_CSR + CSRS.len()];
    let mut set = |first: usize, new: Vec<Register>| {
        for (at, register) in registers[first..].iter_mut().zip(new) {
            *at = Some(register);
        }
    };
    set(0, (0..32).map(Register::X).chain([Register::Pc]).collect());
    if isa_has_f {
        set(FIRST_F, (0..32).map(Register::F).collect());
        set(FIRST_FLOAT_CSR, csrs(&FLOAT_CSRS));
    }
    set(FIRST_CSR, csrs(&CSRS));
    registers
}

fn description(isa_has_f: bool) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\"?><!DOCTYPE target SYSTEM \"gdb-target.dtd\"><target version=\"1.0\">\
         <architecture>riscv:rv32</architecture>",
    );
    let mut feature = |name: &str, registers: Vec<(String, usize, &str)>| {
        let _ = write!(xml, "<feature name=\"org.gnu.gdb.riscv.{name}\">");
        for (name, number, kind) in registers {
            let _ = write!(xml, "<reg name=\"{name}\" bitsize=\"32\" regnum=\"{number}\" type=\"{kind}\"/>");
        }
        xml.push_str("</feature>");
    };
    let csrs = |csrs: &[(&str, u32)], first: usize| {
        csrs.iter().enumerate().map(|(i, (name, _))| (name.to_string(), first + i, "int")).collect::<Vec<_>>()
    };
    let mut whole: Vec<_> = (0..32).map(|n| (format!("x{n}"), n, "int")).collect();
    whole.push(("pc".into(), 32, "code_ptr"));
    feature("cpu", whole);
    if isa_has_f {
        let mut floats: Vec<_> = (0..32).map(|n| (format!("f{n}"), FIRST_F + n, "ieee_single")).collect();
        floats.extend(csrs(&FLOAT_CSRS, FIRST_FLOAT_CSR));
        feature("fpu", floats);
    }
    feature("csr", csrs(&CSRS, FIRST_CSR));
    xml.push_str("</target>");
    xml
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    let byte = |pair: &[u8; 2]| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok();
    rest.is_empty().then(|| pairs.iter().map(byte).collect())?
}

/// Of binary data, in which `}` changes the byte after it.
fn unescape(data: &[u8]) -> Vec<u8> {
    let mut data = data.iter();
    std::iter::from_fn(|| match data.next()? {
        b'}' => data.next().map(|byte| byte ^ 0x20),
        byte => Some(*byte),
    })
    .collect()
}

fn number(text: &str) -> Option<u32> {
    u32::from_str_radix(text, 16).ok()
}

/// Two numbers with `separator` between them.
fn numbers(text: &str, separator: char) -> Option<(u32, u32)> {
    let (a, b) = text.split_once(separator)?;
    Some((number(a)?, number(b)?))
}

const OK: &str = "OK";
const ERROR: &str = "E01";

fn result(result: Option<()>) -> String {
    if result.is_some() { OK } else { ERROR }.into()
}

impl Client<'_> {
    fn acknowledge(&mut self, how: &[u8]) -> io::Result<()> {
        if self.acknowledges { self.stream.write_all(how) } else { Ok(()) }
    }

    /// Nothing that is sent has bytes to escape.
    fn send(&mut self, packet: &str) -> io::Result<()> {
        let sum = packet.bytes().fold(0u8, u8::wrapping_add);
        self.stream.write_all(format!("${packet}#{sum:02x}").as_bytes())
    }

    /// Returns whether the connection goes on, as do the others.
    fn tell(&mut self, halt: Halt, requested: u8) -> io::Result<bool> {
        self.runs = false;
        let (hart, cause) = match halt {
            Ok(halt) => halt,
            Err(exit) => {
                self.send(&match exit {
                    Exit::Status(status) => format!("W{:02x}", status as u8),
                    Exit::Fault(_) => format!("X{SIGABRT:02x}"),
                    Exit::Reset | Exit::Interrupted => "W00".into(),
                })?;
                return Ok(false);
            }
        };
        self.hart = hart;
        let (signal, reason) = match cause {
            Cause::Requested => (requested, String::new()),
            Cause::Step | Cause::Breakpoint => (SIGTRAP, String::new()),
            Cause::Watchpoint(address) => {
                let kind = match self.debugger.watchpoint(address) {
                    Some(Watchpoint { reads: true, writes: true, .. }) => "awatch",
                    Some(Watchpoint { reads: true, .. }) => "rwatch",
                    _ => "watch",
                };
                (SIGTRAP, format!("{kind}:{address:x};"))
            }
        };
        self.send(&format!("T{signal:02x}{reason}thread:{:x};", hart + 1))?;
        Ok(true)
    }

    fn answer(&mut self, packet: &[u8]) -> io::Result<bool> {
        if let Some(rest) = packet.strip_prefix(b"X") {
            let answer = self.write_binary(rest);
            self.send(&result(answer))?;
            return Ok(true);
        }
        let packet = String::from_utf8_lossy(packet);
        let (kind, rest) = packet.split_at_checked(1).unwrap_or(("", ""));
        let answer = match kind {
            "?" => {
                let halt = self.debugger.wait_halt();
                return self.tell(halt, SIGTRAP);
            }
            "v" if rest.starts_with("Cont;") => {
                if self.resume(&rest[5..]).is_some() {
                    return Ok(true);
                }
                ERROR.into()
            }
            "D" => {
                self.send(OK)?;
                return Ok(false);
            }
            "k" => {
                self.session.quit();
                return Ok(false);
            }
            "Q" if rest == "StartNoAckMode" => {
                self.acknowledges = false;
                OK.into()
            }
            "g" => {
                let registers = registers(false);
                let values = self.debugger.with(self.hart, move |hart| {
                    let values = registers[..FIRST_F].iter().map(|r| r.and_then(|r| hart.register(r)).unwrap_or(0));
                    values.flat_map(u32::to_le_bytes).collect::<Vec<_>>()
                });
                values.map_or_else(|| ERROR.into(), |values| hex(&values))
            }
            "p" => self.read_register(rest),
            "G" => result(self.write_registers(rest)),
            "P" => result(self.write_register(rest)),
            "m" => self.read_memory(rest).map_or_else(|| ERROR.into(), |data| hex(&data)),
            "M" => result(self.write_memory(rest)),
            "Z" => self.set_point(rest, true),
            "z" => self.set_point(rest, false),
            "H" => result(self.select(rest)),
            "T" => result(self.thread(rest).filter(|hart| self.debugger.harts().contains(hart)).map(|_| ())),
            "v" if rest == "Cont?" => "vCont;c;C;s;S".into(),
            "q" => self.query(rest),
            _ => String::new(),
        };
        self.send(&answer)?;
        Ok(true)
    }

    fn query(&self, query: &str) -> String {
        let (name, args) = query.split_once(':').unwrap_or((query, ""));
        match name {
            "Supported" => {
                format!("PacketSize={PACKET_SIZE:x};QStartNoAckMode+;vContSupported+;qXfer:features:read+")
            }
            // Leaves the program running when it quits.
            "Attached" => "1".into(),
            "C" => format!("QC{:x}", self.hart + 1),
            "fThreadInfo" => {
                let _ = self.debugger.wait_halt();
                let threads: Vec<_> = self.debugger.harts().iter().map(|hart| format!("{:x}", hart + 1)).collect();
                format!("m{}", threads.join(","))
            }
            "sThreadInfo" => "l".into(),
            "Xfer" => {
                let range = args.strip_prefix("features:read:target.xml:").and_then(|range| numbers(range, ','));
                let Some((offset, len)) = range else { return String::new() };
                let xml = description(self.has_f());
                let rest = xml.get(offset as usize..).unwrap_or("");
                let part = rest.get(..len as usize).unwrap_or(rest);
                format!("{}{part}", if part.len() < rest.len() { 'm' } else { 'l' })
            }
            _ => match query.split_once(',') {
                Some(("ThreadExtraInfo", thread)) => match self.thread(thread) {
                    Some(hart) => hex(format!("hart {hart}").as_bytes()),
                    None => ERROR.into(),
                },
                _ => String::new(),
            },
        }
    }

    fn has_f(&self) -> bool {
        const F: u32 = 1 << 5;
        let misa = self.debugger.with(0, |hart| hart.register(Register::Csr(0x301))).flatten();
        misa.is_some_and(|misa| misa & F != 0)
    }

    fn thread(&self, id: &str) -> Option<usize> {
        match id {
            "-1" | "0" => Some(self.hart),
            id => (number(id)? as usize).checked_sub(1),
        }
    }

    /// Only for reading and writing. `vCont` says itself which harts it is for.
    fn select(&mut self, operation: &str) -> Option<()> {
        if let Some(id) = operation.strip_prefix('g') {
            self.hart = self.thread(id)?;
        }
        Some(())
    }

    /// The first action for a hart counts.
    fn resume(&mut self, actions: &str) -> Option<()> {
        let mut gos = Vec::new();
        for action in actions.split(';') {
            let (action, thread) = action.split_once(':').unwrap_or((action, "-1"));
            // Signals mean nothing to the program.
            let go = match action.as_bytes().first()? {
                b'c' | b'C' => Go::Run,
                b's' | b'S' => Go::Step,
                _ => return None,
            };
            let hart = if thread == "-1" { None } else { Some(self.thread(thread)?) };
            // It may be gone after a reset. GDB fails if another halts instead.
            if hart.is_some_and(|hart| !self.debugger.harts().contains(&hart)) {
                return None;
            }
            gos.push((hart, go));
        }
        self.runs = true;
        self.debugger.resume(|id| {
            gos.iter().find(|(hart, _)| hart.is_none_or(|hart| hart == id)).map(|&(_, go)| go)
        });
        Some(())
    }

    fn register(&self, number: &str) -> Option<Register> {
        *registers(self.has_f()).get(self::number(number)? as usize)?
    }

    fn read_register(&self, number: &str) -> String {
        let Some(register) = self.register(number) else { return ERROR.into() };
        match self.debugger.with(self.hart, move |hart| hart.register(register)) {
            Some(Some(value)) => hex(&value.to_le_bytes()),
            // It has no value now.
            Some(None) => "x".repeat(8),
            None => ERROR.into(),
        }
    }

    fn write_register(&self, args: &str) -> Option<()> {
        let (number, value) = args.split_once('=')?;
        let (register, value) = (self.register(number)?, u32::from_le_bytes(unhex(value)?.try_into().ok()?));
        self.debugger.with(self.hart, move |hart| hart.set_register(register, value))?
    }

    /// Those that `g` reads.
    fn write_registers(&self, values: &str) -> Option<()> {
        let values = unhex(values)?;
        let registers = registers(false);
        self.debugger.with(self.hart, move |hart| {
            let values = values.as_chunks().0.iter().map(|value| u32::from_le_bytes(*value));
            values.zip(&registers[..FIRST_F]).try_for_each(|(value, register)| hart.set_register((*register)?, value))
        })?
    }

    fn read_memory(&self, args: &str) -> Option<Vec<u8>> {
        let (address, len) = numbers(args, ',')?;
        let mut data = vec![0; (len as usize).min(PACKET_SIZE / 2)];
        self.debugger.with(self.hart, move |hart| hart.peek(address, &mut data).map(|()| data))?
    }

    fn write_memory(&self, args: &str) -> Option<()> {
        let (range, data) = args.split_once(':')?;
        let ((address, len), data) = (numbers(range, ',')?, unhex(data)?);
        (data.len() == len as usize).then(|| self.debugger.write(self.hart, address, data))?
    }

    fn write_binary(&self, args: &[u8]) -> Option<()> {
        let colon = args.iter().position(|&byte| byte == b':')?;
        let (address, len) = numbers(std::str::from_utf8(&args[..colon]).ok()?, ',')?;
        let data = unescape(&args[colon + 1..]);
        (data.len() == len as usize).then(|| self.debugger.write(self.hart, address, data))?
    }

    fn set_point(&self, args: &str, on: bool) -> String {
        let point = args.split_once(',').and_then(|(kind, range)| Some((kind, numbers(range, ',')?)));
        let Some((kind, (address, len))) = point else { return ERROR.into() };
        let watch = |reads, writes| self.debugger.set_watchpoint(Watchpoint { address, len, reads, writes }, on);
        match kind {
            "0" | "1" => self.debugger.set_breakpoint(address, on),
            "2" => watch(false, true),
            "3" => watch(true, false),
            "4" => watch(true, true),
            _ => return String::new(),
        }
        OK.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SYSTEM_START;
    use crate::session::tests::file;

    /// Starts hart 1 at `RAM + 0x40`, where it does nothing, and then counts in
    /// x6 and at `RAM + 0x7f0`.
    const PROGRAM: [u32; 17] = {
        let mut code = [0x13; 17];
        code[0] = 0x1000_12b7; // lui x5, SYSTEM
        code[1] = 0x8000_0337; // lui x6, RAM
        code[2] = 0x0403_0313; // addi x6, x6, 0x40
        code[3] = 0x0062_a023 | (SYSTEM_START as u32 + 4) << 7; // sw x6, START + 4(x5)
        code[4] = 0x8000_02b7; // lui x5, RAM
        code[5] = 0x0013_0313; // addi x6, x6, 1
        code[6] = 0x7e62_a823; // sw x6, 0x7f0(x5)
        code[7] = 0xff9f_f06f; // j -8
        code[16] = 0x6f; // j .
        code
    };

    struct Tester(TcpStream);

    impl Tester {
        fn connect(gdb: &Gdb) -> Self {
            let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, gdb.port())).unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
            let mut tester = Self(stream);
            tester.send("QStartNoAckMode");
            assert_eq!((tester.byte(), tester.answer()), (b'+', "OK".into()));
            tester
        }

        fn send(&mut self, packet: &str) {
            let sum = packet.bytes().fold(0u8, u8::wrapping_add);
            write!(self.0, "${packet}#{sum:02x}").unwrap();
        }

        fn byte(&mut self) -> u8 {
            let mut byte = [0];
            self.0.read_exact(&mut byte).unwrap();
            byte[0]
        }

        fn answer(&mut self) -> String {
            assert_eq!(self.byte(), b'$');
            let answer = std::iter::from_fn(|| Some(self.byte()).filter(|&byte| byte != b'#')).collect();
            let _ = (self.byte(), self.byte());
            String::from_utf8(answer).unwrap()
        }

        fn ask(&mut self, packet: &str) -> String {
            self.send(packet);
            self.answer()
        }

        fn word(&mut self, packet: &str) -> u32 {
            u32::from_le_bytes(unhex(&self.ask(packet)).unwrap().try_into().unwrap())
        }
    }

    fn start(program: &[u32]) -> (Arc<Session>, Gdb) {
        let session = Session::new(Arc::new(Mutex::new(Vec::new())), None, false).unwrap();
        let gdb = Gdb::listen(0, session.clone()).unwrap();
        session.load(&file(program, b"")).unwrap();
        (session, gdb)
    }

    #[test]
    fn halts_steps_and_goes_on() {
        let (session, gdb) = start(&PROGRAM);
        let mut gdb_ = Tester::connect(&gdb);
        assert_eq!(gdb_.ask("?"), "T05thread:1;");
        assert_eq!((gdb_.word("p20"), gdb_.ask("qfThreadInfo")), (0x8000_0000, "m1".into()));
        assert_eq!((gdb_.ask("vCont;s:1"), gdb_.word("p20")), ("T05thread:1;".into(), 0x8000_0004));
        assert_eq!(gdb_.word("p5"), 0x1000_1000);

        assert_eq!(gdb_.ask("Z0,80000018,4"), "OK");
        assert_eq!(gdb_.ask("vCont;c"), "T05thread:1;");
        assert_eq!((gdb_.word("p20"), gdb_.word("p6")), (0x8000_0018, 0x8000_0041));
        assert_eq!(gdb_.ask("qfThreadInfo"), "m1,2");
        assert_eq!((gdb_.ask("Hg2"), gdb_.word("p20"), gdb_.word("p4f")), ("OK".into(), 0x8000_0040, 1));
        assert_eq!(gdb_.ask("z0,80000018,4"), "OK");

        // Hart 1 stays halted, and the count is wrong for what is written.
        assert_eq!((gdb_.ask("Hg1"), gdb_.ask("P6=00010000")), ("OK".into(), "OK".into()));
        assert_eq!(gdb_.ask("Z2,800007f0,4"), "OK");
        assert_eq!(gdb_.ask("vCont;c:1"), "T05watch:800007f0;thread:1;");
        assert_eq!((gdb_.ask("z2,800007f0,4"), gdb_.ask("vCont;s:1")), ("OK".into(), "T05thread:1;".into()));
        assert_eq!(gdb_.ask("m800007f0,4"), "00010000");

        gdb_.send("vCont;c");
        thread::sleep(Duration::from_millis(5));
        gdb_.0.write_all(&[3]).unwrap();
        assert!(gdb_.answer().starts_with("T02thread:"));
        assert!(gdb_.word("m800007f0,4") > 0x100);

        // The program is changed: it ends with status 7.
        assert_eq!(gdb_.ask("Hg1"), "OK");
        // lui x5, SYSTEM; addi x6, x0, 7; sw x6, 0(x5)
        assert_eq!(gdb_.ask("M80000014,c:b71200101303700023a06200"), "OK");
        assert_eq!((gdb_.ask("P20=14000080"), gdb_.ask("vCont;c")), ("OK".into(), "W07".into()));
        drop(gdb);
        session.quit();
    }

    #[test]
    fn a_connection_that_ends_leaves_the_program_running() {
        let (session, gdb) = start(&PROGRAM);
        for packet in ["D", ""] {
            let mut gdb_ = Tester::connect(&gdb);
            assert!(gdb_.ask("?").starts_with("T05"));
            assert_eq!(gdb_.ask("Z0,80000014,4"), "OK");
            if !packet.is_empty() {
                assert_eq!(gdb_.ask(packet), "OK");
            }
            drop(gdb_);
            let connected = gdb.connected.0.lock().unwrap();
            drop(gdb.connected.1.wait_while(connected, |connected| *connected).unwrap());
            assert_eq!(session.debugger().halt(), None);
        }
        session.quit();
    }

    #[test]
    fn breakpoints_stay_across_resets() {
        let (session, gdb) = start(&PROGRAM);
        let mut gdb_ = Tester::connect(&gdb);
        assert_eq!((gdb_.ask("Z0,8000000c,4"), gdb_.ask("vCont;c")), ("OK".into(), "T05thread:1;".into()));
        // Halted, so the next machine is, too.
        session.reset();
        assert_eq!((gdb_.word("p20"), gdb_.ask("vCont;s:2")), (0x8000_0000, ERROR.into()));
        assert_eq!(gdb_.ask("vCont;c"), "T05thread:1;");
        assert_eq!((gdb_.ask("z0,8000000c,4"), gdb_.ask("Z0,80000008,4")), ("OK".into(), "OK".into()));
        gdb_.send("vCont;c");
        session.reset();
        assert_eq!((gdb_.answer(), gdb_.word("p20")), ("T05thread:1;".into(), 0x8000_0008));
        gdb_.send("k");
        while session.state() != crate::session::State::Quit {
            thread::yield_now();
        }
    }

    #[test]
    fn describes_the_registers() {
        let (session, gdb) = start(&PROGRAM);
        let mut gdb_ = Tester::connect(&gdb);
        let mut xml = String::new();
        loop {
            let part = gdb_.ask(&format!("qXfer:features:read:target.xml:{:x},100", xml.len()));
            xml.push_str(&part[1..]);
            if part.starts_with('l') {
                break;
            }
        }
        assert_eq!(xml, description(true));
        assert_eq!(xml.matches("<reg ").count(), registers(true).iter().flatten().count());
        // The FPU is off, so `fcsr` has no value.
        assert_eq!((gdb_.ask("p21"), gdb_.ask("p44")), ("00000000".into(), "xxxxxxxx".into()));
        assert_eq!((gdb_.ask("p50"), gdb_.ask("m1000,4"), gdb_.ask("vNew")), (ERROR.into(), ERROR.into(), "".into()));
        assert_eq!(gdb_.ask("g").len(), FIRST_F * 8);
        session.quit();
    }

    #[test]
    fn binary_data_is_unescaped() {
        assert_eq!(unescape(b"a}\x03}]b"), b"a#}b");
        assert_eq!((unhex("0aff"), unhex("0"), unhex("zz")), (Some(vec![10, 255]), None, None));
    }
}
