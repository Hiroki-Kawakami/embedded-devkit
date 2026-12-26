/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The monitor on the whole terminal.
 */

use std::io;
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use devkit_console::client;
use devkit_console::decoder::Decoder;
use devkit_console::wire::{Event, Port, Request};
use ratatui::Frame;
use ratatui::crossterm::event::{self, Event as Input, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};

use crate::Options;
use crate::elf::ElfFile;
use crate::plain::subscribe;
use view::{View, rows};

mod view;

/// At most one picture in this time, however much the program sends.
const FRAME_INTERVAL: Duration = Duration::from_millis(33);
const KEYS: &str = "Tab input  ^T view  ^L level  ^O module  ^F text  ^S pause  PgUp/PgDn  ^C quit";

enum Happened {
    Event(Event),
    Closed,
    Input(Input),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Command,
    Input,
    Module,
    Text,
}

impl Field {
    fn prompt(self) -> &'static str {
        match self {
            Self::Command => "command> ",
            Self::Input => "stdin> ",
            Self::Module => "module filter> ",
            Self::Text => "text filter> ",
        }
    }
}

struct App {
    sender: client::Sender,
    elf: ElfFile,
    decoder: Decoder,
    view: View,
    description: String,
    port: Option<Port>,
    ended: Option<u8>,
    is_closed: bool,
    field: Field,
    /// Where `Module` and `Text` go back to.
    last_field: Field,
    line: String,
    /// In characters.
    cursor: usize,
    sent: Vec<String>,
    /// Which of `sent` the line is.
    recalled: Option<usize>,
    next_id: u32,
    is_quitting: bool,
}

pub fn run(options: &Options) -> Result<ExitCode, String> {
    let mut client = options.connect()?;
    let mut elf = options.elf();
    let mut app = App {
        sender: client.sender().map_err(|e| e.to_string())?,
        decoder: elf.decoder(),
        elf,
        view: View::default(),
        description: client.description().into(),
        port: None,
        ended: None,
        is_closed: false,
        field: Field::Command,
        last_field: Field::Command,
        line: String::new(),
        cursor: 0,
        sent: Vec::new(),
        recalled: None,
        next_id: 1,
        is_quitting: false,
    };
    // Before anything is drawn.
    if !subscribe(&mut client, options)? {
        return Ok(ExitCode::FAILURE);
    }
    let (sender, happened) = channel();
    thread::spawn({
        let sender = sender.clone();
        move || {
            while let Ok(event) = client.next() {
                if sender.send(Happened::Event(event)).is_err() {
                    return;
                }
            }
            let _ = sender.send(Happened::Closed);
        }
    });
    let mut terminal = ratatui::try_init().map_err(|e| e.to_string())?;
    thread::spawn(move || read_input(&sender));
    let result = app.run(&happened, |app| terminal.draw(|frame| app.draw(frame)).map(|_| ()));
    ratatui::restore();
    result.map_err(|e| e.to_string())?;
    Ok(app.ended.unwrap_or(0).into())
}

fn read_input(sender: &Sender<Happened>) {
    while let Ok(input) = event::read() {
        if sender.send(Happened::Input(input)).is_err() {
            return;
        }
    }
}

impl App {
    fn run(&mut self, happened: &Receiver<Happened>, mut draw: impl FnMut(&mut Self) -> io::Result<()>) -> io::Result<()> {
        while !self.is_quitting {
            draw(self)?;
            let end = Instant::now() + FRAME_INTERVAL;
            let Ok(first) = happened.recv() else { break };
            self.happened(first);
            while let Ok(next) = happened.recv_timeout(end.saturating_duration_since(Instant::now())) {
                self.happened(next);
                if self.is_quitting || Instant::now() >= end {
                    break;
                }
            }
        }
        Ok(())
    }

    fn happened(&mut self, happened: Happened) {
        match happened {
            Happened::Event(event) => self.event(&event),
            Happened::Closed => {
                self.is_closed = true;
                self.view.notice("the connection is closed");
            }
            Happened::Input(Input::Key(key)) if key.kind != KeyEventKind::Release => self.key(key),
            Happened::Input(_) => {}
        }
    }

    fn event(&mut self, event: &Event) {
        self.elf.update(&mut self.decoder, event);
        match event {
            Event::Packet { kind, content } => {
                if let Some(message) = self.decoder.decode(*kind, content) {
                    self.view.message(message);
                }
            }
            Event::Raw(bytes) => self.view.text(bytes),
            Event::Damaged(count) => self.view.notice(&format!("{count} bytes were damaged")),
            Event::Lost(count) => self.view.lost(u64::from(*count)),
            Event::Port(port) => {
                if self.port != Some(*port) {
                    match port {
                        Port::Open => {}
                        Port::Gone => self.view.notice("the port is gone; waiting for it"),
                        // By whoever started this, if it was so from the start.
                        Port::Flashing if self.port.is_none() => {}
                        Port::Flashing => self.view.notice("the flash is being written"),
                    }
                }
                self.port = Some(*port);
            }
            Event::Ended { status, text } => {
                self.ended = Some(*status);
                self.view.notice(text);
            }
            Event::Answer { result: Ok(text), .. } if text.is_empty() => {}
            Event::Answer { result: Ok(text), .. } => self.view.notice(text),
            Event::Answer { result: Err(text), .. } => self.view.error(text),
            Event::Hello(_) => {}
        }
    }

