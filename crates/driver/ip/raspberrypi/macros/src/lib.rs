/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The parser of `pio!` and `pio_instr!` of `driver_raspberrypi`, which turns
 * PIO assembly into calls of its assembler for const evaluation.
 */

use std::collections::HashMap;

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// `krate; program`, from `driver_raspberrypi::pio!`.
#[doc(hidden)]
#[proc_macro]
pub fn pio(input: TokenStream) -> TokenStream {
    let (krate, tokens) = split_krate(input);
    program(&krate, tokens).unwrap_or_else(Error::into_tokens)
}

/// `krate; instruction`, from `driver_raspberrypi::pio_instr!`.
#[doc(hidden)]
#[proc_macro]
pub fn pio_instr(input: TokenStream) -> TokenStream {
    let (krate, tokens) = split_krate(input);
    instruction(&krate, tokens).unwrap_or_else(Error::into_tokens)
}

struct Error {
    span: Span,
    message: String,
}

type Result<T> = std::result::Result<T, Error>;

impl Error {
    fn new(span: Span, message: impl Into<String>) -> Self {
        Self { span, message: message.into() }
    }

    fn into_tokens(self) -> TokenStream {
        let mut message = Literal::string(&self.message);
        message.set_span(self.span);
        let tokens: [TokenTree; 4] = [
            Ident::new("compile_error", self.span).into(),
            punct('!', self.span),
            TokenTree::Group(Group::new(Delimiter::Parenthesis, TokenTree::Literal(message).into())),
            punct(';', self.span),
        ];
        let mut block = TokenStream::new();
        block.extend(tokens);
        TokenTree::Group(Group::new(Delimiter::Brace, block)).into()
    }
}

fn punct(c: char, span: Span) -> TokenTree {
    let mut p = Punct::new(c, Spacing::Alone);
    p.set_span(span);
    p.into()
}

fn split_krate(input: TokenStream) -> (TokenStream, Vec<TokenTree>) {
    let mut krate = TokenStream::new();
    let mut tokens = input.into_iter();
    for token in tokens.by_ref() {
        if is_punct(&token, ';') {
            break;
        }
        krate.extend([token]);
    }
    (krate, tokens.collect())
}

fn is_punct(token: &TokenTree, c: char) -> bool {
    matches!(token, TokenTree::Punct(p) if p.as_char() == c)
}

fn is_word(token: Option<&TokenTree>, word: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(i)) if i.to_string() == word)
}

fn word(token: &TokenTree) -> Option<String> {
    match token {
        TokenTree::Ident(i) => Some(i.to_string()),
        _ => None,
    }
}

fn code(s: &str) -> TokenStream {
    s.parse().unwrap()
}

fn brace(stream: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(Delimiter::Brace, stream))
}

fn paren(stream: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(Delimiter::Parenthesis, stream))
}

enum Stmt {
    /// After the `.`, without the `;`.
    Directive(Vec<TokenTree>),
    Label { public: bool, name: Ident, index: Option<TokenTree> },
    /// Without the `;`.
    Instr(Vec<TokenTree>),
    /// The branches; the last has no condition if it is an `else`.
    If(Vec<(Option<TokenStream>, Vec<Stmt>)>),
    For { var: Ident, start: TokenStream, end: TokenStream, inclusive: bool, body: Vec<Stmt>, scope: usize },
}

fn parse_block(tokens: Vec<TokenTree>) -> Result<Vec<Stmt>> {
    let mut stmts = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        if is_punct(token, '.') {
            let (statement, next) = until_semicolon(&tokens, i + 1)?;
            stmts.push(Stmt::Directive(statement));
            i = next;
            continue;
        }
        let Some(name) = word(token) else {
            return Err(Error::new(token.span(), "expected a directive, a label or an instruction"));
        };
        match name.as_str() {
            "if" => {
                let (stmt, next) = parse_if(&tokens, i)?;
                stmts.push(stmt);
                i = next;
            }
            "for" => {
                let (stmt, next) = parse_for(&tokens, i)?;
                stmts.push(stmt);
                i = next;
            }
            "public" => {
                let Some(TokenTree::Ident(label)) = tokens.get(i + 1) else {
                    return Err(Error::new(token.span(), "expected a label after `public`"));
                };
                if !tokens.get(i + 2).is_some_and(|t| is_label_colon(&tokens, i + 2, t)) {
                    return Err(Error::new(label.span(), "expected `:` after the label"));
                }
                stmts.push(Stmt::Label { public: true, name: label.clone(), index: None });
                i += 3;
            }
            _ => {
                let TokenTree::Ident(ident) = token else { unreachable!() };
                if tokens.get(i + 1).is_some_and(|t| is_label_colon(&tokens, i + 1, t)) {
                    stmts.push(Stmt::Label { public: false, name: ident.clone(), index: None });
                    i += 2;
                } else if let Some(TokenTree::Group(g)) = tokens.get(i + 1)
                    && g.delimiter() == Delimiter::Bracket
                    && tokens.get(i + 2).is_some_and(|t| is_label_colon(&tokens, i + 2, t))
                {
                    let index = single(g)?;
                    stmts.push(Stmt::Label { public: false, name: ident.clone(), index: Some(index) });
                    i += 3;
                } else {
                    let (statement, next) = until_semicolon(&tokens, i)?;
                    stmts.push(Stmt::Instr(statement));
                    i = next;
                }
            }
        }
    }
    Ok(stmts)
}

