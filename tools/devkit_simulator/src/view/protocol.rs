/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What goes over the socket for the screen, in both directions: a line of text
 * for each. The cockpit compiles this file too, so it depends on nothing.
 */

use std::fmt;
use std::str::FromStr;

/// From who shows the screen.
#[derive(Clone, PartialEq, Debug)]
pub enum Request {
    /// A finger, in the coordinates of the touch panel.
    Down { id: u8, x: u32, y: u32 },
    Move { id: u8, x: u32, y: u32 },
    Up { id: u8 },
    Power(bool),
    /// Start the program of the file as it is now.
    Load,
    /// Whether to `Load` whenever the file changes.
    Follow(bool),
    /// Do not `Load` for a change until `Load` or `Hold(false)`, as the file is
    /// about to be made and loaded.
    Hold(bool),
    /// How the board is held: clockwise, in degrees.
    Turn(f32),
    Lay(Lies),
    Shake,
    /// An SD card, in place of the one that is there: a file or a directory.
    SdInsert { access: Access, path: String },
    SdEject,
    /// Whether headphones are in the jack.
    Headphone(bool),
}

/// What becomes of what the program writes to an SD card.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Access {
    #[default]
    Write,
    ReadOnly,
    /// It is gone once the card is ejected.
    Discard,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Lies {
    #[default]
    Upright,
    FaceUp,
    FaceDown,
}

/// From the simulator. At first and whenever it changes, but for `Loaded` and
/// `Failed`.
#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    /// The program has a display of this size, whose frames are in a flow of
    /// this domain.
    Screen { width: u32, height: u32, flow: String, domain: String },
    /// From 0 to 100. The frames are as they are at 100.
    Brightness(u32),
    /// The program has set up a touch panel, an IMU, a slot for SD cards, or an
    /// audio output.
    Touch(bool),
    Imu(bool),
    SdSlot(bool),
    Audio(bool),
    /// The program plays sound of another format, which is in a flow of this
    /// domain, as it is heard.
    Sound { flow: String, domain: String },
    /// Whether headphones are in the jack.
    Headphone(bool),
    /// What the sound comes out of.
    Heard { speaker: bool, headphone: bool },
    /// The card that was chosen last, and whether it is in the slot.
    SdCard { is_inserted: bool, access: Access, path: String },
    /// Why it is not, or nothing.
    SdProblem(String),
    Power(bool),
    Follow(bool),
    /// Whether the file has another program than the one that was started.
    Newer(bool),
    /// The file changed, and was loaded for it.
    Loaded,
    Failed(String),
}

const LIES: [(Lies, &str); 3] = [(Lies::Upright, "upright"), (Lies::FaceUp, "face-up"), (Lies::FaceDown, "face-down")];
const ACCESSES: [(Access, &str); 3] =
    [(Access::Write, "write"), (Access::ReadOnly, "read-only"), (Access::Discard, "discard")];

