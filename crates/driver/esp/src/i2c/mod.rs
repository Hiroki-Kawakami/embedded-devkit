/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The I2C controller, as a master, in batches of what fits into its commands
 * and FIFOs. See the README.
 */

#[rustfmt::skip]
pub mod regs;

use devkit_core::hal::i2c::{Address, Operation};
use devkit_core::hal::{Error, Result};
use devkit_core::sync::Signal;

const COMMANDS: usize = 8;
const FIFO_LEN: usize = 32;
/// Enough for a target that holds SDA low in the middle of a byte to let go.
const RECOVERY_PULSES: u32 = 9;
const FILTER: u32 = 7;

const RSTART: u32 = 6;
const WRITE: u32 = 1;
const READ: u32 = 3;
const STOP: u32 = 2;
const END: u32 = 4;

const ACK_CHECK: u32 = 1 << 8;
const NACK: u32 = 1 << 10;

/// The interrupts that end a batch.
const NACK_INT: u32 = 1 << 10;
const TIMEOUT_INT: u32 = 1 << 8;
const ARBITRATION_LOST_INT: u32 = 1 << 5;
const END_DETECT_INT: u32 = 1 << 3;
const TRANS_COMPLETE_INT: u32 = 1 << 7;
const EVENTS: u32 = NACK_INT | TIMEOUT_INT | ARBITRATION_LOST_INT | END_DETECT_INT | TRANS_COMPLETE_INT;

/// How the bus is clocked, from the controller's source clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Timing {
    /// What the SoC divides the source clock by, for the controller.
    pub clock_divider: u32,
    low: u32,
    high: u32,
    wait_high: u32,
    hold: u32,
    sample: u32,
    setup: u32,
    timeout: u32,
}

impl Timing {
    /// For `frequency_hz` from `source_hz`, as ESP-IDF does it. `None` if the
    /// registers cannot hold that.
    pub fn new(source_hz: u32, frequency_hz: u32) -> Option<Self> {
        if frequency_hz == 0 {
            return None;
        }
        let clock_divider = source_hz / frequency_hz.checked_mul(1024)? + 1;
        let half = source_hz / clock_divider / frequency_hz / 2;
        let wait_high = if frequency_hz >= 80_000 { (half / 2).checked_sub(2)? } else { half / 4 };
        let timing = Self {
            clock_divider,
            low: half,
            high: half - wait_high,
            wait_high,
            hold: half / 4,
            sample: half / 2,
            setup: half,
            timeout: u32::BITS - (5 * half).leading_zeros() + 2,
        };
        let fits = (8..=0x1ff).contains(&half) && timing.wait_high <= 0x7f && timing.hold >= 1;
        (fits && timing.wait_high < timing.sample && timing.sample < timing.high).then_some(timing)
    }
}

/// A controller, and what its interrupt wakes. The SoC gives its interrupt to
/// `handler`, with a pointer to this.
pub struct Controller {
    regs: regs::I2c,
    wake: Signal<()>,
}

/// Turns the interrupts off, for the waiting transaction to look.
pub unsafe fn handler(controller: *mut ()) {
    let controller = unsafe { &*controller.cast::<Controller>() };
    controller.regs.int_ena().write(|_| {});
    controller.wake.signal(());
}

