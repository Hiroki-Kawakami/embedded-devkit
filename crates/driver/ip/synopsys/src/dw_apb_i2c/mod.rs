/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DW_apb_i2c as a master, through its FIFOs.
 */

pub mod regs;

use core::sync::atomic::{AtomicBool, Ordering};

use devkit_core::executor;
use devkit_core::hal::i2c::{Address, Operation};
use devkit_core::hal::{Error, Result};
use devkit_core::sync::Signal;
use devkit_core::time::{Duration, Instant};

const FIFO_DEPTH: u32 = 16;
const SPEED_FAST: u32 = 2;
const MAX_FREQUENCY_HZ: u32 = 1_000_000;
const IDLE_POLL: Duration = Duration::from_micros(20);

/// How SCL is clocked, from the controller's clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Timing {
    high: u32,
    low: u32,
    spike: u32,
    hold: u32,
}

impl Timing {
    /// SCL low for 60% of the period, and SDA held for 300 ns after SCL
    /// falls, or 120 ns in fast mode plus. `Unsupported` above 1 MHz, or if
    /// the registers cannot hold it.
    pub fn new(clock_hz: u32, frequency_hz: u32) -> Result<Self> {
        if frequency_hz == 0 || frequency_hz > MAX_FREQUENCY_HZ {
            return Err(Error::Unsupported);
        }
        let period = (clock_hz + frequency_hz / 2) / frequency_hz;
        let low = period * 3 / 5;
        let high = period - low;
        let hold =
            if frequency_hz < MAX_FREQUENCY_HZ { clock_hz * 3 / 10_000_000 + 1 } else { clock_hz * 3 / 25_000_000 + 1 };
        if !(8..=0xffff).contains(&high) || !(8..=0xffff).contains(&low) || hold + 2 > low {
            return Err(Error::Unsupported);
        }
        // The register has 8 bits, which low frequencies would exceed.
        let spike = (low / 16).clamp(1, 0xff);
        Ok(Self { high, low, spike, hold })
    }
}

/// A controller, and what its interrupt wakes. The SoC gives its interrupt to
/// `handler`, with a pointer to this.
pub struct Controller {
    regs: regs::I2c,
    wake: Signal<()>,
    /// A transaction was dropped while it ran, and the next one has to wait for
    /// the abort.
    aborted: AtomicBool,
}

/// Turns the interrupts off, for the waiting transaction to look.
pub unsafe fn handler(controller: *mut ()) {
    let controller = unsafe { &*controller.cast::<Controller>() };
    controller.regs.intr_mask().write(|_| {});
    controller.wake.signal(());
}

