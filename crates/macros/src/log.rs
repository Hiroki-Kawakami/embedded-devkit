/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The code of a log that the host formats: its format becomes a record of the
 * ELF file, and the program only sends the arguments.
 */

use std::iter::Peekable;
use std::str::Chars;

use proc_macro::{Delimiter, Group, Ident, Literal, Span, TokenStream, TokenTree};

pub fn expand(input: TokenStream) -> Result<TokenStream, String> {
    let mut args = split(input).into_iter();
    let (Some(krate), Some(level), Some(format)) = (args.next(), args.next(), args.next()) else {
        return Err("expected a crate, a level and a format".into());
    };
    let format = literal(format).ok_or("the format has to be a string")?;
    let text = format.str_value().map_err(|_| "the format has to be a string")?;
    let mut values = Values::new(args);
    let mut record = String::new();
    let mut puts = TokenStream::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        record.push(c);
        match c {
            '{' | '}' if chars.next_if_eq(&c).is_some() => record.push(c),
            '}' => return Err("there is a `}` without a `{` in the format".into()),
            '{' => {
                let placeholder = Placeholder::parse(&mut chars)?;
                puts.extend(placeholder.put(&krate, &mut record, &mut values, format.span())?);
                record.push('}');
            }
            _ => {}
        }
    }
    if let Some(unused) = values.used.iter().position(|used| !used) {
        return Err(format!("argument {unused} of the log is not used"));
    }

    let mut references = TokenStream::new();
    for value in values.tokens {
        references.extend(fill("&(__0),", &[value]));
    }
    let record: TokenStream = TokenTree::Literal(Literal::string(&record)).into();
    Ok(fill(
        "if __0::log::is_on(__0::log::Level::__1) {
            #[cfg_attr(target_os = \"none\", unsafe(link_section = \".devkit_log\"))]
            static RECORD: __0::console::record::Record<{ module_path!().len() }, { __2.len() }> =
                __0::console::record::Record::new(__0::log::Level::__1 as u8, line!(), module_path!(), __2);
            match (__3) {
                __args => {
                    #[allow(unused_imports)]
                    use __0::console::record::{ByText as _, ByValue as _};
                    #[allow(unused_mut)]
                    let mut __line = __0::console::record::Line::new(&raw const RECORD as usize);
                    __4
                    __line.send();
                }
            }
        }",
        &[krate, level, record, references, puts],
    ))
}

/// At its commas, which are not those of the expressions, as macros give each of
/// them as a group.
fn split(input: TokenStream) -> Vec<TokenStream> {
    let mut parts = vec![TokenStream::new()];
    for token in input {
        match token {
            TokenTree::Punct(p) if p.as_char() == ',' => parts.push(TokenStream::new()),
            token => parts.last_mut().unwrap().extend([token]),
        }
    }
    parts
}

/// Without the group that macros put around what they took as one.
fn ungroup(tokens: TokenStream) -> TokenStream {
    let mut inside = tokens.clone().into_iter();
    match (inside.next(), inside.next()) {
        (Some(TokenTree::Group(group)), None) if group.delimiter() == Delimiter::None => ungroup(group.stream()),
        _ => tokens,
    }
}

fn literal(tokens: TokenStream) -> Option<Literal> {
    match ungroup(tokens).into_iter().next()? {
        TokenTree::Literal(literal) => Some(literal),
        _ => None,
    }
}

/// `code` with `parts[n]` for each `__n`.
pub fn fill(code: &str, parts: &[TokenStream]) -> TokenStream {
    fn replace(tokens: TokenStream, parts: &[TokenStream]) -> TokenStream {
        let mut out = TokenStream::new();
        for token in tokens {
            match token {
                TokenTree::Group(group) => {
                    let inside = replace(group.stream(), parts);
                    out.extend([TokenTree::Group(Group::new(group.delimiter(), inside))]);
                }
                TokenTree::Ident(ident) => {
                    let part = ident.to_string().strip_prefix("__").and_then(|n| n.parse::<usize>().ok());
                    match part {
                        Some(part) => out.extend(parts[part].clone()),
                        None => out.extend([TokenTree::Ident(ident)]),
                    }
                }
                token => out.extend([token]),
            }
        }
        out
    }
    replace(code.parse().unwrap(), parts)
}

/// The arguments of the log: first those that are given, then the variables
/// that the format names.
struct Values {
    tokens: Vec<TokenStream>,
    names: Vec<Option<String>>,
    used: Vec<bool>,
    given: usize,
    next: usize,
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Argument {
    Next,
    Index(usize),
    Name(String),
}

impl Values {
    fn new(args: impl Iterator<Item = TokenStream>) -> Self {
        let mut values = Self { tokens: vec![], names: vec![], used: vec![], given: 0, next: 0 };
        for arg in args {
            let tokens: Vec<_> = ungroup(arg.clone()).into_iter().collect();
            let (name, value) = match &tokens[..] {
                [TokenTree::Ident(name), TokenTree::Punct(is), value @ ..]
                    if is.as_char() == '='
                        && !matches!(value.first(), Some(TokenTree::Punct(p)) if p.as_char() == '=') =>
                {
                    (Some(name.to_string()), value.iter().cloned().collect())
                }
                _ => (None, arg),
            };
            values.add(name, value, false);
        }
        values.given = values.tokens.len();
        values
    }

    fn add(&mut self, name: Option<String>, tokens: TokenStream, used: bool) -> usize {
        self.names.push(name);
        self.tokens.push(tokens);
        self.used.push(used);
        self.tokens.len() - 1
    }

