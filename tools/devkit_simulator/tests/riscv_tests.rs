/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Runs the ELFs of riscv-tests in $DEVKIT_RISCV_TESTS, which nix/riscv-tests.nix
 * builds. Does nothing without it.
 */

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use devkit_simulator::devices::Exit;
use devkit_simulator::elf::Elf;
use devkit_simulator::machine::{Config, Machine};

const RAM: u32 = 0x8000_0000;
const TIMEOUT: Duration = Duration::from_secs(10);

/// What the test writes to `tohost`: 1 if it passed.
fn result(path: &Path) -> Result<(), String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let elf = Elf::parse(&data)?;
    let config = Config {
        isa: "rv32imafc".parse()?,
        cores: 1,
        ram: vec![(RAM, 0x10_0000)],
        flash: None,
        output: Arc::new(Mutex::new(std::io::sink())),
    };
    let machine = Machine::new(&config)?;
    machine.load(&elf)?;
    let tohost = elf.symbol("tohost").ok_or("no symbol `tohost`")?;
    let exit = std::thread::scope(|scope| {
        scope.spawn(|| {
            let end = Instant::now() + TIMEOUT;
            let mut value = [0; 4];
            while value == [0; 4] && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(1));
                machine.memory().read(tohost, &mut value).unwrap();
            }
            machine.panel().control.end(match u32::from_le_bytes(value) {
                0 => Exit::Timeout,
                value => Exit::Status(value),
            });
        });
        machine.run(elf.entry, None)
    });
    match exit {
        Exit::Status(1) => Ok(()),
        Exit::Status(value) => Err(format!("test case {} failed", value >> 1)),
        exit => Err(format!("{exit:?}")),
    }
}

#[test]
fn riscv_tests_pass() {
    let Some(dir) = std::env::var_os("DEVKIT_RISCV_TESTS") else {
        eprintln!("DEVKIT_RISCV_TESTS is not set; nothing was tested");
        return;
    };
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()).collect();
    paths.sort();
    assert!(!paths.is_empty(), "there are no tests");
    let failures: Vec<String> = paths
        .iter()
        .filter_map(|path| Some(format!("{}: {}", path.file_name()?.display(), result(path).err()?)))
        .collect();
    assert!(failures.is_empty(), "{} of {} failed:\n{}", failures.len(), paths.len(), failures.join("\n"));
}
