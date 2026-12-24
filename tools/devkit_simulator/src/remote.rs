/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands from other processes, through a Unix socket: lines, each answered by
 * one. See docs/simulator.md.
 */

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use crate::session::Session;

/// Listens until the process ends, and removes the socket when it is dropped.
pub struct Remote {
    path: PathBuf,
}

impl Remote {
    /// Takes the place of a socket that nobody listens to any more.
    pub fn listen(path: &Path, session: Arc<Session>) -> Result<Self, String> {
        let error = |e: std::io::Error| format!("{}: {e}", path.display());
        if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket()) {
            if UnixStream::connect(path).is_ok() {
                return Err(format!("{}: another simulator listens there", path.display()));
            }
            fs::remove_file(path).map_err(error)?;
        }
        let listener = UnixListener::bind(path).map_err(error)?;
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let session = session.clone();
                thread::spawn(move || serve(&stream, &session));
            }
        });
        Ok(Self { path: path.into() })
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Until the other side closes the connection.
fn serve(mut stream: &UnixStream, session: &Session) {
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let answer = match session.execute(&line) {
            Ok(answer) if answer.is_empty() => "ok\n".into(),
            Ok(answer) => format!("ok {answer}\n"),
            Err(error) => format!("error: {error}\n"),
        };
        if stream.write_all(answer.as_bytes()).is_err() {
            return;
        }
    }
}
