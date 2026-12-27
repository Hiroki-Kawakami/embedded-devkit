/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where in the sources addresses are.
 */

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Before the paths of the sources of the standard library.
const LIBRARY: &str = "/lib/rustlib/src/rust/library/";
/// The same if it came built, and then the commit and `library/`.
const BUILT_LIBRARY: &str = "/rustc/";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Frame {
    pub function: String,
    /// The file and the line, if they are known.
    pub place: Option<String>,
}

impl fmt::Display for Frame {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.function)?;
        match &self.place {
            Some(place) => write!(f, " at {place}"),
            None => Ok(()),
        }
    }
}

/// Runs `llvm-symbolizer`.
pub struct Symbolizer {
    tool: PathBuf,
}

impl Symbolizer {
    pub fn new(tool: PathBuf) -> Self {
        Self { tool }
    }

    /// For each address the function that has it, after those that are inlined
    /// there, from the innermost on. Empty if it is not in the code.
    pub fn frames(&self, elf: &Path, addresses: &[u32]) -> Result<Vec<Vec<Frame>>, String> {
        let error = |e: &dyn fmt::Display| format!("{}: {e}", self.tool.display());
        let output = Command::new(&self.tool)
            .arg("--obj")
            .arg(elf)
            .args(["--inlines", "--demangle"])
            .args(addresses.iter().map(|address| format!("{address:#x}")))
            .output()
            .map_err(|e| error(&e))?;
        if !output.status.success() {
            return Err(error(&output.status));
        }
        let here = std::env::current_dir().map(|dir| format!("{}/", dir.display())).unwrap_or_default();
        let output = String::from_utf8_lossy(&output.stdout);
        let mut frames: Vec<_> = output.split("\n\n").map(|part| parse(part, &here)).collect();
        frames.resize(addresses.len(), Vec::new());
        Ok(frames)
    }
}

/// Lines of functions, each with one of its file, line and column after it.
/// Paths are from the directory `here` on, if they are in it.
fn parse(output: &str, here: &str) -> Vec<Frame> {
    let lines: Vec<&str> = output.lines().collect();
    let frame = |pair: &[&str]| {
        let place = pair[1].rsplit_once(':').map_or(pair[1], |(place, _)| place);
        let built = || place.strip_prefix(BUILT_LIBRARY)?.split_once("/library/");
        let library = place.split_once(LIBRARY).or_else(built).map(|(_, rest)| rest);
        let short = library.or_else(|| place.strip_prefix(here));
        let is_known = !place.starts_with("??");
        Frame { function: pair[0].into(), place: is_known.then(|| short.unwrap_or(place).into()) }
    };
    lines.chunks_exact(2).filter(|pair| pair[0] != "??").map(frame).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inlined_functions_come_first() {
        let shown = |output| parse(output, "/p/").iter().map(Frame::to_string).collect::<Vec<_>>();
        let output = "a::inner\n/p/a.rs:3:9\na::outer\n/q/a.rs:20:5\n";
        assert_eq!(shown(output), ["a::inner at a.rs:3", "a::outer at /q/a.rs:20"]);
        assert_eq!(shown("read\n/t/lib/rustlib/src/rust/library/core/src/ptr.rs:1:2\n"), ["read at core/src/ptr.rs:1"]);
        assert_eq!(shown("fmt\n/rustc/0a1b/library/core/src/fmt.rs:1:2\n"), ["fmt at core/src/fmt.rs:1"]);
        assert_eq!(shown("start\n??:0:0\n"), ["start"]);
        assert!(shown("??\n??:0:0\n").is_empty());
    }
}
