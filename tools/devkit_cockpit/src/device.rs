/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The board in the simulator: its screen, to be touched with the mouse, and what
 * is on it besides.
 */

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use lorius::kit::{
    Theme, TooltipExt, button, choice, icons, meter, segmented, select, slider, split, switch, tab, tabs, theme,
};
use lorius::gesture::DragMove;
use lorius::gfx::{Color, Point, Rect, Size};
use lorius::*;

use crate::look::{HEADER, bold, icon_button};
use crate::settings::Settings;
use crate::simulator::{Access, Event, Lies, Request, Simulator};
use crate::sound::Sound;

const PADDING: f32 = 10.0;
const FINGER: f32 = 26.0;
const LEVEL_INTERVAL: Duration = Duration::from_millis(50);
/// What the meters show at least.
const LEVEL_DB: f32 = -60.0;
/// Of a meter, in an interval.
const LEVEL_FALL: f32 = 0.04;

/// The picture around the screen, in pixels of that.
#[derive(Clone, PartialEq)]
pub struct Case {
    picture: Image,
    size: Size,
    screen: Rect,
}

/// The value of an attribute of an element, which starts at `element`.
fn attribute(element: &str, name: &str) -> Option<f32> {
    let element = &element[..element.find('>')?];
    let start = element.find(&format!(" {name}=\""))? + name.len() + 3;
    element[start..].split('"').next()?.parse().ok()
}

impl Case {
    /// An SVG file whose `viewBox` starts at 0, with a `rect` where the screen
    /// is, of the id `screen-area`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let error = |e: String| format!("{}: {e}", path.display());
        let file = std::fs::read_to_string(path).map_err(|e| error(e.to_string()))?;
        Self::parse(file).ok_or_else(|| error("it has no viewBox, or no rect `screen-area`".into()))
    }

    fn parse(file: String) -> Option<Self> {
        let view = file.split_once("viewBox=\"")?.1.split('"').next()?;
        let [_, _, width, height] = view.split_whitespace().map(str::parse).collect::<Result<Vec<f32>, _>>().ok()?[..]
        else {
            return None;
        };
        let rect = &file[file[..file.find("id=\"screen-area\"")?].rfind('<')?..];
        let [x, y, w, h] = ["x", "y", "width", "height"].map(|name| attribute(rect, name));
        let screen = Rect { x: x?, y: y?, width: w?, height: h? };
        Some(Self { size: Size { width, height }, screen, picture: Image::encoded(file.into_bytes()) })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Display,
    Imu,
    Card,
    Audio,
}

/// What the sound of the board comes out of.
#[derive(Clone, Copy, PartialEq, Default)]
struct Heard {
    speaker: bool,
    headphone: bool,
}

impl Heard {
    fn name(self) -> &'static str {
        match (self.speaker, self.headphone) {
            (true, true) => "Speaker and headphones",
            (true, false) => "Speaker",
            (false, true) => "Headphones",
            (false, false) => "Nothing",
        }
    }
}

/// The SD card that was chosen last.
#[derive(Clone, PartialEq)]
struct Card {
    is_inserted: bool,
    path: String,
}

impl Card {
    fn name(&self) -> String {
        let name = Path::new(&self.path).file_name();
        name.map_or_else(|| self.path.clone(), |name| name.to_string_lossy().into_owned())
    }
}

/// The frames of a screen. Two are the same if they are of one flow.
#[derive(Clone)]
struct Screen {
    size: Size,
    flow: String,
    source: Rc<FlowSource>,
}

impl PartialEq for Screen {
    fn eq(&self, other: &Self) -> bool {
        self.flow == other.flow
    }
}

/// Of a window. Clones are the same one.
#[derive(Clone)]
pub struct Device {
    simulator: Rc<Simulator>,
    case: Option<Case>,
    screen: State<Option<Screen>>,
    brightness: State<u32>,
    has_imu: State<bool>,
    has_card_slot: State<bool>,
    card: State<Option<Card>>,
    /// Of the card, or for the next one.
    access: State<Access>,
    card_problem: State<String>,
    sound: Sound,
    has_audio: State<bool>,
    has_headphone: State<bool>,
    heard: State<Heard>,
    /// Of the host, from 0 to 100.
    pub volume: State<f32>,
    pub is_muted: State<bool>,
    pub has_power: State<bool>,
    pub follows: State<bool>,
    pub is_newer: State<bool>,
    pub shows_case: State<bool>,
    pub shows_touches: State<bool>,
    /// Of quarters, clockwise. It goes on past a whole turn.
    turn: State<i32>,
    imu_turns: State<bool>,
    lies: State<Lies>,
    dims: State<bool>,
    /// Pixels of the window for each of the screen, or `None` to fit.
    zoom: State<Option<u32>>,
    /// The room for the screen.
    room: State<Size>,
    /// The screen above the controls.
    pub regions: State<Vec<PaneState>>,
    part: State<Part>,
    /// Where a finger is, in the screen.
    finger: State<Option<Point>>,
}