/// A `:` that is not part of `::`.
fn is_label_colon(tokens: &[TokenTree], i: usize, token: &TokenTree) -> bool {
    match token {
        TokenTree::Punct(p) if p.as_char() == ':' => {
            p.spacing() == Spacing::Alone && !tokens.get(i + 1).is_some_and(|t| is_punct(t, ':'))
        }
        _ => false,
    }
}

fn until_semicolon(tokens: &[TokenTree], start: usize) -> Result<(Vec<TokenTree>, usize)> {
    let mut end = start;
    while end < tokens.len() && !is_punct(&tokens[end], ';') {
        end += 1;
    }
    if end == tokens.len() {
        let span = tokens.get(start).or(tokens.last()).map_or(Span::call_site(), TokenTree::span);
        return Err(Error::new(span, "expected `;` at the end"));
    }
    Ok((tokens[start..end].to_vec(), end + 1))
}

/// The tokens up to the next `{ ... }`, which is returned too.
fn until_brace(tokens: &[TokenTree], start: usize) -> Result<(TokenStream, Group, usize)> {
    let mut stream = TokenStream::new();
    let mut i = start;
    while i < tokens.len() {
        if let TokenTree::Group(g) = &tokens[i]
            && g.delimiter() == Delimiter::Brace
        {
            return Ok((stream, g.clone(), i + 1));
        }
        stream.extend([tokens[i].clone()]);
        i += 1;
    }
    Err(Error::new(tokens[start - 1].span(), "expected `{ ... }`"))
}

fn parse_if(tokens: &[TokenTree], start: usize) -> Result<(Stmt, usize)> {
    let mut branches = Vec::new();
    let mut i = start;
    loop {
        let (condition, body, next) = until_brace(tokens, i + 1)?;
        branches.push((Some(condition), parse_block(body.stream().into_iter().collect())?));
        i = next;
        if !is_word(tokens.get(i), "else") {
            break;
        }
        if is_word(tokens.get(i + 1), "if") {
            i += 1;
            continue;
        }
        let Some(TokenTree::Group(body)) = tokens.get(i + 1) else {
            return Err(Error::new(tokens[i].span(), "expected `{ ... }` after `else`"));
        };
        branches.push((None, parse_block(body.stream().into_iter().collect())?));
        i += 2;
        break;
    }
    Ok((Stmt::If(branches), i))
}

fn parse_for(tokens: &[TokenTree], start: usize) -> Result<(Stmt, usize)> {
    let Some(TokenTree::Ident(var)) = tokens.get(start + 1) else {
        return Err(Error::new(tokens[start].span(), "expected the name of the variable"));
    };
    if !is_word(tokens.get(start + 2), "in") {
        return Err(Error::new(var.span(), "expected `in`"));
    }
    let (range, body, next) = until_brace(tokens, start + 3)?;
    let range: Vec<TokenTree> = range.into_iter().collect();
    let mut split = None;
    for i in 0..range.len().saturating_sub(1) {
        if let (TokenTree::Punct(a), TokenTree::Punct(b)) = (&range[i], &range[i + 1])
            && a.as_char() == '.'
            && a.spacing() == Spacing::Joint
            && b.as_char() == '.'
        {
            let inclusive = b.spacing() == Spacing::Joint && range.get(i + 2).is_some_and(|t| is_punct(t, '='));
            split = Some((i, inclusive));
            break;
        }
    }
    let Some((at, inclusive)) = split else {
        return Err(Error::new(var.span(), "expected a range, `a..b` or `a..=b`"));
    };
    let start_tokens: TokenStream = range[..at].iter().cloned().collect();
    let end_tokens: TokenStream = range[at + 2 + inclusive as usize..].iter().cloned().collect();
    if start_tokens.is_empty() || end_tokens.is_empty() {
        return Err(Error::new(var.span(), "the range needs a start and an end"));
    }
    let body = parse_block(body.stream().into_iter().collect())?;
    Ok((Stmt::For { var: var.clone(), start: start_tokens, end: end_tokens, inclusive, body, scope: 0 }, next))
}

/// The only token of `[...]`.
fn single(group: &Group) -> Result<TokenTree> {
    let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
    match &tokens[..] {
        [token] => Ok(token.clone()),
        _ => Err(Error::new(group.span(), "expected one value: a literal, a name, or `{ expression }`")),
    }
}

struct Scope {
    parent: Option<usize>,
    labels: HashMap<String, u16>,
}

#[derive(Default)]
struct Names {
    scopes: Vec<Scope>,
    indexed: HashMap<String, u16>,
    next_id: u16,
    /// Of `public` labels, in order.
    public: Vec<(String, u16)>,
    irqs: HashMap<String, u8>,
    irq_order: Vec<(String, bool)>,
}

