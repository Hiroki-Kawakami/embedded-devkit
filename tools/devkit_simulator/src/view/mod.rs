/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The board as its user has it: the screen, fingers, sound, power, how it is held
 * and the program that is on it. Over a socket of its own, so that nothing of it
 * waits for a command. See docs/simulator.md.
 */

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime};
use std::{env, fs, mem};

use crate::devices::{Access as Kept, Choice, Heard, Lies as Held};
use crate::remote::Remote;
use crate::session::{Session, State};

mod picture;
pub mod protocol;
mod sound;

use picture::Picture;
use protocol::{Access, Event, Lies, Request};
use sound::Sound;

/// How long a change of what is not on the screen may go unnoticed.
const STATE_INTERVAL: Duration = Duration::from_millis(50);
const FILE_INTERVAL: Duration = Duration::from_millis(500);

/// Tells one version of a file from another.
type Stamp = Option<(SystemTime, u64)>;

fn stamp(path: &Path) -> Stamp {
    let metadata = fs::metadata(path).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}

/// Of the flows.
fn domain() -> PathBuf {
    env::temp_dir().join("devkit-simulator")
}

fn card_event(choice: &Choice, is_inserted: bool) -> Option<Event> {
    let access = match choice.access {
        Kept::Write => Access::Write,
        Kept::ReadOnly => Access::ReadOnly,
        Kept::Discard => Access::Discard,
    };
    Some(Event::SdCard { is_inserted, access, path: choice.path.to_str()?.into() })
}

#[derive(Default)]
struct Shared {
    /// What clients know, each as one kind of event.
    told: Vec<Event>,
    clients: Vec<Sender<Event>>,
}

impl Shared {
    fn send(&mut self, event: &Event) {
        self.clients.retain(|client| client.send(event.clone()).is_ok());
    }

    fn tell(&mut self, event: Event) {
        let is_same_kind = |told: &&mut Event| mem::discriminant(*told) == mem::discriminant(&event);
        match self.told.iter_mut().find(is_same_kind) {
            Some(told) if *told == event => return,
            Some(told) => *told = event.clone(),
            None => self.told.push(event.clone()),
        }
        self.send(&event);
    }
}

struct Program {
    /// Of the file that was loaded last.
    loaded: Stamp,
    follows: bool,
    is_held: bool,
}

pub struct View {
    session: Arc<Session>,
    remote: Arc<Remote>,
    file: PathBuf,
    program: Mutex<Program>,
    shared: Mutex<Shared>,
    is_over: AtomicBool,
}

/// Ends the view when dropped, and removes the socket.
pub struct Server {
    view: Arc<View>,
    socket: PathBuf,
    screen: Option<JoinHandle<()>>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.view.is_over.store(true, Ordering::Relaxed);
        self.view.session.devices().audio.set_listener(None);
        let _ = self.screen.take().map(JoinHandle::join);
        let _ = fs::remove_file(&self.socket);
    }
}

impl View {
    /// Shows the `session` at `socket`. `file` is what it loads at first, and is
    /// not read here.
    pub fn serve(session: Arc<Session>, remote: Arc<Remote>, file: &Path, socket: &Path) -> Result<Server, String> {
        let listener = UnixListener::bind(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
        let program = Program { loaded: stamp(file), follows: true, is_held: false };
        let view = Arc::new(Self {
            session,
            remote,
            file: file.into(),
            program: Mutex::new(program),
            shared: Mutex::default(),
            is_over: AtomicBool::new(false),
        });
        view.session.devices().audio.set_listener(Some(Box::new({
            let (view, mut sound) = (view.clone(), Sound::new(domain()));
            move |format, block| {
                if let Some((flow, domain)) = sound.play(format, block) {
                    view.shared.lock().unwrap().tell(Event::Sound { flow, domain });
                }
            }
        })));
        let screen = Some(thread::spawn({
            let view = view.clone();
            move || view.show_screen()
        }));
        thread::spawn({
            let view = view.clone();
            move || view.watch_file()
        });
        thread::spawn({
            let view = view.clone();
            move || {
                for stream in listener.incoming().flatten() {
                    let view = view.clone();
                    thread::spawn(move || view.client(stream));
                }
            }
        });
        Ok(Server { view, socket: socket.into(), screen })
    }

    fn client(&self, stream: UnixStream) {
        let Ok(mut writer) = stream.try_clone() else { return };
        let (sender, events) = channel();
        {
            let mut shared = self.shared.lock().unwrap();
            // Its receiver is there.
            shared.told.iter().for_each(|event| drop(sender.send(event.clone())));
            shared.clients.push(sender);
        }
        thread::spawn(move || {
            for event in events {
                if writeln!(writer, "{event}").is_err() {
                    break;
                }
            }
        });
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { break };
            let done = line.parse().and_then(|request| self.carry_out(request));
            if let Err(error) = done {
                self.shared.lock().unwrap().send(&Event::Failed(error));
            }
        }
        self.program.lock().unwrap().is_held = false;
    }

