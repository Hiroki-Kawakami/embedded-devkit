/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the window shows: what can be done to the program at the top, one of the
 * tools below that, and the board of a simulator at the right.
 */

use std::cell::OnceCell;
use std::rc::Rc;

use devkit_console_protocol::reader::{Filter, Item, Notice};
use lorius::gfx::Size;
use lorius::kit::{self, divider, split, theme};
use lorius::*;

use crate::bar::{Bar, Card};
use crate::builds::{Builds, BuildsView};
use crate::cli::{Cli, Said};
use crate::commands::{Console, ConsoleView};
use crate::connection::{self, Commands, Connection, Update};
use crate::device::{Case, Device, DeviceView};
use crate::journal::Content;
use crate::log::{Log, LogView};
use crate::rail::Rail;
use crate::settings::{Action, Settings};
use crate::simulator::{Event, Request, Simulator};

actions![Reset, Download, Run];

pub fn keys() -> Keymap {
    keymap().bind("mod-r", Run, "").bind("mod-d", Download, "").bind("mod-shift-r", Reset, "")
}

/// What the window is told about the program.
#[derive(Default)]
pub struct About {
    pub title: String,
    pub subtitle: String,
    /// What the board is called. None for a simulator.
    pub device: Option<String>,
    /// What there is to say about it, each with its name.
    pub facts: Vec<(String, String)>,
    /// Whether the CLI resets the board, rather than a command.
    pub asks_reset: bool,
    pub case: Option<Case>,
}

pub struct App {
    pub about: Rc<About>,
    pub connection: Rc<Connection>,
    pub cli: Rc<Cli>,
    pub simulator: Option<Rc<Simulator>>,
    pub settings: Settings,
    /// What the log shows at first.
    pub filter: Filter,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Log,
    Commands,
    Build,
}

/// Of a window. Clones are the same one.
#[derive(Clone)]
pub struct Model {
    pub about: Rc<About>,
    pub program: State<connection::State>,
    /// What was asked for and is not done.
    pub job: State<Option<Action>>,
    pub action: State<Action>,
    pub tool: State<Tool>,
    pub has_log_below: State<bool>,
    pub builds: Builds,
    pub console: Console,
    pub device: Option<Device>,
    /// Whether the pointer is over the state of the program, and over the card.
    pub is_asked: State<(bool, bool)>,
    log: Log,
    cli: Rc<Cli>,
    commands: Commands,
    size: State<Size>,
    /// The tool above the log.
    regions: State<Vec<PaneState>>,
    /// The tools beside the device.
    columns: State<Vec<PaneState>>,
}

impl Model {
    pub fn has_power(&self, cx: &mut ViewCx) -> bool {
        self.device.as_ref().is_none_or(|device| cx.read(&device.has_power))
    }

    fn is_off(&self) -> bool {
        self.device.as_ref().is_some_and(|device| !device.has_power.get())
    }

    pub fn start(&self, action: Action) {
        if self.job.get().is_some() || action == Action::Reset && self.is_off() {
            return;
        }
        match (action, &self.device) {
            (Action::Reset, _) => {
                self.job.set(Some(action));
                if self.about.asks_reset { self.cli.ask("reset") } else { self.commands.reset() }
            }
            (Action::Download, Some(device)) => device.send(Request::Load),
            (Action::Download, None) => {
                self.job.set(Some(action));
                self.builds.clear();
                self.cli.ask("download");
            }
            (Action::Run, device) => {
                if let Some(device) = device {
                    device.send(Request::Hold(true));
                }
                self.job.set(Some(action));
                self.builds.clear();
                self.cli.ask("run");
            }
        }
    }

    pub fn show(&self, tool: Tool) {
        self.tool.set(tool);
        if tool == Tool::Commands {
            self.console.refresh();
        }
    }

    fn notice(&self, text: impl Into<String>) {
        self.log.put(Content::Notice(text.into()));
    }

