/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Formats the arguments of logs as `core::fmt` does.
 */

#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    /// Formatted already.
    Text(String),
    Str(String),
    Bool(bool),
    Char(char),
    Unsigned(u64),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
}

#[derive(Default)]
struct Spec<'a> {
    fill: Option<char>,
    align: Option<char>,
    plus: bool,
    alternate: bool,
    zero: bool,
    width: usize,
    precision: Option<usize>,
    kind: &'a str,
}

/// `values` are what the format takes, in its order. `None` if they do not
/// match it.
pub fn format(format: &str, values: impl IntoIterator<Item = Value>) -> Option<String> {
    let mut values = values.into_iter();
    let mut out = String::new();
    let mut rest = format;
    while let Some(at) = rest.find(['{', '}']) {
        out.push_str(&rest[..at]);
        let brace = &rest[at..at + 1];
        rest = &rest[at + 1..];
        if let Some(after) = rest.strip_prefix(brace) {
            out.push_str(brace);
            rest = after;
        } else {
            let fills = rest.starts_with(":}<") || rest.starts_with(":}^") || rest.starts_with(":}>");
            let start = if fills { 2 } else { 0 };
            let end = start + rest[start..].find('}')?;
            out.push_str(&argument(rest[..end].strip_prefix(':').unwrap_or(""), &mut values)?);
            rest = &rest[end + 1..];
        }
    }
    out.push_str(rest);
    values.next().is_none().then_some(out)
}

/// Digits, or a `$` for a value that comes before the argument.
fn size<'a>(text: &'a str, values: &mut Vec<Value>) -> Option<(Option<usize>, &'a str)> {
    if let Some(rest) = text.strip_prefix('$') {
        return match values.pop()? {
            Value::Unsigned(size) => Some((Some(usize::try_from(size).ok()?), rest)),
            _ => None,
        };
    }
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let size = if digits == 0 { None } else { Some(text[..digits].parse().ok()?) };
    Some((size, &text[digits..]))
}

fn argument(spec: &str, values: &mut impl Iterator<Item = Value>) -> Option<String> {
    let mut parsed = Spec::default();
    let mut chars = spec.chars();
    let (first, second) = (chars.next(), chars.next());
    let is_align = |c: Option<char>| c.is_some_and(|c| "<^>".contains(c));
    let mut rest = spec;
    if is_align(second) {
        (parsed.fill, parsed.align) = (first, second);
        rest = chars.as_str();
    } else if is_align(first) {
        parsed.align = first;
        rest = &rest[1..];
    }
    let mut flag = |c: char| {
        let found = rest.strip_prefix(c);
        rest = found.unwrap_or(rest);
        found.is_some()
    };
    parsed.plus = flag('+');
    flag('-');
    parsed.alternate = flag('#');
    parsed.zero = flag('0');

    let mut value = values.next()?;
    // It comes instead of the sizes too.
    if let Value::Text(text) = value {
        return Some(text);
    }
    let mut sizes = Vec::new();
    for _ in 0..rest.matches('$').count() {
        sizes.insert(0, std::mem::replace(&mut value, values.next()?));
    }
    let (width, rest) = size(rest, &mut sizes)?;
    let (precision, rest) = match rest.strip_prefix('.') {
        Some(rest) => size(rest, &mut sizes)?,
        None => (None, rest),
    };
    (parsed.width, parsed.precision, parsed.kind) = (width.unwrap_or(0), precision, rest);
    parsed.apply(value)
}

/// `format!` with the flags of `$spec`, for each of `$kinds`. The width is only
/// used for zeros, as `Spec::pad` does the rest.
macro_rules! native {
    ($spec:ident, $value:expr, $($kind:literal)+) => {{
        let (value, w, p) = ($value, if $spec.zero { $spec.width } else { 0 }, $spec.precision);
        match (($spec.plus, $spec.alternate, $spec.zero), $spec.kind) {
            $(
                ((false, false, false), $kind) => native!(p, value, w, "", $kind),
                ((false, false, true), $kind) => native!(p, value, w, "0", $kind),
                ((false, true, false), $kind) => native!(p, value, w, "#", $kind),
                ((false, true, true), $kind) => native!(p, value, w, "#0", $kind),
                ((true, false, false), $kind) => native!(p, value, w, "+", $kind),
                ((true, false, true), $kind) => native!(p, value, w, "+0", $kind),
                ((true, true, false), $kind) => native!(p, value, w, "+#", $kind),
                ((true, true, true), $kind) => native!(p, value, w, "+#0", $kind),
            )+
            _ => return None,
        }
    }};
    ($p:ident, $value:ident, $w:ident, $flags:literal, $kind:literal) => {
        match $p {
            Some(p) => format!(concat!("{:", $flags, "w$.p$", $kind, "}"), $value, w = $w, p = p),
            None => format!(concat!("{:", $flags, "w$", $kind, "}"), $value, w = $w),
        }
    };
}

