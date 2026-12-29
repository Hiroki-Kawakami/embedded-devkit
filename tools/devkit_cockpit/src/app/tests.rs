/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use devkit_console_protocol::call::Call;
use devkit_console_protocol::hub::{Hub, Machine, Socket};
use devkit_console_protocol::packet;
use devkit_console_protocol::reader::Reader;
use devkit_console_protocol::schema::{self, Command, HELP};
use devkit_console_protocol::wire::{Answer, Event as Sent, Port};
use lorius::automation::TestApp;
use lorius::media_interposer::FlowId;

use super::*;

const COMMANDS: [Command; 3] = [
    Command { name: "capture", arguments: &[], data: Some("image/png"), about: "Takes a picture." },
    Command { name: "tap", arguments: &["x integer 0 99", "?y integer 0 99"], data: None, about: "Taps." },
    Command { name: "wait", arguments: &[], data: Some("text/plain"), about: "Waits." },
];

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
        if call.name == HELP.name {
            return Ok(schema::help(&COMMANDS, &Answer::default()));
        }
        self.note(call.name.clone());
        match &call.name[..] {
            "tap" => Ok(Answer { text: "tapped".into(), data: Vec::new() }),
            "wait" => Ok(Answer { text: String::new(), data: b"waited".to_vec() }),
            "capture" => Ok(Answer { text: String::new(), data: b"not a picture".to_vec() }),
            _ => Err("it does not reset".into()),
        }
    }

    fn begin_flash(&self, _: bool) -> Result<(), String> {
        Ok(())
    }

    fn end_flash(&self) {}

    fn quit(&self) {}
}

/// The other end of what the window reads and writes in lines.
struct Peer {
    stream: UnixStream,
    lines: BufReader<UnixStream>,
}

impl Peer {
    fn new(stream: UnixStream) -> Self {
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        Self { lines: BufReader::new(stream.try_clone().unwrap()), stream }
    }

    fn say(&mut self, line: &str) {
        writeln!(self.stream, "{line}").unwrap();
    }

    fn hear(&mut self) -> String {
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        line.trim_end().into()
    }
}

struct Test {
    app: TestApp,
    hub: Arc<Hub>,
    program: Arc<Program>,
    cli: Peer,
    simulator: Option<Peer>,
    _socket: Socket,
}

#[derive(Default)]
struct With {
    filter: Filter,
    asks_reset: bool,
    has_simulator: bool,
}

fn temporary() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!("devkit-cockpit-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    std::env::temp_dir().join(name)
}

impl Test {
    fn new(with: With) -> Self {
        let path = temporary();
        let (hub, program) = (Hub::new("a test", false), Arc::<Program>::default());
        let socket = hub.serve(Socket::listen(&path).unwrap(), program.clone()).unwrap();
        let connection = Rc::new(Connection::open(&path, Reader::default).unwrap());
        let (cli, ours) = UnixStream::pair().unwrap();
        let cli = Rc::new(Cli::new(BufReader::new(cli.try_clone().unwrap()), cli));
        let (simulator, theirs) = if with.has_simulator {
            let path = temporary();
            let listener = UnixListener::bind(&path).unwrap();
            let simulator = Simulator::connect(&path).unwrap();
            std::fs::remove_file(path).unwrap();
            (Some(Rc::new(simulator)), Some(Peer::new(listener.accept().unwrap().0)))
        } else {
            (None, None)
        };
        let facts = vec![("Port".into(), "/dev/a.port".into())];
        let about = About {
            title: "app".into(),
            subtitle: "board, release".into(),
            device: (!with.has_simulator).then(|| "desk".into()),
            facts,
            asks_reset: with.asks_reset,
            case: None,
        };
        let settings = Settings::default();
        let content = App { about: about.into(), connection, cli, simulator, settings, filter: with.filter };
        let window = window("app", content).size(1200.0, 700.0).hidden_title_bar(crate::bar::HEIGHT);
        let mut app = TestApp::start(move |app| {
            app.set_keymap(keys());
            app.open(window);
        });
        app.advance(Duration::from_millis(16));
        Self { app, hub, program, cli: Peer::new(ours), simulator: theirs, _socket: socket }
    }

    fn wait(&mut self, what: &str, is_there: bool) {
        for _ in 0..500 {
            self.app.advance(Duration::from_millis(16));
            if self.app.outline().contains(what) == is_there {
                return;
            }
            thread::sleep(Duration::from_millis(2));
        }
        panic!("{what} is there: {}\n{}", !is_there, self.app.outline());
    }

