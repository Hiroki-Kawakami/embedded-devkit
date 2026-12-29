/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the user set, kept for the next window: a line for each, with its name
 * and value.
 */

use std::path::PathBuf;
use std::{env, fs};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Reset,
    Download,
    Run,
}

impl Action {
    pub const ALL: [Self; 3] = [Self::Reset, Self::Download, Self::Run];

    pub fn name(self) -> &'static str {
        match self {
            Self::Reset => "Reset",
            Self::Download => "Download",
            Self::Run => "Run",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// Of the window, in points.
    pub width: f32,
    pub height: f32,
    /// How wide the region of the device is.
    pub device: f32,
    /// How high what is below the screen is.
    pub controls: f32,
    /// How high the log is below a tool, and whether it is there.
    pub log: f32,
    pub has_log_below: bool,
    /// What the first button does.
    pub action: Action,
    /// Whether the case is around the screen.
    pub shows_case: bool,
    /// Whether a ring is where the screen is touched.
    pub shows_touches: bool,
    /// Of the simulator's sound, from 0 to 100.
    pub volume: f32,
    pub is_muted: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: 1240.0,
            height: 800.0,
            device: 380.0,
            controls: 200.0,
            log: 230.0,
            has_log_below: true,
            action: Action::Run,
            shows_case: true,
            shows_touches: false,
            volume: 100.0,
            is_muted: false,
        }
    }
}

fn path() -> Option<PathBuf> {
    let set = env::var_os("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty()).map(PathBuf::from);
    let dir = set.or_else(|| Some(env::home_dir()?.join(".config")))?;
    Some(dir.join("embedded-devkit").join("cockpit"))
}

fn length(value: &str) -> Option<f32> {
    value.parse().ok().filter(|value: &f32| value.is_finite() && *value > 0.0)
}

impl Settings {
    /// The default for what was not saved.
    pub fn load() -> Self {
        Self::parse(&path().and_then(|path| fs::read_to_string(path).ok()).unwrap_or_default())
    }

    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once(' ')) {
            match name {
                "width" => settings.width = length(value).unwrap_or(settings.width),
                "height" => settings.height = length(value).unwrap_or(settings.height),
                "device" => settings.device = length(value).unwrap_or(settings.device),
                "controls" => settings.controls = length(value).unwrap_or(settings.controls),
                "log" => settings.log = length(value).unwrap_or(settings.log),
                "log-below" => settings.has_log_below = value == "true",
                "action" => {
                    let action = Action::ALL.into_iter().find(|action| action.name() == value);
                    settings.action = action.unwrap_or(settings.action);
                }
                "case" => settings.shows_case = value == "true",
                "touches" => settings.shows_touches = value == "true",
                "volume" => {
                    let volume = value.parse().ok().filter(|volume| (0.0..=100.0).contains(volume));
                    settings.volume = volume.unwrap_or(settings.volume);
                }
                "muted" => settings.is_muted = value == "true",
                _ => {}
            }
        }
        settings
    }

    fn text(&self) -> String {
        let Self { width, height, device, controls, log, has_log_below, action, .. } = self;
        let Self { shows_case, shows_touches, volume, is_muted, .. } = self;
        let sizes = format!("width {width}\nheight {height}\ndevice {device}\ncontrols {controls}\nlog {log}\n");
        let action = action.name();
        let rest = format!("log-below {has_log_below}\naction {action}\ncase {shows_case}\ntouches {shows_touches}\n");
        sizes + &rest + &format!("volume {volume}\nmuted {is_muted}\n")
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        let written = path.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&path, self.text()));
        if let Err(error) = written {
            eprintln!("cockpit: {}: {error}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_saved_is_read() {
        let settings = Settings {
            width: 900.0,
            height: 600.5,
            device: 312.5,
            controls: 150.5,
            log: 99.0,
            has_log_below: false,
            action: Action::Reset,
            shows_case: false,
            shows_touches: true,
            volume: 0.0,
            is_muted: true,
        };
        assert_eq!(Settings::parse(&settings.text()), settings);
        let wrong = "device wide\nlog NaN\naction Jump\nvolume 101\nother 1\n";
        assert_eq!(Settings::parse(wrong), Settings::default());
    }
}
