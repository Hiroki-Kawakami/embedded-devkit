/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Runs machine after machine, across resets and changes of the program.
 */

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use devkit_console_protocol::decoder::Program;
use devkit_console_protocol::wire::Answer;

use crate::clock::{Clock, Waiter};
use crate::control::{Control, Exit};
use crate::debugger::Debugger;
use crate::devices::{Devices, Files, Output};
use crate::image::Image;
use crate::machine::Machine;
use crate::operator::Operator;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum State {
    Starting,
    Running,
    /// The program is over, or could not start: `Exit::Status` or
    /// `Exit::Fault`. It can be reset.
    Ended(Exit),
    /// The board has no power, after `turn_off`.
    Off,
    /// For good, after `quit`.
    Quit,
}

pub(crate) const NO_POWER: &str = "the board has no power";

enum Request {
    Load(Image),
    Reset,
    TurnOff,
    TurnOn,
    Quit,
}

struct Shared {
    state: State,
    request: Option<Request>,
    /// Of the machine that runs.
    machine: Option<(Arc<Control>, Arc<Clock>)>,
    /// Those of the last machine, by the id of the `Operator`.
    waiters: HashMap<u64, Option<Arc<Waiter>>>,
    next_id: u64,
    /// The ELF file that was loaded last.
    program: Arc<Program>,
}

pub struct Session {
    skip_idle: bool,
    devices: Devices,
    debugger: Arc<Debugger>,
    shared: Mutex<Shared>,
    changed: Condvar,
}

impl Session {
    /// Without a program yet. The flash has its contents from its file, and
    /// saves them there at each reset and end of a program. `skip_idle` is that
    /// of `Clock`.
    pub fn new(output: Output, files: Files, skip_idle: bool) -> Result<Arc<Self>, String> {
        let state = State::Ended(Exit::Fault("there is no program".into()));
        let shared = Mutex::new(Shared {
            state,
            request: None,
            machine: None,
            waiters: HashMap::new(),
            next_id: 0,
            program: Arc::default(),
        });
        let devices = Devices::new(output, files)?;
        let debugger = Arc::default();
        let session = Arc::new(Self { skip_idle, devices, debugger, shared, changed: Condvar::new() });
        thread::spawn({
            let session = session.clone();
            move || session.run()
        });
        Ok(session)
    }

    pub fn devices(&self) -> &Devices {
        &self.devices
    }

    pub fn debugger(&self) -> &Arc<Debugger> {
        &self.debugger
    }

    /// Ends the program, and starts that of `file`, the contents of a file as
    /// `Image` reads it. If it cannot be read, the program goes on.
    pub fn load(&self, file: &[u8]) -> Result<(), String> {
        let image = Image::parse(file)?;
        // One that is damaged does not start either.
        self.shared.lock().unwrap().program = Program::parse(&image.elf).unwrap_or_default().into();
        self.request(Request::Load(image));
        Ok(())
    }

    /// Starts the program again, as it was loaded. Nothing while the board has no
    /// power.
    pub fn reset(&self) {
        self.request(Request::Reset);
    }

    /// `reset` as a command.
    pub(crate) fn execute_reset(&self) -> Result<(), String> {
        if self.state() == State::Off {
            return Err(NO_POWER.into());
        }
        self.reset();
        Ok(())
    }

    /// Ends the program, and shows nothing. `turn_on` and `load` start one again.
    pub fn turn_off(&self) {
        self.request(Request::TurnOff);
    }

    /// Nothing if the board has power.
    pub fn turn_on(&self) {
        self.request(Request::TurnOn);
    }

    /// Returns at once, unlike the others, which wait for the start.
    pub fn quit(&self) {
        self.request(Request::Quit);
    }

    pub fn state(&self) -> State {
        self.shared.lock().unwrap().state.clone()
    }

    /// Waits until the program is over, for `timeout` at most.
    pub fn wait(&self, timeout: Option<Duration>) -> State {
        let runs = |shared: &mut Shared| matches!(shared.state, State::Starting | State::Running);
        let shared = self.shared.lock().unwrap();
        let shared = match timeout {
            None => self.changed.wait_while(shared, runs).unwrap(),
            Some(timeout) => self.changed.wait_timeout_while(shared, timeout, runs).unwrap().0,
        };
        shared.state.clone()
    }

