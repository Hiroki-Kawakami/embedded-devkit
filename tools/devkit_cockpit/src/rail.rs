/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The tools, to choose the one that shows.
 */

use lorius::kit::{Theme, TooltipExt, icons, theme};
use lorius::*;

use crate::app::{Model, Tool};
use crate::builds::Status;

const WIDTH: f32 = 76.0;

pub struct Rail(pub Model);

impl Component for Rail {
    type State = ();

    fn init(&self, _: &mut InitCx) {}

    fn view(&self, _: &(), cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let model = &self.0;
        let chosen = cx.read(&model.tool);
        let has_failed = matches!(cx.read(&model.builds.status), Status::Failed { .. });
        let tools = [
            (Tool::Log, "Log", icons::LIST),
            (Tool::Commands, "Commands", icons::TERMINAL_2),
            (Tool::Build, "Build", icons::HAMMER),
        ];
        let mut shown: Vec<Element> = Vec::new();
        for (tool, name, icon) in tools {
            let model = model.clone();
            let is_marked = tool == Tool::Build && has_failed;
            shown.push(choice(name, icon, tool == chosen, is_marked, &theme).on_press(move |_| model.show(tool)));
        }
        shown.push(spacer());
        if chosen != Tool::Log {
            let below = model.has_log_below.clone();
            let button = choice("Log below", icons::LAYOUT_BOTTOMBAR, cx.read(&below), false, &theme);
            let button = button.tooltip("Keep the log below the tool");
            shown.push(button.on_press(move |_| below.update(|below| *below = !*below)));
        }
        column([]).children(shown).gap(2.0).padding_xy(5.0, 6.0).width(WIDTH)
    }
}

fn choice(name: &str, shown: Icon, is_chosen: bool, is_marked: bool, theme: &Theme) -> std::rc::Rc<Flex> {
    let colors = &theme.colors;
    let small = TextStyle { size: 10.5, line_height: 12.0, weight: 500, ..theme.text };
    let mark: Element = if is_marked {
        let edges = Edges { top: Some(5.0), right: Some(19.0), ..Edges::default() };
        row([]).size(7.0, 7.0).radius(3.5).background(colors.danger).absolute(edges)
    } else {
        empty()
    };
    let (hovered, chosen, ink) = (colors.strip, colors.accent.alpha(0.2), colors.ink);
    column([icon(shown).size(19.0, 19.0), text(name).text_style(small).max_lines(1), mark])
        .align(Align::Center)
        .justify(Justify::Center)
        .gap(4.0)
        .height(46.0)
        .radius(4.0)
        .foreground(colors.ink_secondary)
        .selected(is_chosen)
        .when(Condition::HOVERED, |v| v.background(hovered))
        .when(Condition::SELECTED, |v| v.background(chosen).foreground(ink))
        .when(Condition::FOCUS_VISIBLE, |v| v.border(1.0, colors.accent))
        .label(name)
}
