/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The program behind a socket: what it sends, and what is sent to it. All that
 * takes time is on threads of its own.
 */

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, channel};
use std::sync::{Arc, Mutex};
use std::{fs, thread};

use devkit_console_protocol::call::Call;
use devkit_console_protocol::client::{self, Client};
use devkit_console_protocol::line::Line;
use devkit_console_protocol::packet;
use devkit_console_protocol::reader::{Item, Reader};
use devkit_console_protocol::schema::{self, HELP, Schema};
use devkit_console_protocol::wire::{Answer, Event, Lock, Port, Request};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum State {
    /// Nothing is known of a program yet.
    Waiting,
    Running,
    /// It reported a panic or a fault, and does nothing until a reset.
    Crashed,
    PortGone,
    Flashing,
    /// With why.
    Ended(String),
    /// For good.
    Closed,
}

/// What a command answered.
#[derive(Clone, PartialEq, Debug)]
pub struct Answered {
    pub text: String,
    /// The media type of the data.
    pub kind: Option<String>,
    pub data: Vec<u8>,
}

#[derive(Debug)]
pub enum Update {
    Items(Vec<Item>),
    State(State),
    /// What could not be done.
    Error(String),
    /// It is done, or could not be.
    Reset(Result<(), String>),
    Listed(Result<Vec<Schema>, String>),
    /// To the line of this number.
    Answered(u64, Result<Answered, String>),
    /// A line of a script is carried out, or could not be.
    ScriptLine(String, Result<Answered, String>),
    ScriptEnded(Result<(), String>),
}

/// What is carried out one after another.
pub enum Ask {
    /// Which commands there are.
    List,
    Line(u64, String),
    Script(PathBuf),
}

type MakeReader = Arc<dyn Fn() -> Reader + Send + Sync>;

pub struct Connection {
    socket: PathBuf,
    make_reader: MakeReader,
    /// Until `start`.
    incoming: Mutex<Option<Client>>,
    input: client::Sender,
}

fn connect(socket: &Path) -> Result<Client, String> {
    Client::connect(socket).map_err(|e| format!("{}: {e}", socket.display()))
}

impl Connection {
    /// Nothing that the program sends from now on is missed.
    pub fn open(socket: &Path, make_reader: impl Fn() -> Reader + Send + Sync + 'static) -> Result<Self, String> {
        let mut client = connect(socket)?;
        client.subscribe()?;
        let input = client.sender().map_err(|e| e.to_string())?;
        let make_reader = Arc::new(make_reader);
        Ok(Self { socket: socket.into(), make_reader, incoming: Mutex::new(Some(client)), input })
    }

    /// Has `send` get everything, until it returns false. Only once.
    pub fn start(&self, send: impl Fn(Update) -> bool + Clone + Send + 'static) -> Commands {
        if let Some(client) = self.incoming.lock().unwrap().take() {
            let (send, make_reader) = (send.clone(), self.make_reader.clone());
            thread::spawn(move || read(client, make_reader(), send));
        }
        // On a thread of their own, as they do not wait for a command that hangs.
        let (reset, resets) = channel();
        let (socket, tell) = (self.socket.clone(), send.clone());
        thread::spawn(move || resets.into_iter().all(|()| tell(Update::Reset(reset_by_command(&socket)))));
        let (ask, asked) = channel();
        let (socket, make_reader) = (self.socket.clone(), self.make_reader.clone());
        thread::spawn(move || asked.into_iter().all(|ask| carry_out(ask, &socket, &make_reader, &send)));
        Commands { ask, reset }
    }

    /// Gives the program a line on its standard input.
    pub fn input(&self, line: &str) -> Result<(), String> {
        let bytes = format!("{line}\n").into_bytes();
        self.input.send(&Request::Input(bytes)).map_err(|_| "the connection is closed".into())
    }
}