    fn wait_for(&mut self, what: &str) {
        self.wait(what, true);
    }

    fn has(&mut self, what: &str) -> bool {
        self.app.outline().contains(what)
    }

    fn output(&self, text: &str) {
        self.hub.publish(&Sent::Packet { kind: packet::STDIO, content: text.into() });
    }

    fn start_program(&self) {
        self.hub.publish(&Sent::Packet { kind: packet::STATUS, content: vec![packet::STARTING, 0] });
    }

    fn noted(&self, count: usize) -> Vec<String> {
        for _ in 0..500 {
            let notes = self.program.0.lock().unwrap().clone();
            if notes.len() >= count {
                return notes;
            }
            thread::sleep(Duration::from_millis(2));
        }
        panic!("only {:?}", self.program.0.lock().unwrap());
    }

    fn simulator(&mut self) -> &mut Peer {
        self.simulator.as_mut().unwrap()
    }

    /// Before the finger is up.
    fn last_move(&mut self) -> String {
        let mut last = String::new();
        loop {
            match self.simulator().hear() {
                line if line == "up 0" => return last,
                line => last = line,
            }
        }
    }

    fn choose(&mut self, action: &str) {
        self.app.find("button 'Choose what the button does'").click();
        self.wait_for("menu-item");
        self.app.find(&format!("menu-item '{action}'")).click();
        self.wait("menu-item", false);
    }
}

fn simulated() -> Test {
    let mut test = Test::new(With { has_simulator: true, ..With::default() });
    let flow = "01234567-89ab-cdef-0123-456789abcdef".parse::<FlowId>().unwrap();
    test.simulator().say(&format!("screen 100 200 {flow} {}", temporary().display()));
    test.wait_for("100×200");
    test
}

#[test]
fn the_newest_line_is_followed() {
    let mut test = Test::new(With::default());
    (0..200).for_each(|i| test.output(&format!("line {i}\n")));
    test.wait_for("text \"line 199\"");
    assert!(!test.has("\"line 0\"") && !test.has("Newest"));
    test.app.find("list 'Log'").scroll(0.0, -400.0);
    test.wait_for("button \"Newest\"");
    test.output("line 200\n");
    test.app.find("button 'Newest'").click();
    test.wait_for("text \"line 200\"");
    test.app.find("text-input 'Text or module'").click();
    test.app.type_text("line 7");
    test.wait_for("text \"line 79\"");
    assert!(!test.has("\"line 199\""));
}

#[test]
fn a_line_is_as_high_as_its_text() {
    let mut test = Test::new(With::default());
    let long = "long".repeat(200);
    test.output(&format!("short\n{long}\nend\n"));
    test.wait_for("text \"end\"");
    let [short, long, end] = ["short", &long, "end"].map(|text| test.app.find(&format!("text '{text}'")).frame());
    assert!(short.height == end.height && long.height > 1.5 * short.height);
    let gap = long.y - short.y - short.height;
    assert_eq!(end.y - long.y - long.height, gap);
}

#[test]
fn a_line_is_copied_as_a_whole() {
    let mut test = Test::new(With::default());
    test.output("said\n");
    test.app.find("text-input 'Send a line to the program'").click();
    test.app.type_text("typed");
    test.app.key("enter");
    test.wait_for("text \"typed\"");
    for (line, copied) in [("said", "said"), ("typed", ">\ttyped")] {
        test.app.find(&format!("text '{line}'")).click();
        test.app.key("mod-a");
        assert_eq!(test.app.selected_text(), copied);
    }
}

#[test]
fn the_log_starts_with_a_filter() {
    let filter = Filter { hides_output: true, ..Filter::default() };
    let mut test = Test::new(With { filter, ..With::default() });
    test.output("hidden\n");
    test.hub.publish(&Sent::Raw(b"shown\n".to_vec()));
    test.wait_for("text \"shown\"");
    assert!(!test.has("hidden"));
    test.app.find("button 'Output'").click();
    test.wait_for("text \"hidden\"");
}

#[test]
fn what_is_typed_goes_to_the_program() {
    let mut test = Test::new(With::default());
    test.app.find("text-input 'Send a line to the program'").click();
    test.app.type_text("hello");
    test.app.key("enter");
    test.wait_for("text \"hello\"");
    assert_eq!(test.noted(1), ["input hello\n"]);
}

