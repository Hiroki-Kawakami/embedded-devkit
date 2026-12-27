/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The console of one program: what it sends as events, and what it is sent.
 */

use std::collections::VecDeque;

use crate::packet::{self, Frame, MAX_CONTENT};
use crate::splitter::{Piece, Splitter};
use crate::wire::Event;

struct Request {
    number: u8,
    answer: Vec<u8>,
    result: Option<Result<String, String>>,
}

/// Of one request at a time.
#[derive(Default)]
pub struct Link {
    splitter: Splitter,
    is_ready: bool,
    /// Whether all comes from the program that runs. Before that, there may be
    /// a part of a packet: adapters keep some bytes until their port is opened.
    is_current: bool,
    last_number: u8,
    request: Option<Request>,
}

impl Link {
    /// Returns what the bytes say, but not the answers.
    pub fn received(&mut self, bytes: &[u8]) -> Vec<Event> {
        let mut pieces = Vec::new();
        self.splitter.push(bytes, &mut pieces);
        self.events(pieces)
    }

    /// Nothing was received for `splitter::IDLE`.
    pub fn idle(&mut self) -> Vec<Event> {
        let mut pieces = Vec::new();
        self.splitter.flush(&mut pieces);
        let events = self.events(pieces);
        self.is_current = true;
        events
    }

    /// The program is gone, or another one may run.
    pub fn lost(&mut self) {
        self.is_ready = false;
        self.is_current = false;
        self.fail("the program is gone");
    }

    /// Whether the program takes requests.
    pub fn is_ready(&self) -> bool {
        self.is_ready
    }

    /// Returns what to send. The answer to the request before is not waited
    /// for any more.
    pub fn request(&mut self, line: &str) -> Vec<u8> {
        // The program takes 0 for that of its last one after a start.
        self.last_number = self.last_number.wrapping_add(1).max(1);
        let number = self.last_number;
        self.request = Some(Request { number, answer: Vec::new(), result: None });
        let mut parts: VecDeque<_> = line.as_bytes().chunks(MAX_CONTENT - 2).collect();
        let last = parts.pop_back().unwrap_or_default();
        let part = |kind: u8, text: &[u8]| frame(packet::COMMAND, &[&[number, kind], text].concat());
        let mut bytes: Vec<u8> = parts.into_iter().flat_map(|text| part(packet::REQUEST_PART, text)).collect();
        bytes.extend(part(packet::REQUEST, last));
        bytes
    }

    /// Takes the answer to the last request, if there is one.
    pub fn answer(&mut self) -> Option<Result<String, String>> {
        self.request.take_if(|request| request.result.is_some())?.result
    }

    fn fail(&mut self, error: &str) {
        if let Some(request) = &mut self.request {
            request.result.get_or_insert_with(|| Err(error.into()));
        }
    }

    fn events(&mut self, pieces: Vec<Piece>) -> Vec<Event> {
        pieces.into_iter().filter_map(|piece| self.event(piece)).collect()
    }

    fn event(&mut self, piece: Piece) -> Option<Event> {
        let (kind, content) = match piece {
            Piece::Raw(bytes) => return Some(Event::Raw(bytes)),
            Piece::Damaged(count) => return self.is_current.then_some(Event::Damaged(count as u32)),
            Piece::Packet { kind, content } => (kind, content),
        };
        self.is_current |= kind == packet::STATUS;
        match (kind, &content[..]) {
            (packet::COMMAND, [number, kind, text @ ..]) => {
                let request = self.request.as_mut().filter(|r| r.number == *number && r.result.is_none())?;
                request.answer.extend(text);
                let text = || String::from_utf8_lossy(&request.answer).into_owned();
                match *kind {
                    packet::ANSWER_OK => request.result = Some(Ok(text())),
                    packet::ANSWER_ERROR => request.result = Some(Err(text())),
                    _ => {}
                }
                return None;
            }
            (packet::STATUS, [packet::STARTING, ..]) => {
                self.is_ready = false;
                self.fail("the program started again");
            }
            (packet::STATUS, _) => self.is_ready = true,
            _ => {}
        }
        Some(Event::Packet { kind, content })
    }
}

fn frame(kind: u8, content: &[u8]) -> Vec<u8> {
    let mut frame = Frame::new(kind);
    frame.push(content);
    frame.finish().to_vec()
}

pub fn input(bytes: &[u8]) -> Vec<u8> {
    bytes.chunks(MAX_CONTENT).flat_map(|chunk| frame(packet::STDIO, chunk)).collect()
}

/// What to send to be told whether the program is ready, and which it is.
pub fn status_request() -> Vec<u8> {
    frame(packet::STATUS, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::Segment;

    fn answer(number: u8, kind: u8, text: &str) -> Vec<u8> {
        frame(packet::COMMAND, &[&[number, kind], text.as_bytes()].concat())
    }

    #[test]
    fn requests_are_answered() {
        let mut link = Link::default();
        let line = "x".repeat(600);
        let mut segment = Segment::new();
        let mut sent = Vec::new();
        for byte in link.request(&line) {
            if let Some((packet::COMMAND, [1, kind, text @ ..])) = segment.push(byte) {
                sent.push((*kind, text.len()));
            }
        }
        let part = packet::REQUEST_PART;
        assert_eq!(sent, [(part, 249), (part, 249), (packet::REQUEST, 102)]);
        assert_eq!(link.received(&answer(1, packet::ANSWER_PART, "a ")), []);
        // That of an older one.
        link.received(&answer(9, packet::ANSWER_ERROR, "no"));
        assert_eq!(link.answer(), None);
        link.received(&answer(1, packet::ANSWER_OK, "b"));
        assert_eq!(link.answer(), Some(Ok("a b".into())));
        assert_eq!(link.answer(), None);
        link.request("");
        link.received(&answer(2, packet::ANSWER_ERROR, "bad"));
        assert_eq!(link.answer(), Some(Err("bad".into())));
    }

    #[test]
    fn what_is_left_of_the_last_program_is_not_damaged() {
        let cut = [0, 2, 1, 6, 0xe1, 0xa5];
        let start = frame(packet::STATUS, &[packet::STARTING, 0]);
        let mut link = Link::default();
        // The next program starts at once, or later.
        assert_eq!(link.received(&[&cut[..], &start].concat()).len(), 1);
        assert_eq!(link.received(&[&cut[..], &start].concat())[0], Event::Damaged(5));
        link.lost();
        link.received(&cut);
        assert_eq!(link.idle(), []);
        link.received(&cut);
        assert_eq!(link.idle(), [Event::Damaged(5)]);
    }

    #[test]
    fn a_program_that_starts_again_answers_nothing() {
        let mut link = Link::default();
        let status = |state: u8| frame(packet::STATUS, &[state, 0]);
        assert_eq!(link.received(&status(packet::READY)).len(), 1);
        assert!(link.is_ready());
        link.request("a");
        link.received(&status(packet::STARTING));
        assert!(!link.is_ready() && link.answer().is_some_and(|answer| answer.is_err()));
        link.received(&status(packet::RUNNING));
        link.request("a");
        link.lost();
        assert!(!link.is_ready() && link.answer().is_some_and(|answer| answer.is_err()));
    }
}