impl Controller {
    /// # Safety
    /// `address` must be that of an I2C controller.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::I2c::new(address) }, wake: Signal::new() }
    }

    /// A master with open-drain outputs, which the SoC has clocked.
    pub fn init(&self) {
        let regs = self.regs;
        regs.int_ena().write(|_| {});
        regs.ctr().write(|w| {
            w.set_ms_mode(true);
            w.set_clk_en(true);
            w.set_sda_force_out(false);
            w.set_scl_force_out(false);
        });
        regs.filter_cfg().write(|w| {
            w.set_scl_filter_thres(FILTER);
            w.set_sda_filter_thres(FILTER);
            w.set_scl_filter_en(true);
            w.set_sda_filter_en(true);
        });
        regs.fifo_conf().write(|w| {
            w.set_nonfifo_en(false);
            w.set_fifo_addr_cfg_en(false);
        });
        self.update();
        self.reset();
    }

    pub fn set_timing(&self, timing: &Timing) {
        let regs = self.regs;
        regs.scl_low_period().write(|w| w.set_scl_low_period(timing.low - 1));
        regs.scl_high_period().write(|w| {
            w.set_scl_high_period(timing.high);
            w.set_scl_wait_high_period(timing.wait_high);
        });
        regs.sda_hold().write(|w| w.set_sda_hold_time(timing.hold - 1));
        regs.sda_sample().write(|w| w.set_sda_sample_time(timing.sample - 1));
        regs.scl_rstart_setup().write(|w| w.set_scl_rstart_setup_time(timing.setup - 1));
        regs.scl_stop_setup().write(|w| w.set_scl_stop_setup_time(timing.setup - 1));
        regs.scl_start_hold().write(|w| w.set_scl_start_hold_time(timing.setup - 1));
        regs.scl_stop_hold().write(|w| w.set_scl_stop_hold_time(timing.setup - 1));
        regs.to().write(|w| {
            w.set_time_out_value(timing.timeout);
            w.set_time_out_en(true);
        });
        self.update();
    }

    /// Makes the configuration take effect in the controller's clock domain.
    fn update(&self) {
        self.regs.ctr().modify(|w| w.set_conf_upgate(true));
    }

    /// Stops whatever it does, and empties the FIFOs.
    pub fn reset(&self) {
        let regs = self.regs;
        regs.int_ena().write(|_| {});
        regs.ctr().modify(|w| w.set_fsm_rst(true));
        regs.fifo_conf().modify(|w| {
            w.set_tx_fifo_rst(true);
            w.set_rx_fifo_rst(true);
        });
        regs.fifo_conf().modify(|w| {
            w.set_tx_fifo_rst(false);
            w.set_rx_fifo_rst(false);
        });
        regs.int_clr().write(|w| w.0 = u32::MAX);
    }

    /// Clocks SCL until a target that holds SDA low lets go.
    pub fn recover(&self) {
        let regs = self.regs;
        regs.scl_sp_conf().modify(|w| {
            w.set_scl_rst_slv_num(RECOVERY_PULSES);
            w.set_scl_rst_slv_en(true);
        });
        self.update();
        while regs.scl_sp_conf().read().scl_rst_slv_en() {}
        self.reset();
    }

    /// One transaction. The operations must not be empty. If the future is
    /// dropped, call `reset` before the next one.
    pub async fn transaction(&self, address: Address, operations: &mut [Operation<'_>]) -> Result<()> {
        if operations.is_empty() || operations.iter().any(|op| length(op) == 0) {
            return Err(Error::Unsupported);
        }
        self.reset();
        let mut cursor = Cursor::new(address);
        loop {
            let batch = cursor.load(self.regs, operations);
            self.regs.int_clr().write(|w| w.0 = u32::MAX);
            self.update();
            self.regs.int_ena().write(|w| w.0 = EVENTS);
            self.regs.ctr().modify(|w| w.set_trans_start(true));
            let events = loop {
                let raw = self.regs.int_raw().read().0 & EVENTS;
                if raw != 0 {
                    break raw;
                }
                self.wake.wait_async().await;
                self.regs.int_ena().write(|w| w.0 = EVENTS);
            };
            self.regs.int_ena().write(|_| {});
            if let Err(error) = self.check(events, &batch) {
                self.reset();
                return Err(error);
            }
            batch.unload(self.regs, operations);
            if batch.last {
                return Ok(());
            }
        }
    }

    fn check(&self, events: u32, batch: &Batch) -> Result<()> {
        if events & ARBITRATION_LOST_INT != 0 {
            Err(Error::ArbitrationLost)
        } else if events & NACK_INT != 0 {
            // The byte that was not acknowledged has left the FIFO.
            let sent = batch.tx - self.regs.sr().read().txfifo_cnt() as usize;
            let address = batch.addresses[..batch.address_count].iter().any(|&(start, end)| start < sent && sent <= end);
            Err(if address { Error::AddressNack } else { Error::DataNack })
        } else if events & TIMEOUT_INT != 0 {
            Err(Error::Timeout)
        } else {
            Ok(())
        }
    }
}

fn length(operation: &Operation<'_>) -> usize {
    match operation {
        Operation::Write(data) => data.len(),
        Operation::Read(data) => data.len(),
    }
}

fn is_read(operation: &Operation<'_>) -> bool {
    matches!(operation, Operation::Read(_))
}

/// Where the next batch starts.
struct Cursor {
    address: Address,
    op: usize,
    byte: usize,
    /// Whether the address was sent for the group of operations that `op` is
    /// in.
    addressed: bool,
}

/// What one batch reads, as (operation, offset, length), and whether it ends
/// the transaction.
struct Batch {
    reads: [(usize, usize, usize); COMMANDS],
    read_count: usize,
    /// How many bytes it sends, and which of them address the target, as
    /// counts of bytes before and after them.
    tx: usize,
    addresses: [(usize, usize); COMMANDS / 2],
    address_count: usize,
    last: bool,
}