#[test]
fn the_state_is_that_of_the_program() {
    let mut test = Test::new(With::default());
    test.wait_for("text \"Waiting\"");
    test.start_program();
    test.wait_for("text \"Running\"");
    test.hub.publish(&Sent::Port(Port::Open));
    test.output("there\n");
    test.wait_for("text \"there\"");
    assert!(test.has("text \"Running\"") && !test.has("/dev/a.port"));
    test.app.find("text 'Running'").hover();
    test.wait_for("text \"/dev/a.port\"");
    test.app.find("list 'Log'").hover();
    test.wait("/dev/a.port", false);
    test.hub.publish(&Sent::Ended { status: 3, text: "it ended with 3".into() });
    test.wait_for("text \"Ended\"");
    test.hub.end();
    test.wait_for("text \"Closed\"");
}

#[test]
fn the_board_is_reset_as_it_can_be() {
    let mut test = Test::new(With::default());
    test.app.key("mod-shift-r");
    test.wait_for("text \"no reset: it does not reset\"");
    assert_eq!(test.noted(1), ["reset"]);
    let mut test = Test::new(With { asks_reset: true, ..With::default() });
    test.app.key("mod-shift-r");
    assert_eq!(test.cli.hear(), "reset");
    test.wait_for("text \"Resetting\"");
    let runs = || Sent::Packet { kind: packet::STATUS, content: vec![packet::RUNNING, 0] };
    let sent = [Sent::Port(Port::Open), runs(), Sent::Port(Port::Flashing), Sent::Port(Port::Open), runs()];
    sent.iter().for_each(|event| test.hub.publish(event));
    test.wait_for("text \"Started again\"");
    assert!(!test.has("Another tool"));
    test.cli.say("done 0.5");
    test.wait("Resetting", false);
    test.app.key("mod-shift-r");
    test.cli.say("failed no port");
    test.wait_for("text \"no reset: no port\"");
    test.hub.publish(&Sent::Port(Port::Flashing));
    test.wait_for("text \"Another tool writes the flash or resets the board\"");
}

#[test]
fn the_program_is_built_and_written() {
    let mut test = Test::new(With::default());
    test.start_program();
    test.app.find("button 'Run'").click();
    assert_eq!(test.cli.hear(), "run");
    test.cli.say("phase building\nprogress 1 4 app");
    test.wait_for("text \"Building\"");
    assert!(test.app.find("button 'Run'").is("disabled"));
    test.cli.say("say \u{1b}[1;31merror\u{1b}[0m: no\nfailed it did not build");
    test.wait_for("text \"Running\"");
    test.app.find("button 'Build failed'").click();
    test.wait_for("text \"1 error; the last build still runs\"");
    test.wait_for("text \"error: no\"");
    test.app.find("button 'Copy all'").click();
    assert_eq!(test.app.clipboard().as_deref(), Some("error: no\n"));
    test.app.key("mod-d");
    assert_eq!(test.cli.hear(), "download");
    test.cli.say("phase writing\ndone 2.5");
    test.wait_for("text \"Done in 2.5 s\"");
    assert!(!test.has("Build failed"));
}

#[test]
fn commands_are_run_from_a_form_and_a_line() {
    let mut test = Test::new(With::default());
    test.app.find("button 'Commands'").click();
    test.wait_for("text \"Of the host\"");
    test.app.find("button 'tap'").click();
    test.app.find("text-input 'x'").click();
    test.app.type_text("7");
    test.app.find("button 'Run the command'").click();
    test.wait_for("text \"tap 7\"");
    test.wait_for("text \"tapped\"");
    test.app.find("text-input 'A command, such as tap 360 400'").click();
    test.app.type_text("tap 200");
    test.app.key("enter");
    test.wait_for("is not X");
    let script = temporary();
    std::fs::write(&script, "# taps\nwait\nquit\ntap 1\n").unwrap();
    test.app.find("button 'Run script…'").click();
    test.app.choose_files([script.clone()]);
    test.wait_for("text \"waited\"");
    test.wait_for("text \"Done\"");
    assert!(!test.has("tap 1\"") && test.has("button \"Save…\""));
    std::fs::remove_file(script).unwrap();
    assert_eq!(test.noted(2), ["tap", "wait"]);
}