fn name<T: PartialEq>(names: &[(T, &'static str)], value: &T) -> &'static str {
    names.iter().find(|(other, _)| other == value).map_or("", |(_, name)| name)
}

fn named<T: Copy>(names: &[(T, &str)], name: &str) -> Option<T> {
    names.iter().find(|(_, other)| *other == name).map(|(value, _)| *value)
}

fn on(is_on: bool) -> &'static str {
    if is_on { "on" } else { "off" }
}

fn is_on(word: &str) -> Option<bool> {
    match word {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// `text` at the first space.
fn split(text: &str) -> (&str, &str) {
    text.split_once(' ').unwrap_or((text, ""))
}

impl fmt::Display for Request {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Down { id, x, y } => write!(f, "down {id} {x} {y}"),
            Self::Move { id, x, y } => write!(f, "move {id} {x} {y}"),
            Self::Up { id } => write!(f, "up {id}"),
            Self::Power(power) => write!(f, "power {}", on(*power)),
            Self::Load => write!(f, "load"),
            Self::Follow(follow) => write!(f, "follow {}", on(*follow)),
            Self::Hold(hold) => write!(f, "hold {}", on(*hold)),
            Self::Turn(degrees) => write!(f, "turn {degrees}"),
            Self::Lay(lies) => write!(f, "lay {}", name(&LIES, lies)),
            Self::Shake => write!(f, "shake"),
            Self::SdInsert { access, path } => write!(f, "sd-insert {} {path}", name(&ACCESSES, access)),
            Self::SdEject => write!(f, "sd-eject"),
            Self::Headphone(is_inserted) => write!(f, "headphone {}", on(*is_inserted)),
        }
    }
}

impl FromStr for Request {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, String> {
        let parse = || {
            let (name, rest) = split(line);
            let finger = || {
                let (id, place) = split(rest);
                let (x, y) = split(place);
                Some((id.parse().ok()?, x.parse().ok()?, y.parse().ok()?))
            };
            Some(match name {
                "down" => finger().map(|(id, x, y)| Self::Down { id, x, y })?,
                "move" => finger().map(|(id, x, y)| Self::Move { id, x, y })?,
                "up" => Self::Up { id: rest.parse().ok()? },
                "power" => Self::Power(is_on(rest)?),
                "load" => Self::Load,
                "follow" => Self::Follow(is_on(rest)?),
                "hold" => Self::Hold(is_on(rest)?),
                "turn" => Self::Turn(rest.parse().ok().filter(|degrees: &f32| degrees.is_finite())?),
                "lay" => Self::Lay(named(&LIES, rest)?),
                "shake" => Self::Shake,
                "sd-insert" => {
                    let (access, path) = rest.split_once(' ')?;
                    Self::SdInsert { access: named(&ACCESSES, access)?, path: path.into() }
                }
                "sd-eject" => Self::SdEject,
                "headphone" => Self::Headphone(is_on(rest)?),
                _ => return None,
            })
        };
        parse().ok_or_else(|| format!("cannot read `{line}`"))
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Screen { width, height, flow, domain } => write!(f, "screen {width} {height} {flow} {domain}"),
            Self::Brightness(brightness) => write!(f, "brightness {brightness}"),
            Self::Touch(is_used) => write!(f, "touch {}", on(*is_used)),
            Self::Imu(is_used) => write!(f, "imu {}", on(*is_used)),
            Self::SdSlot(is_used) => write!(f, "sd-slot {}", on(*is_used)),
            Self::Audio(is_used) => write!(f, "audio {}", on(*is_used)),
            Self::Sound { flow, domain } => write!(f, "sound {flow} {domain}"),
            Self::Headphone(is_inserted) => write!(f, "headphone {}", on(*is_inserted)),
            Self::Heard { speaker, headphone } => write!(f, "heard {} {}", on(*speaker), on(*headphone)),
            Self::SdCard { is_inserted, access, path } => {
                write!(f, "sd-card {} {} {path}", if *is_inserted { "in" } else { "out" }, name(&ACCESSES, access))
            }
            Self::SdProblem(why) => write!(f, "sd-problem {}", why.replace('\n', " ")),
            Self::Power(power) => write!(f, "power {}", on(*power)),
            Self::Follow(follow) => write!(f, "follow {}", on(*follow)),
            Self::Newer(newer) => write!(f, "newer {}", on(*newer)),
            Self::Loaded => write!(f, "loaded"),
            Self::Failed(why) => write!(f, "failed {}", why.replace('\n', " ")),
        }
    }
}

impl FromStr for Event {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, String> {
        let parse = || {
            let (name, rest) = split(line);
            Some(match name {
                "screen" => {
                    let (width, rest) = split(rest);
                    let (height, rest) = split(rest);
                    let (flow, domain) = split(rest);
                    let (width, height) = (width.parse().ok()?, height.parse().ok()?);
                    Self::Screen { width, height, flow: flow.into(), domain: domain.into() }
                }
                "brightness" => Self::Brightness(rest.parse().ok()?),
                "touch" => Self::Touch(is_on(rest)?),
                "imu" => Self::Imu(is_on(rest)?),
                "sd-slot" => Self::SdSlot(is_on(rest)?),
                "audio" => Self::Audio(is_on(rest)?),
                "sound" => {
                    let (flow, domain) = split(rest);
                    Self::Sound { flow: flow.into(), domain: domain.into() }
                }
                "headphone" => Self::Headphone(is_on(rest)?),
                "heard" => {
                    let (speaker, headphone) = split(rest);
                    Self::Heard { speaker: is_on(speaker)?, headphone: is_on(headphone)? }
                }
                "sd-card" => {
                    let (place, rest) = split(rest);
                    let (access, path) = rest.split_once(' ')?;
                    let is_inserted = match place {
                        "in" => true,
                        "out" => false,
                        _ => return None,
                    };
                    Self::SdCard { is_inserted, access: named(&ACCESSES, access)?, path: path.into() }
                }
                "sd-problem" => Self::SdProblem(rest.into()),
                "power" => Self::Power(is_on(rest)?),
                "follow" => Self::Follow(is_on(rest)?),
                "newer" => Self::Newer(is_on(rest)?),
                "loaded" => Self::Loaded,
                "failed" => Self::Failed(rest.into()),
                _ => return None,
            })
        };
        parse().ok_or_else(|| format!("cannot read `{line}`"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_read_as_they_are_written() {
        let mut requests = vec![
            Request::Down { id: 0, x: 1, y: 2 },
            Request::Move { id: 9, x: 719, y: 1279 },
            Request::Up { id: 9 },
            Request::Load,
            Request::Turn(-90.0),
            Request::Shake,
            Request::SdEject,
        ];
        requests.extend(LIES.map(|(lies, _)| Request::Lay(lies)));
        requests.extend(ACCESSES.map(|(access, _)| Request::SdInsert { access, path: "/a dir/ b.img".into() }));
        for on in [true, false] {
            requests.extend([Request::Power(on), Request::Follow(on), Request::Hold(on), Request::Headphone(on)]);
        }
        for request in requests {
            assert_eq!(request.to_string().parse(), Ok(request));
        }
        let mut events = vec![
            Event::Screen { width: 720, height: 1280, flow: "a-b".into(), domain: "/a dir/b".into() },
            Event::Brightness(80),
            Event::Sound { flow: "a-b".into(), domain: "/a dir/b".into() },
            Event::Loaded,
            Event::Failed("no file".into()),
            Event::SdProblem("in use".into()),
            Event::SdProblem(String::new()),
        ];
        for on in [true, false] {
            events.extend([Event::Touch(on), Event::Imu(on), Event::Power(on), Event::Follow(on), Event::Newer(on)]);
            events.extend([
                Event::SdSlot(on),
                Event::Audio(on),
                Event::Headphone(on),
                Event::Heard { speaker: on, headphone: !on },
                Event::SdCard { is_inserted: on, access: Access::ReadOnly, path: "/a dir/b".into() },
            ]);
        }
        for event in events {
            assert_eq!(event.to_string().parse(), Ok(event));
        }
        for line in ["", "down 1", "down 256 1 1", "turn NaN", "power", "lay down", "jump", "sd-insert write", "headphone"] {
            assert!(line.parse::<Request>().is_err(), "{line}");
        }
    }
}
