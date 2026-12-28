/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The title bar: what can be done to the program, and how it is.
 */

use lorius::kit::{Theme, TooltipExt, button, float, icons, menu, meter, theme};
use lorius::gfx::{Color, Corners};
use lorius::*;

use crate::app::{Model, Tool};
use crate::builds::Status;
use crate::cli::Phase;
use crate::connection::State as Program;
use crate::look::bold;
use crate::settings::Action;
use crate::simulator::Request;

pub const HEIGHT: f32 = 42.0;
const CORNER: f32 = 4.0;

fn icon_of(action: Action) -> Icon {
    match action {
        Action::Reset => icons::REFRESH,
        Action::Download => icons::UPLOAD,
        Action::Run => icons::PLAYER_PLAY,
    }
}

fn about(action: Action, is_simulated: bool) -> &'static str {
    match (action, is_simulated) {
        (Action::Reset, _) => "Starts the program again",
        (Action::Download, false) => "Writes the last build and starts it",
        (Action::Download, true) => "Loads the last build and starts it",
        (Action::Run, false) => "Builds, writes and starts it",
        (Action::Run, true) => "Builds and starts it",
    }
}

fn keys_of(action: Action) -> &'static str {
    match action {
        Action::Reset => "mod-shift-r",
        Action::Download => "mod-d",
        Action::Run => "mod-r",
    }
}

pub struct Bar(pub Model);

impl Component for Bar {
    type State = ();

    fn init(&self, _: &mut InitCx) {}

    fn view(&self, _: &(), cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let model = &self.0;
        let has_power = model.has_power(cx);
        let name = TextStyle { size: 13.0, ..bold(theme.text) };
        let mut buttons: Vec<Element> = vec![self.actions(has_power, cx)];
        if let Some(device) = model.device.clone() {
            let power = button(if has_power { "Power off" } else { "Power on" }).icon(icons::POWER);
            buttons.push(power.on_press(move |_| device.send(Request::Power(!has_power))));
        }
        let console = model.console.clone();
        let screenshot = button("").icon(icons::CAMERA).label("Screenshot").tooltip("Screenshot");
        buttons.push(screenshot.disabled(!has_power).on_press(move |_| console.take_screenshot()));

        let status = cx.read(&model.builds.status);
        let failed: Element = match &status {
            Status::Failed { phase, .. } => {
                let shown = model.clone();
                let name = if *phase == Phase::Building { "Build failed" } else { "Not written" };
                button(name).quiet().foreground(theme.colors.danger).on_press(move |_| shown.show(Tool::Build))
            }
            _ => empty(),
        };
        let newer: Element = match &model.device {
            Some(device) if cx.read(&device.is_newer) && !cx.read(&device.follows) => {
                text("There is a newer build").foreground(theme.colors.ink_secondary)
            }
            _ => empty(),
        };
        let progress: Element = match status {
            Status::Busy { part, .. } => {
                let edges = Edges { left: Some(0.0), right: Some(0.0), bottom: Some(0.0), top: None };
                meter(part).height(2.0).label("Progress").absolute(edges)
            }
            _ => empty(),
        };
        let secondary = theme.colors.ink_secondary;
        let start = Insets { left: 4.0, ..Insets::ZERO };
        let bar = title_bar([
            text(&model.about.title).text_style(name).max_lines(1),
            text(&model.about.subtitle).foreground(secondary).max_lines(1),
            row([]).children(buttons).align(Align::Center).gap(theme.gap).padding_insets(start),
            spacer(),
            newer,
            failed,
            self.state(&theme, cx),
        ])
        .gap(10.0)
        .padding_insets(Insets { left: 14.0, right: 10.0, ..Insets::ZERO })
        .grow(1.0);
        row([bar, progress]).height(HEIGHT)
    }
}

impl Bar {
    /// One button, for what was chosen last, and another to choose.
    fn actions(&self, has_power: bool, cx: &mut ViewCx) -> Element {
        let model = self.0.clone();
        let action = cx.read(&model.action);
        let is_simulated = model.device.is_some();
        let is_disabled = cx.read(&model.job).is_some() || !has_power && action == Action::Reset;
        let first = Corners { top_left: CORNER, bottom_left: CORNER, ..Corners::SQUARE };
        let second = Corners { top_right: CORNER, bottom_right: CORNER, ..Corners::SQUARE };
        let starting = model.clone();
        row([
            button(action.name())
                .icon(icon_of(action))
                .tooltip(about(action, is_simulated))
                .corners(first)
                .disabled(is_disabled)
                .on_press(move |_| starting.start(action)),
            button("")
                .icon(icons::CHEVRON_DOWN)
                .label("Choose what the button does")
                .tooltip("Choose what the button does")
                .corners(second)
                .width(20.0)
                .drop_down(move |cx| menu(choices(&model, cx))),
        ])
    }