#[test]
fn a_screenshot_is_saved() {
    let mut test = Test::new(With::default());
    test.app.find("button 'Screenshot'").click();
    test.noted(1);
    let file = temporary();
    for _ in 0..100 {
        test.app.advance(Duration::from_millis(16));
        thread::sleep(Duration::from_millis(2));
    }
    test.app.choose_files([file.clone()]);
    for _ in 0..100 {
        test.app.advance(Duration::from_millis(16));
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"not a picture");
    std::fs::remove_file(file).unwrap();
}

#[test]
fn a_new_build_is_loaded_by_the_simulator() {
    let mut test = simulated();
    test.app.key("mod-r");
    assert_eq!((test.simulator().hear(), test.cli.hear()), ("hold on".into(), "run".into()));
    test.cli.say("phase building\nfailed no");
    test.wait_for("Build failed");
    assert_eq!(test.simulator().hear(), "hold off");
    test.app.key("mod-r");
    assert_eq!((test.simulator().hear(), test.cli.hear()), ("hold on".into(), "run".into()));
    test.cli.say("phase building");
    test.wait_for("text \"Building\"");
    test.cli.say("done 1.0");
    test.wait("text \"Building\"", false);
    assert_eq!(test.simulator().hear(), "load");
    test.simulator().say("follow on\nnewer on");
    test.wait_for("text \"Waiting\"");
    assert!(!test.has("Build failed"));
    test.choose("Download each new build by itself");
    assert_eq!(test.simulator().hear(), "follow off");
    test.simulator().say("follow off");
    test.wait_for("text \"There is a newer build\"");
}

#[test]
fn a_board_without_power_only_starts() {
    let mut test = simulated();
    test.simulator().say("power on");
    test.app.find("button 'Power off'").click();
    assert_eq!(test.simulator().hear(), "power off");
    test.simulator().say("power off");
    test.wait_for("text \"Powered off\"");
    assert!(test.has("text \"Off\"") && test.app.find("button 'Screenshot'").is("disabled"));
    test.app.key("mod-shift-r");
    test.app.find("button 'Power on'").click();
    assert_eq!(test.simulator().hear(), "power on");
    assert!(test.program.0.lock().unwrap().is_empty());
}

#[test]
fn the_screen_is_touched_where_it_shows() {
    let mut test = simulated();
    let frame = test.app.find("image 'Screen'").frame();
    let is_near = |line: &str, name: &str, x: f32, y: f32| {
        let words: Vec<_> = line.split(' ').collect();
        let at = |word: &str| word.parse::<f32>().unwrap();
        assert!(words[0] == name && (at(words[2]) - x).abs() < 2.0 && (at(words[3]) - y).abs() < 2.0, "{line}");
    };
    test.app.find("image 'Screen'").drag(frame.width / 4.0, 0.0);
    is_near(&test.simulator().hear(), "down", 50.0, 100.0);
    is_near(&test.last_move(), "move", 75.0, 100.0);
    test.app.find("button 'Turn right'").click();
    assert_eq!(test.simulator().hear(), "turn 90");
    test.wait_for("200×100");
    // The right of the window is the top of the screen.
    let turned = test.app.find("image 'Screen'").frame();
    let grown = frame.height / turned.width;
    test.app.find("image 'Screen'").drag(30.0, 0.0);
    is_near(&test.simulator().hear(), "down", 50.0, 100.0);
    is_near(&test.last_move(), "move", 50.0, 100.0 - 30.0 / frame.height * 200.0 * grown);
}

#[test]
fn a_large_picture_scrolls_in_its_region() {
    let mut test = Test::new(With { has_simulator: true, ..With::default() });
    let flow = "01234567-89ab-cdef-0123-456789abcdef";
    test.simulator().say(&format!("screen 1000 3000 {flow} {}", temporary().display()));
    test.wait_for("1000×3000");
    let before = test.app.find("button 'Turn left'").frame();
    test.app.find("select 'Zoom'").click();
    test.wait_for("option \"100%\"");
    test.app.find("option '100%'").click();
    test.wait("option", false);
    test.app.advance(Duration::from_millis(500));
    assert_eq!(test.app.find("button 'Turn left'").frame(), before);
    for _ in 0..3 {
        let screen = test.app.find("image 'Screen'").frame();
        assert!((screen.width, screen.height) == (500.0, 1500.0) && screen.y < 100.0, "{screen:?}");
        test.app.advance(Duration::from_millis(16));
    }
}