impl Device {
    pub fn new(simulator: Rc<Simulator>, case: Option<Case>, settings: &Settings) -> Self {
        let device = Self {
            simulator,
            case,
            screen: state(None),
            brightness: state(100),
            has_imu: state(false),
            has_card_slot: state(false),
            card: state(None),
            access: state(Access::default()),
            card_problem: state(String::new()),
            sound: Sound::default(),
            has_audio: state(false),
            has_headphone: state(false),
            heard: state(Heard::default()),
            volume: state(settings.volume),
            is_muted: state(settings.is_muted),
            has_power: state(true),
            follows: state(true),
            is_newer: state(false),
            shows_case: state(settings.shows_case),
            shows_touches: state(settings.shows_touches),
            turn: state(0),
            imu_turns: state(true),
            lies: state(Lies::Upright),
            dims: state(true),
            zoom: state(None),
            room: state(Size { width: 0.0, height: 0.0 }),
            regions: state(vec![PaneState::new(400.0), PaneState::new(settings.controls)]),
            part: state(Part::Display),
            finger: state(None),
        };
        device.change_gain();
        device
    }

    pub fn send(&self, request: Request) {
        self.simulator.send(request);
    }

    /// Whether the program has a display.
    pub fn has_screen(&self, cx: &mut ViewCx) -> bool {
        cx.read(&self.screen).is_some()
    }

    pub fn hear(&self, event: &Event) {
        match event {
            Event::Screen { width, height, flow, domain } => {
                let Ok(id) = flow.parse() else { return };
                let source = flow_source(domain, id);
                let size = Size { width: *width as f32, height: *height as f32 };
                self.screen.set(Some(Screen { size, flow: flow.clone(), source }));
            }
            Event::Brightness(brightness) => self.brightness.set(*brightness),
            Event::Imu(has_imu) => self.has_imu.set(*has_imu),
            Event::SdSlot(has_slot) => self.has_card_slot.set(*has_slot),
            Event::SdCard { is_inserted, access, path } => {
                self.card.set(Some(Card { is_inserted: *is_inserted, path: path.clone() }));
                self.access.set(*access);
            }
            Event::SdProblem(why) => self.card_problem.set(why.clone()),
            Event::Audio(has_audio) => {
                self.has_audio.set(*has_audio);
                if *has_audio {
                    self.sound.open();
                }
            }
            Event::Sound { flow, domain } => {
                if let Ok(id) = flow.parse() {
                    self.sound.play(domain, id);
                }
            }
            Event::Headphone(is_inserted) => self.has_headphone.set(*is_inserted),
            Event::Heard { speaker, headphone } => {
                self.heard.set(Heard { speaker: *speaker, headphone: *headphone });
            }
            Event::Power(has_power) => self.has_power.set(*has_power),
            Event::Follow(follows) => self.follows.set(*follows),
            Event::Newer(is_newer) => self.is_newer.set(*is_newer),
            Event::Touch(_) | Event::Loaded | Event::Failed(_) => {}
        }
    }

    fn turn_by(&self, quarters: i32) {
        self.turn.update(|turn| *turn += quarters);
        self.turn_imu();
    }

    fn turn_imu(&self) {
        if self.imu_turns.get() {
            self.send(Request::Turn(self.turn.get() as f32 * 90.0));
        }
    }

    /// Squared, as what is heard is not even in the gain.
    fn change_gain(&self) {
        let gain = if self.is_muted.get() { 0.0 } else { (self.volume.get() / 100.0).powi(2) };
        self.sound.set_gain(gain);
    }

    fn insert(&self, path: String) {
        self.send(Request::SdInsert { access: self.access.get(), path });
    }

