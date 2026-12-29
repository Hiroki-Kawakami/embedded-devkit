/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * An SPI bus with a single data line, on a state machine.
 */

use alloc::sync::Arc;

use devkit::hal::spi::{Bus, Config, Mode, Operation, SharedBus};
use devkit::hal::{self, Error};

use super::{Builder, Chip, Label, Program, StateMachine, pio, pio_instr};

/// Writes X + 1 bits from `write`, or none from `read`, then reads Y bits,
/// and pushes what is left in the ISR, which tells that it is done. A bit is
/// two cycles low and one high, and data is sampled as the clock rises,
/// without the input synchronizer. Waits for the FIFOs come while the clock is
/// low, so that a device which changes data on the rising edge is still
/// sampled before it does.
const PROGRAM: Program = pio! {
    .side_set: low;
    .out: low;
    .set: low;
    .in;
    .osr left auto;
    .isr left;
public write:
    out pins, 1         side 0 [1];
    jmp x-- write       side 1;
public read:
    set pindirs, 0      side 0;
    jmp y-- bit         side 0;
    jmp done            side 0;
bit:
    in pins, 1          side 1;
    push iffull block   side 0;
    jmp y-- bit         side 0;
done:
    push                side 0;
halt:
    jmp halt            side 0;
};

const WRITE: Label = PROGRAM.label("write");
const READ: Label = PROGRAM.label("read");
/// FIFO polls before waiting for its interrupt, which costs more than a word
/// takes at the bus's speed.
const SPINS: u32 = 64;

/// Data is sampled on the rising edge of the clock, mode 0 of
/// [`Config`]; the others are `Unsupported`, and so are frequencies above a
/// sixth of the PIO's clock.
pub struct HalfDuplexSpi<C: Chip> {
    sm: StateMachine<C>,
    frequency_hz: u32,
}

impl<C: Chip> HalfDuplexSpi<C> {
    /// Claims a state machine for the clock and the data line, both of which
    /// it drives low until the first transaction.
    pub fn new(clock: usize, data: usize) -> hal::Result<Arc<SharedBus<Self>>>
    where
        StateMachine<C>: Send,
    {
        let mut sm =
            Builder::<C>::new(&PROGRAM).side_set_pin(clock).out_pin(data).set_pin(data).in_pin(data).claim()?;
        sm.bypass_input_sync(data);
        Ok(SharedBus::new(Self { sm, frequency_hz: 0 }))
    }

    fn configure(&mut self, config: &Config) -> hal::Result<()> {
        if config.mode != Mode::Mode0 || config.frequency_hz == 0 {
            return Err(Error::Unsupported);
        }
        if config.frequency_hz != self.frequency_hz {
            if config.frequency_hz > C::CLOCK_HZ / 6 {
                return Err(Error::Unsupported);
            }
            self.sm.set_frequency_hz(config.frequency_hz * 3)?;
            self.frequency_hz = config.frequency_hz;
        }
        Ok(())
    }

    fn set_counter(&mut self, word: u32, out: super::Instr) -> hal::Result<()> {
        if self.sm.try_put(word).is_err() {
            return Err(Error::Bus);
        }
        self.sm.exec(pio_instr!(pull side 0))?;
        self.sm.exec(out)
    }

    async fn segment(&mut self, writes: &[Operation<'_>], reads: &mut [Operation<'_>]) -> hal::Result<()> {
        let write_len: usize = writes.iter().map(len).sum();
        let read_len: usize = reads.iter().map(len).sum();
        let read_bits = u32::try_from(read_len * 8).map_err(|_| Error::InvalidArgument)?;
        self.sm.stop();
        self.sm.clear_fifos();
        self.sm.restart();
        if write_len > 0 {
            let write_bits = u32::try_from(write_len * 8).map_err(|_| Error::InvalidArgument)?;
            self.set_counter(write_bits - 1, pio_instr!(out x, 32 side 0))?;
        }
        self.set_counter(read_bits, pio_instr!(out y, 32 side 0))?;
        if write_len > 0 {
            self.sm.exec(pio_instr!(set pindirs, 1 side 0))?;
            self.sm.jump(WRITE);
        } else {
            self.sm.jump(READ);
        }
        self.sm.start();

        let (mut tx, mut rx) = self.sm.fifos();
        let mut bytes = writes.iter().flat_map(|operation| match operation {
            Operation::Write(data) => data.iter(),
            _ => [].iter(),
        });
        let mut left = write_len;
        while left > 0 {
            let n = left.min(4);
            let mut word = [0; 4];
            for byte in &mut word[..n] {
                *byte = bytes.next().copied().unwrap_or(0);
            }
            left -= n;
            let word = u32::from_be_bytes(word);
            let mut spins = 0;
            while tx.try_put(word).is_err() {
                spins += 1;
                if spins == SPINS {
                    tx.put(word).await;
                    break;
                }
            }
        }

        let mut out = reads.iter_mut().flat_map(|operation| match operation {
            Operation::Read(data) => data.iter_mut(),
            _ => [].iter_mut(),
        });
        for i in 0..read_len / 4 + 1 {
            let mut spins = 0;
            let word = loop {
                if let Some(word) = rx.try_get() {
                    break word;
                }
                spins += 1;
                if spins == SPINS {
                    break rx.get().await;
                }
            };
            let valid = (read_len - i * 4).min(4);
            let word = if valid < 4 { word << (32 - valid * 8) } else { word };
            for &byte in &word.to_be_bytes()[..valid] {
                if let Some(slot) = out.next() {
                    *slot = byte;
                }
            }
        }
        self.sm.stop();
        Ok(())
    }
}

fn len(operation: &Operation<'_>) -> usize {
    match operation {
        Operation::Write(data) => data.len(),
        Operation::Read(data) => data.len(),
        Operation::Transfer { read, .. } => read.len(),
    }
}

impl<C: Chip> Bus for HalfDuplexSpi<C>
where
    StateMachine<C>: Send,
{
    async fn transaction(&mut self, config: &Config, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        if operations.iter().any(|o| matches!(o, Operation::Transfer { .. })) {
            return Err(Error::Unsupported);
        }
        self.configure(config)?;
        let mut rest = operations;
        while !rest.is_empty() {
            let writes = rest.iter().take_while(|o| matches!(o, Operation::Write(_))).count();
            let reads = rest[writes..].iter().take_while(|o| matches!(o, Operation::Read(_))).count();
            let (segment, next) = rest.split_at_mut(writes + reads);
            let (writes, reads) = segment.split_at_mut(writes);
            self.segment(writes, reads).await?;
            rest = next;
        }
        Ok(())
    }
}
