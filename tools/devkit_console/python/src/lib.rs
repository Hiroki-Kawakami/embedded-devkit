/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The Python module `devkit_console`: a client of a console, and what prints
 * what it gets.
 */

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use devkit_console_protocol::decoder::Level;
use devkit_console_protocol::elf_file::ElfFile;
use devkit_console_protocol::reader::{Filter, Reader};
use devkit_console_protocol::symbols::Symbolizer;
use devkit_console_protocol::wire::{Lock, Request};
use devkit_console_protocol::{client, line, printer, wire};
use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// How long a Ctrl-C may take while something is waited for.
const SIGNAL_INTERVAL: Duration = Duration::from_millis(100);

create_exception!(devkit_console, ConsoleError, PyException);

fn error(error: impl ToString) -> PyErr {
    ConsoleError::new_err(error.to_string())
}

fn closed(e: io::Error) -> PyErr {
    match e.kind() {
        io::ErrorKind::InvalidData => error(e),
        _ => error("the connection is closed"),
    }
}

#[pyclass(frozen)]
struct Event(wire::Event);

#[pymethods]
impl Event {
    /// The id of the request that it is the answer to, if it is one. That of
    /// input is 0, which is only answered with an error.
    #[getter]
    fn answer(&self) -> Option<u32> {
        match self.0 {
            wire::Event::Answer { id, .. } => Some(id),
            _ => None,
        }
    }

    /// The text of an answer. Raises that of an error.
    fn result(&self) -> PyResult<&str> {
        self.ok().map(|answer| &answer.text[..])
    }

    /// The status of the program, if it is over.
    #[getter]
    fn ended(&self) -> Option<u8> {
        match self.0 {
            wire::Event::Ended { status, .. } => Some(status),
            _ => None,
        }
    }
}

impl Event {
    fn ok(&self) -> PyResult<&wire::Answer> {
        match &self.0 {
            wire::Event::Answer { result: Ok(answer), .. } => Ok(answer),
            wire::Event::Answer { result: Err(text), .. } => Err(error(text)),
            _ => Err(PyValueError::new_err("it is no answer")),
        }
    }
}

/// A command as it is written. Raises an error if it cannot be one.
#[pyclass]
struct Line(line::Line);

#[pymethods]
impl Line {
    #[new]
    fn new(text: &str) -> PyResult<Self> {
        line::Line::parse(text).map(Self).map_err(error)
    }
}

#[pyclass]
struct Client(client::Client, PathBuf);

#[pymethods]
impl Client {
    /// Raises an OSError if nobody listens at `path`.
    #[new]
    fn new(py: Python, path: PathBuf) -> PyResult<Self> {
        let client = py.detach(|| client::Client::connect(&path)).map_err(|e| match e.kind() {
            io::ErrorKind::InvalidData => error(e),
            _ => e.into(),
        })?;
        Ok(Self(client, path))
    }

    /// Where it is connected to, for another client.
    #[getter]
    fn path(&self) -> &Path {
        &self.1
    }

    /// The next event, or None if there is none within `timeout` seconds. Waits
    /// for it without a `timeout`.
    #[pyo3(signature = (timeout=None))]
    fn next(&mut self, py: Python, timeout: Option<f64>) -> PyResult<Option<Event>> {
        let step = match timeout {
            Some(seconds) => Duration::try_from_secs_f64(seconds).map_err(|e| PyValueError::new_err(e.to_string()))?,
            None => SIGNAL_INTERVAL,
        };
        loop {
            let event = py.detach(|| self.0.next_timeout(step)).map_err(closed)?;
            if event.is_some() || timeout.is_some() {
                return Ok(event.map(Event));
            }
            py.check_signals()?;
        }
    }

    /// The text of the answer to the request `id`. Keeps the events before it for `next`.
    fn answer(&mut self, py: Python, id: u32) -> PyResult<String> {
        loop {
            match py.detach(|| self.0.answer_timeout(id, SIGNAL_INTERVAL)).map_err(closed)? {
                Some(answer) => return answer.map(|answer| answer.text).map_err(error),
                None => py.check_signals()?,
            }
        }
    }

    /// Asks for all events from now on. This and the others that return an id
    /// do not wait for the answer.
    fn subscribe(&mut self) -> PyResult<u32> {
        self.0.start_subscribe().map_err(closed)
    }