    fn carry_out(&self, request: Request) -> Result<(), String> {
        let devices = self.session.devices();
        match request {
            Request::Down { .. } if self.remote.is_scripted() => return Err("a script uses the touch panel".into()),
            Request::Down { id, x, y } => devices.touch.down(id, x, y)?,
            // What goes wrong with these went wrong with the `Down` before.
            Request::Move { id, x, y } => {
                if devices.touch.is_down(id) {
                    let _ = devices.touch.down(id, x, y);
                }
            }
            Request::Up { id } => {
                if devices.touch.is_down(id) {
                    let _ = devices.touch.up(id);
                }
            }
            Request::Power(false) => self.session.turn_off(),
            Request::Power(true) => {
                let mut program = self.program.lock().unwrap();
                if program.follows && program.loaded != stamp(&self.file) {
                    self.load(&mut program)?;
                } else {
                    self.session.turn_on();
                }
            }
            Request::Load => {
                let mut program = self.program.lock().unwrap();
                program.is_held = false;
                self.load(&mut program)?;
            }
            Request::Follow(follows) => {
                self.program.lock().unwrap().follows = follows;
                self.shared.lock().unwrap().tell(Event::Follow(follows));
            }
            Request::Hold(is_held) => self.program.lock().unwrap().is_held = is_held,
            Request::Turn(degrees) => devices.imu.turn(degrees),
            Request::Lay(lies) => devices.imu.lay(match lies {
                Lies::Upright => Held::Upright,
                Lies::FaceUp => Held::FaceUp,
                Lies::FaceDown => Held::FaceDown,
            }),
            Request::Shake => devices.imu.shake(),
            Request::SdInsert { access, path } => devices.sd_card.insert(Path::new(&path), match access {
                Access::Write => Kept::Write,
                Access::ReadOnly => Kept::ReadOnly,
                Access::Discard => Kept::Discard,
            })?,
            Request::SdEject => devices.sd_card.eject()?,
            Request::Headphone(is_inserted) => devices.audio.insert_headphone(is_inserted),
        }
        Ok(())
    }

    /// The file is not tried again before it is another, also if it is damaged.
    fn load(&self, program: &mut Program) -> Result<(), String> {
        program.loaded = stamp(&self.file);
        let error = |e: String| format!("{}: {e}", self.file.display());
        let file = fs::read(&self.file).map_err(|e| error(e.to_string()))?;
        self.session.load(&file).map_err(error)
    }

    fn watch_file(&self) {
        while !self.is_over.load(Ordering::Relaxed) {
            let mut program = self.program.lock().unwrap();
            let now = stamp(&self.file);
            let is_newer = now.is_some() && now != program.loaded;
            if is_newer && program.follows && !program.is_held && self.session.state() != State::Off {
                self.shared.lock().unwrap().send(&Event::Loaded);
                if let Err(error) = self.load(&mut program) {
                    self.shared.lock().unwrap().send(&Event::Failed(error));
                }
            }
            let is_newer = is_newer && program.loaded != now;
            self.shared.lock().unwrap().tell(Event::Newer(is_newer));
            drop(program);
            thread::sleep(FILE_INTERVAL);
        }
    }