    /// Takes the card out and puts it in again if it is there.
    fn allow(&self, access: Access) {
        match self.card.get().filter(|card| card.is_inserted) {
            Some(card) => self.send(Request::SdInsert { access, path: card.path }),
            None => self.access.set(access),
        }
    }

    fn touch(&self, size: Size, drag: &DragMove) {
        let is_over = matches!(drag.phase, DragPhase::End | DragPhase::Cancel);
        if is_over {
            self.finger.set(None);
            self.send(Request::Up { id: 0 });
            return;
        }
        let at = |position: f32, len: f32, pixels: f32| (position / len * pixels).clamp(0.0, pixels - 1.0);
        let x = at(drag.position.x, drag.size.width, size.width);
        let y = at(drag.position.y, drag.size.height, size.height);
        let is_first = self.finger.get().is_none();
        self.finger.set(Some(Point { x, y }));
        let (id, x, y) = (0, x as u32, y as u32);
        self.send(if is_first { Request::Down { id, x, y } } else { Request::Move { id, x, y } });
    }
}

/// How loud the left and the right are.
struct Levels(Sound);

impl Component for Levels {
    type State = State<[f32; 2]>;

    fn init(&self, cx: &mut InitCx) -> Self::State {
        let (levels, sound) = (state([0.0; 2]), self.0.clone());
        let shown = levels.clone();
        cx.interval(LEVEL_INTERVAL, move || {
            let (peaks, last) = (sound.peaks(), shown.get());
            let level = |channel: usize| {
                let level = 1.0 - 20.0 * peaks[channel].log10() / LEVEL_DB;
                level.max(last[channel] - LEVEL_FALL).clamp(0.0, 1.0)
            };
            let next = [level(0), level(1)];
            if next != last {
                shown.set(next);
            }
        });
        levels
    }

    fn view(&self, levels: &Self::State, cx: &mut ViewCx) -> Element {
        let [left, right] = cx.read(levels);
        column([meter(left).label("Left"), meter(right).label("Right")]).gap(4.0)
    }
}

pub struct DeviceView(pub Device);

impl Component for DeviceView {
    type State = ();

    fn init(&self, _: &mut InitCx) {}

    fn view(&self, _: &(), cx: &mut ViewCx) -> Element {
        let theme = theme(cx);
        let device = &self.0;
        let Some(screen) = cx.read(&device.screen) else { return empty() };
        let controls = column([
            self.tools(screen.size, &theme, cx),
            self.parts(cx),
            scroll(Direction::Column, self.part(&theme, cx)).key(self.chosen(cx)).basis(0.0).grow(1.0),
        ]);
        let controls = pane(controls).min(110.0).grow(0.0).shrink(0.0).reset_to(Settings::default().controls);
        let changed = device.regions.clone();
        let panes = [pane(self.stage(&screen, &theme, cx)).min(120.0), controls];
        split(Direction::Column, cx.read(&device.regions), panes).on_change(move |to, _| changed.set(to.to_vec()))
    }
}

