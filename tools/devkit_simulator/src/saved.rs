/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What devices keep for the next start of the simulator: a file with a line for
 * each, of its name and what it has to say.
 */

use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::Mutex;

/// Keeps nothing without a file.
#[derive(Default)]
pub struct Saved(Option<Mutex<PathBuf>>);

fn read(file: &PathBuf) -> io::Result<String> {
    match fs::read_to_string(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
        result => result,
    }
}

fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.strip_prefix(name)?.strip_prefix(' ')
}

impl Saved {
    pub fn new(file: Option<PathBuf>) -> Self {
        Self(file.map(Mutex::new))
    }

    pub fn get(&self, name: &str) -> Option<String> {
        let file = self.0.as_ref()?.lock().unwrap();
        let text = read(&file).inspect_err(|e| eprintln!("simulator: cannot read {}: {e}", file.display())).ok()?;
        text.lines().find_map(|line| value(line, name)).map(String::from)
    }

    /// `new` is a single line.
    pub fn set(&self, name: &str, new: &str) {
        let Some(file) = &self.0 else { return };
        let file = file.lock().unwrap();
        // Read again, as another simulator may have changed the other lines.
        let result = read(&file).and_then(|text| {
            let others = text.lines().filter(|line| value(line, name).is_none());
            let text: String = others.chain([&*format!("{name} {new}")]).flat_map(|line| [line, "\n"]).collect();
            let mut part = file.clone().into_os_string();
            part.push(format!(".{}", std::process::id()));
            fs::write(&part, text)?;
            fs::rename(&part, &*file)
        });
        if let Err(e) = result {
            eprintln!("simulator: cannot save to {}: {e}", file.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_has_a_line_of_its_own() {
        let file = std::env::temp_dir().join(format!("devkit-saved-{}", std::process::id()));
        let saved = || Saved::new(Some(file.clone()));
        assert_eq!(saved().get("one"), None);
        saved().set("one", "1 a  b");
        saved().set("one_more", "2");
        saved().set("one", "3");
        assert_eq!(["one", "one_more", "on"].map(|name| saved().get(name)), [Some("3".into()), Some("2".into()), None]);
        assert_eq!(fs::read_to_string(&file).unwrap(), "one_more 2\none 3\n");
        fs::remove_file(&file).unwrap();
        Saved::default().set("one", "1");
        assert_eq!(Saved::default().get("one"), None);
    }
}
