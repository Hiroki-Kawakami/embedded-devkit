/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Procedural macros, which devkit-core exports.
 */

#![feature(proc_macro_value)]

mod command;
mod log;

use proc_macro::{Delimiter, Group, Ident, Span, TokenStream, TokenTree};

/// Makes an `async fn` that returns a `Result<String, String>` a command of the
/// console, for `console::commands!`. With `data = "image/png"`, or another media
/// type, it returns an `Answer` instead of the text. Its arguments are integers,
/// floats, `bool`s and `String`s, those at the end maybe in an `Option`.
/// `#[range(0..=9)]` is for numbers, and `#[choices("a", "b")]` for a `String`.
/// The host shows them with the documentation of the function.
#[proc_macro_attribute]
pub fn command(options: TokenStream, item: TokenStream) -> TokenStream {
    command::expand(options, item)
        .unwrap_or_else(|message| format!("::core::compile_error!({message:?});").parse().unwrap())
}

/// Puts a function into a group of code, whose memory the target's `code`
/// settings choose: `#[code(my_isr)]` is for `my-isr` there. `#[code(ram)]` is
/// always in RAM. What it calls stays where it is, unless it is inlined or has
/// this, too, so it is not safe to call without the flash by itself.
#[proc_macro_attribute]
pub fn code(group: TokenStream, item: TokenStream) -> TokenStream {
    match attributes(&group.to_string(), item.clone()) {
        Ok(mut out) => {
            out.extend(item);
            out
        }
        Err(message) => {
            let mut out: TokenStream = format!("::core::compile_error!({message:?});").parse().unwrap();
            out.extend(item);
            out
        }
    }
}

fn attributes(group: &str, item: TokenStream) -> Result<TokenStream, &'static str> {
    let is_word = |word: &str| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    if !group.split('_').all(is_word) {
        return Err("expected the name of a group: lowercase words and digits, with `_` in between");
    }
    let function = function(item)?;
    // The linker drops unused functions by section, so each has its own.
    let span = Span::call_site();
    let file = span.file().bytes().fold(0x811c_9dc5, |hash: u32, b| (hash ^ b as u32).wrapping_mul(0x0100_0193));
    let section = format!(".code.{}.{function}.{file:08x}.{}", group.replace('_', "-"), span.line());
    // Hosts, for unit tests, may have other rules for names. Inlined into a
    // caller, the function would be where that is.
    let attributes = format!("#[cfg_attr(target_os = \"none\", unsafe(link_section = {section:?}))] #[inline(never)]");
    Ok(attributes.parse().unwrap())
}

/// Its name.
fn function(item: TokenStream) -> Result<String, &'static str> {
    let mut tokens = item.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                if let Some(TokenTree::Group(attribute)) = tokens.next()
                    && let Some(TokenTree::Ident(name)) = attribute.stream().into_iter().next()
                    && name.to_string() == "inline"
                {
                    return Err("`code` functions are never inlined");
                }
            }
            TokenTree::Ident(word) => match (word.to_string().as_str(), tokens.peek()) {
                ("async", _) => return Err("`code` would not apply to the body of an async fn"),
                ("fn", Some(TokenTree::Ident(name))) => return Ok(name.to_string().replace("r#", "")),
                _ => {}
            },
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => break,
            _ => {}
        }
    }
    Err("`code` is only for functions")
}

/// A log for the host to format, for the macros of `devkit::log`:
/// `(krate, level, format, arguments..)`.
#[doc(hidden)]
#[proc_macro]
pub fn log_record(input: TokenStream) -> TokenStream {
    log::expand(input).unwrap_or_else(|message| format!("::core::compile_error!({message:?})").parse().unwrap())
}

/// The getter and setter of a field, for `devkit::reg_fields!`:
/// `(krate, name, msb, lsb)` for a `u32`, or `(krate, name, bit)` for a `bool`.
// A procedural macro, as `macro_rules!` can only make the setter's name with a
// feature that every crate using it would have to enable.
#[doc(hidden)]
#[proc_macro]
pub fn reg_field(input: TokenStream) -> TokenStream {
    let mut args = vec![TokenStream::new()];
    for token in input {
        match token {
            TokenTree::Punct(p) if p.as_char() == ',' => args.push(TokenStream::new()),
            token => args.last_mut().unwrap().extend([token]),
        }
    }
    let name = match args.get(1).map(|a| a.clone().into_iter().collect::<Vec<_>>()).as_deref() {
        Some([TokenTree::Ident(name)]) => name.clone(),
        _ => return "::core::compile_error!(\"expected the name of a field\");".parse().unwrap(),
    };
    let (lsb, width, kind) = match &args[..] {
        [_, _, bit] => (bit.clone(), "1".parse().unwrap(), "bool"),
        [_, _, msb, lsb] => {
            let mut width = TokenStream::new();
            width.extend([group(Delimiter::Parenthesis, msb.clone())]);
            width.extend("-".parse::<TokenStream>().unwrap());
            width.extend([group(Delimiter::Parenthesis, lsb.clone())]);
            width.extend("+ 1".parse::<TokenStream>().unwrap());
            (lsb.clone(), width, "u32")
        }
        _ => return "::core::compile_error!(\"expected `krate, name, msb, lsb` or `krate, name, bit`\");".parse().unwrap(),
    };
    let krate = &args[0];
    let call = |function: &str, first: &str, value: TokenStream| {
        let mut call = krate.clone();
        call.extend(format!("::reg::{function}").parse::<TokenStream>().unwrap());
        let mut arguments: TokenStream = first.parse().unwrap();
        arguments.extend([group(Delimiter::Parenthesis, lsb.clone())]);
        arguments.extend(",".parse::<TokenStream>().unwrap());
        arguments.extend([group(Delimiter::Parenthesis, width.clone())]);
        arguments.extend(value);
        call.extend([group(Delimiter::Parenthesis, arguments)]);
        call
    };

    let mut get = call("get", "self.0,", TokenStream::new());
    if kind == "bool" {
        get.extend("!= 0".parse::<TokenStream>().unwrap());
    }
    let value = if kind == "bool" { ", value as u32" } else { ", value" };
    let set = call("set", "&mut self.0,", value.parse().unwrap());
    let setter = Ident::new(&format!("set_{name}"), name.span());

    let mut out: TokenStream = "pub const fn".parse().unwrap();
    out.extend([TokenTree::Ident(name)]);
    out.extend(format!("(self) -> {kind}").parse::<TokenStream>().unwrap());
    out.extend([group(Delimiter::Brace, get)]);
    out.extend("pub const fn".parse::<TokenStream>().unwrap());
    out.extend([TokenTree::Ident(setter)]);
    out.extend(format!("(&mut self, value: {kind})").parse::<TokenStream>().unwrap());
    out.extend([group(Delimiter::Brace, set)]);
    out
}

fn group(delimiter: Delimiter, stream: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(delimiter, stream))
}