    fn show_screen(&self) {
        let (devices, mut picture, mut last) = (self.session.devices(), None::<Picture>, 0);
        self.shared.lock().unwrap().tell(Event::Follow(true));
        while !self.is_over.load(Ordering::Relaxed) {
            let change = devices.display.wait_change(last, STATE_INTERVAL);
            if let Some((width, height)) = devices.display.size()
                && picture.as_ref().is_none_or(|picture| picture.size() != (width, height))
            {
                let made = Picture::new(&domain(), width, height);
                let (flow, domain) = (made.flow(), made.domain());
                self.shared.lock().unwrap().tell(Event::Screen { width, height, flow, domain });
                picture = Some(made);
                last = change.wrapping_sub(1);
            }
            if change != last
                && let Some(picture) = &mut picture
            {
                picture.show(devices.display.picture());
            }
            last = change;
            let mut shared = self.shared.lock().unwrap();
            shared.tell(Event::Power(self.session.state() != State::Off));
            shared.tell(Event::Touch(devices.touch.is_used()));
            shared.tell(Event::Imu(devices.imu.is_used()));
            shared.tell(Event::SdSlot(devices.sd_card.is_used()));
            let card = devices.sd_card.shown();
            if let Some(event) = card.choice.and_then(|choice| card_event(&choice, card.has_card)) {
                shared.tell(event);
            }
            shared.tell(Event::SdProblem(card.problem.unwrap_or_default()));
            shared.tell(Event::Audio(devices.audio.is_used()));
            shared.tell(Event::Headphone(devices.audio.has_headphone()));
            let Heard { speaker, headphone } = devices.audio.heard();
            shared.tell(Event::Heard { speaker, headphone });
            shared.tell(Event::Brightness(devices.display.brightness()));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicU32;
    use std::time::Instant;

    use super::*;
    use crate::devices::Files;
    use crate::session::tests::file as program;

    const FOREVER: u32 = 0x6f;

    struct Test {
        dir: PathBuf,
        session: Arc<Session>,
        server: Option<Server>,
        stream: UnixStream,
        events: BufReader<UnixStream>,
    }

    impl Test {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let name = format!("devkit-view-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
            let dir = env::temp_dir().join(name);
            fs::create_dir(&dir).unwrap();
            let (file, socket) = (dir.join("app.sim"), dir.join("view"));
            fs::write(&file, program(&[FOREVER], b"")).unwrap();
            let session = Session::new(Arc::new(|_| {}), Files::default(), false).unwrap();
            let remote = Arc::new(Remote::new(session.clone()));
            let server = Some(View::serve(session.clone(), remote, &file, &socket).unwrap());
            session.load(&fs::read(&file).unwrap()).unwrap();
            let stream = UnixStream::connect(&socket).unwrap();
            let events = BufReader::new(stream.try_clone().unwrap());
            Self { dir, session, server, stream, events }
        }

        fn send(&mut self, request: Request) {
            writeln!(self.stream, "{request}").unwrap();
        }

        fn wait_for(&mut self, wanted: &Event) {
            let begin = Instant::now();
            while begin.elapsed() < Duration::from_secs(10) {
                let mut line = String::new();
                self.events.read_line(&mut line).unwrap();
                if line.trim_end().parse().as_ref() == Ok(wanted) {
                    return;
                }
            }
            panic!("no {wanted}");
        }

        fn build(&self, data: &[u8]) {
            fs::write(self.dir.join("app.sim"), program(&[FOREVER], data)).unwrap();
        }

        fn flash(&self) -> Vec<u8> {
            self.session.devices().flash.contents()[0x1000..0x1003].to_vec()
        }
    }

    impl Drop for Test {
        fn drop(&mut self) {
            self.session.quit();
            drop(self.server.take());
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn a_new_build_is_loaded_unless_it_is_not_to_be() {
        let mut test = Test::new();
        test.wait_for(&Event::Newer(false));
        test.build(b"one");
        test.wait_for(&Event::Loaded);
        test.send(Request::Follow(false));
        test.wait_for(&Event::Follow(false));
        assert_eq!(test.flash(), b"one");
        test.build(b"other");
        test.wait_for(&Event::Newer(true));
        assert_eq!(test.flash(), b"one");
        test.send(Request::Load);
        test.wait_for(&Event::Newer(false));
        assert_eq!(test.flash(), b"oth");
        test.send(Request::Hold(true));
        test.send(Request::Follow(true));
        test.wait_for(&Event::Follow(true));
        test.build(b"held back");
        test.wait_for(&Event::Newer(true));
        assert_eq!(test.flash(), b"oth");
        test.send(Request::Hold(false));
        test.wait_for(&Event::Loaded);
        test.wait_for(&Event::Newer(false));
        fs::write(test.dir.join("app.sim"), "damaged").unwrap();
        test.wait_for(&Event::Failed(format!("{}: not a file for the simulator", test.dir.join("app.sim").display())));
        assert_eq!(test.session.state(), State::Running);
    }

    #[test]
    fn a_build_waits_for_power() {
        let mut test = Test::new();
        test.wait_for(&Event::Power(true));
        test.send(Request::Power(false));
        test.wait_for(&Event::Power(false));
        test.build(b"new");
        test.wait_for(&Event::Newer(true));
        assert_eq!(test.session.state(), State::Off);
        test.send(Request::Power(true));
        test.wait_for(&Event::Power(true));
        assert_eq!((test.session.state(), &test.flash()[..]), (State::Running, &b"new"[..]));
    }

    #[test]
    fn cards_are_inserted_and_ejected() {
        let mut test = Test::new();
        let dir = test.dir.to_str().unwrap().to_string();
        let card = |is_inserted, access, path: &str| Event::SdCard { is_inserted, access, path: path.into() };
        test.send(Request::SdInsert { access: Access::ReadOnly, path: dir.clone() });
        test.wait_for(&card(true, Access::ReadOnly, &dir));
        test.send(Request::SdEject);
        test.wait_for(&card(false, Access::ReadOnly, &dir));
        let empty = format!("{dir}/empty.img");
        fs::write(&empty, "").unwrap();
        test.send(Request::SdInsert { access: Access::Discard, path: empty.clone() });
        test.wait_for(&Event::SdProblem(format!("{empty}: less than a block of 512 bytes")));
        assert_eq!(test.session.devices().sd_card.shown().choice.unwrap().path, Path::new(&empty));
    }

    #[test]
    fn headphones_are_put_in_and_taken_out() {
        let mut test = Test::new();
        test.wait_for(&Event::Headphone(false));
        test.send(Request::Headphone(true));
        test.wait_for(&Event::Headphone(true));
        test.session.execute("headphone_remove").unwrap();
        test.wait_for(&Event::Headphone(false));
    }

    #[test]
    fn what_cannot_be_done_is_told() {
        let mut test = Test::new();
        test.send(Request::Move { id: 0, x: 1, y: 1 });
        test.send(Request::Down { id: 0, x: 1, y: 1 });
        test.wait_for(&Event::Failed("the program uses no touch panel".into()));
        writeln!(test.stream, "jump").unwrap();
        test.wait_for(&Event::Failed("cannot read `jump`".into()));
    }
}