    fn end_reset(&self, result: Result<(), String>) {
        self.job.set(None);
        if let Err(error) = result {
            self.notice(format!("no reset: {error}"));
        }
    }

    fn hear_program(&self, update: Update) {
        match update {
            Update::State(state) => {
                if state == connection::State::Running {
                    self.console.expect_other_commands();
                    if self.tool.get() == Tool::Commands {
                        self.console.refresh();
                    }
                }
                self.program.set(state);
            }
            Update::Items(items) => self.log.change(|journal| {
                // That the board has no power is told already, and the tool is ours
                // while there is a job.
                let is_told = |item: &Item| match item {
                    Item::Notice(Notice::Ended { .. }) => self.is_off(),
                    Item::Notice(Notice::Flashing) => self.job.get().is_some(),
                    _ => false,
                };
                items.into_iter().filter(|item| !is_told(item)).for_each(|item| journal.add(item));
            }),
            Update::Error(error) => self.notice(error),
            Update::Reset(result) => self.end_reset(result),
            update => {
                if let Some(error) = self.console.hear(update) {
                    self.notice(error);
                }
            }
        }
    }

    fn hear_cli(&self, said: Said) {
        self.builds.hear(&said);
        let result = match said {
            Said::Done(_) => Ok(()),
            Said::Failed(why) => Err(why),
            _ => return,
        };
        match self.job.get() {
            Some(Action::Reset) => self.end_reset(result),
            Some(Action::Run | Action::Download) => {
                self.job.set(None);
                if let Some(device) = &self.device {
                    device.send(if result.is_ok() { Request::Load } else { Request::Hold(false) });
                }
            }
            None => {}
        }
    }

    fn hear_simulator(&self, event: Event) {
        let Some(device) = &self.device else { return };
        let was_off = self.is_off();
        device.hear(&event);
        match event {
            Event::Power(false) if !was_off => self.log.put(Content::Break("Powered off".into())),
            Event::Loaded => self.log.put(Content::Break("A new build was loaded".into())),
            Event::Failed(why) => self.notice(why),
            _ => {}
        }
    }

    pub fn save(&self) {
        let Size { width, height } = self.size.get();
        let mut settings = Settings {
            width,
            height,
            device: self.columns.get()[1].size,
            log: self.regions.get()[1].size,
            has_log_below: self.has_log_below.get(),
            action: self.action.get(),
            ..Settings::load()
        };
        if let Some(device) = &self.device {
            settings.controls = device.regions.get()[1].size;
            settings.shows_case = device.shows_case.get();
            settings.shows_touches = device.shows_touches.get();
            settings.volume = device.volume.get();
            settings.is_muted = device.is_muted.get();
        }
        settings.save();
    }
}

impl Component for App {
    type State = Model;

    fn init(&self, cx: &mut InitCx) -> Model {
        // The model needs what the updates come through first.
        let model: Rc<OnceCell<Model>> = Rc::default();
        let heard = model.clone();
        let updates = cx.inbox(move |update| {
            if let Some(model) = heard.get() {
                model.hear_program(update);
            }
        });
        let commands = self.connection.start(move |update| updates.send(update));
        let settings = &self.settings;
        let new_device = |simulator: &Rc<Simulator>| Device::new(simulator.clone(), self.about.case.clone(), settings);
        let device = self.simulator.as_ref().map(new_device);
        let made = Model {
            about: self.about.clone(),
            program: state(connection::State::Waiting),
            job: state(None),
            action: state(settings.action),
            tool: state(Tool::Log),
            has_log_below: state(settings.has_log_below),
            builds: Builds::new(),
            console: Console::new(commands.clone()),
            device,
            is_asked: state((false, false)),
            log: Log::new(cx, self.filter.clone()),
            cli: self.cli.clone(),
            commands,
            size: cx.window().size,
            regions: state(vec![PaneState::new(400.0), PaneState::new(settings.log)]),
            columns: state(vec![PaneState::new(700.0), PaneState::new(settings.device)]),
        };
        let heard = made.clone();
        let said = cx.inbox(move |said| heard.hear_cli(said));
        self.cli.start(move |line| said.send(line));
        if let Some(simulator) = &self.simulator {
            let heard = made.clone();
            let events = cx.inbox(move |event| heard.hear_simulator(event));
            simulator.start(move |event| events.send(event));
        }
        let _ = model.set(made.clone());
        made
    }