impl DeviceView {
    fn stage(&self, screen: &Screen, theme: &Theme, cx: &mut ViewCx) -> Element {
        let device = &self.0;
        let case = device.case.as_ref().filter(|_| cx.read(&device.shows_case));
        let (size, place) = match case {
            Some(case) => (case.size, case.screen),
            None => (screen.size, Rect { x: 0.0, y: 0.0, width: screen.size.width, height: screen.size.height }),
        };
        let turn = cx.read(&device.turn);
        let (width, height) = if turn % 2 == 0 { (size.width, size.height) } else { (size.height, size.width) };
        let room = cx.read(&device.room);
        let scale = match cx.read(&device.zoom) {
            Some(percent) => percent as f32 / 100.0 / cx.read(&cx.window().scale),
            None => {
                let fit = |room: f32, size: f32| (room - 2.0 * PADDING).max(1.0) / size;
                fit(room.width, width).min(fit(room.height, height))
            }
        };

        let edges = |x, y| Edges { left: Some(x), top: Some(y), ..Edges::default() };
        let mut shown: Vec<Element> = Vec::new();
        if let Some(case) = case {
            shown.push(image(case.picture.clone()).size(size.width, size.height).absolute(edges(0.0, 0.0)));
        }
        let (touched, pixels) = (device.clone(), screen.size);
        let has_power = cx.read(&device.has_power);
        let mut on_screen: Vec<Element> = Vec::new();
        if has_power {
            on_screen.push(surface(&screen.source).absolute(edges(0.0, 0.0)).size(place.width, place.height));
            if cx.read(&device.dims) {
                let dark = 0.85 * (1.0 - cx.read(&device.brightness).min(100) as f32 / 100.0);
                let shade = row([]).background(Color::rgb(0).alpha(dark));
                on_screen.push(shade.absolute(edges(0.0, 0.0)).size(place.width, place.height));
            }
        }
        if cx.read(&device.shows_touches)
            && let Some(at) = cx.read(&device.finger)
        {
            let len = FINGER / scale;
            let (x, y) = (at.x / pixels.width * place.width, at.y / pixels.height * place.height);
            let accent = theme.colors.accent;
            let ring = row([]).size(len, len).radius(len / 2.0).background(accent.alpha(0.3));
            let ring = ring.border(1.5 / scale, accent).role("image").label("Touch");
            on_screen.push(ring.absolute(edges(x - len / 2.0, y - len / 2.0)));
        }
        shown.push(
            column([])
                .children(on_screen)
                .role("image")
                .label("Screen")
                .absolute(edges(place.x, place.y))
                .size(place.width, place.height)
                .background(Color::rgb(0))
                .clip()
                .gestures(gesture::drag().on_drag(move |drag, _| touched.touch(pixels, drag))),
        );
        let board = column([]).children(shown).size(size.width, size.height);
        let board = transformed(board).scale(scale).rotate((turn.rem_euclid(4) * 90) as f32);
        let measured = device.room.clone();
        let centered = row([board])
            .align(Align::Center)
            .justify(Justify::Center)
            .padding(PADDING)
            .min_width(room.width)
            .min_height(room.height);
        scroll(Direction::Column, scroll(Direction::Row, centered))
            .on_scroll(move |at, _| measured.set(at.view()))
            .scrollbars(if cx.read(&device.zoom).is_none() { Scrollbars::Hidden } else { Scrollbars::Hover })
            .background(theme.colors.strip)
            .basis(0.0)
            .grow(1.0)
    }

    fn tools(&self, size: Size, theme: &Theme, cx: &mut ViewCx) -> Element {
        let device = &self.0;
        let is_turned = cx.read(&device.turn) % 2 != 0;
        let (width, height) = if is_turned { (size.height, size.width) } else { (size.width, size.height) };
        let (zoom, left, right) = (device.zoom.clone(), device.clone(), device.clone());
        let zooms = [25, 50, 75, 100].map(|percent| choice(Some(percent), format!("{percent}%")));
        let mut shown: Vec<Element> = vec![
            text(format!("{width}×{height}")).selectable().text_style(theme.mono).foreground(theme.colors.ink_faint),
            spacer(),
            select(cx.read(&device.zoom), [choice(None, "Fit")].into_iter().chain(zooms))
                .label("Zoom")
                .on_change(move |to, _| zoom.set(to))
                .width(72.0),
        ];
        let mut toggle = |icon, name, shows: &State<bool>| {
            let (is_shown, shows) = (cx.read(shows), shows.clone());
            let button = icon_button(icon, name).selected(is_shown);
            shown.push(button.on_press(move |_| shows.update(|shows| *shows = !*shows)));
        };
        toggle(icons::VIEWFINDER, "Show touches", &device.shows_touches);
        if device.case.is_some() {
            toggle(icons::DEVICE_MOBILE, "Show the case", &device.shows_case);
        }
        shown.push(icon_button(icons::ROTATE_2, "Turn left").on_press(move |_| left.turn_by(-1)));
        shown.push(icon_button(icons::ROTATE_CLOCKWISE_2, "Turn right").on_press(move |_| right.turn_by(1)));
        let insets = Insets { left: 14.0, right: 10.0, ..Insets::ZERO };
        row([]).children(shown).align(Align::Center).gap(4.0).height(HEADER).padding_insets(insets)
    }

    fn chosen(&self, cx: &mut ViewCx) -> Part {
        let part = cx.read(&self.0.part);
        let is_there = match part {
            Part::Display => true,
            Part::Imu => cx.read(&self.0.has_imu),
            Part::Card => cx.read(&self.0.has_card_slot),
            Part::Audio => cx.read(&self.0.has_audio),
        };
        if is_there { part } else { Part::Display }
    }

