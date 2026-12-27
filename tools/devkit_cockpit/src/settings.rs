/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the user set, kept for the next window: a line for each, with its name
 * and value.
 */

use std::path::PathBuf;
use std::{env, fs};

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// How wide the region at the right is, in points.
    pub controls: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { controls: 240.0 }
    }
}

fn path() -> Option<PathBuf> {
    let set = env::var_os("XDG_CONFIG_HOME").filter(|dir| !dir.is_empty()).map(PathBuf::from);
    let dir = set.or_else(|| Some(env::home_dir()?.join(".config")))?;
    Some(dir.join("embedded-devkit").join("cockpit"))
}

impl Settings {
    /// The default for what was not saved.
    pub fn load() -> Self {
        Self::parse(&path().and_then(|path| fs::read_to_string(path).ok()).unwrap_or_default())
    }

    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once(' ')) {
            if let ("controls", Ok(width)) = (name, value.parse::<f32>())
                && width.is_finite()
            {
                settings.controls = width;
            }
        }
        settings
    }

    fn text(&self) -> String {
        format!("controls {}\n", self.controls)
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
        let settings = Settings { controls: 312.5 };
        assert_eq!(Settings::parse(&settings.text()), settings);
        assert_eq!(Settings::parse("controls wide\ncontrols NaN\nother 1\n"), Settings::default());
    }
}
