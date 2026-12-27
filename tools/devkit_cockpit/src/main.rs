/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The window of a program that runs on a board or in the simulator. The CLI
 * starts it: see docs/cockpit.md.
 */

use std::path::PathBuf;
use std::process::ExitCode;

use devkit_console_protocol::decoder::Level;
use devkit_console_protocol::elf_file::ElfFile;
use devkit_console_protocol::reader::{Filter, Reader};
use devkit_console_protocol::symbols::Symbolizer;
use lorius::{kit, run, window};

use crate::app::App;
use crate::connection::Connection;
use crate::settings::Settings;

mod app;
mod connection;
mod journal;
mod log;
mod settings;

const USAGE: &str = "\
usage: devkit-cockpit --socket PATH --elf PATH --symbolizer PATH --title TEXT
                      [--level LEVEL] [--module TEXT] [--no-logs] [--no-output]
                      [--asks-reset]

Prints `ready` once it misses nothing of what the program sends. The options
from --level on are what the log shows at first. With --asks-reset, prints `reset`
to have the board reset, and reads a line once that is done: an error, or nothing.";

struct Options {
    socket: PathBuf,
    elf: PathBuf,
    symbolizer: PathBuf,
    title: String,
    filter: Filter,
    asks_reset: bool,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let names = ["--socket", "--elf", "--symbolizer", "--title"];
    let mut values = names.map(|_| None);
    let mut filter = Filter::default();
    let mut asks_reset = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-logs" => filter.hides_logs = true,
            "--asks-reset" => asks_reset = true,
            "--no-output" => filter.hides_output = true,
            _ => {
                let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
                if arg == "--level" {
                    let level = Level::ALL.into_iter().find(|level| level.name().eq_ignore_ascii_case(&value));
                    filter.level = Some(level.ok_or_else(|| format!("there is no level {value}"))?);
                } else if arg == "--module" {
                    filter.module = value;
                } else {
                    let at = names.iter().position(|name| *name == arg);
                    values[at.ok_or_else(|| format!("there is no option {arg}"))?] = Some(value);
                }
            }
        }
    }
    let [Some(socket), Some(elf), Some(symbolizer), Some(title)] = values else {
        return Err("an option is missing".into());
    };
    Ok(Options { socket: socket.into(), elf: elf.into(), symbolizer: symbolizer.into(), title, filter, asks_reset })
}

fn show(options: Options) -> Result<(), String> {
    let reader = Reader::with_file(ElfFile::new(options.elf), Symbolizer::new(options.symbolizer));
    let connection = Connection::open(&options.socket, reader, options.asks_reset)?;
    println!("ready");
    let Options { title, filter, .. } = options;
    run(move |app| {
        if let Err(error) = kit::load_fonts(app) {
            eprintln!("cockpit: fonts: {error}");
        }
        let content = App { title: title.clone(), connection: connection.into(), settings: Settings::load(), filter };
        app.open(window(title, content).size(1080.0, 720.0).min_size(640.0, 320.0));
    })
    .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let options = match options(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("cockpit: {error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match show(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("cockpit: {error}");
            ExitCode::FAILURE
        }
    }
}
