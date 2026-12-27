/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Commands of the console: the function, what reads its arguments, and a schema
 * for the ELF file, which docs/console.md describes.
 */

use std::iter::Peekable;

use proc_macro::token_stream::IntoIter;
use proc_macro::{Delimiter, Group, Literal, TokenStream, TokenTree};

use crate::log::fill;

pub fn expand(options: TokenStream, item: TokenStream) -> Result<TokenStream, String> {
    let data = data_of(options)?;
    let mut tokens = item.into_iter().peekable();
    let (attributes, about) = attributes(&mut tokens)?;
    let mut before = TokenStream::new();
    let mut visibility = TokenStream::new();
    let mut is_async = false;
    let name = loop {
        match tokens.next() {
            Some(TokenTree::Ident(word)) if word.to_string() == "fn" => {
                before.extend([TokenTree::Ident(word)]);
                match tokens.next() {
                    Some(TokenTree::Ident(name)) => break name,
                    _ => return Err("expected the name of a function".into()),
                }
            }
            Some(TokenTree::Ident(word)) if word.to_string() == "async" => {
                is_async = true;
                before.extend([TokenTree::Ident(word)]);
            }
            Some(token) => {
                if !is_async {
                    visibility.extend([token.clone()]);
                }
                before.extend([token]);
            }
            None => return Err("a command is a function".into()),
        }
    };
    if !is_async {
        return Err("a command is an `async fn`".into());
    }
    let parameters = match tokens.next() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => group.stream(),
        _ => return Err("a command has no generic parameters".into()),
    };
    if !matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '-') {
        return Err("a command returns a `Result`".into());
    }

    let parameters = parameters_of(parameters)?;
    let text_name = name.to_string().trim_start_matches("r#").to_string();
    let mut schema = format!("{text_name}\n{}:{}\n", name.span().file(), name.span().line());
    let mut declared = TokenStream::new();
    let mut values = TokenStream::new();
    let mut passed = TokenStream::new();
    let mut has_optional = false;
    for (index, parameter) in parameters.iter().enumerate() {
        if has_optional && !parameter.is_optional {
            return Err(format!("`{}` has to be before those that are optional", parameter.name));
        }
        has_optional = parameter.is_optional;
        schema.push_str(&parameter.schema());
        schema.push('\n');
        declared.extend(parameter.declared.clone());
        declared.extend(parse(","));
        values.extend(parameter.value());
        passed.extend(fill("__values.__0,", &[Literal::usize_unsuffixed(index)].map(|i| TokenTree::Literal(i).into())));
    }
    if let Some(data) = &data {
        schema.push_str(&format!("-> {data}\n"));
    }
    schema.push('\n');
    schema.push_str(&about);

    let mut out = attributes;
    out.extend(before);
    out.extend([TokenTree::Ident(name.clone()), group(Delimiter::Parenthesis, declared)]);
    out.extend(tokens);
    let string = |text: &str| -> TokenStream { TokenTree::Literal(Literal::string(text)).into() };
    let length = TokenTree::Literal(Literal::usize_unsuffixed(schema.len())).into();
    // A function and an enum may have the same name, by which `commands!` finds
    // the command.
    out.extend(fill(
        "#[doc(hidden)]
        #[allow(non_camel_case_types)]
        __0 enum __1 {}
        impl __1 {
            pub const COMMAND: ::devkit::console::Command = {
                #[cfg_attr(target_os = \"none\", unsafe(link_section = \".devkit_command\"))]
                static SCHEMA: ::devkit::console::call::Schema<__2> = ::devkit::console::call::Schema::new(__3);
                fn run(bytes: ::devkit::console::call::Bytes) -> ::devkit::console::call::Running {
                    ::devkit::console::call::start(async move {
                        #[allow(unused_variables)]
                        let __values = {
                            #[allow(unused_mut)]
                            let mut __arguments = ::devkit::console::call::Arguments::new(&bytes);
                            let values = (__5);
                            __arguments.end()?;
                            values
                        };
                        __1(__6)
                            .await
                            .map(::devkit::console::call::Returned::<__7>::answer)
                            .map_err(::core::convert::Into::into)
                    })
                }
                ::devkit::console::Command::new(__4, (&raw const SCHEMA).cast(), run)
            };
        }",
        &[
            visibility,
            TokenTree::Ident(name).into(),
            length,
            string(&schema),
            string(&text_name),
            values,
            passed,
            parse(&data.is_some().to_string()),
        ],
    ));
    Ok(out)
}

