/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the window shows: what the program sends at the left, and how it is and
 * what can be done to it at the right.
 */

use std::rc::Rc;

use devkit_console_protocol::reader::Filter;
use lorius::kit::{Theme, badge, button, icons, split, theme};
use lorius::*;

use crate::connection::{self, Connection, Resets, Update};
use crate::log::{Log, LogView};
use crate::settings::Settings;

pub struct App {
    pub title: String,
    pub connection: Rc<Connection>,
    pub settings: Settings,
    /// What the log shows at first.
    pub filter: Filter,
}

pub struct AppState {
    program: State<connection::State>,
    log: Log,
    resets: Resets,
    is_resetting: State<bool>,
    panes: State<Vec<PaneState>>,
}

impl Component for App {
    type State = AppState;

    fn init(&self, cx: &mut InitCx) -> AppState {
        let (program, log) = (state(connection::State::Waiting), Log::new(cx, self.filter.clone()));
        let is_resetting = state(false);
        let updates = cx.inbox({
            let (program, log, is_resetting) = (program.clone(), log.clone(), is_resetting.clone());
            move |update| match update {
                Update::State(state) => program.set(state),
                Update::Items(items) => log.change(|journal| items.into_iter().for_each(|item| journal.add(item))),
                Update::Error(error) => log.change(|journal| journal.remark(&error)),
                Update::Reset(result) => {
                    is_resetting.set(false);
                    if let Err(error) = result {
                        log.change(|journal| journal.remark(&format!("no reset: {error}")));
                    }
                }
            }
        });
        let resets = self.connection.start(move |update| updates.send(update));
        let panes = state(vec![PaneState::new(600.0), PaneState::new(self.settings.controls)]);
        AppState { program, log, resets, is_resetting, panes }
    }

    fn view(&self, s: &AppState, cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let log = component(LogView { log: s.log.clone(), connection: self.connection.clone() });
        let controls = self.controls(s, &theme, cx);
        let (panes, last) = (s.panes.clone(), s.panes.clone());
        split(
            Direction::Row,
            cx.read(&s.panes),
            [pane(log).min(440.0), pane(controls).min(180.0).max(480.0).grow(0.0).shrink(0.0).reset_to(240.0)],
        )
        .on_change(move |to, _| panes.set(to.to_vec()))
        // `run` does not return where the system ends the process.
        .on_close_request(move |_, _| {
            Settings { controls: last.get()[1].size }.save();
            true
        })
        .text_style(theme.text)
        .background(theme.colors.surface)
        .foreground(theme.colors.ink)
        .selection(theme.colors.selection())
    }
}