#[test]
fn the_controls_are_as_high_as_the_user_wants() {
    let mut test = simulated();
    test.simulator().say("imu on");
    test.wait_for("tab \"IMU\"");
    let top = |test: &mut Test| test.app.find("button 'Turn left'").frame().y;
    let screen = |test: &mut Test| test.app.find("image 'Screen'").frame();
    let (before, large) = (top(&mut test), screen(&mut test));
    // The line above the button.
    test.app.find("button 'Turn left'").drag_off((0.0, -crate::look::HEADER / 2.0), (0.0, -100.0));
    test.app.advance(Duration::from_millis(500));
    assert!((before - top(&mut test) - 100.0).abs() < 1.0);
    let small = screen(&mut test);
    assert!(small.height < large.height);
    test.app.find("tab 'IMU'").click();
    test.wait_for("button \"Shake\"");
    assert_eq!(screen(&mut test), small);
}

#[test]
fn only_what_the_board_has_is_shown() {
    let mut test = simulated();
    test.simulator().say("brightness 40");
    test.wait_for("text \"40%\"");
    assert_eq!(test.app.count("tab"), 1);
    let before = test.app.find("image 'Screen'").frame();
    test.simulator().say("imu on");
    test.wait_for("tab \"IMU\"");
    test.app.find("tab 'IMU'").click();
    test.wait_for("button \"Shake\"");
    assert_eq!(test.app.find("image 'Screen'").frame(), before);
    test.app.find("button 'Shake'").click();
    assert_eq!(test.simulator().hear(), "shake");
}

#[test]
fn a_card_is_chosen_and_ejected() {
    let mut test = simulated();
    test.simulator().say("sd-slot on");
    test.wait_for("tab \"SD Card\"");
    test.app.find("tab 'SD Card'").click();
    test.wait_for("button \"Choose…\"");
    assert!(test.app.find("button 'Insert'").is("disabled"));
    test.app.find("button 'Choose…'").click();
    test.app.choose_files(["/a dir/card.img"]);
    assert_eq!(test.simulator().hear(), "sd-insert write /a dir/card.img");
    test.simulator().say("sd-card in write /a dir/card.img");
    test.wait_for("text \"card.img\"");
    // The card that is there is put in again, and else it is for the next one.
    test.app.find("radio 'Read only'").click();
    assert_eq!(test.simulator().hear(), "sd-insert read-only /a dir/card.img");
    test.app.find("button 'Eject'").click();
    assert_eq!(test.simulator().hear(), "sd-eject");
    test.simulator().say("sd-card out read-only /a dir/card.img\nsd-problem /a dir/card.img: in use");
    test.wait_for("text \"card.img: in use\"");
    test.app.find("radio 'Discard changes'").click();
    test.app.find("button 'Insert'").click();
    assert_eq!(test.simulator().hear(), "sd-insert discard /a dir/card.img");
}

#[test]
fn headphones_and_the_volume_are_changed() {
    let mut test = simulated();
    test.simulator().say("heard on off");
    assert_eq!(test.app.count("tab \"Audio\""), 0);
    test.simulator().say("audio on");
    test.wait_for("tab \"Audio\"");
    test.app.find("tab 'Audio'").click();
    test.wait_for("text \"Speaker\"");
    test.app.find("switch 'Headphones'").click();
    assert_eq!(test.simulator().hear(), "headphone on");
    test.simulator().say("headphone on\nheard off on");
    test.wait_for("text \"Headphones\"");
    test.app.find("switch 'Headphones'").click();
    assert_eq!(test.simulator().hear(), "headphone off");
    test.wait_for("text \"100%\"");
    test.app.find("slider 'Volume'").click();
    test.wait_for("text \"50%\"");
    test.app.find("button 'Mute'").click();
    test.wait_for("button \"Unmute\"");
}

#[test]
fn the_log_stays_below_a_tool() {
    let mut test = Test::new(With::default());
    test.output("kept\n");
    test.app.find("button 'Build'").click();
    test.wait_for("text \"kept\"");
    test.app.find("button 'Hide the log here'").click();
    test.wait("kept", false);
    test.app.find("button 'Log below'").click();
    test.wait_for("text \"kept\"");
    test.app.find("button 'Log'").click();
    test.wait("Log below", false);
    test.wait_for("text \"kept\"");
}