impl Cursor {
    fn new(address: Address) -> Self {
        Self { address, op: 0, byte: 0, addressed: false }
    }

    /// The bytes that address the target, and those to send after a repeated
    /// START for a read with 10 bits.
    fn address_bytes(&self, read: bool) -> ([u8; 2], usize, Option<u8>) {
        let value = self.address.value();
        if self.address.is_ten_bit() {
            let high = 0xf0 | (value >> 7) as u8 & 0x06;
            ([high, value as u8], 2, read.then_some(high | 1))
        } else {
            ([(value as u8) << 1 | read as u8, 0], 1, None)
        }
    }

    /// Writes the commands and the bytes to send of the next batch.
    fn load(&mut self, regs: regs::I2c, operations: &mut [Operation<'_>]) -> Batch {
        let mut batch = Batch {
            reads: [(0, 0, 0); COMMANDS],
            read_count: 0,
            tx: 0,
            addresses: [(0, 0); COMMANDS / 2],
            address_count: 0,
            last: false,
        };
        let mut commands = 0;
        let mut tx = 0;
        let mut rx = 0;
        let command = |commands: &mut usize, value: u32| {
            regs.comd(*commands).write(|w| w.set_command(value));
            *commands += 1;
        };
        let push = |byte: u8| regs.data().write(|w| w.set_fifo_rdata(byte.into()));

        // Each step needs a command for itself, and leaves one for END or STOP.
        while self.op < operations.len() {
            let read = is_read(&operations[self.op]);
            if !self.addressed {
                let (bytes, len, read_again) = self.address_bytes(read);
                let needed = if read_again.is_some() { 4 } else { 2 };
                if commands + needed + 1 > COMMANDS || tx + len + 1 > FIFO_LEN {
                    break;
                }
                let start = tx;
                command(&mut commands, RSTART << 11);
                bytes[..len].iter().for_each(|&b| push(b));
                command(&mut commands, WRITE << 11 | ACK_CHECK | len as u32);
                tx += len;
                if let Some(byte) = read_again {
                    command(&mut commands, RSTART << 11);
                    push(byte);
                    command(&mut commands, WRITE << 11 | ACK_CHECK | 1);
                    tx += 1;
                }
                batch.addresses[batch.address_count] = (start, tx);
                batch.address_count += 1;
                self.addressed = true;
                continue;
            }
            if commands + 2 > COMMANDS {
                break;
            }
            let len = length(&operations[self.op]);
            let left = len - self.byte;
            // A read ends with a NACK on the last byte of its group, which has
            // a command of its own.
            let group_ends = operations.get(self.op + 1).is_none_or(|next| is_read(next) != read);
            match &operations[self.op] {
                Operation::Write(data) => {
                    let n = left.min(FIFO_LEN - tx).min(255);
                    if n == 0 {
                        break;
                    }
                    data[self.byte..self.byte + n].iter().for_each(|&b| push(b));
                    command(&mut commands, WRITE << 11 | ACK_CHECK | n as u32);
                    tx += n;
                    self.byte += n;
                }
                Operation::Read(_) => {
                    let last_of_group = group_ends && left == 1;
                    let n = if last_of_group {
                        1
                    } else if group_ends {
                        left - 1
                    } else {
                        left
                    };
                    let n = n.min(FIFO_LEN - rx).min(255);
                    if n == 0 {
                        break;
                    }
                    command(&mut commands, READ << 11 | if last_of_group { NACK } else { 0 } | n as u32);
                    batch.reads[batch.read_count] = (self.op, self.byte, n);
                    batch.read_count += 1;
                    rx += n;
                    self.byte += n;
                }
            }
            if self.byte == len {
                self.op += 1;
                self.byte = 0;
                if group_ends {
                    self.addressed = false;
                }
            }
        }
        batch.tx = tx;
        batch.last = self.op == operations.len();
        command(&mut commands, if batch.last { STOP << 11 } else { END << 11 });
        batch
    }
}

impl Batch {
    /// Moves what was read from the FIFO to the operations.
    fn unload(&self, regs: regs::I2c, operations: &mut [Operation<'_>]) {
        for &(op, offset, len) in &self.reads[..self.read_count] {
            if let Operation::Read(data) = &mut operations[op] {
                for byte in &mut data[offset..offset + len] {
                    *byte = regs.data().read().fifo_rdata() as u8;
                }
            }
        }
    }
}