impl Names {
    fn collect(&mut self, stmts: &mut [Stmt], scope: usize, top: bool) -> Result<()> {
        for stmt in stmts {
            match stmt {
                Stmt::Label { public, name, index } => {
                    let text = name.to_string();
                    if index.is_some() {
                        if self.scopes.iter().any(|s| s.labels.contains_key(&text)) {
                            return Err(Error::new(name.span(), "a label cannot be both indexed and not"));
                        }
                        if !self.indexed.contains_key(&text) {
                            self.indexed.insert(text, self.next_id);
                            self.next_id += 1;
                        }
                        continue;
                    }
                    if self.indexed.contains_key(&text) {
                        return Err(Error::new(name.span(), "a label cannot be both indexed and not"));
                    }
                    let id = match self.scopes[scope].labels.get(&text) {
                        Some(&id) => id,
                        None => {
                            let id = self.next_id;
                            self.next_id += 1;
                            self.scopes[scope].labels.insert(text.clone(), id);
                            id
                        }
                    };
                    if *public {
                        if scope != 0 {
                            return Err(Error::new(name.span(), "`public` labels cannot be in loops"));
                        }
                        if !self.public.iter().any(|(n, _)| *n == text) {
                            self.public.push((text, id));
                        }
                    }
                }
                Stmt::Directive(tokens) if is_word(tokens.first(), "irq") => {
                    if !top {
                        return Err(Error::new(tokens[0].span(), "`.irq` cannot be in `if` or `for`"));
                    }
                    let public = is_word(tokens.get(1), "public");
                    let (name, rest) = match &tokens[1 + public as usize..] {
                        [TokenTree::Ident(name), rest @ ..] => (name, rest),
                        _ => return Err(Error::new(tokens[0].span(), "expected `.irq [public] name;`")),
                    };
                    if let Some(extra) = rest.first() {
                        return Err(Error::new(extra.span(), "expected `;`"));
                    }
                    if self.irqs.contains_key(&name.to_string()) {
                        return Err(Error::new(name.span(), "the flag is declared twice"));
                    }
                    if self.irq_order.len() == 8 {
                        return Err(Error::new(name.span(), "a PIO has 8 flags"));
                    }
                    self.irqs.insert(name.to_string(), self.irq_order.len() as u8);
                    self.irq_order.push((name.to_string(), public));
                }
                Stmt::If(branches) => {
                    for (_, body) in branches {
                        self.collect(body, scope, false)?;
                    }
                }
                Stmt::For { body, scope: id, var, .. } => {
                    *id = self.scopes.len();
                    if *id == 32 {
                        return Err(Error::new(var.span(), "a program has at most 31 loops"));
                    }
                    self.scopes.push(Scope { parent: Some(scope), labels: HashMap::new() });
                    self.collect(body, *id, false)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The label of that name that `scope` sees: its id and the scope that
    /// has it.
    fn label(&self, name: &str, mut scope: usize) -> Option<(u16, usize)> {
        loop {
            if let Some(&id) = self.scopes[scope].labels.get(name) {
                return Some((id, scope));
            }
            scope = self.scopes[scope].parent?;
        }
    }
}

struct Gen<'a> {
    krate: &'a TokenStream,
    names: &'a Names,
    out: TokenStream,
    /// Whether it uses instructions of PIO version 1.
    v1: bool,
}

const ASM: &str = "__pio_asm";

impl Gen<'_> {
    fn path(&self, item: &str) -> TokenStream {
        let mut path = self.krate.clone();
        path.extend(code(&format!("::pio::__asm::{item}")));
        path
    }

    /// `__pio_asm.method(arguments);`
    fn call(&mut self, method: &str, arguments: Vec<TokenStream>) {
        self.out.extend(code(&format!("{ASM}.{method}")));
        self.out.extend([paren(join(arguments))]);
        self.out.extend(code(";"));
    }

    fn block(&mut self, stmts: &[Stmt], scope: usize) -> Result<()> {
        for stmt in stmts {
            match stmt {
                Stmt::Directive(tokens) => self.directive(tokens)?,
                Stmt::Label { name, index, .. } => {
                    let target = match index {
                        Some(index) => self.indexed_target(name, index)?,
                        None => {
                            let (id, _) = self.names.label(&name.to_string(), scope).unwrap();
                            self.target(id, scope, name)
                        }
                    };
                    self.call("label", vec![target]);
                }
                Stmt::Instr(tokens) => self.instruction(tokens, scope)?,
                Stmt::If(branches) => {
                    for (n, (condition, body)) in branches.iter().enumerate() {
                        if n > 0 {
                            self.out.extend(code("else"));
                        }
                        if let Some(condition) = condition {
                            self.out.extend(code("if"));
                            self.out.extend(condition.clone());
                        }
                        let outer = std::mem::take(&mut self.out);
                        self.block(body, scope)?;
                        let inner = std::mem::replace(&mut self.out, outer);
                        self.out.extend([brace(inner)]);
                    }
                }
                Stmt::For { var, start, end, inclusive, body, scope: id } => {
                    let outer = std::mem::take(&mut self.out);
                    self.out.extend(code("let mut __pio_i ="));
                    self.out.extend(start.clone());
                    self.out.extend(code("; let __pio_end ="));
                    self.out.extend(end.clone());
                    self.out.extend(code(&format!("; while __pio_i {} __pio_end", if *inclusive { "<=" } else { "<" })));
                    let header = std::mem::take(&mut self.out);
                    self.out.extend(code("#[allow(unused_variables)] let"));
                    self.out.extend([TokenTree::Ident(var.clone())]);
                    self.out.extend(code("= __pio_i;"));
                    self.call("enter", vec![code(&id.to_string())]);
                    self.block(body, *id)?;
                    self.out.extend(code("__pio_i += 1;"));
                    let looped = std::mem::replace(&mut self.out, header);
                    self.out.extend([brace(looped)]);
                    let whole = std::mem::replace(&mut self.out, outer);
                    self.out.extend([brace(whole)]);
                }
            }
        }
        Ok(())
    }

    fn target(&self, id: u16, scope: usize, name: &Ident) -> TokenStream {
        let mut call = code(&format!("{ASM}.target"));
        call.extend([paren(join(vec![
            code(&id.to_string()),
            code(&scope.to_string()),
            TokenTree::Literal(Literal::string(&format!("label `{name}`"))).into(),
        ]))]);
        call
    }

    fn indexed_target(&self, name: &Ident, index: &TokenTree) -> Result<TokenStream> {
        let Some(&id) = self.names.indexed.get(&name.to_string()) else {
            return Err(Error::new(name.span(), "no label of that name has an index"));
        };
        let mut call = code(&format!("{ASM}.indexed_target"));
        call.extend([paren(join(vec![
            code(&id.to_string()),
            value(index)?,
            TokenTree::Literal(Literal::string(&format!("label `{name}[..]`"))).into(),
        ]))]);
        Ok(call)
    }

    fn directive(&mut self, tokens: &[TokenTree]) -> Result<()> {
        let ctx = context(".", tokens);
        let Some(TokenTree::Ident(name)) = tokens.first() else {
            return Err(Error::new(tokens.first().map_or(Span::call_site(), TokenTree::span), "expected a directive"));
        };
        let rest = &tokens[1..];
        let name_text = name.to_string();
        match name_text.as_str() {
            "out" | "set" | "side_set" | "in" | "jmp" => self.pins(&name_text, name, rest, ctx),
            "gpio" => {
                let (index, rest) = match rest {
                    [TokenTree::Group(g), rest @ ..] if g.delimiter() == Delimiter::Bracket => (single(g)?, rest),
                    _ => return Err(Error::new(name.span(), "expected `.gpio[n]: pull up;` or `pull down`")),
                };
                let pull = match rest {
                    [colon, p, direction] if is_punct(colon, ':') && is_word(Some(p), "pull") => pull(direction)?,
                    _ => return Err(Error::new(name.span(), "expected `: pull up` or `: pull down`")),
                };
                let gpio = value(&index)?;
                self.call("gpio", vec![gpio, pull_path(self, pull), ctx]);
                Ok(())
            }
            "osr" | "isr" => {
                let mut right = true;
                let mut auto = false;
                let mut threshold = code("32");
                let mut i = 0;
                while i < rest.len() {
                    match word(&rest[i]).as_deref() {
                        Some("left") => right = false,
                        Some("right") => right = true,
                        Some("auto") => auto = true,
                        _ => threshold = value(&rest[i])?,
                    }
                    i += 1;
                }
                let osr = name_text == "osr";
                self.call("shift", vec![code(&osr.to_string()), code(&right.to_string()), code(&auto.to_string()), threshold, ctx]);
                Ok(())
            }
            "fifo" => {
                let mode = match rest.first().and_then(word).as_deref() {
                    Some("txrx") => "TxRx",
                    Some("tx") => "Tx",
                    Some("rx") => "Rx",
                    Some("txput") => "TxPut",
                    Some("txget") => "TxGet",
                    Some("putget") => "PutGet",
                    _ => return Err(Error::new(name.span(), "expected txrx, tx, rx, txput, txget or putget")),
                };
                if rest.len() != 1 {
                    return Err(Error::new(rest[1].span(), "expected `;`"));
                }
                if matches!(mode, "TxPut" | "TxGet" | "PutGet") {
                    self.v1 = true;
                }
                let mut fifo = self.krate.clone();
                fifo.extend(code(&format!("::pio::__asm::Fifo::{mode}")));
                self.call("fifo", vec![fifo]);
                Ok(())
            }
            "mov_status" => self.mov_status(name, rest, ctx),
            "origin" => {
                let [origin] = rest else { return Err(Error::new(name.span(), "expected `.origin n;`")) };
                let origin = value(origin)?;
                self.call("origin", vec![origin, ctx]);
                Ok(())
            }
            "wrap_target" | "wrap" => {
                if let Some(extra) = rest.first() {
                    return Err(Error::new(extra.span(), "expected `;`"));
                }
                self.call(&name_text, vec![ctx]);
                Ok(())
            }
            "irq" => {
                let public = is_word(rest.first(), "public");
                let name = &rest[public as usize];
                let literal = TokenTree::Literal(Literal::string(&name.to_string())).into();
                self.call("irq_name", vec![literal, code(&public.to_string())]);
                Ok(())
            }
            "word" => {
                let [word] = rest else { return Err(Error::new(name.span(), "expected `.word value;`")) };
                let word = value(word)?;
                self.call("word", vec![word, ctx]);
                Ok(())
            }
            _ => Err(Error::new(name.span(), "no such directive")),
        }
    }

    fn pins(&mut self, group: &str, name: &Ident, rest: &[TokenTree], ctx: TokenStream) -> Result<()> {
        let id = match group {
            "out" => 0,
            "set" => 1,
            "side_set" => 2,
            "in" => 3,
            _ => 4,
        };
        let (range, rest) = match rest {
            [TokenTree::Group(g), rest @ ..] if g.delimiter() == Delimiter::Bracket => (Some(g), rest),
            _ => (None, rest),
        };
        if group == "side_set" && range.is_none() && rest.first().is_some_and(|t| !is_punct(t, ':')) {
            let mut opt = false;
            let mut pindirs = false;
            for token in rest {
                match word(token).as_deref() {
                    Some("opt") => opt = true,
                    Some("pindirs") => pindirs = true,
                    _ => return Err(Error::new(token.span(), "expected `opt` or `pindirs`")),
                }
            }
            self.call("side_set", vec![code(&opt.to_string()), code(&pindirs.to_string()), ctx]);
            return Ok(());
        }
        let (start, end) = match range {
            Some(g) => self.range(g)?,
            None => (code("0"), code("1")),
        };
        let settings = match rest {
            [] => &[][..],
            [colon, settings @ ..] if is_punct(colon, ':') => settings,
            [other, ..] => return Err(Error::new(other.span(), "expected `:` before the settings, or `;`")),
        };
        let mut state = "None";
        let mut pull_setting = "None";
        let mut i = 0;
        while i < settings.len() {
            match word(&settings[i]).as_deref() {
                Some("low") => state = "Low",
                Some("high") => state = "High",
                Some("float") => state = "Float",
                Some("extern") => state = "Extern",
                Some("pull") => {
                    let Some(direction) = settings.get(i + 1) else {
                        return Err(Error::new(settings[i].span(), "expected `up` or `down`"));
                    };
                    pull_setting = pull(direction)?;
                    i += 1;
                }
                _ => return Err(Error::new(settings[i].span(), "expected low, high, float, extern or pull")),
            }
            i += 1;
        }
        let _ = name;
        let state = self.path(&format!("State::{state}"));
        let pull = pull_path(self, pull_setting);
        self.call("pins", vec![code(&id.to_string()), code(&range.is_none().to_string()), start, end, state, pull, ctx]);
        Ok(())
    }

    /// `[i]`, `[a..b]`, `[..b]`, `[a..=b]` or `[..=b]`, as a start and an
    /// end that is not included.
    fn range(&self, group: &Group) -> Result<(TokenStream, TokenStream)> {
        let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
        let dots = tokens.iter().position(|t| is_punct(t, '.'));
        let Some(at) = dots else {
            let index = single(group)?;
            let start = value(&index)?;
            let mut end = start.clone();
            end.extend(code("+ 1"));
            return Ok((start, end));
        };
        if !tokens.get(at + 1).is_some_and(|t| is_punct(t, '.')) {
            return Err(Error::new(group.span(), "expected `..` or `..=`"));
        }
        let inclusive = tokens.get(at + 2).is_some_and(|t| is_punct(t, '='));
        let start = match &tokens[..at] {
            [] => code("0"),
            [token] => value(token)?,
            _ => return Err(Error::new(group.span(), "expected one value before `..`")),
        };
        let mut end = match &tokens[at + 2 + inclusive as usize..] {
            [token] => value(token)?,
            _ => return Err(Error::new(group.span(), "the range needs an end of one value")),
        };
        if inclusive {
            end.extend(code("+ 1"));
        }
        Ok((start, end))
    }

    fn mov_status(&mut self, name: &Ident, rest: &[TokenTree], ctx: TokenStream) -> Result<()> {
        match rest.first().and_then(word).as_deref() {
            Some(fifo @ ("txfifo" | "rxfifo")) => {
                let [_, less, n] = rest else {
                    return Err(Error::new(name.span(), "expected `.mov_status txfifo < n;`"));
                };
                if !is_punct(less, '<') {
                    return Err(Error::new(less.span(), "expected `<`"));
                }
                let n = value(n)?;
                self.call("mov_status_fifo", vec![code(&(fifo == "rxfifo").to_string()), n, ctx]);
                Ok(())
            }
            Some("irq") => {
                self.v1 = true;
                let mut i = 1;
                let mode = match rest.get(i).and_then(word).as_deref() {
                    Some("prev") => {
                        i += 1;
                        "Prev"
                    }
                    Some("next") => {
                        i += 1;
                        "Next"
                    }
                    _ => "This",
                };
                if !is_word(rest.get(i), "set") {
                    return Err(Error::new(name.span(), "expected `.mov_status irq [prev|next] set n;`"));
                }
                let Some(flag) = rest.get(i + 1) else {
                    return Err(Error::new(name.span(), "expected the flag"));
                };
                if let Some(irq) = word(flag).and_then(|n| self.names.irqs.get(&n)) {
                    if mode != "This" {
                        return Err(Error::new(flag.span(), "flags of other PIOs are given by number"));
                    }
                    self.call("mov_status_irq_name", vec![code(&irq.to_string())]);
                } else {
                    let flag = value(flag)?;
                    let mode = self.path(&format!("IrqMode::{mode}"));
                    self.call("mov_status_irq", vec![mode, flag, ctx]);
                }
                Ok(())
            }
            _ => Err(Error::new(name.span(), "expected txfifo, rxfifo or irq")),
        }
    }

    fn instruction(&mut self, tokens: &[TokenTree], scope: usize) -> Result<()> {
        let ctx = context("", tokens);
        let mnemonic = word(&tokens[0]).unwrap();
        let mut rest = Operands { tokens: &tokens[1..], at: 0, span: tokens[0].span() };
        match mnemonic.as_str() {
            "nop" => self.call("nop", vec![ctx]),
            "jmp" => self.jmp(&mut rest, scope, ctx)?,
            "wait" => self.wait(&mut rest, ctx)?,
            "in" | "out" | "set" => {
                let (table, method): (&[(&str, u32)], &str) = match mnemonic.as_str() {
                    "in" => (&[("pins", 0), ("x", 1), ("y", 2), ("null", 3), ("isr", 6), ("osr", 7)], "r#in"),
                    "out" => (
                        &[("pins", 0), ("x", 1), ("y", 2), ("null", 3), ("pindirs", 4), ("pc", 5), ("isr", 6), ("exec", 7)],
                        "out",
                    ),
                    _ => (&[("pins", 0), ("x", 1), ("y", 2), ("pindirs", 4)], "set"),
                };
                let operand = rest.choose(table)?;
                rest.comma()?;
                let count = rest.value()?;
                self.call(method, vec![code(&operand.to_string()), count, ctx]);
            }
            "push" | "pull" => {
                let condition = if mnemonic == "push" { "iffull" } else { "ifempty" };
                let conditional = rest.take_word(condition);
                let block = if rest.take_word("noblock") {
                    false
                } else {
                    rest.take_word("block");
                    true
                };
                let method = if mnemonic == "push" { "push_isr" } else { "pull_osr" };
                self.call(method, vec![code(&conditional.to_string()), code(&block.to_string()), ctx]);
            }
            "mov" => self.mov(&mut rest, ctx)?,
            "irq" => self.irq(&mut rest, ctx)?,
            _ => return Err(Error::new(tokens[0].span(), "no such instruction")),
        }
        self.modifiers(&mut rest)
    }

    /// `side v` and `[delay]`, in either order.
    fn modifiers(&mut self, rest: &mut Operands) -> Result<()> {
        while let Some(token) = rest.peek().cloned() {
            if is_word(Some(&token), "side") {
                rest.at += 1;
                let side = rest.value()?;
                self.call("side", vec![side]);
            } else if let TokenTree::Group(g) = &token
                && g.delimiter() == Delimiter::Bracket
            {
                rest.at += 1;
                let delay = value(&single(g)?)?;
                self.call("delay", vec![delay]);
            } else {
                return Err(Error::new(token.span(), "expected `side`, `[delay]` or `;`"));
            }
        }
        Ok(())
    }

    fn jmp(&mut self, rest: &mut Operands, scope: usize, ctx: TokenStream) -> Result<()> {
        let tokens = &rest.tokens[rest.at..];
        let text: Vec<String> = tokens.iter().take(4).map(|t| t.to_string()).collect();
        let text: Vec<&str> = text.iter().map(String::as_str).collect();
        let (condition, used) = match text[..] {
            ["!", "x", ..] => (1, 2),
            ["x", "-", "-", ..] => (2, 3),
            ["!", "y", ..] => (3, 2),
            ["y", "-", "-", ..] => (4, 3),
            ["x", "!", "=", "y", ..] => (5, 4),
            ["pin", _, ..] => (6, 1),
            ["!", "osre", ..] => (7, 2),
            _ => (0, 0),
        };
        rest.at += used;
        let Some(target) = rest.peek().cloned() else {
            return Err(Error::new(rest.span, "expected where it jumps to"));
        };
        if let TokenTree::Ident(name) = &target {
            let text = name.to_string();
            if self.names.indexed.contains_key(&text) {
                rest.at += 1;
                let Some(TokenTree::Group(g)) = rest.peek().cloned() else {
                    return Err(Error::new(name.span(), "the label needs its index"));
                };
                rest.at += 1;
                let target = self.indexed_target(name, &single(&g)?)?;
                self.call("jmp", vec![code(&condition.to_string()), target, ctx]);
                return Ok(());
            }
            if let Some((id, declared)) = self.names.label(&text, scope) {
                rest.at += 1;
                let target = self.target(id, declared, name);
                self.call("jmp", vec![code(&condition.to_string()), target, ctx]);
                return Ok(());
            }
        }
        let address = rest.value()?;
        self.call("jmp_to", vec![code(&condition.to_string()), address, ctx]);
        Ok(())
    }

    fn wait(&mut self, rest: &mut Operands, ctx: TokenStream) -> Result<()> {
        let polarity = rest.value()?;
        match rest.choose(&[("gpio", 0), ("pin", 1), ("irq", 2), ("jmppin", 3)])? {
            2 => {
                let (mode, flag, rel) = self.flag(rest)?;
                match flag {
                    Flag::Name(irq) => self.call("wait_irq_name", vec![polarity, code(&irq.to_string()), code(&rel.to_string()), ctx]),
                    Flag::Number(flag) => {
                        let mode = self.path(&format!("IrqMode::{mode}"));
                        self.call("wait_irq", vec![polarity, mode, flag, ctx]);
                    }
                }
            }
            3 => {
                self.v1 = true;
                let offset = if rest.peek().is_some_and(|t| is_punct(t, '+')) {
                    rest.at += 1;
                    rest.value()?
                } else {
                    code("0")
                };
                self.call("wait", vec![polarity, code("3"), offset, ctx]);
            }
            source => {
                let index = rest.value()?;
                self.call("wait", vec![polarity, code(&source.to_string()), index, ctx]);
            }
        }
        Ok(())
    }

    /// `[prev|next] n|name [rel]`; the mode is `This`, `Prev`, `Next` or
    /// `Rel`.
    fn flag(&mut self, rest: &mut Operands) -> Result<(&'static str, Flag, bool)> {
        let mut mode = "This";
        if rest.take_word("prev") {
            mode = "Prev";
        } else if rest.take_word("next") {
            mode = "Next";
        }
        if mode != "This" {
            self.v1 = true;
        }
        let Some(token) = rest.peek().cloned() else {
            return Err(Error::new(rest.span, "expected the flag"));
        };
        let named = word(&token).and_then(|n| self.names.irqs.get(&n).copied());
        let flag = match named {
            Some(irq) => {
                if mode != "This" {
                    return Err(Error::new(token.span(), "flags of other PIOs are given by number"));
                }
                rest.at += 1;
                Flag::Name(irq)
            }
            None => Flag::Number(rest.value()?),
        };
        let rel = rest.take_word("rel");
        if rel {
            if mode != "This" {
                return Err(Error::new(token.span(), "`rel` is for flags of this PIO"));
            }
            mode = "Rel";
        }
        Ok((mode, flag, rel))
    }

    fn irq(&mut self, rest: &mut Operands, ctx: TokenStream) -> Result<()> {
        let mut mode_first = None;
        if rest.take_word("prev") {
            mode_first = Some("prev");
        } else if rest.take_word("next") {
            mode_first = Some("next");
        }
        let (clear, wait) = if rest.take_word("clear") {
            (true, false)
        } else if rest.take_word("wait") {
            (false, true)
        } else {
            if !rest.take_word("set") {
                rest.take_word("nowait");
            }
            (false, false)
        };
        let (mode, flag, rel) = match mode_first {
            Some(m) => {
                self.v1 = true;
                let flag = match self.flag(rest)? {
                    (_, Flag::Number(flag), false) => flag,
                    _ => return Err(Error::new(rest.span, "flags of other PIOs are given by number, without `rel`")),
                };
                (if m == "prev" { "Prev" } else { "Next" }, Flag::Number(flag), false)
            }
            None => self.flag(rest)?,
        };
        let (clear, wait) = (code(&clear.to_string()), code(&wait.to_string()));
        match flag {
            Flag::Name(irq) => self.call("irq_named", vec![clear, wait, code(&irq.to_string()), code(&rel.to_string()), ctx]),
            Flag::Number(flag) => {
                let mode = self.path(&format!("IrqMode::{mode}"));
                self.call("irq", vec![clear, wait, mode, flag, ctx]);
            }
        }
        Ok(())
    }

    fn mov(&mut self, rest: &mut Operands, ctx: TokenStream) -> Result<()> {
        if rest.take_word("rxfifo") {
            let index = rest.rx_index()?;
            rest.comma()?;
            if !rest.take_word("isr") {
                return Err(Error::new(rest.span, "`mov rxfifo[..]` takes the ISR"));
            }
            self.v1 = true;
            self.call("mov_to_rx", vec![index, ctx]);
            return Ok(());
        }
        let destination =
            rest.choose(&[("pins", 0), ("x", 1), ("y", 2), ("pindirs", 3), ("exec", 4), ("pc", 5), ("isr", 6), ("osr", 7)])?;
        rest.comma()?;
        if destination == 7 && rest.take_word("rxfifo") {
            let index = rest.rx_index()?;
            self.v1 = true;
            self.call("mov_from_rx", vec![index, ctx]);
            return Ok(());
        }
        if destination == 3 {
            self.v1 = true;
        }
        let op = match rest.peek().cloned() {
            Some(t) if is_punct(&t, '!') || is_punct(&t, '~') => {
                rest.at += 1;
                1
            }
            Some(t) if is_punct(&t, ':') => {
                rest.at += 1;
                if !rest.peek().is_some_and(|t| is_punct(t, ':')) {
                    return Err(Error::new(t.span(), "expected `::`"));
                }
                rest.at += 1;
                2
            }
            _ => 0,
        };
        let source = rest.choose(&[("pins", 0), ("x", 1), ("y", 2), ("null", 3), ("status", 5), ("isr", 6), ("osr", 7)])?;
        self.call(
            "mov",
            vec![code(&destination.to_string()), code(&op.to_string()), code(&source.to_string()), ctx],
        );
        Ok(())
    }
}

enum Flag {
    Name(u8),
    Number(TokenStream),
}

struct Operands<'a> {
    tokens: &'a [TokenTree],
    at: usize,
    span: Span,
}

impl Operands<'_> {
    fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.at)
    }

    fn take_word(&mut self, w: &str) -> bool {
        if is_word(self.peek(), w) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn choose(&mut self, table: &[(&str, u32)]) -> Result<u32> {
        let found = self.peek().and_then(word).and_then(|w| table.iter().find(|(name, _)| *name == w));
        match found {
            Some(&(_, value)) => {
                self.at += 1;
                Ok(value)
            }
            None => {
                let names: Vec<&str> = table.iter().map(|(name, _)| *name).collect();
                let span = self.peek().map_or(self.span, TokenTree::span);
                Err(Error::new(span, format!("expected one of: {}", names.join(", "))))
            }
        }
    }

    fn comma(&mut self) -> Result<()> {
        match self.peek() {
            Some(t) if is_punct(t, ',') => {
                self.at += 1;
                Ok(())
            }
            other => Err(Error::new(other.map_or(self.span, TokenTree::span), "expected `,`")),
        }
    }

    fn value(&mut self) -> Result<TokenStream> {
        let Some(token) = self.peek().cloned() else {
            return Err(Error::new(self.span, "expected a value"));
        };
        self.at += 1;
        value(&token)
    }

    /// `[y]` as `None`, or `[i]`.
    fn rx_index(&mut self) -> Result<TokenStream> {
        let Some(TokenTree::Group(g)) = self.peek().cloned() else {
            return Err(Error::new(self.span, "expected `[y]` or `[index]`"));
        };
        self.at += 1;
        let index = single(&g)?;
        if is_word(Some(&index), "y") {
            return Ok(code("None"));
        }
        let mut some = code("Some");
        some.extend([paren(value(&index)?)]);
        Ok(some)
    }
}