    fn parts(&self, cx: &mut ViewCx) -> Element {
        let device = &self.0;
        let brightness = cx.read(&device.brightness);
        let mut parts = vec![(Part::Display, icons::SUN_HIGH, "Display", format!("{brightness}%"))];
        if cx.read(&device.has_imu) {
            parts.push((Part::Imu, icons::GIZMO, "IMU", name_of(cx.read(&device.lies)).into()));
        }
        if cx.read(&device.has_card_slot) {
            let card = cx.read(&device.card).filter(|card| card.is_inserted);
            let value = card.map_or("None".into(), |card| card.name());
            parts.push((Part::Card, icons::DEVICE_SD_CARD, "SD Card", value));
        }
        if cx.read(&device.has_audio) {
            parts.push((Part::Audio, icons::VOLUME, "Audio", cx.read(&device.heard).name().into()));
        }
        let chosen = device.part.clone();
        let shown = parts.into_iter().map(|(part, icon, name, value)| {
            tab(part, "").icon(icon).label(name).tooltip(format!("{name}: {value}"))
        });
        tabs(self.chosen(cx), shown).underlined().on_change(move |part, _| chosen.set(part))
    }

    fn part(&self, theme: &Theme, cx: &mut ViewCx) -> Element {
        let device = &self.0;
        let labeled = |name: &str, value: Element| {
            row([text(name).foreground(theme.colors.ink_secondary).width(96.0), value])
                .align(Align::Center)
                .gap(8.0)
                .min_height(24.0)
        };
        let (name, lines): (_, Vec<Element>) = match self.chosen(cx) {
            Part::Display => {
                let (brightness, dims) = (cx.read(&device.brightness), device.dims.clone());
                let shown = text(format!("{brightness}%")).text_style(theme.mono);
                let value = row([meter(brightness as f32 / 100.0).grow(1.0), shown]).align(Align::Center).gap(8.0);
                let is_dimmed = cx.read(&dims);
                let dim = switch(is_dimmed).label("Dim the picture").on_change(move |on, _| dims.set(on));
                ("Display", vec![labeled("Brightness", value.grow(1.0)), labeled("Dim the picture", dim)])
            }
            Part::Imu => {
                let (turning, laying, shaken) = (device.clone(), device.clone(), device.clone());
                let turns = switch(cx.read(&device.imu_turns)).label("Turns with it").on_change(move |on, _| {
                    turning.imu_turns.set(on);
                    turning.turn_imu();
                });
                let ways = [Lies::Upright, Lies::FaceUp, Lies::FaceDown].map(|lies| choice(lies, name_of(lies)));
                let lies = segmented(cx.read(&device.lies), ways).label("Lies").on_change(move |lies, _| {
                    laying.lies.set(lies);
                    laying.send(Request::Lay(lies));
                });
                let shake = button("Shake").on_press(move |_| shaken.send(Request::Shake));
                ("IMU", vec![labeled("Turns with it", turns), labeled("Lies", lies), labeled("", shake)])
            }
            Part::Card => {
                let (card, problem) = (cx.read(&device.card), cx.read(&device.card_problem));
                let is_inserted = card.as_ref().is_some_and(|card| card.is_inserted);
                let (shown, ink, about) = match &card {
                    Some(card) if !problem.is_empty() => {
                        let why = problem.strip_prefix(&format!("{}: ", card.path)).unwrap_or(&problem);
                        (format!("{}: {why}", card.name()), theme.colors.danger, problem.clone())
                    }
                    Some(card) if is_inserted => (card.name(), theme.colors.ink, card.path.clone()),
                    Some(card) => (card.name(), theme.colors.ink_faint, card.path.clone()),
                    None => ("None".into(), theme.colors.ink_faint, "No card was chosen yet".into()),
                };
                let shown = text(shown).foreground(ink).selectable().max_lines(1).tooltip(about);
                let allowed = device.clone();
                let accesses = [
                    (Access::Write, "Write"),
                    (Access::ReadOnly, "Read only"),
                    (Access::Discard, "Discard changes"),
                ];
                let access = segmented(cx.read(&device.access), accesses.map(|(access, name)| choice(access, name)))
                    .label("Access")
                    .on_change(move |access, _| allowed.allow(access));
                let (choosing, moved) = (device.clone(), device.clone());
                let choose = button("Choose…").on_press(move |cx| {
                    let device = choosing.clone();
                    let picker = file_picker(move |files, _| {
                        if let Some(path) = files.first().and_then(|file| file.path()) {
                            device.insert(path.to_string_lossy().into_owned());
                        }
                    });
                    cx.open(picker.filter(any_file()).filter(folders()));
                });
                let has_none = card.is_none();
                let shift = button(if is_inserted { "Eject" } else { "Insert" }).disabled(has_none).on_press(move |_| {
                    match &card {
                        Some(card) if !card.is_inserted => moved.insert(card.path.clone()),
                        _ => moved.send(Request::SdEject),
                    }
                });
                let shown = shown.basis(0.0).grow(1.0).min_width(0.0);
                let buttons = row([choose, shift]).gap(8.0);
                ("SD Card", vec![labeled("Card", shown), labeled("Access", access), labeled("", buttons)])
            }
            Part::Audio => {
                let (plugged, muting, turned) = (device.clone(), device.clone(), device.clone());
                let headphones = switch(cx.read(&device.has_headphone))
                    .label("Headphones")
                    .on_change(move |is_in, _| plugged.send(Request::Headphone(is_in)));
                let (is_muted, volume) = (cx.read(&device.is_muted), cx.read(&device.volume));
                let (icon, name) = if is_muted { (icons::VOLUME_OFF, "Unmute") } else { (icons::VOLUME, "Mute") };
                let mute = icon_button(icon, name).selected(is_muted).on_press(move |_| {
                    muting.is_muted.set(!is_muted);
                    muting.change_gain();
                });
                let shown = text(format!("{volume:.0}%")).text_style(theme.mono);
                let volume = slider(volume, 0.0..=100.0).step(1.0).label("Volume").on_change(move |volume, _| {
                    turned.volume.set(volume);
                    turned.change_gain();
                });
                let volume = row([mute, volume.basis(0.0).grow(1.0), shown]).align(Align::Center).gap(8.0);
                let levels = component(Levels(device.sound.clone()));
                let levels = column([levels]).basis(0.0).grow(1.0);
                let heard = row([text(cx.read(&device.heard).name()), levels]).align(Align::Center).gap(12.0);
                ("Audio", vec![
                    labeled("Headphones", headphones),
                    labeled("Heard from", heard.basis(0.0).grow(1.0)),
                    labeled("Volume here", volume.basis(0.0).grow(1.0)),
                ])
            }
        };
        let mut shown: Vec<Element> = vec![text(name).text_style(bold(theme.text))];
        shown.extend(lines);
        column([]).children(shown).gap(5.0).padding_xy(14.0, 10.0)
    }
}