    /// Waits until the state is not `state` any more.
    pub fn wait_change(&self, state: &State) -> State {
        let shared = self.shared.lock().unwrap();
        self.changed.wait_while(shared, |shared| shared.state == *state).unwrap().state.clone()
    }

    /// As `Operator::execute`, which is for several.
    pub fn execute(self: &Arc<Self>, line: &str) -> Result<Answer, String> {
        Operator::new(self).execute(line)
    }

    /// What the ELF file has that was loaded last.
    pub(crate) fn program(&self) -> Arc<Program> {
        self.shared.lock().unwrap().program.clone()
    }

    /// Returns the id of the operator.
    pub(crate) fn enter(&self) -> u64 {
        let mut shared = self.shared.lock().unwrap();
        let id = shared.next_id;
        shared.next_id += 1;
        let waiter = shared.machine.as_ref().map(|(_, clock)| Arc::new(Waiter::new(clock.clone())));
        shared.waiters.insert(id, waiter);
        id
    }

    pub(crate) fn leave(&self, id: u64) {
        self.shared.lock().unwrap().waiters.remove(&id);
    }

    /// Of an operator for the machine that runs, after the start if there is
    /// one. Without a machine it is the state.
    pub(crate) fn waiter(&self, id: u64) -> Result<Arc<Waiter>, State> {
        let shared = self.shared.lock().unwrap();
        let shared = self.changed.wait_while(shared, |s| s.state == State::Starting).unwrap();
        let waiter = shared.machine.as_ref().and(shared.waiters[&id].as_ref());
        waiter.cloned().ok_or_else(|| shared.state.clone())
    }

    pub(crate) fn is_quitting(&self) -> bool {
        let shared = self.shared.lock().unwrap();
        shared.state == State::Quit || matches!(shared.request, Some(Request::Quit))
    }

    fn request(&self, request: Request) {
        let mut shared = self.shared.lock().unwrap();
        if shared.state == State::Quit || matches!(shared.request, Some(Request::Quit)) {
            return;
        }
        match request {
            Request::Reset if shared.state == State::Off => return,
            Request::TurnOn if shared.state != State::Off => return,
            _ => {}
        }
        let waits = !matches!(request, Request::Quit);
        // A reset adds nothing to what already waits to be done.
        if !matches!(request, Request::Reset) || shared.request.is_none() {
            shared.request = Some(request);
        }
        shared.state = State::Starting;
        if let Some((control, _)) = shared.machine.take() {
            control.end(Exit::Interrupted);
        }
        self.changed.notify_all();
        if waits {
            drop(self.changed.wait_while(shared, |s| s.state == State::Starting).unwrap());
        }
    }

    fn set(&self, mut shared: MutexGuard<Shared>, state: State) {
        match &state {
            State::Ended(exit) => self.debugger.end(exit.clone()),
            State::Off | State::Quit => self.debugger.end(Exit::Interrupted),
            State::Starting | State::Running => {}
        }
        shared.state = state;
        self.changed.notify_all();
    }

    fn machine(&self, image: &Image) -> Result<Machine, String> {
        Machine::new(image, self.devices.slots(), Clock::new(self.skip_idle), self.debugger.clone())
    }