impl Controller {
    /// # Safety
    /// `address` must be that of a DW_apb_i2c.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { regs::I2c::new(address) }, wake: Signal::new(), aborted: AtomicBool::new(false) }
    }

    /// A master, disabled until `configure`. After a reset of it.
    pub fn init(&self) {
        let regs = self.regs;
        regs.enable().write(|w| w.set_enable(false));
        regs.con().write(|w| {
            w.set_master_mode(true);
            w.set_ic_slave_disable(true);
            w.set_ic_restart_en(true);
            w.set_speed(SPEED_FAST);
        });
        regs.tx_tl().write(|w| w.set_tx_tl(FIFO_DEPTH / 2));
        regs.rx_tl().write(|w| w.set_rx_tl(0));
        regs.intr_mask().write(|_| {});
    }

    /// For transactions with `address`, and enables it.
    pub fn configure(&self, address: Address, timing: &Timing) {
        let regs = self.regs;
        regs.enable().write(|w| w.set_enable(false));
        regs.con().modify(|w| w.set_ic_10bitaddr_master(address.is_ten_bit()));
        regs.tar().write(|w| w.set_ic_tar(address.value().into()));
        regs.fs_scl_hcnt().write(|w| w.set_ic_fs_scl_hcnt(timing.high));
        regs.fs_scl_lcnt().write(|w| w.set_ic_fs_scl_lcnt(timing.low));
        regs.fs_spklen().write(|w| w.set_ic_fs_spklen(timing.spike));
        regs.sda_hold().modify(|w| w.set_ic_sda_tx_hold(timing.hold));
        regs.enable().write(|w| w.set_enable(true));
    }

    /// Waits out a transaction whose future was dropped. Returns false if the
    /// controller did not finish it within `timeout`, so that the SoC frees
    /// the bus and resets it.
    pub async fn settle(&self, timeout: Duration) -> bool {
        // Cleared only once it is over, as this future may be dropped, too.
        let settled = !self.aborted.load(Ordering::Acquire) || self.idle(timeout).await.is_ok();
        self.aborted.store(false, Ordering::Release);
        settled
    }

    async fn idle(&self, timeout: Duration) -> Result<()> {
        let regs = self.regs;
        let start = Instant::now();
        while regs.status().read().mst_activity() || !regs.status().read().tfe() {
            if start.elapsed() >= timeout {
                return Err(Error::Timeout);
            }
            executor::sleep(IDLE_POLL).await;
        }
        Ok(())
    }

    async fn wait(&self, timeout: Duration) -> Result<()> {
        executor::timeout(timeout, self.wake.wait_async()).await.map_err(|_| Error::Timeout)
    }

    /// One transaction, on a configured controller and a free bus. The
    /// operations must not be empty. `Timeout` if the bus makes no progress
    /// for `timeout`.
    pub async fn transaction(&self, operations: &mut [Operation<'_>], timeout: Duration) -> Result<()> {
        if operations.is_empty() || operations.iter().any(|op| length(op) == 0) {
            return Err(Error::Unsupported);
        }
        let regs = self.regs;
        regs.clr_intr().read();
        while regs.status().read().rfne() {
            regs.data_cmd().read();
        }
        let mut abort = AbortOnDrop { controller: self, armed: true };
        let result = self.run(operations, timeout).await;
        abort.armed = false;
        regs.intr_mask().write(|_| {});
        result
    }

    async fn run(&self, operations: &mut [Operation<'_>], timeout: Duration) -> Result<()> {
        let regs = self.regs;
        let mut progress = Progress::default();
        loop {
            self.check_abort(timeout).await?;
            progress.receive(regs, operations);
            progress.send(regs, operations);
            let sending = progress.op < operations.len();
            if !sending && progress.pending == 0 {
                break;
            }
            self.wake.try_take();
            if progress.pending > 0 {
                regs.rx_tl().write(|w| w.set_rx_tl(progress.pending - 1));
            }
            regs.intr_mask().write(|w| {
                w.set_m_tx_abrt(true);
                w.set_m_rx_full(progress.pending > 0);
                w.set_m_tx_empty(sending);
            });
            self.wait(timeout).await?;
        }

        // The last command had a STOP. An abort ends with one, too, and is
        // flagged before it, so it is checked for after the STOP is seen.
        loop {
            if regs.raw_intr_stat().read().stop_det() {
                self.check_abort(timeout).await?;
                regs.clr_stop_det().read();
                return Ok(());
            }
            self.check_abort(timeout).await?;
            self.wake.try_take();
            regs.intr_mask().write(|w| {
                w.set_m_tx_abrt(true);
                w.set_m_stop_det(true);
            });
            self.wait(timeout).await?;
        }
    }

    /// On an abort, the controller flushes its transmit FIFO and ends the
    /// transfer by itself.
    async fn check_abort(&self, timeout: Duration) -> Result<()> {
        let regs = self.regs;
        if !regs.raw_intr_stat().read().tx_abrt() {
            return Ok(());
        }
        let source = regs.tx_abrt_source().read();
        regs.clr_tx_abrt().read();
        let error = if source.abrt_7b_addr_noack() || source.abrt_10addr1_noack() || source.abrt_10addr2_noack() {
            Error::AddressNack
        } else if source.abrt_txdata_noack() {
            Error::DataNack
        } else if source.arb_lost() {
            Error::ArbitrationLost
        } else {
            Error::Bus
        };
        self.idle(timeout).await?;
        Err(error)
    }
}

#[derive(Default)]
struct Progress {
    /// The next command for the transmit FIFO.
    op: usize,
    byte: usize,
    /// Where the next byte from the receive FIFO goes.
    read_op: usize,
    read_byte: usize,
    /// Read commands whose byte was not taken yet, which the receive FIFO has
    /// to have room for.
    pending: u32,
}

impl Progress {
    fn receive(&mut self, regs: regs::I2c, operations: &mut [Operation<'_>]) {
        while self.pending > 0 && regs.status().read().rfne() {
            while !matches!(operations[self.read_op], Operation::Read(_)) {
                self.read_op += 1;
            }
            let Operation::Read(data) = &mut operations[self.read_op] else { unreachable!() };
            data[self.read_byte] = regs.data_cmd().read().dat() as u8;
            self.read_byte += 1;
            if self.read_byte == data.len() {
                (self.read_op, self.read_byte) = (self.read_op + 1, 0);
            }
            self.pending -= 1;
        }
    }

    fn send(&mut self, regs: regs::I2c, operations: &[Operation<'_>]) {
        let count = operations.len();
        let mut room = FIFO_DEPTH - regs.txflr().read().txflr();
        while self.op < count && room > 0 {
            let (op, byte) = (self.op, self.byte);
            let read = matches!(operations[op], Operation::Read(_));
            if read && self.pending == FIFO_DEPTH {
                break;
            }
            let len = length(&operations[op]);
            let restart = byte == 0 && op > 0 && matches!(operations[op - 1], Operation::Read(_)) != read;
            let stop = op == count - 1 && byte == len - 1;
            let data = match &operations[op] {
                Operation::Write(data) => data[byte],
                Operation::Read(_) => 0,
            };
            regs.data_cmd().write(|w| {
                w.set_dat(data.into());
                w.set_cmd(read);
                w.set_stop(stop);
                w.set_restart(restart);
            });
            self.pending += u32::from(read);
            room -= 1;
            self.byte += 1;
            if self.byte == len {
                (self.op, self.byte) = (op + 1, 0);
            }
        }
    }
}

/// Stops a transaction whose future is dropped, for the next one to finish.
struct AbortOnDrop<'a> {
    controller: &'a Controller,
    armed: bool,
}

impl Drop for AbortOnDrop<'_> {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let regs = self.controller.regs;
        regs.intr_mask().write(|_| {});
        regs.enable().modify(|w| w.set_abort(true));
        self.controller.aborted.store(true, Ordering::Release);
    }
}

fn length(operation: &Operation<'_>) -> usize {
    match operation {
        Operation::Write(data) => data.len(),
        Operation::Read(data) => data.len(),
    }
}