/// A literal, a name, or `{ expression }`, as a `u32`.
fn value(token: &TokenTree) -> Result<TokenStream> {
    match token {
        TokenTree::Literal(_) | TokenTree::Ident(_) => {}
        TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => {}
        _ => return Err(Error::new(token.span(), "expected a literal, a name, or `{ expression }`")),
    }
    let mut out = TokenStream::new();
    out.extend([paren(token.clone().into())]);
    out.extend(code("as u32"));
    Ok(out)
}

fn pull(direction: &TokenTree) -> Result<&'static str> {
    match word(direction).as_deref() {
        Some("up") => Ok("Up"),
        Some("down") => Ok("Down"),
        _ => Err(Error::new(direction.span(), "expected `up` or `down`")),
    }
}

fn pull_path(generator: &Gen, pull: &str) -> TokenStream {
    generator.path(&format!("Pull::{pull}"))
}

fn join(arguments: Vec<TokenStream>) -> TokenStream {
    let mut out = TokenStream::new();
    for (i, argument) in arguments.into_iter().enumerate() {
        if i > 0 {
            out.extend(code(","));
        }
        out.extend(argument);
    }
    out
}

/// Where a statement is, for the errors of the assembler.
fn context(prefix: &str, tokens: &[TokenTree]) -> TokenStream {
    let text: TokenStream = tokens.iter().cloned().collect();
    let line = tokens.first().map_or(0, |t| t.span().line());
    TokenTree::Literal(Literal::string(&format!("`{prefix}{text}` (line {line})"))).into()
}

