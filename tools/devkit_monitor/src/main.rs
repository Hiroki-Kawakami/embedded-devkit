/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Shows and controls the program on a board or in the simulator. See
 * docs/console.md.
 */

use std::fs::File;
use std::io::{IsTerminal, Write};
use std::os::fd::{FromRawFd, RawFd};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use devkit_console::client::Client;

use elf::ElfFile;
use port::{Port, Wanted};

mod elf;
mod lend;
mod plain;
mod port;
mod script;
mod serve;
mod tui;

const USAGE: &str = "\
usage: devkit-monitor <command> [options]

  monitor            show the program
  script FILE        carry out the commands in this file
  cmd LINE...        carry out these commands
  lend               keep the port free, from `ready` on stdout to the end of
                     stdin; says `none` if there is no port
  serve              share the port; the others start this

  --port NAME        the serial port, by its path or the serial number of its
                     device; `serve` takes a path
  --usb VID:PID,...  what the port may be of, without --port
  --socket PATH      that of a simulator, instead of a port
  --elf PATH         the program, for the text of its logs
  --plain            print lines, also in a terminal
  --wait             wait for the port, and for others who use it
  --start            start the program of the simulator
  --ready-fd N       write a line there once connected
  --shared           with `lend`, the port is not needed itself";

/// How long `--wait` waits for the port.
const PORT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Options {
    wanted: Wanted,
    socket: Option<PathBuf>,
    elf: Option<PathBuf>,
    plain: bool,
    wait: bool,
    start: bool,
    ready_fd: Option<RawFd>,
    shared: bool,
    args: Vec<String>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        while let Some(arg) = args.next() {
            if arg == "--" {
                options.args.extend(args);
                break;
            }
            let flag = match arg.as_str() {
                "--plain" => &mut options.plain,
                "--wait" => &mut options.wait,
                "--start" => &mut options.start,
                "--shared" => &mut options.shared,
                _ if !arg.starts_with("--") => {
                    options.args.push(arg);
                    continue;
                }
                _ => {
                    let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
                    match arg.as_str() {
                        "--port" => options.wanted.name = Some(value),
                        "--usb" => options.wanted.usb = value.split(',').map(str::parse).collect::<Result<_, _>>()?,
                        "--socket" => options.socket = Some(value.into()),
                        "--elf" => options.elf = Some(value.into()),
                        "--ready-fd" => {
                            let fd = value.parse().map_err(|_| format!("--ready-fd: `{value}` is not a number"))?;
                            options.ready_fd = Some(fd);
                        }
                        _ => return Err(format!("there is no option {arg}")),
                    }
                    continue;
                }
            };
            *flag = true;
        }
        Ok(options)
    }

    fn connect(&self) -> Result<Client, String> {
        if let Some(socket) = &self.socket {
            return Client::connect(socket).map_err(|_| "the simulator does not run".into());
        }
        let timeout = if self.wait { PORT_TIMEOUT } else { Duration::ZERO };
        Port::wait_for(&self.wanted, Some(timeout))?.connect()
    }

    fn elf(&self) -> ElfFile {
        ElfFile::new(self.elf.clone())
    }

    fn tell_ready(&self) {
        if let Some(fd) = self.ready_fd {
            // Whoever started this opened it for this.
            let _ = unsafe { File::from_raw_fd(fd) }.write_all(b"ready\n");
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    if matches!(command.as_str(), "" | "help" | "--help" | "-h") {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    let options = Options::parse(args)?;
    match (command.as_str(), &options.args[..]) {
        ("monitor", []) if options.plain || !std::io::stdout().is_terminal() || !std::io::stdin().is_terminal() => {
            plain::run(&options)
        }
        ("monitor", []) => tui::run(&options),
        ("script", [file]) => script::run_file(&options, file),
        ("cmd", lines @ [_, ..]) => script::run_lines(&options, lines),
        ("lend", []) => lend::run(&options),
        ("serve", []) => {
            serve::serve(options.wanted.name.as_deref().ok_or("serve needs --port")?);
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        eprintln!("monitor: {error}");
        ExitCode::FAILURE
    })
}