    fn run(&self) {
        let mut image = None;
        loop {
            let mut shared = self.shared.lock().unwrap();
            shared = self.changed.wait_while(shared, |s| s.request.is_none()).unwrap();
            let request = shared.request.take();
            drop(shared);
            let machine = match request {
                Some(Request::Quit) => return self.set(self.shared.lock().unwrap(), State::Quit),
                Some(Request::TurnOff) => {
                    let shared = self.shared.lock().unwrap();
                    if shared.request.is_none() {
                        self.devices.display.turn_off();
                        self.set(shared, State::Off);
                    }
                    continue;
                }
                Some(Request::Load(new)) => {
                    let applied = self.devices.flash.load(new.flash.as_ref());
                    let new = image.insert(new);
                    applied.and_then(|()| self.machine(new))
                }
                Some(Request::Reset | Request::TurnOn) | None => match &image {
                    Some(image) => self.machine(image),
                    None => Err("there is no program".into()),
                },
            };

            let mut shared = self.shared.lock().unwrap();
            if shared.request.is_some() {
                continue;
            }
            let machine = match machine {
                Ok(machine) => machine,
                Err(error) => {
                    self.set(shared, State::Ended(Exit::Fault(error)));
                    continue;
                }
            };
            // Before it runs, so that it skips no time that an operator is busy in.
            for waiter in shared.waiters.values_mut() {
                *waiter = Some(Arc::new(Waiter::new(machine.clock().clone())));
            }
            shared.machine = Some((machine.control().clone(), machine.clock().clone()));
            self.set(shared, State::Running);
            let exit = machine.run();
            if let Err(error) = self.devices.flash.save() {
                eprintln!("simulator: {error}");
            }

            let mut shared = self.shared.lock().unwrap();
            shared.machine = None;
            // With the lock, so that who waited finds what came of it.
            machine.clock().end();
            if shared.request.is_some() {
                continue;
            }
            if exit == Exit::Reset {
                shared.request = Some(Request::Reset);
                self.set(shared, State::Starting);
            } else {
                self.set(shared, State::Ended(exit));
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::time::Instant;

    use devkit_console_protocol::wire::Event;

    use super::*;
    use crate::protocol::{
        ACLINT, ACLINT_MTIMECMP, CONSOLE, CONSOLE_TX, FLASH, FLASH_COMMAND, FLASH_ERASE, FLASH_OFFSET, SYSTEM,
        SYSTEM_EXIT, SYSTEM_RESET,
    };

    const FLASH_START: usize = 0x4000_0000;
    const RAM: usize = 0x8000_0000;

    const T0: u32 = 5;
    const T1: u32 = 6;

    fn lui(register: u32, value: usize) -> u32 {
        value as u32 & 0xffff_f000 | register << 7 | 0x37
    }

    fn addi(register: u32, value: u32) -> u32 {
        value << 20 | register << 15 | register << 7 | 0x13
    }

    /// Stores `T1` to `offset` from `T0`.
    fn sw(offset: usize) -> u32 {
        let offset = offset as u32;
        offset >> 5 << 25 | T1 << 20 | T0 << 15 | 2 << 12 | (offset & 0x1f) << 7 | 0x23
    }

    const FOREVER: u32 = 0x6f;
    /// Jumps to the instruction before.
    const BACK: u32 = 0xffdf_f06f;
    const WFI: u32 = 0x1050_0073;
    const CSRW_MIE_T1: u32 = 0x3043_1073;

    /// Writes `value` to a register of the device at `address`.
    fn write(address: usize, register: usize, value: u32) -> [u32; 4] {
        [lui(T0, address), lui(T1, 0), addi(T1, value), sw(register)]
    }

    /// A file of a program at the start of the RAM, with `data` in the flash.
    pub(crate) fn file(code: &[u32], data: &[u8]) -> Vec<u8> {
        let code: Vec<u8> = code.iter().flat_map(|word| word.to_le_bytes()).collect();
        let mut elf = vec![0; 0x54];
        elf[..6].copy_from_slice(b"\x7fELF\x01\x01");
        let mut word = |at: usize, value: usize| elf[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
        word(0x18, RAM);
        word(0x1c, 0x34);
        word(0x28, 0x20 << 16);
        word(0x2c, 1);
        for (i, value) in [1, 0x54, RAM, RAM, code.len(), code.len(), 7, 4].into_iter().enumerate() {
            word(0x34 + i * 4, value);
        }
        elf.extend(code);
        let mut file = format!(
            "devkit-simulator 1\nisa rv32imafc\ncores 2\nram {RAM:#x} 0x1000\nflash {FLASH_START:#x} 0x2000\n\
             table 0 0x1000 1\ndata 0x1000 0x1000 {}\nelf {}\n\nt",
            data.len(),
            elf.len()
        )
        .into_bytes();
        file.extend(data);
        file.extend(elf);
        file
    }

    fn session() -> (Arc<Session>, Arc<Mutex<Vec<Event>>>) {
        let events = Arc::new(Mutex::new(Vec::new()));
        let output = events.clone();
        let output = Arc::new(move |event: &Event| output.lock().unwrap().push(event.clone()));
        (Session::new(output, Files::default(), false).unwrap(), events)
    }

    const LONG: Option<Duration> = Some(Duration::from_secs(20));

    #[test]
    fn a_program_that_ended_can_be_reset() {
        let (session, output) = session();
        let code = [write(CONSOLE, CONSOLE_TX, u32::from(b'x')), write(SYSTEM, SYSTEM_EXIT, 7)].concat();
        session.load(&file(&code, b"")).unwrap();
        assert_eq!(session.wait(LONG), State::Ended(Exit::Status(7)));
        session.reset();
        assert_eq!(session.wait(LONG), State::Ended(Exit::Status(7)));
        assert_eq!(*output.lock().unwrap(), [b"x"; 2].map(|text| Event::Raw(text.to_vec())));
        session.quit();
        while session.state() != State::Quit {
            thread::yield_now();
        }
        session.reset();
        assert_eq!(session.state(), State::Quit);
    }

    #[test]
    fn a_program_is_replaced_as_it_runs() {
        let (session, _) = session();
        session.load(&file(&[FOREVER], b"")).unwrap();
        assert_eq!(session.wait(Some(Duration::ZERO)), State::Running);
        session.execute("reset").unwrap();
        assert!(session.load(b"damaged").is_err());
        assert_eq!(session.state(), State::Running);
        session.load(&file(&write(SYSTEM, SYSTEM_EXIT, 3), b"")).unwrap();
        assert_eq!(session.wait(LONG), State::Ended(Exit::Status(3)));
        session.quit();
    }

    #[test]
    fn without_power_there_is_no_program() {
        let (session, _) = session();
        session.load(&file(&[FOREVER], b"")).unwrap();
        session.turn_on();
        assert_eq!(session.state(), State::Running);
        session.turn_off();
        session.reset();
        assert_eq!(session.state(), State::Off);
        assert_eq!(session.execute("reset"), Err("the board has no power".into()));
        assert_eq!(session.execute("wait 1"), Err("the board has no power".into()));
        session.turn_on();
        assert_eq!(session.state(), State::Running);
        session.turn_off();
        session.load(&file(&write(SYSTEM, SYSTEM_EXIT, 3), b"")).unwrap();
        assert_eq!(session.wait(LONG), State::Ended(Exit::Status(3)));
        session.turn_off();
        session.quit();
        while session.wait(LONG) != State::Quit {}
    }

    #[test]
    fn a_program_that_resets_itself_can_be_ended() {
        let (session, _) = session();
        session.load(&file(&write(SYSTEM, SYSTEM_RESET, 0), b"")).unwrap();
        assert!(matches!(session.wait(Some(Duration::from_millis(50))), State::Starting | State::Running));
        session.quit();
        while session.wait(LONG) != State::Quit {}
    }

    #[test]
    fn idle_time_can_be_skipped() {
        // Waits for more than an hour, on hart 0 while hart 1 is not started.
        let sleep = [
            &write(ACLINT + ACLINT_MTIMECMP, 4, 1)[..],
            &write(ACLINT + ACLINT_MTIMECMP, 0, 0),
            &[lui(T1, 0), addi(T1, 0x80), CSRW_MIE_T1, WFI],
            &write(SYSTEM, SYSTEM_EXIT, 5),
        ]
        .concat();
        for (skip_idle, end) in [(true, State::Ended(Exit::Status(5))), (false, State::Running)] {
            let session = Session::new(Arc::new(|_| {}), Files::default(), skip_idle).unwrap();
            session.load(&file(&sleep, b"")).unwrap();
            let timeout = if skip_idle { LONG } else { Some(Duration::from_millis(50)) };
            assert_eq!(session.wait(timeout), end);
            session.quit();
            while session.wait(LONG) != State::Quit {}
        }
    }

    #[test]
    fn faults_are_told_and_a_new_program_starts() {
        let (session, _) = session();
        session.reset();
        assert_eq!(session.state(), State::Ended(Exit::Fault("there is no program".into())));
        session.load(&file(&[0], b"")).unwrap();
        assert!(matches!(session.wait(LONG), State::Ended(Exit::Fault(_))));
        let program = file(&[FOREVER], b"");
        let mut damaged = program.clone();
        *damaged.iter_mut().find(|byte| **byte == 0x7f).unwrap() = 0;
        session.load(&damaged).unwrap();
        assert!(matches!(session.state(), State::Ended(Exit::Fault(_))));
        session.load(&program).unwrap();
        assert_eq!(session.state(), State::Running);
        session.quit();
    }

    #[test]
    fn a_reset_keeps_the_flash_and_a_load_writes_it() {
        let (session, _) = session();
        // Erases the sector that the file has data for.
        let erase = [
            &[lui(T0, FLASH), lui(T1, 0x1000), sw(FLASH_OFFSET)][..],
            &write(FLASH, FLASH_COMMAND, FLASH_ERASE),
            &write(SYSTEM, SYSTEM_EXIT, 0),
        ]
        .concat();
        let program = file(&erase, b"data");
        session.load(&program).unwrap();
        session.wait(LONG);
        assert_eq!(session.devices.flash.contents()[0x1000..0x1004], [0xff; 4]);
        session.reset();
        session.wait(LONG);
        assert_eq!(session.devices.flash.contents()[0x1000..0x1004], [0xff; 4]);
        session.load(&file(&[FOREVER], b"data")).unwrap();
        assert_eq!(session.devices.flash.contents()[0x1000..0x1005], *b"data\xff");
        session.quit();
    }

    #[test]
    fn scripts_end_at_an_error_or_with_the_program() {
        let session = Session::new(Arc::new(|_| {}), Files::default(), true).unwrap();
        let begin = Instant::now();
        let run = |program: &[u8], script: &str| {
            let mut operator = Operator::new(&session);
            session.load(program).unwrap();
            // Time that is not to be skipped.
            thread::sleep(Duration::from_millis(5));
            operator.run(script)
        };
        let idle = file(&[WFI, BACK], b"");
        assert_eq!(run(&idle, "# hours\nwait 3600000\n\nreset\nwait 3600000"), Ok(()));
        assert_eq!(session.state(), State::Running);
        let error = session.execute("jump").unwrap_err();
        assert_eq!(run(&idle, "wait 1\n\njump\nquit"), Err(format!("line 3: {error}")));
        // The device is waited for, but not used.
        assert_eq!(run(&idle, "tap 1 2"), Err("line 1: the program uses no touch panel".into()));
        assert_eq!(run(&idle, "capture"), Err("line 1: the screen is off".into()));
        assert_eq!(run(&idle, "wait 1 > x"), Err("line 1: `wait` answers no data for a file".into()));

        // Ends after almost a second.
        let sleep = [
            &[lui(T0, ACLINT + ACLINT_MTIMECMP), lui(T1, 1_000_000), sw(0)][..],
            &write(ACLINT + ACLINT_MTIMECMP, 4, 0),
            &[lui(T1, 0), addi(T1, 0x80), CSRW_MIE_T1, WFI],
            &write(SYSTEM, SYSTEM_EXIT, 5),
        ]
        .concat();
        let program = file(&sleep, b"");
        for script in ["wait 500\nwait 600", "wait 500\nwait 600\nreset"] {
            assert_eq!(run(&program, script), Err("line 2: the program ended with status 5".into()));
        }
        assert_eq!(run(&program, "wait 900\nreset\nwait 900\nquit\njump"), Ok(()));
        assert_eq!(session.wait(LONG), State::Quit);
        assert!(begin.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn a_wait_goes_on_after_the_program_resets_itself() {
        let (session, _) = session();
        session.load(&file(&write(SYSTEM, SYSTEM_RESET, 0), b"")).unwrap();
        let begin = Instant::now();
        thread::scope(|scope| {
            let script = scope.spawn(|| Operator::new(&session).run("wait 100000"));
            thread::sleep(Duration::from_millis(50));
            assert!(!script.is_finished());
            session.quit();
            assert_eq!(script.join().unwrap(), Ok(()));
        });
        assert!(begin.elapsed() < Duration::from_secs(10));
    }
}