impl Spec<'_> {
    fn apply(&self, value: Value) -> Option<String> {
        let is_debug = matches!(self.kind, "?" | "x?" | "X?");
        let number = match value {
            Value::Str(text) if is_debug => return Some(format!("{text:?}")),
            Value::Char(c) if is_debug => return Some(format!("{c:?}")),
            Value::Bool(value) if is_debug => return Some(self.pad_text(&value.to_string())),
            Value::Str(text) if self.kind.is_empty() => return Some(self.pad_text(&text)),
            Value::Char(c) if self.kind.is_empty() => return Some(self.pad_text(&c.to_string())),
            Value::Bool(value) if self.kind.is_empty() => return Some(self.pad_text(&value.to_string())),
            Value::Text(_) | Value::Str(_) | Value::Char(_) | Value::Bool(_) => return None,
            Value::Unsigned(value) => native!(self, value, "" "?" "x?" "X?" "x" "X" "o" "b" "e" "E"),
            Value::I8(value) => native!(self, value, "" "?" "x?" "X?" "x" "X" "o" "b" "e" "E"),
            Value::I16(value) => native!(self, value, "" "?" "x?" "X?" "x" "X" "o" "b" "e" "E"),
            Value::I32(value) => native!(self, value, "" "?" "x?" "X?" "x" "X" "o" "b" "e" "E"),
            Value::I64(value) => native!(self, value, "" "?" "x?" "X?" "x" "X" "o" "b" "e" "E"),
            Value::F32(value) => native!(self, value, "" "?" "x?" "X?" "e" "E"),
            Value::F64(value) => native!(self, value, "" "?" "x?" "X?" "e" "E"),
        };
        Some(self.pad(&number, '>'))
    }

    fn pad_text(&self, text: &str) -> String {
        match self.precision {
            Some(precision) => self.pad(&text.chars().take(precision).collect::<String>(), '<'),
            None => self.pad(text, '<'),
        }
    }

    fn pad(&self, text: &str, align: char) -> String {
        let missing = self.width.saturating_sub(text.chars().count());
        let before = match self.align.unwrap_or(align) {
            '<' => 0,
            '^' => missing / 2,
            _ => missing,
        };
        let fill = |count: usize| self.fill.unwrap_or(' ').to_string().repeat(count);
        format!("{}{text}{}", fill(before), fill(missing - before))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! same {
        ($($format:literal, $value:expr => $kind:ident;)+) => {
            $(assert_eq!(super::format($format, [Value::$kind($value.into())]), Some(format!($format, $value)));)+
        };
    }

    #[test]
    fn numbers_are_formatted_as_the_program_would() {
        same! {
            "a {} b {{}}", 5u32 => Unsigned;
            "{:5}|", 42u8 => Unsigned;
            "{:<5}|", 42u8 => Unsigned;
            "{:*^+6}|", 42u8 => Unsigned;
            "{:05}", -42i32 => I32;
            "{:<05}", -42i32 => I32;
            "{:#010x}", 0xbeefu32 => Unsigned;
            "{:#X}", 0xbeefu32 => Unsigned;
            "{:x}", -1i8 => I8;
            "{:08b}", 5u8 => Unsigned;
            "{:#o}", -8i16 => I16;
            "{:>#12x?}", -8i64 => I64;
            "{:?}", 7u64 => Unsigned;
            "{:e}", 1500u32 => Unsigned;
            "{:.3}", 1.0f32 => F32;
            "{}", 0.1f32 => F32;
            "{:?}", 1e20f64 => F64;
            "{:+08.2}|", 6.789f64 => F64;
            "{:-^12.2e}|", 1234.5f64 => F64;
            "{:08}", f64::NAN => F64;
            "{:8}|", f64::INFINITY => F64;
        }
    }

    #[test]
    fn texts_are_formatted_as_the_program_would() {
        same! {
            "{}", "text" => Str;
            "{:6}|", "text" => Str;
            "{:>6.2}|", "text" => Str;
            "{:}<6}|", "text" => Str;
            "{:?}", "a\n\"b\"" => Str;
            "{:9?}|", "text" => Str;
            "{:é^5}|", 'x' => Char;
            "{:?}", '\'' => Char;
            "{:>7}|", true => Bool;
            "{:7?}|", false => Bool;
        }
    }

    #[test]
    fn sizes_come_before_their_argument() {
        use Value::{F64, Str, Text, Unsigned};
        let all = [Unsigned(8), Unsigned(2), F64(1.0), Str("x".into())];
        assert_eq!(super::format("{:$.$}|{}", all), Some("    1.00|x".into()));
        assert_eq!(super::format("{:.$}|", [Unsigned(1), F64(1.0)]), Some("1.0|".into()));
        assert_eq!(super::format("{:>$?}|{}", [Text("Some(1)".into()), Unsigned(1)]), Some("Some(1)|1".into()));
        assert_eq!(super::format("{} {}", [Unsigned(1)]), None);
        assert_eq!(super::format("{}", [Unsigned(1), Unsigned(1)]), None);
        assert_eq!(super::format("{:x}", [Str("x".into())]), None);
        assert_eq!(super::format("{:$}", [Str("x".into()), Unsigned(1)]), None);
        assert_eq!(super::format("{", []), None);
    }
}
