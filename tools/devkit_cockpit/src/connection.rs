/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The program behind a socket: what it sends, and what is sent to it. All that
 * takes time is on threads of its own.
 */

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc::{self, channel};
use std::thread;

use devkit_console_protocol::call::Call;
use devkit_console_protocol::client::{self, Client};
use devkit_console_protocol::packet;
use devkit_console_protocol::reader::{Item, Reader};
use devkit_console_protocol::wire::{Event, Port, Request};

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

#[derive(Debug)]
pub enum Update {
    Items(Vec<Item>),
    State(State),
    /// What could not be done.
    Error(String),
    /// It is done, or could not be.
    Reset(Result<(), String>),
}

pub struct Connection {
    socket: PathBuf,
    /// Until `start`.
    incoming: Mutex<Option<(Client, Reader)>>,
    input: client::Sender,
    asks_reset: bool,
}

fn connect(socket: &Path) -> Result<Client, String> {
    Client::connect(socket).map_err(|e| format!("{}: {e}", socket.display()))
}

impl Connection {
    /// Nothing that the program sends from now on is missed. With `asks_reset`,
    /// the CLI resets the board, and otherwise a command.
    pub fn open(socket: &Path, reader: Reader, asks_reset: bool) -> Result<Self, String> {
        let mut client = connect(socket)?;
        client.subscribe()?;
        let input = client.sender().map_err(|e| e.to_string())?;
        Ok(Self { socket: socket.into(), incoming: Mutex::new(Some((client, reader))), input, asks_reset })
    }

    /// Has `send` get everything, until it returns false. Only once.
    pub fn start(&self, send: impl Fn(Update) -> bool + Clone + Send + 'static) -> Resets {
        if let Some((client, reader)) = self.incoming.lock().unwrap().take() {
            let send = send.clone();
            thread::spawn(move || read(client, reader, send));
        }
        let (sender, resets) = channel();
        let (socket, asks_reset) = (self.socket.clone(), self.asks_reset);
        thread::spawn(move || {
            for () in resets {
                let result = if asks_reset { reset_by_cli() } else { reset_by_command(&socket) };
                if !send(Update::Reset(result)) {
                    return;
                }
            }
        });
        Resets(sender)
    }

    /// Gives the program a line on its standard input.
    pub fn input(&self, line: &str) -> Result<(), String> {
        let bytes = format!("{line}\n").into_bytes();
        self.input.send(&Request::Input(bytes)).map_err(|_| "the connection is closed".into())
    }
}

fn read(mut client: Client, mut reader: Reader, send: impl Fn(Update) -> bool) {
    while let Ok(event) = client.next() {
        let items = reader.event(&event);
        let state = match &event {
            Event::Packet { kind: packet::STATUS, .. } => Some(State::Running),
            Event::Port(Port::Open) => Some(State::Waiting),
            Event::Port(Port::Gone) => Some(State::PortGone),
            Event::Port(Port::Flashing) => Some(State::Flashing),
            Event::Ended { text, .. } => Some(State::Ended(text.clone())),
            _ => items.iter().any(|item| matches!(item, Item::Calls(_))).then_some(State::Crashed),
        };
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

/// Resets on a connection of their own, as they do not wait for a command that
/// hangs on another.
#[derive(Clone)]
pub struct Resets(mpsc::Sender<()>);

impl Resets {
    /// `Update::Reset` tells the end.
    pub fn start(&self) {
        // Fails if the connection is closed, which the state tells.
        let _ = self.0.send(());
    }
}

fn reset_by_command(socket: &Path) -> Result<(), String> {
    connect(socket)?.command(Call::new("reset", Vec::new())).map(|_| ())
}

fn reset_by_cli() -> Result<(), String> {
    println!("reset");
    let mut answer = String::new();
    match io::stdin().read_line(&mut answer) {
        Ok(0) | Err(_) => Err("the CLI is gone, which resets the board".into()),
        Ok(_) if answer.trim().is_empty() => Ok(()),
        Ok(_) => Err(answer.trim().into()),
    }
}
