/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Finds the packets in what a program sends, which may have other text between
 * them: that of a boot ROM, for one.
 */

use std::time::Duration;

use crate::packet::{MAX_SEGMENT, decode};

/// How long nothing has to come before `Splitter::flush` is called.
pub const IDLE: Duration = Duration::from_millis(200);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Piece {
    Packet { kind: u8, content: Vec<u8> },
    /// What is in no packet.
    Raw(Vec<u8>),
    /// So many bytes that are neither.
    Damaged(usize),
}

#[derive(Default)]
pub struct Splitter {
    /// What came after a zero, which may be a packet.
    segment: Option<Vec<u8>>,
    /// Whether the start of `segment` was missed.
    is_cut: bool,
}

impl Splitter {
    pub fn push(&mut self, mut bytes: &[u8], pieces: &mut Vec<Piece>) {
        while !bytes.is_empty() {
            let zero = bytes.iter().position(|&byte| byte == 0);
            let (before, after) = bytes.split_at(zero.unwrap_or(bytes.len()));
            bytes = after.get(1..).unwrap_or(&[]);
            match &mut self.segment {
                None if before.is_empty() => {}
                None if is_text(after_character(before)) => pieces.push(Piece::Raw(before.to_vec())),
                None => {
                    self.segment = Some(before.to_vec());
                    self.is_cut = true;
                }
                Some(segment) => segment.extend(before),
            }
            if zero.is_some() {
                let mut segment = self.segment.replace(Vec::new()).unwrap_or_default();
                if std::mem::take(&mut self.is_cut) {
                    continue;
                }
                let bytes = segment.clone();
                match decode(&mut segment) {
                    Some((kind, content)) => pieces.push(Piece::Packet { kind, content: content.to_vec() }),
                    None => other(bytes, pieces),
                }
            } else if self.segment.as_ref().is_some_and(|segment| segment.len() > MAX_SEGMENT) {
                self.flush(pieces);
            }
        }
    }

    /// Nothing came for `IDLE`, so what there is belongs to no packet.
    pub fn flush(&mut self, pieces: &mut Vec<Piece>) {
        let mut bytes = self.segment.take().unwrap_or_default();
        if std::mem::take(&mut self.is_cut) {
            // Text may have come after the end of a packet, or noise.
            let lines = bytes.split_inclusive(|&byte| byte == b'\n').filter(|line| is_line(line));
            bytes = lines.flatten().copied().collect();
        }
        other(bytes, pieces);
    }
}

fn is_line(bytes: &[u8]) -> bool {
    bytes.ends_with(b"\n") && is_text(bytes)
}

/// Without the rest of a character that began in what came before.
fn after_character(bytes: &[u8]) -> &[u8] {
    let rest = bytes.iter().take(3).take_while(|&&byte| byte & 0xc0 == 0x80).count();
    &bytes[rest..]
}

fn other(bytes: Vec<u8>, pieces: &mut Vec<Piece>) {
    if bytes.is_empty() {
        return;
    }
    pieces.push(if is_text(&bytes) { Piece::Raw(bytes) } else { Piece::Damaged(bytes.len()) });
}