fn program(krate: &TokenStream, tokens: Vec<TokenTree>) -> Result<TokenStream> {
    let mut stmts = parse_block(tokens)?;
    let mut names = Names::default();
    names.scopes.push(Scope { parent: None, labels: HashMap::new() });
    names.collect(&mut stmts, 0, true)?;
    let mut generator = Gen { krate, names: &names, out: TokenStream::new(), v1: false };
    generator.block(&stmts, 0)?;
    let build = build(krate, generator.out);

    let mut irqs = code("&");
    if names.irq_order.is_empty() {
        irqs.extend(code("[]"));
    } else {
        let mut table = TokenStream::new();
        table.extend([paren(build.clone())]);
        table.extend(code(&format!(".irq_names::<{}>()", names.irq_order.len())));
        irqs.extend(code("const"));
        irqs.extend([brace(table)]);
    }
    let mut labels = code("&");
    if names.public.is_empty() {
        labels.extend(code("[]"));
    } else {
        let ids: Vec<String> = names.public.iter().map(|(_, id)| id.to_string()).collect();
        let strings: Vec<String> = names.public.iter().map(|(name, _)| format!("{name:?}")).collect();
        let mut table = TokenStream::new();
        table.extend([paren(build.clone())]);
        table.extend(code(&format!(
            ".public_labels::<{}>([{}], [{}])",
            names.public.len(),
            ids.join(","),
            strings.join(",")
        )));
        labels.extend(code("const"));
        labels.extend([brace(table)]);
    }

    let mut out = code("const");
    out.extend([brace(build)]);
    let finish = if generator.v1 { "finish_v1" } else { "finish_v0" };
    out.extend(code(&format!(".{finish}")));
    out.extend([paren(join(vec![irqs, labels]))]);
    Ok(TokenTree::Group(Group::new(Delimiter::Parenthesis, out)).into())
}