    fn key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('c' | 'q') => self.is_quitting = true,
                KeyCode::Char('t') => self.view.next_stream(),
                KeyCode::Char('l') => self.view.next_level(),
                KeyCode::Char('s') => self.view.toggle_pause(),
                KeyCode::Char('o') => self.edit(Field::Module, self.view.module().into()),
                KeyCode::Char('f') => self.edit(Field::Text, self.view.pattern().into()),
                KeyCode::Char('u') => self.set_line(String::new()),
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::PageUp => self.view.scroll_page(-1),
            KeyCode::PageDown => self.view.scroll_page(1),
            KeyCode::Tab => {
                let next = if self.last_field == Field::Command { Field::Input } else { Field::Command };
                self.last_field = next;
                self.edit(next, String::new());
            }
            KeyCode::Esc => self.edit(self.last_field, String::new()),
            KeyCode::Enter => self.enter(),
            KeyCode::Up => self.recall(-1),
            KeyCode::Down => self.recall(1),
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(self.line.chars().count()),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.line.chars().count(),
            KeyCode::Backspace if self.cursor != 0 => {
                self.cursor -= 1;
                self.line.remove(self.at_cursor());
            }
            KeyCode::Delete if self.at_cursor() < self.line.len() => {
                self.line.remove(self.at_cursor());
            }
            KeyCode::Char(c) => {
                self.line.insert(self.at_cursor(), c);
                self.cursor += 1;
            }
            _ => {}
        }
    }

    /// In bytes.
    fn at_cursor(&self) -> usize {
        self.line.char_indices().nth(self.cursor).map_or(self.line.len(), |(at, _)| at)
    }

    fn set_line(&mut self, line: String) {
        self.cursor = line.chars().count();
        self.line = line;
    }

    fn edit(&mut self, field: Field, line: String) {
        self.field = field;
        self.recalled = None;
        self.set_line(line);
    }

    fn recall(&mut self, step: isize) {
        if self.field != self.last_field {
            return;
        }
        let at = self.recalled.unwrap_or(self.sent.len()).saturating_add_signed(step);
        self.recalled = (at < self.sent.len()).then_some(at);
        self.set_line(self.sent.get(at).cloned().unwrap_or_default());
    }

    fn enter(&mut self) {
        let line = std::mem::take(&mut self.line);
        self.cursor = 0;
        match self.field {
            Field::Module => self.view.set_module(line),
            Field::Text => self.view.set_pattern(line),
            Field::Command if line.trim().is_empty() => return,
            Field::Command => {
                self.view.typed(&format!("> {line}"));
                let id = self.next_id;
                self.next_id += 1;
                self.send(&Request::Command { id, line: line.clone() });
                self.remember(line);
            }
            Field::Input => {
                self.view.typed(&format!("< {line}"));
                self.send(&Request::Input(format!("{line}\n").into_bytes()));
                self.remember(line);
            }
        }
        self.field = self.last_field;
    }

    fn remember(&mut self, line: String) {
        self.recalled = None;
        if !line.is_empty() && self.sent.last() != Some(&line) {
            self.sent.push(line);
        }
    }

    fn send(&mut self, request: &Request) {
        if self.sender.send(request).is_err() {
            self.view.error("it is not connected any more");
        }
    }

    fn state(&self) -> &'static str {
        match (self.is_closed, self.ended, self.port) {
            (true, ..) => "closed",
            (_, Some(_), _) => "ended",
            (.., Some(Port::Gone)) => "waiting for the port",
            (.., Some(Port::Flashing)) => "flashing",
            _ => "connected",
        }
    }

    fn status(&self) -> String {
        let elf = match self.decoder.matches() {
            Some(true) => "ELF matches",
            Some(false) => "ELF of another build",
            None => "ELF not checked",
        };
        format!(" {} | {} | {elf} | {}", self.description, self.state(), self.view.status())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [body, status, input, keys] =
            Layout::vertical([Constraint::Min(1), Constraint::Length(1), Constraint::Length(1), Constraint::Length(1)])
                .areas(frame.area());
        frame.render_widget(ratatui::text::Text::from(self.view.lines(body.width, body.height)), body);
        frame.render_widget(Line::raw(self.status()).style(Style::new().reversed()), status);
        frame.render_widget(Line::raw(KEYS).dim(), keys);

        let prompt = self.field.prompt();
        let before = &self.line[..self.at_cursor()];
        let width = usize::from(input.width).saturating_sub(prompt.len() + 1).max(1);
        // The part with the cursor, if the line is longer than the terminal.
        let (first, column) = rows(before, width).last().map_or((0, 0), |row| (row.start, Span::raw(&before[row.clone()]).width()));
        let line = Line::from(vec![Span::styled(prompt, Color::Cyan), Span::raw(&self.line[first..])]);
        frame.render_widget(line, input);
        frame.set_cursor_position(Position::new(input.x + (prompt.len() + column) as u16, input.y));
    }
}