fn is_text(bytes: &[u8]) -> bool {
    let whole = match str::from_utf8(bytes) {
        // The rest of the last character is still to come.
        Err(error) if error.error_len().is_none() => &bytes[..error.valid_up_to()],
        _ => bytes,
    };
    str::from_utf8(whole).is_ok_and(|text| text.chars().all(|c| !c.is_control() || "\t\r\n\x1b".contains(c)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{Frame, LOG, STDIO};

    fn frame(kind: u8, content: &[u8]) -> Vec<u8> {
        let mut frame = Frame::new(kind);
        frame.push(content);
        frame.finish().to_vec()
    }

    fn packet(kind: u8, content: &[u8]) -> Piece {
        Piece::Packet { kind, content: content.to_vec() }
    }

    /// With the text in one piece.
    fn split(bytes: &[u8], step: usize) -> Vec<Piece> {
        let (mut splitter, mut pieces) = (Splitter::default(), Vec::new());
        bytes.chunks(step).for_each(|chunk| splitter.push(chunk, &mut pieces));
        splitter.flush(&mut pieces);
        let mut joined: Vec<Piece> = Vec::new();
        for piece in pieces {
            match (joined.last_mut(), piece) {
                (Some(Piece::Raw(text)), Piece::Raw(more)) => text.extend(more),
                (_, piece) => joined.push(piece),
            }
        }
        joined
    }

    #[test]
    fn packets_and_text_are_told_apart() {
        let stream =
            [b"rom v1\r\n", &frame(LOG, b"a\0b")[..], &frame(STDIO, &[0; 251]), b"boot:8\r\n", &frame(LOG, b"c")]
                .concat();
        let expected = [
            Piece::Raw(b"rom v1\r\n".to_vec()),
            packet(LOG, b"a\0b"),
            packet(STDIO, &[0; 251]),
            Piece::Raw(b"boot:8\r\n".to_vec()),
            packet(LOG, b"c"),
        ];
        for step in [1, 2, 7, stream.len()] {
            assert_eq!(split(&stream, step), expected);
        }
    }

    #[test]
    fn text_that_begins_with_a_zero_is_kept_after_half_a_packet() {
        let text = "パニック\n".repeat(50).into_bytes();
        let stream = [&frame(LOG, b"a")[..], &frame(LOG, b"\x01lost")[..6], &[0], &text].concat();
        for step in [1, 7, 64, stream.len()] {
            let pieces = split(&stream, step);
            assert_eq!(pieces[0], packet(LOG, b"a"));
            assert_eq!(pieces[2..], [Piece::Raw(text.clone())]);
        }
    }

    #[test]
    fn the_end_of_a_packet_is_no_text() {
        let (mut splitter, mut pieces) = (Splitter::default(), Vec::new());
        // Its zero comes later, or never.
        splitter.push(b"\x04\xff\xfe\xfd", &mut pieces);
        splitter.push(b"ab", &mut pieces);
        assert_eq!(pieces, []);
        splitter.push(&[&[0][..], &frame(LOG, b"a")].concat(), &mut pieces);
        assert_eq!(std::mem::take(&mut pieces), [packet(LOG, b"a")]);
        let mut splitter = Splitter::default();
        splitter.push(b"\x04\xff\xfe\xfd", &mut pieces);
        splitter.flush(&mut pieces);
        assert_eq!(pieces, []);
        splitter.push(b"\x04\xff\nrom v1\r\n", &mut pieces);
        splitter.flush(&mut pieces);
        assert_eq!(std::mem::take(&mut pieces), [Piece::Raw(b"rom v1\r\n".to_vec())]);
        // Characters may be cut by the reads.
        "パニック".as_bytes().chunks(2).for_each(|chunk| splitter.push(chunk, &mut pieces));
        assert!(pieces.iter().all(|piece| matches!(piece, Piece::Raw(_))) && pieces.len() == 6);
    }

    #[test]
    fn it_goes_on_after_what_is_damaged() {
        let mut bad = frame(LOG, b"text\0");
        bad[4] ^= 1;
        let len = bad.len() - 2;
        let stream = [&bad[..], &frame(LOG, b"a")].concat();
        assert_eq!(split(&stream, 3), [Piece::Damaged(len), packet(LOG, b"a")]);
        // The first half of one, and then another program.
        let stream = [&frame(LOG, b"lost")[..5], &frame(LOG, b"a")].concat();
        assert_eq!(split(&stream, 3)[1..], [packet(LOG, b"a")]);
        let stream = [&[0x80, 0x19, 0][..], &frame(LOG, b"a")].concat();
        assert_eq!(split(&stream, stream.len()), [packet(LOG, b"a")]);
        let long = [&[0][..], &[b'x'; 1000], &frame(LOG, b"a")].concat();
        assert_eq!(split(&long, 10), [Piece::Raw(vec![b'x'; 1000]), packet(LOG, b"a")]);
    }
}