impl App {
    fn controls(&self, s: &AppState, theme: &Theme, cx: &mut ViewCx) -> Element {
        use connection::State::*;
        let program = cx.read(&s.program);
        let is_resetting = cx.read(&s.is_resetting);
        let (mark, more) = match &program {
            _ if is_resetting => (badge("Resetting"), ""),
            Waiting => (badge("Waiting"), "Nothing came from a program yet."),
            Running => (badge("Running").ok(), ""),
            Crashed => (badge("Crashed").danger(), "It stopped with a panic or a fault."),
            PortGone => (badge("Disconnected").warn(), "The port is gone. This goes on once it is back."),
            Flashing => (badge("Busy").warn(), "Another tool writes the flash or resets the board."),
            Ended(text) => (badge("Ended"), &text[..]),
            Closed => (badge("Closed").danger(), "The connection has ended."),
        };
        let (resets, resetting) = (s.resets.clone(), s.is_resetting.clone());
        let more: Element = if more.is_empty() {
            empty()
        } else {
            text(more).foreground(theme.colors.ink_secondary).selectable()
        };
        column([
            text(&self.title).selectable(),
            row([mark]),
            more,
            button("Reset")
                .icon(icons::REFRESH)
                .disabled(is_resetting || matches!(program, PortGone | Flashing | Closed))
                .on_press(move |_| {
                    resetting.set(true);
                    resets.start();
                }),
        ])
        .gap(theme.gap)
        .padding(theme.gap * 2.0)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use devkit_console_protocol::call::Call;
    use devkit_console_protocol::hub::{Hub, Machine, Socket};
    use devkit_console_protocol::packet;
    use devkit_console_protocol::reader::Reader;
    use devkit_console_protocol::wire::{Answer, Event};
    use lorius::automation::{self, TestApp};

    use super::*;

    #[derive(Default)]
    struct Program(Mutex<Vec<String>>);

    impl Program {
        fn note(&self, note: String) {
            self.0.lock().unwrap().push(note);
        }
    }

    impl Machine for Program {
        fn input(&self, bytes: &[u8]) -> Result<(), String> {
            self.note(format!("input {}", String::from_utf8_lossy(bytes)));
            Ok(())
        }

        fn execute(&self, call: &Call) -> Result<Answer, String> {
            self.note(call.name.clone());
            Err("it does not reset".into())
        }

        fn begin_flash(&self, _: bool) -> Result<(), String> {
            Ok(())
        }

        fn end_flash(&self) {}

        fn quit(&self) {}
    }

    struct Test {
        app: TestApp,
        hub: Arc<Hub>,
        program: Arc<Program>,
        _socket: Socket,
    }

    impl Test {
        fn new() -> Self {
            Self::with_filter(Filter::default())
        }

        fn with_filter(filter: Filter) -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let name = format!("devkit-cockpit-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            let (hub, program) = (Hub::new("a test", false), Arc::<Program>::default());
            let socket = hub.serve(Socket::listen(&path).unwrap(), program.clone()).unwrap();
            let connection = Rc::new(Connection::open(&path, Reader::default(), false).unwrap());
            let content = App { title: "app: board".into(), connection, settings: Settings::default(), filter };
            let app = automation::open(content, 1000.0, 600.0);
            Self { app, hub, program, _socket: socket }
        }

        fn wait_for(&mut self, what: &str) {
            for _ in 0..500 {
                self.app.advance(Duration::from_millis(16));
                if self.app.outline().contains(what) {
                    return;
                }
                thread::sleep(Duration::from_millis(2));
            }
            panic!("no {what} in\n{}", self.app.outline());
        }

        fn output(&self, text: &str) {
            self.hub.publish(&Event::Packet { kind: packet::STDIO, content: text.into() });
        }
    }

    #[test]
    fn the_newest_line_is_followed() {
        let mut test = Test::new();
        (0..200).for_each(|i| test.output(&format!("line {i}\n")));
        test.wait_for("text \"line 199\"");
        assert!(!test.app.outline().contains("\"line 0\""));
        test.app.find("button 'Follow'").click();
        test.output("line 200\nlast\n");
        (0..100).for_each(|i| test.output(&format!("more {i}\n")));
        test.app.find("text-input 'Search'").click();
        test.app.type_text("last");
        test.wait_for("text \"last\"");
        assert!(!test.app.outline().contains("\"line 199\""));
    }

    #[test]
    fn the_log_starts_with_a_filter() {
        let mut test = Test::with_filter(Filter { hides_output: true, ..Filter::default() });
        test.output("hidden\n");
        test.hub.publish(&Event::Raw(b"shown\n".to_vec()));
        test.wait_for("text \"shown\"");
        assert!(!test.app.outline().contains("hidden"));
        test.app.find("checkbox 'Output'").click();
        test.wait_for("text \"hidden\"");
    }

    #[test]
    fn what_is_typed_goes_to_the_program() {
        let mut test = Test::new();
        test.app.find("text-input 'Standard input'").click();
        test.app.type_text("hello");
        test.app.key("enter");
        test.wait_for("text \"> hello\"");
        for _ in 0..500 {
            if !test.program.0.lock().unwrap().is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(*test.program.0.lock().unwrap(), ["input hello\n"]);
    }

    #[test]
    fn the_state_is_that_of_the_program() {
        let mut test = Test::new();
        test.wait_for("text \"Waiting\"");
        test.hub.publish(&Event::Packet { kind: packet::STATUS, content: vec![packet::STARTING, 0] });
        test.wait_for("text \"Running\"");
        test.app.find("button 'Reset'").click();
        test.wait_for("text \"no reset: it does not reset\"");
        assert!(!test.app.outline().contains("Resetting"));
        assert_eq!(*test.program.0.lock().unwrap(), ["reset"]);
        test.hub.publish(&Event::Ended { status: 3, text: "it ended with 3".into() });
        test.wait_for("text \"Ended\"");
        test.hub.end();
        test.wait_for("text \"Closed\"");
        assert!(test.app.find("button 'Reset'").is("disabled"));
    }

    #[test]
    fn the_width_of_the_controls_can_be_changed() {
        let mut test = Test::new();
        let before = test.app.find("button 'Reset'").frame().width;
        test.app.find("splitter").drag(-60.0, 0.0);
        assert_eq!(test.app.find("button 'Reset'").frame().width, before + 60.0);
    }
}
