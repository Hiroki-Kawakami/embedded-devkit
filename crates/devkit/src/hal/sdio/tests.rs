/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::collections::HashMap;
use std::sync::{Arc as StdArc, Mutex as StdMutex};
use std::vec::Vec;

use super::*;
use crate::executor::block_on;
use crate::hal::sdmmc::{self, Layout};
use crate::heap::Caps;

/// An SDIO card of one function, with high speed, that takes four data lines.
struct FakeHost {
    log: StdArc<StdMutex<Vec<(Config, Command, Option<(usize, usize, Direction)>)>>>,
    registers: HashMap<(u8, u32), u8>,
    op_conds: usize,
    /// The flags of the next R5.
    flags: u32,
}

#[derive(Clone)]
struct NoInterrupt;

impl sdmmc::CardInterrupt for NoInterrupt {
    async fn wait(&self) -> Result<()> {
        Ok(())
    }
}

impl FakeHost {
    fn new() -> (Self, StdArc<StdMutex<Vec<(Config, Command, Option<(usize, usize, Direction)>)>>>) {
        let log = StdArc::new(StdMutex::new(Vec::new()));
        let mut registers = HashMap::new();
        registers.insert((0, CCCR_HIGH_SPEED), HIGH_SPEED_SUPPORT);
        (Self { log: log.clone(), registers, op_conds: 0, flags: 0 }, log)
    }
}

impl Host for FakeHost {
    type CardInterrupt = NoInterrupt;

    fn layout(&self) -> Layout {
        Layout { align: 4, caps: Caps::empty() }
    }

    async fn command(&mut self, config: &Config, command: &Command) -> Result<[u32; 4]> {
        self.log.lock().unwrap().push((*config, *command, None));
        let argument = command.argument;
        let response = match command.index {
            IO_SEND_OP_COND if argument == 0 => 0x1000_0000 | OCR_VOLTAGES,
            IO_SEND_OP_COND => {
                self.op_conds += 1;
                if self.op_conds > 1 { OCR_READY | argument } else { argument }
            }
            SEND_RELATIVE_ADDR => 0x1234_0000,
            IO_RW_DIRECT => {
                let function = ((argument >> 28) & 7) as u8;
                let register = (argument >> 9) & ADDRESS_MASK;
                if argument & ARG_WRITE != 0 {
                    let mut value = argument as u8;
                    if (function, register) == (0, CCCR_HIGH_SPEED) {
                        value |= HIGH_SPEED_SUPPORT;
                    }
                    self.registers.insert((function, register), value);
                    if (function, register) == (0, CCCR_FN_ENABLE) {
                        self.registers.insert((0, CCCR_FN_READY), value);
                    }
                }
                u32::from(*self.registers.get(&(function, register)).unwrap_or(&0)) | core::mem::take(&mut self.flags)
            }
            _ => 0,
        };
        Ok([response, 0, 0, 0])
    }

    async fn transfer(&mut self, config: &Config, command: &Command, mut data: Data) -> (Result<[u32; 4]>, Buffer) {
        self.log.lock().unwrap().push((*config, *command, Some((data.len, data.block_size, data.direction))));
        if data.direction == Direction::Read {
            for (i, byte) in data.buffer.bytes_mut()[..data.len].iter_mut().enumerate() {
                *byte = i as u8;
            }
        }
        (Ok([core::mem::take(&mut self.flags), 0, 0, 0]), data.buffer)
    }

    fn card_interrupt(&mut self, _slot: u8) -> Result<NoInterrupt> {
        Ok(NoInterrupt)
    }
}

const CONFIG: Config = Config { slot: 1, width: Width::Four, frequency_hz: 40_000_000 };

fn card() -> (Card<FakeHost>, StdArc<StdMutex<Vec<(Config, Command, Option<(usize, usize, Direction)>)>>>) {
    let (host, log) = FakeHost::new();
    let card = block_on(Card::init(SharedHost::new(host), CONFIG)).unwrap();
    (card, log)
}

#[test]
fn a_card_comes_up_slowly_then_at_its_width_and_speed() {
    let (card, log) = card();
    let log = log.lock().unwrap();
    assert!(log.iter().take_while(|(_, command, _)| command.index != SELECT_CARD).all(|(config, _, _)| {
        *config == Config { slot: 1, width: Width::One, frequency_hz: PROBE_HZ }
    }));
    let select = log.iter().find(|(_, command, _)| command.index == SELECT_CARD).unwrap();
    assert_eq!(select.1.argument, 0x1234_0000);
    assert!(log.iter().any(|(_, command, _)| command.index == GO_IDLE_STATE));
    assert_eq!(*card.config(), CONFIG);
    assert_eq!(card.functions(), 1);
}

#[test]
fn transfers_go_in_blocks_or_bytes() {
    let (mut card, log) = card();
    block_on(async {
        card.set_block_size(1, 512).await.unwrap();
        card.enable_function(1).await.unwrap();
        let buffer = card.host().layout().allocate(1024, Caps::empty()).unwrap();
        let (result, buffer) = card.read(1, 0x1f000, true, buffer, 1024).await;
        result.unwrap();
        assert_eq!(buffer.bytes()[3], 3);
        let (result, buffer) = card.write(1, 0x44, false, buffer, 32).await;
        result.unwrap();
        let (result, _) = card.read(1, 0, true, buffer, 600).await;
        assert_eq!(result, Err(Error::InvalidArgument));
    });
    let log = log.lock().unwrap();
    let transfers: Vec<_> = log.iter().filter_map(|(_, command, data)| data.map(|data| (command.argument, data))).collect();
    assert_eq!(transfers.len(), 2);
    let (argument, data) = transfers[0];
    assert_eq!(argument, 1 << 28 | ARG_BLOCK_MODE | ARG_INCREMENT | 0x1f000 << 9 | 2);
    assert_eq!(data, (1024, 512, Direction::Read));
    let (argument, data) = transfers[1];
    assert_eq!(argument, ARG_WRITE | 1 << 28 | 0x44 << 9 | 32);
    assert_eq!(data, (32, 32, Direction::Write));
}

#[test]
fn flags_of_an_r5_are_errors() {
    let (host, _) = FakeHost::new();
    let host = SharedHost::new(host);
    let card = block_on(Card::init(host.clone(), CONFIG)).unwrap();
    block_on(async {
        host.lock().await.flags = 1 << 8;
        assert_eq!(card.read_byte(1, 0).await, Err(Error::InvalidArgument));
        host.lock().await.flags = 1 << 15;
        assert_eq!(card.read_byte(1, 0).await, Err(Error::Bus));
        assert_eq!(card.enable_function(2).await, Err(Error::InvalidArgument));
    });
}
