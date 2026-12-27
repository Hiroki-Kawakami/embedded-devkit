/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where in the sources the addresses in the report of a fault are.
 */

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A register of a report that has the address of code.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Register {
    pub name: String,
    pub value: u32,
}

impl Register {
    /// Those in a line of a report, as `PC 40012a3c`.
    pub fn find(line: &str) -> Vec<Self> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let register = |pair: &[&str]| {
            let is_code = matches!(pair[0], "PC" | "RA" | "LR") && pair[1].len() == 8;
            let value = u32::from_str_radix(pair[1], 16).ok().filter(|_| is_code)?;
            Some(Self { name: pair[0].into(), value })
        };
        words.windows(2).filter_map(register).collect()
    }

    /// An address within the instruction that it is about.
    fn address(&self) -> u32 {
        // The lowest bit of an address only tells that it is of Thumb code.
        let address = self.value & !1;
        // Others than PC have that after the call, which may be of another line.
        if self.name == "PC" { address } else { address.wrapping_sub(1) }
    }
}

/// Before the paths of the sources of the standard library.
const LIBRARY: &str = "/lib/rustlib/src/rust/library/";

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

    /// The function that has the register's address, after those that are
    /// inlined there, from the innermost on. Empty if it is not in the code.
    pub fn frames(&self, elf: &Path, register: &Register) -> Result<Vec<Frame>, String> {
        let error = |e: &dyn fmt::Display| format!("{}: {e}", self.tool.display());
        let output = Command::new(&self.tool)
            .arg("--obj")
            .arg(elf)
            .args(["--inlines", "--demangle"])
            .arg(format!("{:#x}", register.address()))
            .output()
            .map_err(|e| error(&e))?;
        if !output.status.success() {
            return Err(error(&output.status));
        }
        let here = std::env::current_dir().map(|dir| format!("{}/", dir.display())).unwrap_or_default();
        Ok(parse(&String::from_utf8_lossy(&output.stdout), &here))
    }
}

/// Lines of functions, each with one of its file, line and column after it.
/// Paths are from the directory `here` on, if they are in it.
fn parse(output: &str, here: &str) -> Vec<Frame> {
    let lines: Vec<&str> = output.lines().take_while(|line| !line.is_empty()).collect();
    let frame = |pair: &[&str]| {
        let place = pair[1].rsplit_once(':').map_or(pair[1], |(place, _)| place);
        let short = place.split_once(LIBRARY).map(|(_, rest)| rest).or_else(|| place.strip_prefix(here));
        let is_known = !place.starts_with("??");
        Frame { function: pair[0].into(), place: is_known.then(|| short.unwrap_or(place).into()) }
    };
    lines.chunks_exact(2).filter(|pair| pair[0] != "??").map(frame).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_with_code_are_found() {
        let line = "exception 5: PC 40012a3c RA 40011f08 SP 4ff3a1c0 MTVAL 00000000";
        let register = |name: &str, value| Register { name: name.into(), value };
        assert_eq!(Register::find(line), [register("PC", 0x4001_2a3c), register("RA", 0x4001_1f08)]);
        assert_eq!(Register::find("LR 10000101\r"), [register("LR", 0x1000_0101)]);
        for line in ["PC", "PC 12", "PC is there", "R0 10000101", ""] {
            assert_eq!(Register::find(line), []);
        }
        let addresses = Register::find("PC 10000100 LR 10000101").iter().map(Register::address).collect::<Vec<_>>();
        assert_eq!(addresses, [0x1000_0100, 0x1000_00ff]);
    }

    #[test]
    fn inlined_functions_come_first() {
        let shown = |output| parse(output, "/p/").iter().map(Frame::to_string).collect::<Vec<_>>();
        let output = "a::inner\n/p/a.rs:3:9\na::outer\n/q/a.rs:20:5\n\n";
        assert_eq!(shown(output), ["a::inner at a.rs:3", "a::outer at /q/a.rs:20"]);
        assert_eq!(shown("read\n/t/lib/rustlib/src/rust/library/core/src/ptr.rs:1:2\n"), ["read at core/src/ptr.rs:1"]);
        assert_eq!(shown("start\n??:0:0\n\n"), ["start"]);
        assert!(shown("??\n??:0:0\n\n").is_empty());
    }
}