    fn state(&self, theme: &Theme, cx: &mut ViewCx) -> Element {
        let model = &self.0;
        let (name, color, _) = state_of(model, theme, cx);
        let device: Element = match &model.about.device {
            Some(device) => text(device).foreground(theme.colors.ink_secondary).max_lines(1),
            None => empty(),
        };
        let (over, left) = (model.is_asked.clone(), model.is_asked.clone());
        let dot = row([]).size(7.0, 7.0).radius(3.5).background(color);
        let shown = row([dot, text(name).foreground(color).text_style(bold(theme.text))]);
        row([device, shown.align(Align::Center).gap(6.0)])
            .align(Align::Center)
            .gap(10.0)
            .height(28.0)
            .label("State")
            .gestures(
                gesture::hover()
                    .on_move(move |_, _| over.update(|over| over.0 = true))
                    .on_leave(move |_| left.update(|over| over.0 = false)),
            )
    }
}

/// Its name, its color and what else there is to say.
fn state_of(model: &Model, theme: &Theme, cx: &mut ViewCx) -> (&'static str, Color, String) {
    let colors = &theme.colors;
    let program = cx.read(&model.program);
    let has_power = model.has_power(cx);
    let plain = |name, color| (name, color, String::new());
    match cx.read(&model.builds.status) {
        Status::Busy { phase: Phase::Building, .. } => return plain("Building", colors.accent),
        Status::Busy { phase: Phase::Writing, .. } => return plain("Writing", colors.accent),
        _ => {}
    }
    if cx.read(&model.job) == Some(Action::Reset) {
        return plain("Resetting", colors.accent);
    }
    let more = |name, color, text: &str| (name, color, text.to_string());
    match program {
        Program::Closed => more("Closed", colors.danger, "The connection has ended."),
        _ if !has_power => plain("Off", colors.ink_faint),
        Program::Waiting => more("Waiting", colors.ink_faint, "Nothing came from a program yet."),
        Program::Running => plain("Running", colors.ok),
        Program::Crashed => more("Crashed", colors.danger, "It stopped with a panic or a fault."),
        Program::PortGone => more("Disconnected", colors.warn, "The port is gone. This goes on once it is back."),
        Program::Flashing => more("Busy", colors.warn, "Another tool writes the flash or resets the board."),
        Program::Ended(text) => ("Ended", colors.ink_faint, text),
    }
}

/// About the device, while the pointer is on its state or here.
pub struct Card(pub Model);

impl Component for Card {
    type State = ();

    fn init(&self, _: &mut InitCx) {}

    fn view(&self, _: &(), cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let model = &self.0;
        if cx.read(&model.is_asked) == (false, false) {
            return empty();
        }
        let (.., more) = state_of(model, &theme, cx);
        let mut lines: Vec<Element> = Vec::new();
        if !more.is_empty() {
            lines.push(text(more).max_width(320.0));
        }
        for (name, value) in &model.about.facts {
            lines.push(row([
                text(name).foreground(theme.colors.ink_secondary).width(86.0),
                text(value).text_style(theme.mono),
            ]));
        }
        let (over, left) = (model.is_asked.clone(), model.is_asked.clone());
        let card = float(column([]).children(lines).gap(4.0).selectable()).padding_xy(12.0, 8.0).gestures(
            gesture::hover()
                .on_move(move |_, _| over.update(|over| over.1 = true))
                .on_leave(move |_| left.update(|over| over.1 = false)),
        );
        // Without a gap to its state, on the way to which the pointer would leave
        // both.
        let edges = Edges { right: Some(6.0), top: Some((HEIGHT + 28.0) / 2.0), ..Edges::default() };
        row([card.label("About the device")]).absolute(edges)
    }
}

/// What the button can do.
fn choices(model: &Model, cx: &mut ViewCx) -> Vec<MenuItem> {
    let chosen = cx.read(&model.action);
    let mut items = Vec::from(Action::ALL.map(|action| {
        let model = model.clone();
        let choice = item(action.name()).icon(icon_of(action)).shortcut(keys_of(action)).checked(action == chosen);
        choice.on_choose(move |_| {
            model.action.set(action);
            model.save();
        })
    }));
    if let Some(device) = &model.device {
        let (device, follows) = (device.clone(), cx.read(&device.follows));
        let follow = item("Download each new build by itself").checked(follows);
        items.extend([separator(), follow.on_choose(move |_| device.send(Request::Follow(!follows)))]);
    }
    items
}