fn name_of(lies: Lies) -> &'static str {
    match lies {
        Lies::Upright => "Upright",
        Lies::FaceUp => "Face up",
        Lies::FaceDown => "Face down",
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use lorius::automation::open;

    use super::*;

    #[test]
    fn touches_show_if_that_is_wanted() {
        let socket = std::env::temp_dir().join(format!("devkit-cockpit-device-{}", std::process::id()));
        let _listener = UnixListener::bind(&socket).unwrap();
        let simulator = Rc::new(Simulator::connect(&socket).unwrap());
        std::fs::remove_file(socket).unwrap();
        let device = Device::new(simulator, None, &Settings::default());
        let flow = "01234567-89ab-cdef-0123-456789abcdef".into();
        device.hear(&Event::Screen { width: 100, height: 200, flow, domain: "/none".into() });
        device.finger.set(Some(Point { x: 50.0, y: 50.0 }));
        let mut app = open(DeviceView(device), 400.0, 700.0);
        assert_eq!(app.count("image 'Touch'"), 0);
        app.find("button 'Show touches'").click();
        assert_eq!(app.count("image 'Touch'"), 1);
    }

    #[test]
    fn a_case_tells_where_the_screen_is() {
        let rect = r#"<rect x="1"/><rect id="screen-area" x="12" y="8.5" width="72" height="128" fill="none"/>"#;
        let case = Case::parse(format!(r#"<svg viewBox="0 0 97 152">{rect}</svg>"#)).unwrap();
        assert_eq!(case.size, Size { width: 97.0, height: 152.0 });
        assert_eq!(case.screen, Rect { x: 12.0, y: 8.5, width: 72.0, height: 128.0 });
        assert!(Case::parse(r#"<svg viewBox="0 0 97 152"></svg>"#.into()).is_none());
    }
}