    /// Asks for something that `Printer.learn` needs to know what the command
    /// takes, or returns None once that is known.
    fn ask(&mut self, line: &Line) -> PyResult<Option<u32>> {
        line.0.question().map(|call| self.0.start_command(call)).transpose().map_err(closed)
    }

    /// Gives the command, once what it takes is known.
    fn command(&mut self, line: &Line) -> PyResult<u32> {
        self.0.start_command(line.0.call().clone()).map_err(closed)
    }

    /// Keeps others from sending, or answers an error if one does so already,
    /// but with `wait`, only once it does not any more.
    #[pyo3(signature = (*, wait=false))]
    fn lock_script(&mut self, wait: bool) -> PyResult<u32> {
        self.0.start_lock(Lock::Script, wait).map_err(closed)
    }

    /// As `lock_script`, while the flash is written. With `close`, nobody has
    /// the port open.
    #[pyo3(signature = (*, close))]
    fn lock_flash(&mut self, close: bool) -> PyResult<u32> {
        self.0.start_lock(Lock::Flash { close }, false).map_err(closed)
    }

    fn unlock(&self) -> PyResult<()> {
        self.0.send(&Request::Unlock).map_err(closed)
    }

    /// Starts the program, if it waits for its clients.
    fn start(&self) -> PyResult<()> {
        self.0.send(&Request::Start).map_err(closed)
    }

    /// Ends the connection, also for each `input`.
    fn close(&self) {
        self.0.close();
    }

    /// What sends the standard input, also from another thread.
    fn input(&self) -> PyResult<Input> {
        self.0.sender().map(Input).map_err(closed)
    }
}

#[pyclass(frozen)]
struct Input(client::Sender);

#[pymethods]
impl Input {
    fn send(&self, py: Python, bytes: Vec<u8>) -> PyResult<()> {
        py.detach(|| self.0.send(&Request::Input(bytes))).map_err(closed)
    }
}

/// Makes the events of a program text. `elf` is its ELF file, which may be built
/// again meanwhile. `level` is the least severe one that is shown.
#[pyclass]
struct Printer(printer::Printer<Vec<u8>>);

#[pymethods]
impl Printer {
    #[new]
    #[pyo3(signature = (elf, symbolizer, *, color=false, level=None, module="", logs=true, output=true))]
    fn new(
        elf: PathBuf, symbolizer: PathBuf, color: bool, level: Option<&str>, module: &str, logs: bool, output: bool,
    ) -> PyResult<Self> {
        let named = |name: &str| Level::ALL.into_iter().find(|level| level.name().eq_ignore_ascii_case(name));
        let level = level.map(|name| named(name).ok_or_else(|| PyValueError::new_err(format!("no level `{name}`"))));
        let filter =
            Filter { level: level.transpose()?, module: module.into(), hides_logs: !logs, hides_output: !output };
        let reader = Reader::with_file(ElfFile::new(elf), Symbolizer::new(symbolizer));
        Ok(Self(printer::Printer::new(Vec::new(), reader, color).with_filter(filter)))
    }

    /// What to write for the event.
    fn event<'py>(&mut self, py: Python<'py>, event: &Event) -> PyResult<Bound<'py, PyBytes>> {
        self.0.event(&event.0)?;
        Ok(PyBytes::new(py, &std::mem::take(self.0.out())))
    }

    /// Takes the answer to `Client.ask`. Raises an error if the line is not what
    /// the command takes, or the ELF file is not known to be that of the program,
    /// as `event` was told.
    fn learn(&self, line: &mut Line, answer: &Event) -> PyResult<()> {
        line.0.learn(answer.ok()?, self.0.decoder().running()).map_err(error)
    }

    /// What to show of the answer to `Client.command`, whose data is written to
    /// the file in the line, if there is one.
    fn answer(&self, line: &Line, answer: &Event) -> PyResult<String> {
        let answer = answer.ok()?;
        line.0.save(answer).map_err(error)?;
        Ok(line.0.show(answer, self.0.decoder().running()))
    }

    /// `text` on a line of its own.
    fn notice<'py>(&mut self, py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyBytes>> {
        self.0.notice(text)?;
        Ok(PyBytes::new(py, &std::mem::take(self.0.out())))
    }
}

#[pymodule]
fn devkit_console(m: &Bound<PyModule>) -> PyResult<()> {
    m.add("ConsoleError", m.py().get_type::<ConsoleError>())?;
    m.add_class::<Client>()?;
    m.add_class::<Input>()?;
    m.add_class::<Event>()?;
    m.add_class::<Line>()?;
    m.add_class::<Printer>()
}