/// The media type of `data = ".."`.
fn data_of(options: TokenStream) -> Result<Option<String>, String> {
    let options: Vec<_> = options.into_iter().collect();
    let kind = match &options[..] {
        [] => return Ok(None),
        [TokenTree::Ident(name), TokenTree::Punct(equals), TokenTree::Literal(kind)]
            if name.to_string() == "data" && equals.as_char() == '=' =>
        {
            kind.str_value().ok()
        }
        _ => None,
    };
    let is_type = |kind: &String| {
        kind.split('/').count() == 2 && !kind.split('/').any(str::is_empty) && !kind.contains(char::is_whitespace)
    };
    kind.filter(is_type).map(Some).ok_or_else(|| "expected a media type, as `data = \"image/png\"`".into())
}

fn parse(code: &str) -> TokenStream {
    code.parse().unwrap()
}

fn group(delimiter: Delimiter, stream: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(delimiter, stream))
}

/// Those before an item, and the text of its documentation.
fn attributes(tokens: &mut Peekable<IntoIter>) -> Result<(TokenStream, String), String> {
    let mut attributes = TokenStream::new();
    let mut lines = Vec::new();
    while let Some(sign) = tokens.next_if(|token| matches!(token, TokenTree::Punct(p) if p.as_char() == '#')) {
        let Some(TokenTree::Group(attribute)) = tokens.next() else { return Err("expected an attribute".into()) };
        let inside: Vec<_> = attribute.stream().into_iter().collect();
        if let [TokenTree::Ident(name), TokenTree::Punct(_), TokenTree::Literal(text)] = &inside[..]
            && name.to_string() == "doc"
            && let Ok(text) = text.str_value()
        {
            lines.push(text.strip_prefix(' ').unwrap_or(&text).to_string());
        }
        attributes.extend([sign, TokenTree::Group(attribute)]);
    }
    Ok((attributes, lines.join("\n").trim().into()))
}

enum Kind {
    /// Its type, and the least and the greatest value.
    Integer(String, Option<(String, String)>),
    Number(String, Option<(String, String)>),
    Bool,
    Choice(Vec<String>),
    Text,
}

struct Parameter {
    name: String,
    is_optional: bool,
    kind: Kind,
    /// Without what is only for this macro.
    declared: TokenStream,
}

fn parameters_of(tokens: TokenStream) -> Result<Vec<Parameter>, String> {
    let mut parts = vec![TokenStream::new()];
    for token in tokens {
        match token {
            TokenTree::Punct(p) if p.as_char() == ',' => parts.push(TokenStream::new()),
            token => parts.last_mut().unwrap().extend([token]),
        }
    }
    parts.into_iter().filter(|part| !part.is_empty()).map(Parameter::parse).collect()
}

impl Parameter {
    fn parse(tokens: TokenStream) -> Result<Self, String> {
        let mut declared = TokenStream::new();
        let mut range = None;
        let mut choices = None;
        let mut tokens = tokens.into_iter().peekable();
        while let Some(sign) = tokens.next_if(|token| matches!(token, TokenTree::Punct(p) if p.as_char() == '#')) {
            let Some(TokenTree::Group(attribute)) = tokens.next() else { return Err("expected an attribute".into()) };
            let inside: Vec<_> = attribute.stream().into_iter().collect();
            match &inside[..] {
                [TokenTree::Ident(name), TokenTree::Group(values)] if name.to_string() == "range" => {
                    range = Some(limits(&values.stream().to_string())?);
                }
                [TokenTree::Ident(name), TokenTree::Group(values)] if name.to_string() == "choices" => {
                    choices = Some(words(values.stream())?);
                }
                _ => declared.extend([sign, TokenTree::Group(attribute)]),
            }
        }
        let rest: Vec<_> = tokens.collect();
        let colon = rest.iter().position(|token| matches!(token, TokenTree::Punct(p) if p.as_char() == ':'));
        let name = match colon.and_then(|at| rest[..at].last()) {
            Some(TokenTree::Ident(name)) => name.to_string().trim_start_matches("r#").to_string(),
            _ => return Err("an argument of a command needs a name".into()),
        };
        let written: String = rest[colon.unwrap() + 1..].iter().map(ToString::to_string).collect();
        let inner = written.strip_prefix("Option<").and_then(|rest| rest.strip_suffix('>'));
        let is_optional = inner.is_some();
        let is_text = |kind: &str| kind.trim_start_matches("::").rsplit("::").next() == Some("String");
        let kind = match (inner.unwrap_or(&written), range, choices) {
            (kind, range, None) if bounds(kind).is_some() => {
                if let (Some((least, greatest)), Some(bounds)) = (&range, bounds(kind)) {
                    let has = |value: &str| {
                        value.parse().is_ok_and(|value: i128| (bounds.0..=bounds.1).contains(&value))
                    };
                    if !has(least) || !has(greatest) {
                        return Err(format!("the `range` of `{name}` is not one of `{kind}`"));
                    }
                }
                Kind::Integer(kind.into(), range)
            }
            (kind @ ("f32" | "f64"), range, None) => Kind::Number(kind.into(), range),
            ("bool", None, None) => Kind::Bool,
            (kind, None, Some(choices)) if kind == "&'staticstr" || is_text(kind) => Kind::Choice(choices),
            (kind, None, None) if is_text(kind) => Kind::Text,
            (_, None, None) => {
                return Err(format!(
                    "`{name}` has to be an integer, a float, a `bool` or a `String`, or an `Option` of one"
                ));
            }
            _ => return Err(format!("`range` is for numbers, and `choices` for a `String`, which `{name}` is not")),
        };
        declared.extend(rest);
        Ok(Self { name, is_optional, kind, declared })
    }

