/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Attribute macros, which devkit-core exports.
 */

use proc_macro::{Delimiter, Span, TokenStream, TokenTree};

/// Puts a function into a group of code, whose memory the target's `code`
/// settings choose: `#[code(my_isr)]` is for `my-isr` there. What it calls
/// stays where it is, unless it is inlined or has this, too. Is for speed, and
/// does not make the function safe to call without the flash.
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
    if group == "ram" {
        return Err("`ram` is reserved");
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