/// `{ let mut __pio_asm = Asm::new(); ...; __pio_asm }`
fn build(krate: &TokenStream, statements: TokenStream) -> TokenStream {
    let mut block = code(&format!("let mut {ASM} ="));
    block.extend(krate.clone());
    block.extend(code("::pio::__asm::Asm::new();"));
    block.extend(statements);
    block.extend(code(ASM));
    let mut out = TokenStream::new();
    out.extend([brace(block)]);
    out
}

fn instruction(krate: &TokenStream, tokens: Vec<TokenTree>) -> Result<TokenStream> {
    let tokens = match tokens.last() {
        Some(t) if is_punct(t, ';') => tokens[..tokens.len() - 1].to_vec(),
        _ => tokens,
    };
    if !tokens.first().is_some_and(|t| matches!(t, TokenTree::Ident(_))) {
        return Err(Error::new(Span::call_site(), "expected an instruction"));
    }
    let mut names = Names::default();
    names.scopes.push(Scope { parent: None, labels: HashMap::new() });
    let mut generator = Gen { krate, names: &names, out: TokenStream::new(), v1: false };
    generator.instruction(&tokens, 0)?;
    let mut out = code("const");
    let mut inner = TokenStream::new();
    inner.extend([paren(build(krate, generator.out.clone()))]);
    inner.extend(code(if generator.v1 { ".instr_v1()" } else { ".instr_v0()" }));
    out.extend([brace(inner)]);
    Ok(TokenTree::Group(Group::new(Delimiter::Parenthesis, out)).into())
}