    /// Its line, as docs/console.md tells.
    fn schema(&self) -> String {
        let optional = if self.is_optional { "?" } else { "" };
        let limits = |limits: &Option<(String, String)>| match limits {
            Some((least, greatest)) => format!(" {least} {greatest}"),
            None => String::new(),
        };
        let kind = match &self.kind {
            Kind::Integer(kind, range) => {
                let bounds = || bounds(kind).map(|(least, greatest)| (least.to_string(), greatest.to_string()));
                format!("integer{}", limits(&range.clone().or_else(bounds)))
            }
            Kind::Number(_, range) => format!("number{}", limits(range)),
            Kind::Bool => "bool".into(),
            Kind::Choice(choices) => format!("choice {}", choices.join(" ")),
            Kind::Text => "text".into(),
        };
        format!("{optional}{} {kind}", self.name)
    }

    /// The code that reads it, with a comma.
    fn value(&self) -> TokenStream {
        let read = match &self.kind {
            Kind::Integer(kind, _) => format!("__arguments.integer::<{kind}>()?"),
            Kind::Number(kind, _) => format!("__arguments.number()? as {kind}"),
            Kind::Bool => "__arguments.flag()?".into(),
            Kind::Choice(choices) => format!("::core::convert::Into::into(__arguments.choice(&{choices:?})?)"),
            Kind::Text => "__arguments.text()?".into(),
        };
        if self.is_optional {
            parse(&format!("if __arguments.is_over() {{ None }} else {{ Some({read}) }},"))
        } else {
            parse(&format!("{read},"))
        }
    }
}

/// The least and the greatest value of an integer.
fn bounds(kind: &str) -> Option<(i128, i128)> {
    Some(match kind {
        "u8" => (0, u8::MAX.into()),
        "u16" => (0, u16::MAX.into()),
        "u32" | "usize" => (0, u32::MAX.into()),
        "u64" => (0, u64::MAX.into()),
        "i8" => (i8::MIN.into(), i8::MAX.into()),
        "i16" => (i16::MIN.into(), i16::MAX.into()),
        "i32" | "isize" => (i32::MIN.into(), i32::MAX.into()),
        "i64" => (i64::MIN.into(), i64::MAX.into()),
        _ => return None,
    })
}

fn limits(range: &str) -> Result<(String, String), String> {
    let plain: String = range.chars().filter(|c| !c.is_whitespace() && *c != '_').collect();
    let is_number = |text: &str| text.parse::<f64>().is_ok_and(f64::is_finite);
    match plain.split_once("..=") {
        Some((least, greatest)) if is_number(least) && is_number(greatest) => Ok((least.into(), greatest.into())),
        _ => Err("`range` takes two numbers, as `0..=100`".into()),
    }
}

fn words(tokens: TokenStream) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    for token in tokens {
        match token {
            TokenTree::Punct(p) if p.as_char() == ',' => {}
            TokenTree::Literal(literal) => match literal.str_value() {
                Ok(word) if !word.is_empty() && !word.contains(char::is_whitespace) => words.push(word),
                _ => return Err("each of the `choices` is a word".into()),
            },
            _ => return Err("`choices` takes strings".into()),
        }
    }
    if words.is_empty() { Err("there are no `choices`".into()) } else { Ok(words) }
}