fn read(mut client: Client, mut reader: Reader, send: impl Fn(Update) -> bool) {
    let mut has_status = false;
    while let Ok(event) = client.next() {
        let items = reader.event(&event);
        let state = match &event {
            Event::Packet { kind: packet::STATUS, .. } => Some(State::Running),
            // A new connection is told of the status first, and then of the port.
            Event::Port(Port::Open) => (!has_status).then_some(State::Waiting),
            Event::Port(Port::Gone) => Some(State::PortGone),
            Event::Port(Port::Flashing) => Some(State::Flashing),
            Event::Ended { text, .. } => Some(State::Ended(text.clone())),
            _ => items.iter().any(|item| matches!(item, Item::Calls(_))).then_some(State::Crashed),
        };
        match &event {
            Event::Packet { kind: packet::STATUS, .. } => has_status = true,
            Event::Port(Port::Gone | Port::Flashing) => has_status = false,
            _ => {}
        }
        // The answers to what is typed are only errors.
        let error = match &event {
            Event::Answer { result: Err(error), .. } => Some(error.clone()),
            _ => None,
        };
        let items = Some(items).filter(|items| !items.is_empty());
        let updates = [items.map(Update::Items), state.map(Update::State), error.map(Update::Error)];
        if !updates.into_iter().flatten().all(&send) {
            return;
        }
    }
    send(Update::State(State::Closed));
}

/// Whoever drops the last clone ends the threads.
#[derive(Clone)]
pub struct Commands {
    ask: mpsc::Sender<Ask>,
    reset: mpsc::Sender<()>,
}

impl Commands {
    pub fn ask(&self, ask: Ask) {
        let _ = self.ask.send(ask);
    }

    /// The `reset` of the program or the simulator. `Update::Reset` tells the end.
    pub fn reset(&self) {
        let _ = self.reset.send(());
    }
}

fn reset_by_command(socket: &Path) -> Result<(), String> {
    connect(socket)?.command(Call::new("reset", Vec::new())).map(|_| ())
}

struct Session {
    client: Client,
    /// Knows which program answers.
    reader: Reader,
}

impl Session {
    fn open(socket: &Path, reader: Reader) -> Result<Self, String> {
        let mut client = connect(socket)?;
        // For the status of the program, which tells which one it is.
        client.subscribe()?;
        Ok(Self { client, reader })
    }

    fn command(&mut self, call: Call) -> Result<Answer, String> {
        let closed = |e: std::io::Error| format!("the connection is closed: {e}");
        let wanted = self.client.start_command(call).map_err(closed)?;
        loop {
            match self.client.next().map_err(closed)? {
                Event::Answer { id, result } if id == wanted => return result,
                event => drop(self.reader.event(&event)),
            }
        }
    }

    fn list(&mut self) -> Result<Vec<Schema>, String> {
        let answer = self.command(Call::new(HELP.name, Vec::new()))?;
        let commands = schema::commands(&answer.data, self.reader.decoder().running());
        commands.ok_or_else(|| "the program that runs is not that of the ELF file".into())
    }

    fn line(&mut self, text: &str) -> Result<Answered, String> {
        let mut line = Line::parse(text)?;
        while let Some(question) = line.question() {
            let answer = self.command(question)?;
            line.learn(&answer, self.reader.decoder().running())?;
        }
        let answer = self.command(line.call().clone())?;
        line.save(&answer)?;
        let kind = line.data().map(String::from);
        let is_text = |kind: &str| kind.starts_with("text/") || kind == schema::COMMANDS_TYPE;
        let shows_data = kind.as_deref().is_none_or(is_text);
        let text = if shows_data { line.show(&answer, self.reader.decoder().running()) } else { answer.text };
        Ok(Answered { text, kind, data: answer.data })
    }
}

fn carry_out(ask: Ask, socket: &Path, make_reader: &MakeReader, send: &impl Fn(Update) -> bool) -> bool {
    let session = Session::open(socket, make_reader());
    match ask {
        Ask::List => send(Update::Listed(session.and_then(|mut session| session.list()))),
        Ask::Line(number, text) => send(Update::Answered(number, session.and_then(|mut session| session.line(&text)))),
        Ask::Script(path) => {
            let result = session.and_then(|mut session| script(&mut session, &path, send));
            send(Update::ScriptEnded(result))
        }
    }
}

/// Whether there is no command in it.
pub fn is_blank(line: &str) -> bool {
    line.trim().is_empty() || line.trim_start().starts_with('#')
}

/// Up to a `quit`, which here only ends the script.
fn script(session: &mut Session, path: &Path, send: &impl Fn(Update) -> bool) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    session.client.lock(Lock::Script, false)?;
    for (number, line) in text.lines().enumerate() {
        if line.trim() == "quit" {
            break;
        }
        if is_blank(line) {
            continue;
        }
        let result = session.line(line);
        let error = result.as_ref().err().map(|error| format!("line {}: {error}", number + 1));
        if !send(Update::ScriptLine(line.trim().into(), result)) {
            break;
        }
        if let Some(error) = error {
            return Err(error);
        }
    }
    Ok(())
}
