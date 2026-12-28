/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The report of a panic or a fault, out of its lines and those of the calls that
 * led to it. See docs/console.md for both.
 */

/// The crates whose calls are shown together.
const LIBRARY: [&str; 3] = ["core", "alloc", "std"];
const REGISTERS_IN_LINE: usize = 4;

#[derive(Clone, PartialEq, Debug)]
pub struct Call {
    pub function: String,
    /// The file and the line, from the directory of the crate on.
    pub place: String,
    pub is_inlined: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Calls {
    One(Call),
    /// Of a crate that comes with Rust, one after another.
    Library(String, Vec<Call>),
    /// What there is to say between them.
    Remark(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Report {
    pub title: String,
    /// Empty if there is none.
    pub message: String,
    pub calls: Vec<Calls>,
    /// Lines of them.
    pub registers: Vec<String>,
    /// As it came.
    lines: Vec<String>,
}

fn is_register(name: &str, value: &str) -> bool {
    let is_name = name.starts_with(|c: char| c.is_ascii_uppercase()) && name.len() <= 8;
    is_name && value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// What is before the first register of a line, and the registers.
fn registers(line: &str) -> (&str, Vec<String>) {
    let words: Vec<_> = line.split_whitespace().collect();
    let Some(first) = words.windows(2).position(|pair| is_register(pair[0], pair[1])) else {
        return (line.trim_end(), Vec::new());
    };
    let start = line.find(&format!("{} {}", words[first], words[first + 1])).unwrap_or(0);
    let all = words[first..].chunks(2).map(|pair| pair.join(" ")).collect();
    (line[..start].trim_end_matches([' ', ':']), all)
}

/// `path` from the directory of its crate on.
fn short(path: &str) -> &str {
    let Some(source) = path.find("/src/") else { return path };
    let start = path[..source].rfind('/').map_or(0, |at| at + 1);
    if path.starts_with('/') { &path[start..] } else { path }
}

fn call(line: &str) -> Option<Call> {
    let (is_inlined, rest) = match line.strip_prefix("  inlined in ") {
        Some(rest) => (true, rest),
        None => {
            let (address, rest) = line.split_once(' ')?;
            if !is_register("PC", address) || rest.starts_with("is not in") {
                return None;
            }
            (false, rest)
        }
    };
    let (function, place) = rest.rsplit_once(" at ").unwrap_or((rest, ""));
    Some(Call { function: function.into(), place: short(place).into(), is_inlined })
}

fn grouped(lines: &[String]) -> Vec<Calls> {
    let mut all = Vec::new();
    for line in lines {
        let Some(call) = call(line) else {
            all.push(Calls::Remark(line.trim().into()));
            continue;
        };
        let library = LIBRARY.into_iter().find(|name| call.place.starts_with(&format!("{name}/src/")));
        match (library, all.last_mut()) {
            (Some(name), Some(Calls::Library(last, calls))) if last == name => calls.push(call),
            (Some(name), _) => all.push(Calls::Library(name.into(), vec![call])),
            (None, _) => all.push(Calls::One(call)),
        }
    }
    all
}

impl Report {
    /// Which of the lines before the calls is the first of the report.
    pub fn start(lines: &[String]) -> Option<usize> {
        let is_first = |line: &String| line.starts_with("panicked at ") || line.starts_with("fault in ");
        let is_any = |line: &String| !registers(line).1.is_empty();
        lines.iter().rposition(is_first).or_else(|| lines.iter().position(is_any))
    }

    pub fn new(lines: &[String], calls: &[String]) -> Self {
        let (title, rest) = match lines.split_first() {
            Some((first, rest)) if first.starts_with("panicked at ") => {
                let place = first["panicked at ".len()..].trim_end().trim_end_matches(':');
                // Without the column.
                let place = place.rsplit_once(':').map_or(place, |(place, _)| place);
                (format!("Panicked at {}", short(place)), rest)
            }
            Some((first, rest)) if first.starts_with("fault in ") => {
                (format!("Fault in {}", first["fault in ".len()..].trim_end().replace('`', "")), rest)
            }
            _ => ("Stopped".into(), lines),
        };
        let (mut message, mut all) = (Vec::new(), Vec::new());
        for line in rest {
            let (text, registers) = registers(line);
            if !text.is_empty() {
                message.push(text);
            }
            all.extend(registers);
        }
        let registers = all.chunks(REGISTERS_IN_LINE).map(|line| line.join("  ")).collect();
        let lines = lines.iter().chain(calls).cloned().collect();
        Self { title, message: message.join("\n"), calls: grouped(calls), registers, lines }
    }

    /// All of it, as a terminal would show it.
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(String::from).collect()
    }

    #[test]
    fn a_panic_is_taken_apart() {
        let all = lines(
            "rom\npanicked at /home/dir/app/src/main.rs:14:25:\ncalled `unwrap()`: Full\nor not\n\
             PC 4000676e SP 800059d0\nS0 40015bd0 S1 80005abb S2 800059dc",
        );
        let calls = lines(
            "400133a0 core::panicking::panic_fmt at core/src/panicking.rs:80\n\
             40005836 <Result<u32, E>>::unwrap at core/src/result.rs:1232\n  \
             inlined in app::inner at src/main.rs:14\n\
             40005856 devkit::run at /home/dir/crates/devkit/src/executor/mod.rs:17\n  and 2 more times\n\
             00000010 is not in the program",
        );
        let start = Report::start(&all).unwrap();
        assert_eq!(start, 1);
        let report = Report::new(&all[start..], &calls);
        assert_eq!(report.title, "Panicked at app/src/main.rs:14");
        assert_eq!(report.message, "called `unwrap()`: Full\nor not");
        assert_eq!(report.registers, ["PC 4000676e  SP 800059d0  S0 40015bd0  S1 80005abb", "S2 800059dc"]);
        let call = |function: &str, place: &str, is_inlined| Call {
            function: function.into(),
            place: place.into(),
            is_inlined,
        };
        let core = vec![
            call("core::panicking::panic_fmt", "core/src/panicking.rs:80", false),
            call("<Result<u32, E>>::unwrap", "core/src/result.rs:1232", false),
        ];
        let expected = [
            Calls::Library("core".into(), core),
            Calls::One(call("app::inner", "src/main.rs:14", true)),
            Calls::One(call("devkit::run", "devkit/src/executor/mod.rs:17", false)),
            Calls::Remark("and 2 more times".into()),
            Calls::Remark("00000010 is not in the program".into()),
        ];
        assert_eq!(report.calls, expected);
        assert!(report.text().starts_with("panicked at") && report.text().ends_with("in the program"));
    }

    #[test]
    fn a_fault_has_its_cause_as_the_message() {
        let all = lines("fault in thread `main`\nexception 4: PC 4000562e RA 4000529a\n");
        let report = Report::new(&all, &["the calls are unknown".into()]);
        assert_eq!((&report.title[..], &report.message[..]), ("Fault in thread main", "exception 4"));
        assert_eq!(report.registers, ["PC 4000562e  RA 4000529a"]);
        assert_eq!(report.calls, [Calls::Remark("the calls are unknown".into())]);
        assert_eq!(Report::start(&lines("text")), None);
    }
}