    fn view(&self, model: &Model, cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let body = row([component(Rail(model.clone())), divider(), self.regions(model, cx).grow(1.0)]).grow(1.0);
        let by_key = |action| {
            let model = model.clone();
            move || model.start(action)
        };
        let (reset, download, run) = (by_key(Action::Reset), by_key(Action::Download), by_key(Action::Run));
        let last = model.clone();
        let bar = component(Bar(model.clone()));
        column([bar, divider(), body, component(Card(model.clone()))])
            .on_action(move |_: &Reset, _| reset())
            .on_action(move |_: &Download, _| download())
            .on_action(move |_: &Run, _| run())
            .opens(&model.console.is_saving, model.console.save_screenshot())
            // `run` does not return where the system ends the process.
            .on_close_request(move |_, _| {
                last.save();
                true
            })
            .text_style(theme.text)
            .background(theme.colors.surface)
            .foreground(theme.colors.ink)
            .selection(theme.colors.selection())
    }
}

impl App {
    /// All panes are always there, so that what is in them stays as it is.
    fn regions(&self, model: &Model, cx: &mut ViewCx) -> Rc<kit::Split> {
        let tool = cx.read(&model.tool);
        let shown: Element = match tool {
            Tool::Log => empty(),
            Tool::Commands => {
                component(ConsoleView { console: model.console.clone(), is_simulated: self.simulator.is_some() })
            }
            Tool::Build => component(BuildsView(model.builds.clone())),
        };
        let has_log = tool == Tool::Log || cx.read(&model.has_log_below);
        let below = model.has_log_below.clone();
        let on_close = (tool != Tool::Log).then(|| Rc::new(move || below.set(false)) as Rc<dyn Fn()>);
        let log = component(LogView { log: model.log.clone(), connection: self.connection.clone(), on_close });
        let mut states = cx.read(&model.regions);
        (states[0].closed, states[1].closed) = (tool == Tool::Log, !has_log);
        let upper = pane(shown.key(tool as u8)).min(120.0).when_collapsed(empty());
        let mut lower = pane(log).min(110.0).when_collapsed(empty());
        if tool != Tool::Log {
            lower = lower.grow(0.0).shrink(0.0).reset_to(Settings::default().log);
        }
        let changed = model.regions.clone();
        let tools = split(Direction::Column, states, [upper, lower])
            .on_change(move |to, _| changed.set(opened(to, &changed.get())));

        let has_device = model.device.as_ref().is_some_and(|device| device.has_screen(cx));
        let device: Element = match &model.device {
            Some(device) => component(DeviceView(device.clone())),
            None => empty(),
        };
        let mut states = cx.read(&model.columns);
        states[1].closed = !has_device;
        let device = pane(device).min(240.0).grow(0.0).shrink(0.0).reset_to(Settings::default().device);
        let changed = model.columns.clone();
        split(Direction::Row, states, [pane(tools).min(420.0), device.when_collapsed(empty())])
            .on_change(move |to, _| changed.set(opened(to, &changed.get())))
    }
}

/// The states after a drag, which closes nothing here.
fn opened(to: &[PaneState], before: &[PaneState]) -> Vec<PaneState> {
    if to.iter().zip(before).any(|(to, before)| to.closed != before.closed && to.closed) {
        return before.to_vec();
    }
    to.iter().map(|state| PaneState { closed: false, ..*state }).collect()
}

#[cfg(test)]
mod tests;
