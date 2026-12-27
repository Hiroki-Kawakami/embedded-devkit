/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Has a serial port, and shares the program behind it over a socket. See
 * docs/console.md.
 */

use std::process::ExitCode;

use port::Port;

mod port;
mod serve;

const USAGE: &str = "\
usage: devkit-console-serial <command>

  serve [--idle] PATH  share the port, until nobody uses it any more. Says
                       `ready` and the path of the socket first, `busy` and the
                       path if another process does it, or an error. With
                       --idle, it opens the port once somebody wants it
  list                 the ports that are shared, also if they are gone for a
                       while: for each, the socket, the path, the USB ID and
                       the serial number, with tabs between them";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["serve", path] => serve::serve(path, false),
        ["serve", "--idle", path] => serve::serve(path, true),
        ["list"] => {
            for port in Port::shared()? {
                let usb = port.usb.map(|usb| usb.to_string()).unwrap_or_default();
                println!("{}\t{}\t{usb}\t{}", port.socket()?.display(), port.path, port.serial);
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
