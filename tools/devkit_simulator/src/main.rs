/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The simulator without a window. See docs/simulator.md.
 */

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use devkit_simulator::devices::{Exit, FlashFile};
use devkit_simulator::elf::Elf;
use devkit_simulator::machine::{Config, Machine};
use devkit_simulator::remote::Remote;

const USAGE: &str = "\
usage: devkit-simulator [options] <elf>

  --isa ISA                  the extensions of the harts (default: rv32imafc)
  --cores N                  the number of harts (default: 1)
  --ram ADDRESS:SIZE         memory; can be given several times
  --flash ADDRESS:SIZE:FILE  the flash, whose contents are kept in the file
  --control PATH             a Unix socket to make, which takes commands
  --timeout SECONDS          stop after this time, with exit status 124";

const TIMEOUT_STATUS: u8 = 124;

struct Options {
    config: Config,
    elf: String,
    control: Option<PathBuf>,
    timeout: Option<Duration>,
}

fn number(text: &str) -> Result<usize, String> {
    let parsed = match text.strip_prefix("0x") {
        Some(hex) => usize::from_str_radix(hex, 16),
        None => text.parse(),
    };
    parsed.map_err(|_| format!("`{text}` is not a number"))
}

fn address(text: &str) -> Result<u32, String> {
    number(text)?.try_into().map_err(|_| format!("`{text}` is not an address of 32 bits"))
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let output = Arc::new(Mutex::new(std::io::stdout()));
    let mut config = Config { isa: "rv32imafc".parse()?, cores: 1, ram: Vec::new(), flash: None, output };
    let (mut elf, mut control, mut timeout) = (None, None, None);
    while let Some(arg) = args.next() {
        if !arg.starts_with("--") {
            if elf.replace(arg).is_some() {
                return Err("there is more than one ELF".into());
            }
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
        match arg.as_str() {
            "--isa" => config.isa = value.parse()?,
            "--cores" => config.cores = number(&value)?,
            "--ram" => {
                let (start, len) = value.split_once(':').ok_or("--ram: expected ADDRESS:SIZE")?;
                config.ram.push((address(start)?, number(len)?));
            }
            "--flash" => {
                let mut parts = value.splitn(3, ':');
                let (Some(start), Some(len), Some(path)) = (parts.next(), parts.next(), parts.next()) else {
                    return Err("--flash: expected ADDRESS:SIZE:FILE".into());
                };
                config.flash = Some((address(start)?, Arc::new(FlashFile::open(Path::new(path), number(len)?)?)));
            }
            "--control" => control = Some(value.into()),
            "--timeout" => {
                let seconds = value.parse().ok().and_then(|s| Duration::try_from_secs_f64(s).ok());
                timeout = Some(seconds.ok_or_else(|| format!("--timeout: `{value}` is not a time"))?);
            }
            _ => return Err(format!("there is no option {arg}")),
        }
    }
    if config.cores == 0 {
        return Err("--cores: there has to be one".into());
    }
    Ok(Options { config, elf: elf.ok_or("which ELF?")?, control, timeout })
}

fn run(options: &Options) -> Result<ExitCode, String> {
    let data = std::fs::read(&options.elf).map_err(|e| format!("{}: {e}", options.elf))?;
    let elf = Elf::parse(&data).map_err(|e| format!("{}: {e}", options.elf))?;
    let remote = options.control.as_deref().map(Remote::listen).transpose()?;
    let end = options.timeout.map(|t| Instant::now() + t);
    loop {
        let machine = Machine::new(&options.config)?;
        machine.load(&elf)?;
        if let Some(remote) = &remote {
            remote.attach(machine.panel().clone());
        }
        match machine.run(elf.entry, end.map(|e| e.saturating_duration_since(Instant::now()))) {
            Exit::Status(status) => return Ok(ExitCode::from(status as u8)),
            Exit::Reset => {}
            Exit::Fault(what) => return Err(what),
            Exit::Timeout => {
                eprintln!("simulator: stopped after the timeout");
                return Ok(ExitCode::from(TIMEOUT_STATUS));
            }
        }
    }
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
