/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The simulator without a window. See docs/simulator.md.
 */

use std::fs::{File, OpenOptions, TryLockError};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use devkit_simulator::control::Exit;
use devkit_simulator::gdb::Gdb;
use devkit_simulator::operator::Operator;
use devkit_simulator::remote::Remote;
use devkit_simulator::session::{Session, State};

const USAGE: &str = "\
usage: devkit-simulator [options] <file>

  --flash PATH       keep the contents of the flash in this file
  --control PATH     a Unix socket to make, which takes commands
  --script PATH      carry out the commands in this file, and stop; implies
                     --skip-idle
  --timeout SECONDS  stop after this time, with exit status 124
  --skip-idle        do not wait for the time that the program only waits for
  --gdb PORT         halt at the start, and wait for GDB at this port";

const TIMEOUT_STATUS: u8 = 124;

#[derive(Default)]
struct Options {
    file: PathBuf,
    flash: Option<PathBuf>,
    control: Option<PathBuf>,
    timeout: Option<Duration>,
    skip_idle: bool,
    script: Option<PathBuf>,
    gdb: Option<u16>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let (mut options, mut file) = (Options::default(), None);
    while let Some(arg) = args.next() {
        if !arg.starts_with("--") {
            if file.replace(arg).is_some() {
                return Err("there is more than one file".into());
            }
            continue;
        }
        if arg == "--skip-idle" {
            options.skip_idle = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
        match arg.as_str() {
            "--flash" => options.flash = Some(value.into()),
            "--control" => options.control = Some(value.into()),
            "--script" => options.script = Some(value.into()),
            "--gdb" => {
                options.gdb = Some(value.parse().map_err(|_| format!("--gdb: `{value}` is not a port"))?);
            }
            "--timeout" => {
                let seconds = value.parse().ok().and_then(|s| Duration::try_from_secs_f64(s).ok());
                options.timeout = Some(seconds.ok_or_else(|| format!("--timeout: `{value}` is not a time"))?);
            }
            _ => return Err(format!("there is no option {arg}")),
        }
    }
    options.file = file.ok_or("which file?")?.into();
    Ok(options)
}

/// Locked until the process ends.
fn open_flash(path: &PathBuf) -> Result<File, String> {
    let error = |e: std::io::Error| format!("{}: {e}", path.display());
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map_err(error)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(format!("{}: another simulator uses it", path.display())),
        Err(TryLockError::Error(e)) => Err(error(e)),
    }
}

fn run(options: &Options) -> Result<ExitCode, String> {
    let error = |e: String| format!("{}: {e}", options.file.display());
    let file = std::fs::read(&options.file).map_err(|e| error(e.to_string()))?;
    let read = |path| std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", PathBuf::from(path).display()));
    let script = options.script.as_ref().map(|path| Ok::<_, String>((path, read(path)?))).transpose()?;
    let flash = options.flash.as_ref().map(open_flash).transpose()?;
    let skip_idle = options.skip_idle || script.is_some();
    let session = Session::new(Arc::new(Mutex::new(std::io::stdout())), flash, skip_idle)?;
    let _gdb = match options.gdb {
        Some(port) => {
            let gdb = Gdb::listen(port, session.clone())?;
            eprintln!("simulator: waits for GDB: target remote :{}", gdb.port());
            Some(gdb)
        }
        None => None,
    };
    let _remote = options.control.as_deref().map(|path| Remote::listen(path, session.clone())).transpose()?;
    if let Some((path, text)) = script {
        let mut operator = Operator::new(&session);
        session.load(&file).map_err(error)?;
        let (sender, result) = channel();
        return thread::scope(|scope| {
            scope.spawn(move || sender.send(operator.run(&text)));
            let result = match options.timeout {
                Some(timeout) => result.recv_timeout(timeout).ok(),
                None => result.recv().ok(),
            };
            let Some(result) = result else { return Ok(time_out(&session)) };
            stop(&session);
            result.map(|()| ExitCode::SUCCESS).map_err(|e| format!("{}: {e}", path.display()))
        });
    }
    session.load(&file).map_err(error)?;
    match session.wait(options.timeout) {
        State::Ended(Exit::Fault(what)) => Err(what),
        State::Ended(Exit::Status(status)) => Ok(ExitCode::from(status as u8)),
        State::Ended(Exit::Reset | Exit::Interrupted) | State::Quit => Ok(ExitCode::SUCCESS),
        State::Starting | State::Running => Ok(time_out(&session)),
    }
}

fn stop(session: &Session) {
    session.quit();
    session.wait(None);
}

fn time_out(session: &Session) -> ExitCode {
    stop(session);
    eprintln!("simulator: stopped after the timeout");
    ExitCode::from(TIMEOUT_STATUS)
}

fn main() -> ExitCode {
    let options = match options(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("simulator: {error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    run(&options).unwrap_or_else(|error| {
        eprintln!("simulator: {error}");
        ExitCode::FAILURE
    })
}
