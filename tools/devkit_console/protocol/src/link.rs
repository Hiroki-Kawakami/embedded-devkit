/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The console of one program: what it sends as events, and what it is sent.
 */

use std::collections::VecDeque;

use crate::call::Call;
use crate::packet::{self, Frame, MAX_CONTENT};
use crate::splitter::{Piece, Splitter};
use crate::wire::{Answer, Event};

struct Request {
    number: u8,
    text: Vec<u8>,
    data: Vec<u8>,
    result: Option<Result<Answer, String>>,
}

impl Request {
    /// What is in a packet with a part of the answer.
    fn received(&mut self, kind: u8, content: &[u8]) {
        match kind {
            packet::ANSWER_PART => self.text.extend(content),
            packet::ANSWER_DATA => self.data.extend(content),
            packet::ANSWER_OK | packet::ANSWER_ERROR => {
                let sent = content.split_first_chunk().map(|(sent, rest)| (u32::from_le_bytes(*sent) as usize, rest));
                let Some((_, rest)) = sent.filter(|(sent, _)| *sent == self.len()) else {
                    self.result = Some(Err("a part of the answer was lost".into()));
                    return;
                };
                self.text.extend(rest);
                let text = String::from_utf8_lossy(&self.text).into_owned();
                let is_ok = kind == packet::ANSWER_OK;
                let data = std::mem::take(&mut self.data);
                self.result = Some(if is_ok { Ok(Answer { text, data }) } else { Err(text) });
            }
            _ => {}
        }
    }

    fn len(&self) -> usize {
        self.text.len() + self.data.len()
    }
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
    pub fn request(&mut self, call: &Call) -> Vec<u8> {
        // The program takes 0 for that of its last one after a start.
        self.last_number = self.last_number.wrapping_add(1).max(1);
        let number = self.last_number;
        self.request = Some(Request { number, text: Vec::new(), data: Vec::new(), result: None });
        let encoded = call.encode();
        let mut parts: VecDeque<_> = encoded.chunks(MAX_CONTENT - 2).collect();
        let last = parts.pop_back().unwrap_or_default();
        let part = |kind: u8, content: &[u8]| frame(packet::COMMAND, &[&[number, kind], content].concat());
        let mut bytes: Vec<u8> = parts.into_iter().flat_map(|content| part(packet::REQUEST_PART, content)).collect();
        bytes.extend(part(packet::REQUEST, last));
        bytes
    }

    /// Takes the answer to the last request, if there is one.
    pub fn answer(&mut self) -> Option<Result<Answer, String>> {
        self.request.take_if(|request| request.result.is_some())?.result
    }

    /// How much of the answer has come.
    pub fn answer_len(&self) -> usize {
        self.request.as_ref().map_or(0, Request::len)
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
            (packet::COMMAND, [number, kind, content @ ..]) => {
                let request = self.request.as_mut().filter(|r| r.number == *number && r.result.is_none())?;
                request.received(*kind, content);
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
    use crate::call::Value;
    use crate::packet::Segment;

    fn answer(number: u8, kind: u8, text: &str) -> Vec<u8> {
        frame(packet::COMMAND, &[&[number, kind], text.as_bytes()].concat())
    }

    fn end(number: u8, kind: u8, sent: u32, text: &str) -> Vec<u8> {
        frame(packet::COMMAND, &[&[number, kind], &sent.to_le_bytes()[..], text.as_bytes()].concat())
    }

    #[test]
    fn requests_are_answered() {
        let mut link = Link::default();
        let call = Call::new("say", vec![Value::Str("x".repeat(600))]);
        let mut segment = Segment::new();
        let (mut sent, mut whole) = (Vec::new(), Vec::new());
        for byte in link.request(&call) {
            if let Some((packet::COMMAND, [1, kind, content @ ..])) = segment.push(byte) {
                sent.push((*kind, content.len()));
                whole.extend(content);
            }
        }
        let part = packet::REQUEST_PART;
        assert_eq!(sent, [(part, 249), (part, 249), (packet::REQUEST, 108)]);
        assert_eq!(Call::decode(&whole), Some(call));
        assert_eq!(link.received(&answer(1, packet::ANSWER_PART, "a ")), []);
        // That of an older one.
        link.received(&end(9, packet::ANSWER_ERROR, 0, "no"));
        assert_eq!(link.answer(), None);
        link.received(&answer(1, packet::ANSWER_DATA, "\0\x01"));
        assert_eq!(link.answer_len(), 4);
        link.received(&end(1, packet::ANSWER_OK, 4, "b"));
        assert_eq!(link.answer(), Some(Ok(Answer { text: "a b".into(), data: vec![0, 1] })));
        assert_eq!((link.answer(), link.answer_len()), (None, 0));
        link.request(&Call::default());
        link.received(&end(2, packet::ANSWER_ERROR, 0, "bad"));
        assert_eq!(link.answer(), Some(Err("bad".into())));
    }

    #[test]
    fn answers_are_whole_or_an_error() {
        let mut link = Link::default();
        for (number, last) in [end(1, packet::ANSWER_OK, 5, ""), answer(2, packet::ANSWER_OK, "x")].iter().enumerate() {
            link.request(&Call::default());
            link.received(&answer(number as u8 + 1, packet::ANSWER_DATA, "abc"));
            link.received(last);
            assert_eq!(link.answer(), Some(Err("a part of the answer was lost".into())));
        }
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
        link.request(&Call::default());
        link.received(&status(packet::STARTING));
        assert!(!link.is_ready() && link.answer().is_some_and(|answer| answer.is_err()));
        link.received(&status(packet::RUNNING));
        link.request(&Call::default());
        link.lost();
        assert!(!link.is_ready() && link.answer().is_some_and(|answer| answer.is_err()));
    }
}