    fn find(&mut self, argument: &Argument, span: Span) -> Result<usize, String> {
        let index = match argument {
            Argument::Next => {
                self.next += 1;
                self.next - 1
            }
            Argument::Index(index) => *index,
            Argument::Name(name) => match self.names.iter().position(|n| n.as_ref() == Some(name)) {
                Some(index) => index,
                None => {
                    let ident = match name.strip_prefix("r#") {
                        Some(raw) => Ident::new_raw(raw, span),
                        None => Ident::new(name, span),
                    };
                    return Ok(self.add(Some(name.clone()), TokenTree::Ident(ident).into(), true));
                }
            },
        };
        if !matches!(argument, Argument::Name(_)) && index >= self.given {
            return Err(format!("the format uses argument {index}, but the log has {}", self.given));
        }
        self.used[index] = true;
        Ok(index)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Size {
    None,
    Fixed(String),
    Argument(Argument),
}

/// What is between `{` and `}`.
struct Placeholder {
    argument: Argument,
    /// The fill, alignment, sign and flags.
    flags: String,
    width: Size,
    precision: Size,
    kind: String,
}

impl Placeholder {
    /// Also takes the `}`.
    fn parse(chars: &mut Peekable<Chars>) -> Result<Self, String> {
        let mut text = String::new();
        loop {
            match chars.next().ok_or("there is a `{` without a `}` in the format")? {
                // It may be the fill.
                '}' if !(text.ends_with(':') && chars.peek().is_some_and(|c| "<^>".contains(*c))) => break,
                c => text.push(c),
            }
        }
        let (argument, spec) = text.split_once(':').unwrap_or((&text, ""));
        let argument = Self::argument(argument.trim());
        let spec: Vec<char> = spec.trim_end().chars().collect();
        let mut at = 0;
        let is_align = |at: usize| spec.get(at).is_some_and(|c| "<^>".contains(*c));
        if is_align(1) {
            at = 2;
        } else if is_align(0) {
            at = 1;
        }
        for flag in ["+-", "#"] {
            at += usize::from(spec.get(at).is_some_and(|c| flag.contains(*c)));
        }
        // `0$` is the width that argument 0 has.
        at += usize::from(spec.get(at) == Some(&'0') && spec.get(at + 1) != Some(&'$'));
        let flags = spec[..at].iter().collect();
        let width = Self::size(&spec, &mut at);
        let precision = match spec.get(at) {
            Some('.') => {
                at += 1;
                if spec.get(at) == Some(&'*') {
                    at += 1;
                    Size::Argument(Argument::Next)
                } else {
                    Self::size(&spec, &mut at)
                }
            }
            _ => Size::None,
        };
        Ok(Self { argument, flags, width, precision, kind: spec[at..].iter().collect() })
    }

    fn argument(text: &str) -> Argument {
        match text.parse() {
            Ok(index) => Argument::Index(index),
            Err(_) if text.is_empty() => Argument::Next,
            Err(_) => Argument::Name(text.into()),
        }
    }

    /// Digits, or an argument with a `$` after it.
    fn size(spec: &[char], at: &mut usize) -> Size {
        let is_word = |c: &&char| c.is_alphanumeric() || **c == '_';
        let word: String = spec[*at..].iter().take_while(is_word).collect();
        let len = word.chars().count();
        if len != 0 && spec.get(*at + len) == Some(&'$') {
            *at += len + 1;
            return Size::Argument(Self::argument(&word));
        }
        let digits: String = word.chars().take_while(char::is_ascii_digit).collect();
        *at += digits.len();
        if digits.is_empty() { Size::None } else { Size::Fixed(digits) }
    }

    /// The code that sends it. Adds what the host is to read to `record`: a `$`
    /// is for a size that comes before the value.
    fn put(&self, krate: &TokenStream, record: &mut String, values: &mut Values, span: Span) -> Result<TokenStream, String> {
        // Those that take the next argument do so in this order.
        let precision = match &self.precision {
            Size::Argument(argument) => Some(values.find(argument, span)?),
            _ => None,
        };
        let value = values.find(&self.argument, span)?;
        let width = match &self.width {
            Size::Argument(argument) => Some(values.find(argument, span)?),
            _ => None,
        };

        let mut spec = self.flags.clone();
        let mut text = self.flags.clone();
        let mut used = vec![value];
        let mut add = |size: &Size, index: Option<usize>, before: &str| match (size, index) {
            (_, Some(index)) => {
                text.push_str(&format!("{before}{}$", used.len()));
                spec.push_str(&format!("{before}$"));
                used.push(index);
            }
            (Size::Fixed(digits), _) => {
                text.push_str(&format!("{before}{digits}"));
                spec.push_str(&format!("{before}{digits}"));
            }
            _ => {}
        };
        add(&self.width, width, "");
        add(&self.precision, precision, ".");
        spec.push_str(&self.kind);
        text.push_str(&self.kind);

        if !spec.is_empty() {
            record.push(':');
            record.push_str(&spec);
        }
        let part = |index: usize| -> TokenStream { TokenTree::Literal(Literal::usize_unsuffixed(index)).into() };
        let text: TokenStream = TokenTree::Literal(Literal::string(&format!("{{:{text}}}"))).into();
        let mut sizes = TokenStream::new();
        for &index in &used[1..] {
            sizes.extend(fill("*__args.__0,", &[part(index)]));
        }
        let code = if self.kind == "p" {
            "__0::console::record::put_text(&mut __line, format_args!(__1, *__args.__2, __3));"
        } else {
            "(&__0::console::record::Arg(__args.__2))
                .put(&mut __line, &[__3], format_args!(__1, *__args.__2, __3));"
        };
        Ok(fill(code, &[krate.clone(), text, part(value), sizes]))
    }
}
