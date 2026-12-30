/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The simulator without a window. See docs/simulator.md.
 */

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use devkit_console_protocol::decoder::{Decoder, Program};
use devkit_console_protocol::hub::{Hub, Socket};
use devkit_console_protocol::printer::Printer;
use devkit_console_protocol::reader::Reader;
use devkit_console_protocol::wire::Event;
use devkit_simulator::control::Exit;
use devkit_simulator::devices::{Files, Output};
use devkit_simulator::gdb::Gdb;
use devkit_simulator::image::Image;
use devkit_simulator::operator::Operator;
use devkit_simulator::remote::Remote;
use devkit_simulator::session::{Session, State};
#[cfg(target_os = "macos")]
use devkit_simulator::view::View;

const USAGE: &str = "\
usage: devkit-simulator [options] <file>

  --flash PATH       have the contents of the flash from this file, and save
                     them there at each reset and end of the program
  --state PATH       keep what the user chose for the devices in this file, such
                     as the SD card, and start with it
  --socket PATH      a Unix socket to make, for `devkit monitor` and others
  --attached         start the program once a client of the socket asks for it,
                     print nothing, and stop once the last client is gone
  --view PATH        with --attached, a Unix socket to make for the screen, and
                     load the file again as it changes; only on macOS
  --script PATH      carry out the commands in this file, and stop; implies
                     --skip-idle
  --timeout SECONDS  stop after this time, with exit status 124
  --skip-idle        do not wait for the time that the program only waits for
  --gdb PORT         halt at the start, and wait for GDB at this port
  --usb-listen ADDRESS:PORT
                     let USB/IP clients at this address use the USB device of the
                     program
  --usb-attach ADDRESS[:PORT][/BUSID]
                     plug a device of the USB/IP server at this address into the
                     USB host of the program, once there is one";

const TIMEOUT_STATUS: u8 = 124;
/// How long `--attached` waits for its first client.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Default)]
struct Options {
    file: PathBuf,
    files: Files,
    socket: Option<PathBuf>,
    view: Option<PathBuf>,
    attached: bool,
    timeout: Option<Duration>,
    skip_idle: bool,
    script: Option<PathBuf>,
    gdb: Option<u16>,
    usb_listen: Option<String>,
    usb_attach: Option<String>,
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
        let flag = match arg.as_str() {
            "--skip-idle" => Some(&mut options.skip_idle),
            "--attached" => Some(&mut options.attached),
            _ => None,
        };
        if let Some(flag) = flag {
            *flag = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{arg} needs a value"))?;
        match arg.as_str() {
            "--flash" => options.files.flash = Some(value.into()),
            "--state" => options.files.state = Some(value.into()),
            "--socket" => options.socket = Some(value.into()),
            "--view" => options.view = Some(value.into()),
            "--script" => options.script = Some(value.into()),
            "--usb-listen" => options.usb_listen = Some(value),
            "--usb-attach" => options.usb_attach = Some(value),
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
    if options.attached && (options.socket.is_none() || options.script.is_some()) {
        return Err("--attached needs --socket, and takes no --script".into());
    }
    if options.view.is_some() && !(options.attached && cfg!(target_os = "macos")) {
        return Err("--view needs --attached, and is only there on macOS".into());
    }
    options.file = file.ok_or("which file?")?.into();
    Ok(options)
}

/// Prints on stdout, and tells the hub if there is one.
fn output(elf: &[u8], hub: Option<Arc<Hub>>, prints: bool) -> Result<Output, String> {
    let stdout = std::io::stdout();
    let has_color = stdout.is_terminal();
    let printer = Printer::new(stdout, Reader::new(Decoder::new(Program::parse(elf)?)), has_color);
    let printer = prints.then(|| Mutex::new(printer));
    Ok(Arc::new(move |event: &Event| {
        if let Some(printer) = &printer {
            // The program goes on if nobody reads its output.
            let _ = printer.lock().unwrap().event(event);
        }
        if let Some(hub) = &hub {
            hub.publish(event);
        }
    }))
}

/// Until the last client is gone, or one ends it.
fn run_attached(options: &Options, session: &Arc<Session>, remote: &Remote, hub: &Hub, file: &[u8]) -> Result<(), String> {
    println!("ready");
    if !remote.wait_start(CLIENT_TIMEOUT) {
        return Err("nobody uses the simulator".into());
    }
    let tell = |status: u8, text: String| hub.publish(&Event::Ended { status, text });
    if let Some(timeout) = options.timeout {
        thread::spawn({
            let session = session.clone();
            move || {
                thread::sleep(timeout);
                session.quit();
            }
        });
    }
    let start = Instant::now();
    session.load(file)?;
    remote.set_started();
    let mut state = session.state();
    loop {
        match &state {
            State::Ended(Exit::Status(status)) => tell(*status as u8, format!("the program ended with status {status}")),
            State::Ended(exit) => tell(1, exit.to_string()),
            State::Quit if options.timeout.is_some_and(|timeout| start.elapsed() >= timeout) => {
                tell(TIMEOUT_STATUS, "stopped after the timeout".into());
                break;
            }
            State::Quit => {
                tell(0, "the simulator ended".into());
                break;
            }
            State::Starting | State::Running | State::Off => {}
        }
        state = session.wait_change(&state);
    }
    hub.end();
    Ok(())
}

fn run(options: &Options) -> Result<ExitCode, String> {
    let error = |e: String| format!("{}: {e}", options.file.display());
    let file = std::fs::read(&options.file).map_err(|e| error(e.to_string()))?;
    let read = |path| std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", PathBuf::from(path).display()));
    let script = options.script.as_ref().map(|path| Ok::<_, String>((path, read(path)?))).transpose()?;
    let skip_idle = options.skip_idle || script.is_some();
    let elf = Image::parse(&file).map_err(error)?.elf;
    let socket = options.socket.as_deref().map(Socket::listen).transpose()?;
    let hub = socket.is_some().then(|| Hub::new("the simulator", options.attached));
    let output = output(&elf, hub.clone(), !options.attached).map_err(error)?;
    let session = Session::new(output, options.files.clone(), skip_idle)?;
    let _gdb = match options.gdb {
        Some(port) => {
            let gdb = Gdb::listen(port, session.clone())?;
            eprintln!("simulator: waits for GDB: target remote :{}", gdb.port());
            Some(gdb)
        }
        None => None,
    };
    if let Some(address) = &options.usb_listen {
        let address = session.devices().usb_device.listen(address).map_err(|e| format!("--usb-listen: {e}"))?;
        eprintln!("simulator: USB/IP at {address}, bus id 1-1");
    }
    if let Some(target) = &options.usb_attach {
        let (address, bus_id) = target.split_once('/').map_or((&target[..], None), |(a, b)| (a, Some(b)));
        session.devices().usb_host.attach_later(address, bus_id);
    }
    let _socket = match (&hub, socket) {
        (Some(hub), Some(socket)) => {
            let remote = Arc::new(Remote::new(session.clone()));
            let socket = hub.serve(socket, remote.clone())?;
            if options.attached {
                #[cfg(target_os = "macos")]
                let _view = options
                    .view
                    .as_deref()
                    .map(|path| View::serve(session.clone(), remote.clone(), &options.file, path))
                    .transpose()?;
                return run_attached(options, &session, &remote, hub, &file).map_err(error).map(|()| ExitCode::SUCCESS);
            }
            Some(socket)
        }
        _ => None,
    };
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
        State::Ended(Exit::Reset | Exit::Interrupted) | State::Off | State::Quit => Ok(ExitCode::SUCCESS),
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
