/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * A command with its arguments, as it goes to whoever carries it out.
 */

use std::fmt;

use crate::decoder::values;
pub use crate::format::Value;
use crate::packet::{self, MAX_VARINT, varint, zigzag};

/// Without a name, it is nothing to do. The arguments are of the `Value`s that
/// `encode` takes.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Call {
    pub name: String,
    pub arguments: Vec<Value>,
}

impl Call {
    pub fn new(name: &str, arguments: Vec<Value>) -> Self {
        Self { name: name.into(), arguments }
    }

    /// As in the packets of a request.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![self.name.len() as u8];
        out.extend(self.name.as_bytes());
        let number = |out: &mut Vec<u8>, kind: u8, value: u64| {
            let mut bytes = [0; MAX_VARINT];
            let len = varint(value, &mut bytes);
            out.push(kind);
            out.extend(&bytes[..len]);
        };
        for argument in &self.arguments {
            match argument {
                Value::Bool(value) => out.push(if *value { packet::ARG_TRUE } else { packet::ARG_FALSE }),
                Value::Unsigned(value) => number(&mut out, packet::ARG_UNSIGNED, *value),
                Value::I64(value) => number(&mut out, packet::ARG_I64, zigzag(*value)),
                Value::F64(value) => {
                    out.push(packet::ARG_F64);
                    out.extend(value.to_le_bytes());
                }
                Value::Str(text) => {
                    out.push(packet::ARG_STR);
                    out.extend(text.as_bytes());
                    out.push(packet::ARG_END);
                }
                other => unreachable!("{other:?} is only for logs"),
            }
        }
        out
    }

    /// `None` if it is damaged.
    pub fn decode(mut bytes: &[u8]) -> Option<Self> {
        let len = *bytes.split_off_first()?;
        let name = String::from_utf8(bytes.split_off(..usize::from(len))?.to_vec()).ok()?;
        Some(Self { name, arguments: values(bytes)? })
    }
}

/// As one would write it.
impl fmt::Display for Call {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name)?;
        for argument in &self.arguments {
            match argument {
                Value::Bool(value) => write!(f, " {value}")?,
                Value::Unsigned(value) => write!(f, " {value}")?,
                Value::I64(value) => write!(f, " {value}")?,
                Value::F64(value) => write!(f, " {value}")?,
                Value::Str(text) if text.is_empty() || text.contains([' ', '\t', '"', '>']) => write!(f, " {text:?}")?,
                Value::Str(text) => write!(f, " {text}")?,
                other => write!(f, " {other:?}")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_encoded_is_decoded() {
        let text = |text: &str| Value::Str(text.into());
        let numbers = [Value::Unsigned(u64::MAX), Value::I64(i64::MIN), Value::F64(0.5), Value::Bool(true)];
        let calls = [
            Call::default(),
            Call::new("up", vec![]),
            Call::new("all", numbers.to_vec()),
            Call::new("say", vec![text("a b"), text(""), text("é"), Value::Bool(false)]),
        ];
        calls.iter().for_each(|call| assert_eq!(Call::decode(&call.encode()).as_ref(), Some(call)));
        assert_eq!(calls[3].to_string(), "say \"a b\" \"\" é false");
        assert_eq!(Call::new("tap", vec![Value::Unsigned(300)]).encode(), b"\x03tap\x05\xac\x02");
        for damaged in [&b""[..], b"\x02a", b"\x01a\x05", b"\x01a\x01x", b"\x01a\x63", b"\x01\xff"] {
            assert_eq!(Call::decode(damaged), None);
        }
    }
}
