/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The window of a program that runs on a board or in the simulator. The CLI
 * starts it: see docs/cockpit.md.
 */

use std::io::{self, BufReader};
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;

use devkit_console_protocol::decoder::Level;
use devkit_console_protocol::elf_file::ElfFile;
use devkit_console_protocol::reader::{Filter, Reader};
use devkit_console_protocol::symbols::Symbolizer;
use lorius::{kit, run, window};

use crate::app::{About, App};
use crate::cli::Cli;
use crate::connection::Connection;
use crate::device::Case;
use crate::settings::Settings;
use crate::simulator::Simulator;

mod app;
mod bar;
mod builds;
mod cli;
mod commands;
mod connection;
mod device;
mod journal;
mod log;
mod look;
mod rail;
mod report;
mod settings;
mod simulator;
mod sound;
mod styled;

const USAGE: &str = "\
usage: devkit-cockpit --socket PATH --elf PATH --symbolizer PATH --title TEXT
                      [--subtitle TEXT] [--device NAME] [--fact NAME=VALUE]..
                      [--view PATH [--case PATH]] [--asks-reset]
                      [--level LEVEL] [--module TEXT] [--no-logs] [--no-output]

Prints `ready` once it misses nothing of what the program sends, and then what
is to be done, in a line: `run`, `download`, or with --asks-reset, `reset`. Reads
how that goes. --view is the socket for the screen of a simulator, and --case an
SVG file to show around it. The options from --level on are what the log shows
at first.";

#[derive(Default)]
struct Options {
    socket: PathBuf,
    elf: PathBuf,
    symbolizer: PathBuf,
    about: About,
    view: Option<PathBuf>,
    case: Option<PathBuf>,
    filter: Filter,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    let (about, filter) = (&mut options.about, &mut options.filter);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-logs" => filter.hides_logs = true,
            "--no-output" => filter.hides_output = true,
            "--asks-reset" => about.asks_reset = true,
            _ => {
                let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
                match arg.as_str() {
                    "--socket" => options.socket = value.into(),
                    "--elf" => options.elf = value.into(),
                    "--symbolizer" => options.symbolizer = value.into(),
                    "--title" => about.title = value,
                    "--subtitle" => about.subtitle = value,
                    "--device" => about.device = Some(value),
                    "--fact" => {
                        let (name, value) = value.split_once('=').ok_or("--fact needs NAME=VALUE")?;
                        about.facts.push((name.into(), value.into()));
                    }
                    "--view" => options.view = Some(value.into()),
                    "--case" => options.case = Some(value.into()),
                    "--level" => {
                        let level = Level::ALL.into_iter().find(|level| level.name().eq_ignore_ascii_case(&value));
                        filter.level = Some(level.ok_or_else(|| format!("there is no level {value}"))?);
                    }
                    "--module" => filter.module = value,
                    _ => return Err(format!("there is no option {arg}")),
                }
            }
        }
    }
    let needed = [&options.socket, &options.elf, &options.symbolizer];
    if needed.iter().any(|path| path.as_os_str().is_empty()) || options.about.title.is_empty() {
        return Err("an option is missing".into());
    }
    Ok(options)
}

fn show(options: Options) -> Result<(), String> {
    let Options { socket, elf, symbolizer, mut about, view, case, filter } = options;
    let make_reader = move || Reader::with_file(ElfFile::new(elf.clone()), Symbolizer::new(symbolizer.clone()));
    let connection = Connection::open(&socket, make_reader)?;
    let simulator = view.map(|path| Simulator::connect(&path)).transpose()?;
    about.case = case.and_then(|path| Case::load(&path).inspect_err(|error| eprintln!("cockpit: {error}")).ok());
    println!("ready");
    run(move |app| {
        if let Err(error) = kit::load_fonts(app) {
            eprintln!("cockpit: fonts: {error}");
        }
        app.set_keymap(app::keys());
        let title = format!("{} ({})", about.title, about.subtitle);
        let settings = Settings::load();
        let (width, height) = (settings.width, settings.height);
        let content = App {
            about: about.into(),
            connection: connection.into(),
            cli: Cli::new(BufReader::new(io::stdin()), io::stdout()).into(),
            simulator: simulator.map(Rc::new),
            settings,
            filter,
        };
        let window = window(title, content).size(width, height).min_size(760.0, 420.0);
        app.open(window.hidden_title_bar(bar::HEIGHT));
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
