/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the CLI says while it builds and writes, and how far it is.
 */

use std::rc::Rc;

use lorius::kit::{Theme, copy_menu, divider, icons, theme};
use lorius::*;

use crate::cli::{Phase, Said};
use crate::look::{header, icon_button, title};
use crate::styled::{self, Look, Part, Tint};

#[derive(Clone, PartialEq, Debug)]
pub enum Status {
    /// Nothing was asked for yet.
    Idle,
    Busy { phase: Phase, step: String, part: Option<f32> },
    /// In so many seconds.
    Done(f32),
    Failed { phase: Phase, errors: usize, why: String },
}

/// Of a window. Clones are the same one.
#[derive(Clone)]
pub struct Builds {
    pub status: State<Status>,
    lines: State<Rc<Vec<Vec<Part>>>>,
    look: State<Look>,
}

fn plain_line(line: &[Part]) -> String {
    line.iter().map(|part| &part.text[..]).collect()
}

fn plain(lines: &[Vec<Part>]) -> String {
    lines.iter().map(|line| plain_line(line) + "\n").collect()
}

fn is_error(line: &[Part]) -> bool {
    let text = plain_line(line);
    let is_summary = text.starts_with("error: could not compile") || text.starts_with("error: aborting");
    (text.starts_with("error:") || text.starts_with("error[")) && !is_summary
}

impl Builds {
    pub fn new() -> Self {
        Self { status: state(Status::Idle), lines: state(Rc::default()), look: state(Look::default()) }
    }

    /// Before something new is asked for.
    pub fn clear(&self) {
        self.lines.set(Rc::default());
        self.look.set(Look::default());
    }

    pub fn hear(&self, said: &Said) {
        match said {
            Said::Phase(phase) => self.status.set(Status::Busy { phase: *phase, step: String::new(), part: None }),
            Said::Line(line) => {
                let mut look = self.look.get();
                let parts = styled::parts(line, &mut look);
                self.look.set(look);
                self.lines.update(|lines| Rc::make_mut(lines).push(parts));
            }
            Said::Step { done, total, name } => self.status.update(|status| {
                if let Status::Busy { step, part, .. } = status {
                    *step = name.clone();
                    *part = (*total > 0).then(|| *done as f32 / *total as f32);
                }
            }),
            Said::Done(seconds) => self.status.update(|status| {
                if let Status::Busy { .. } = status {
                    *status = Status::Done(*seconds);
                }
            }),
            Said::Failed(why) => {
                let errors = self.lines.get().iter().filter(|line| is_error(line)).count();
                self.status.update(|status| {
                    if let Status::Busy { phase, .. } = status {
                        *status = Status::Failed { phase: *phase, errors, why: why.clone() };
                    }
                });
            }
        }
    }
}

pub struct BuildsView(pub Builds);

impl Component for BuildsView {
    type State = ();

    fn init(&self, _: &mut InitCx) {}

    fn view(&self, _: &(), cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let colors = &theme.colors;
        let status = match cx.read(&self.0.status) {
            Status::Idle => "Nothing was built from here yet".into_text(),
            Status::Busy { phase: Phase::Building, step, .. } if step.is_empty() => "Building".into_text(),
            Status::Busy { phase: Phase::Building, step, .. } => format!("Compiling {step}").into_text(),
            Status::Busy { phase: Phase::Writing, .. } => "Writing".into_text(),
            Status::Done(seconds) => format!("Done in {seconds:.1} s").into_text(),
            Status::Failed { phase, errors, why } => {
                let what = match errors {
                    0 => why,
                    1 => "1 error".into(),
                    _ => format!("{errors} errors"),
                };
                let more = if phase == Phase::Building { "; the last build still runs" } else { "" };
                rich_text([span(what).foreground(colors.danger), span(more)]).into_text()
            }
        };
        let status = text(status).max_lines(1).foreground(colors.ink_secondary).grow(1.0).shrink(1.0);
        let lines = cx.read(&self.0.lines);
        let (count, copied) = (lines.len(), lines.clone());
        let copy = icon_button(icons::COPY, "Copy all").disabled(count == 0);
        let copy = copy.on_press(move |cx| cx.copy(plain(&copied)));
        let shown = theme.clone();
        column([
            header(vec![title("Build", theme.text), status, copy]),
            divider(),
            collection(0..count, ListLayout::fitted_rows(), move |at, _| line(&lines[*at], &shown))
                .follow_end()
                .label("Build output")
                .text_style(theme.mono)
                .padding_xy(0.0, 6.0)
                .background(colors.well)
                .context_menu(copy_menu)
                .grow(1.0),
        ])
    }
}

fn line(parts: &[Part], theme: &Theme) -> Element {
    let colors = &theme.colors;
    let spans = parts.iter().map(|part| {
        let color = match part.look.tint {
            Tint::None if part.look.is_dim => colors.ink_faint,
            Tint::None => colors.ink,
            Tint::Red => colors.danger,
            Tint::Green => colors.ok,
            Tint::Yellow => colors.warn,
            Tint::Blue => colors.accent,
        };
        let shown = span(&part.text).foreground(color);
        if part.look.is_bold { shown.weight(700) } else { shown }
    });
    text(rich_text(spans)).selectable().padding_xy(14.0, 0.0).min_height(theme.mono.line_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_errors_of_a_build_are_counted() {
        let builds = Builds::new();
        builds.hear(&Said::Done(0.0));
        assert_eq!(builds.status.get(), Status::Idle);
        builds.hear(&Said::Phase(Phase::Building));
        builds.hear(&Said::Step { done: 1, total: 4, name: "ui".into() });
        let step = "ui".into();
        assert_eq!(builds.status.get(), Status::Busy { phase: Phase::Building, step, part: Some(0.25) });
        for line in ["\x1b[1;31merror[E1]\x1b[0m: a", "error: b", "  | error:", "error: could not compile `ui`"] {
            builds.hear(&Said::Line(line.into()));
        }
        builds.hear(&Said::Failed("it failed".into()));
        let failed = Status::Failed { phase: Phase::Building, errors: 2, why: "it failed".into() };
        assert_eq!(builds.status.get(), failed);
        builds.hear(&Said::Phase(Phase::Writing));
        builds.hear(&Said::Done(1.5));
        assert_eq!(builds.status.get(), Status::Done(1.5));
    }
}
