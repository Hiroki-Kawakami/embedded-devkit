/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * I2C controllers (RP2040 datasheet, 4.3) as buses of the HAL, through their
 * FIFOs.
 */

use core::sync::atomic::{AtomicBool, Ordering};

use devkit_core::claim::{Claim, Claims};
use devkit_core::executor;
use devkit_core::hal::i2c::{self, Address, Bus, Operation};
use devkit_core::hal::{self, Error};
use devkit_core::sync::Signal;
use devkit_core::time::{Duration, Instant};

use crate::clocks::PERI_CLOCK_HZ;
use crate::config::CORES;
use crate::gpio::{Function, Pin, Pull};
use crate::interrupt::{Interrupt, Irq};
use crate::regs::resets::Reset;
use crate::regs::{self, I2C0, I2C1, SIO};
use crate::resets;

const FIFO_DEPTH: u32 = 16;
const SPEED_FAST: u32 = 2;
const MAX_FREQUENCY_HZ: u32 = 1_000_000;
/// Enough for a target that holds SDA low in the middle of a byte to let go.
const RECOVERY_PULSES: u32 = 9;
const RECOVERY_HALF_PERIOD: Duration = Duration::from_micros(5);
const IDLE_POLL: Duration = Duration::from_micros(20);

static CLAIMS: Claims = Claims::new();
static WAKE: [Signal<()>; 2] = [const { Signal::new() }; 2];
/// A transaction was dropped while it ran, and the next one has to wait for
/// the abort.
static ABORTED: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum I2cId {
    I2c0,
    I2c1,
}

impl I2cId {
    const fn regs(self) -> regs::i2c::I2c {
        match self {
            Self::I2c0 => I2C0,
            Self::I2c1 => I2C1,
        }
    }

    fn set_reset(self, w: &mut Reset) {
        match self {
            Self::I2c0 => w.set_i2c0(true),
            Self::I2c1 => w.set_i2c1(true),
        }
    }
}

pub struct Config {
    pub sda: usize,
    pub scl: usize,
    /// The internal pull-ups, which are weak: for short buses at low speeds,
    /// without resistors of their own.
    pub pull_up: bool,
    /// How long the bus may make no progress before a transaction fails with
    /// `Timeout`.
    pub timeout: Duration,
    /// The core that handles the interrupt, or the calling one if `None`.
    pub core: Option<u32>,
    /// The priority of the interrupt: 0, the highest, to 3.
    pub priority: u32,
}

/// A controller and its pins. It stops when dropped, which must be done in a
/// thread.
///
/// Transactions fail with `Unsupported` for an empty operation, which the
/// controller cannot do, and for frequencies above 1 MHz or too low for the
/// clock.
pub struct I2c {
    id: I2cId,
    sda: Pin,
    scl: Pin,
    timeout: Duration,
    /// What the controller is set up for.
    current: Option<(Address, u32)>,
    _interrupt: Interrupt,
    _claim: Claim,
}

impl I2c {
    /// The clocks must be set up. `InvalidArgument` if the pins do not suit
    /// this controller, or there is no such core or priority.
    pub fn new(id: I2cId, config: &Config) -> hal::Result<Self> {
        let index = id as usize;
        let sda = config.sda % 2 == 0 && config.sda / 2 % 2 == index;
        let scl = config.scl % 2 == 1 && config.scl / 2 % 2 == index;
        let core = config.core.is_none_or(|core| core < CORES);
        if !sda || !scl || !core || config.priority > 3 {
            return Err(Error::InvalidArgument);
        }

        let claim = CLAIMS.claim(index)?;
        let mut sda = Pin::new(config.sda)?;
        let mut scl = Pin::new(config.scl)?;
        let irq = match id {
            I2cId::I2c0 => Irq::I2c0,
            I2cId::I2c1 => Irq::I2c1,
        };
        let interrupt = unsafe { Interrupt::new(irq, config.core, handler, index as *mut ()) }?;

        resets::cycle(|w| id.set_reset(w));
        init(id);
        let pull = if config.pull_up { Pull::Up } else { Pull::None };
        for pin in [&mut sda, &mut scl] {
            pin.set_pull(pull);
            pin.set_function(Function::I2c);
        }
        interrupt.set_priority(config.priority);
        interrupt.enable();
        Ok(Self { id, sda, scl, timeout: config.timeout, current: None, _interrupt: interrupt, _claim: claim })
    }

    fn index(&self) -> usize {
        self.id as usize
    }

    async fn wait(&self) -> hal::Result<()> {
        executor::timeout(self.timeout, WAKE[self.index()].wait_async()).await.map_err(|_| Error::Timeout)
    }

    async fn idle(&self) -> hal::Result<()> {
        let regs = self.id.regs();
        let start = Instant::now();
        while regs.status().read().mst_activity() || !regs.status().read().tfe() {
            if start.elapsed() >= self.timeout {
                return Err(Error::Timeout);
            }
            executor::sleep(IDLE_POLL).await;
        }
        Ok(())
    }

    /// Leaves the controller idle, with nothing left of what went before, on a
    /// bus that is free.
    async fn prepare(&mut self) -> hal::Result<()> {
        let regs = self.id.regs();
        let aborted = &ABORTED[self.index()];
        // Cleared only once it is over, as this future may be dropped, too.
        let stuck = aborted.load(Ordering::Acquire) && self.idle().await.is_err();
        aborted.store(false, Ordering::Release);
        if stuck || !self.sda.is_high() || !self.scl.is_high() {
            self.recover()?;
        }
        regs.clr_intr().read();
        while regs.status().read().rfne() {
            regs.data_cmd().read();
        }
        Ok(())
    }

    fn configure(&mut self, config: &i2c::Config) -> hal::Result<()> {
        if self.current == Some((config.address, config.frequency_hz)) {
            return Ok(());
        }
        let (address, ten) = (config.address.value().into(), config.address.is_ten_bit());
        let timing = Timing::new(config.frequency_hz)?;
        let regs = self.id.regs();
        regs.enable().write(|w| w.set_enable(false));
        regs.con().modify(|w| w.set_ic_10bitaddr_master(ten));
        regs.tar().write(|w| w.set_ic_tar(address));
        regs.fs_scl_hcnt().write(|w| w.set_ic_fs_scl_hcnt(timing.high));
        regs.fs_scl_lcnt().write(|w| w.set_ic_fs_scl_lcnt(timing.low));
        regs.fs_spklen().write(|w| w.set_ic_fs_spklen(timing.spike));
        regs.sda_hold().modify(|w| w.set_ic_sda_tx_hold(timing.hold));
        regs.enable().write(|w| w.set_enable(true));
        self.current = Some((config.address, config.frequency_hz));
        Ok(())
    }

    async fn run(&self, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        let regs = self.id.regs();
        let mut progress = Progress::default();
        loop {
            self.check_abort().await?;
            progress.receive(self.id, operations);
            progress.send(self.id, operations);
            let sending = progress.op < operations.len();
            if !sending && progress.pending == 0 {
                break;
            }
            WAKE[self.index()].try_take();
            if progress.pending > 0 {
                regs.rx_tl().write(|w| w.set_rx_tl(progress.pending - 1));
            }
            regs.intr_mask().write(|w| {
                w.set_m_tx_abrt(true);
                w.set_m_rx_full(progress.pending > 0);
                w.set_m_tx_empty(sending);
            });
            self.wait().await?;
        }

        // The last command had a STOP. An abort ends with one, too, and is
        // flagged before it, so it is checked for after the STOP is seen.
        loop {
            if regs.raw_intr_stat().read().stop_det() {
                self.check_abort().await?;
                regs.clr_stop_det().read();
                return Ok(());
            }
            self.check_abort().await?;
            WAKE[self.index()].try_take();
            regs.intr_mask().write(|w| {
                w.set_m_tx_abrt(true);
                w.set_m_stop_det(true);
            });
            self.wait().await?;
        }
    }

    /// On an abort, the controller flushes its transmit FIFO and ends the
    /// transfer by itself.
    async fn check_abort(&self) -> hal::Result<()> {
        let regs = self.id.regs();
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
        self.idle().await?;
        Err(error)
    }

    /// Clocks SCL until a target that holds SDA low lets go, then ends with a
    /// STOP. Both lines are open drain meanwhile: driven low or let go. The
    /// controller is reset afterwards, as it is left with what it made of the
    /// lines while they were not its own.
    fn recover(&mut self) -> hal::Result<()> {
        resets::hold(|w| self.id.set_reset(w));
        self.current = None;
        let (sda, scl) = (1 << self.sda.number(), 1 << self.scl.number());
        let low = |mask: u32| SIO.gpio_oe_set().write(|w| w.0 = mask);
        let release = |mask: u32| SIO.gpio_oe_clr().write(|w| w.0 = mask);
        release(sda | scl);
        SIO.gpio_out_clr().write(|w| w.0 = sda | scl);
        self.sda.set_function(Function::Sio);
        self.scl.set_function(Function::Sio);

        for _ in 0..RECOVERY_PULSES {
            if self.sda.is_high() {
                break;
            }
            low(scl);
            delay(RECOVERY_HALF_PERIOD);
            release(scl);
            delay(RECOVERY_HALF_PERIOD);
        }
        low(scl);
        delay(RECOVERY_HALF_PERIOD);
        low(sda);
        delay(RECOVERY_HALF_PERIOD);
        release(scl);
        delay(RECOVERY_HALF_PERIOD);
        release(sda);
        delay(RECOVERY_HALF_PERIOD);
        let free = self.sda.is_high() && self.scl.is_high();

        self.sda.set_function(Function::I2c);
        self.scl.set_function(Function::I2c);
        resets::release(|w| self.id.set_reset(w));
        init(self.id);
        if free { Ok(()) } else { Err(Error::Bus) }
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
    fn receive(&mut self, id: I2cId, operations: &mut [Operation<'_>]) {
        let regs = id.regs();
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

    fn send(&mut self, id: I2cId, operations: &[Operation<'_>]) {
        let regs = id.regs();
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

impl Drop for I2c {
    fn drop(&mut self) {
        resets::hold(|w| self.id.set_reset(w));
    }
}

impl Bus for I2c {
    async fn transaction(&mut self, config: &i2c::Config, operations: &mut [Operation<'_>]) -> hal::Result<()> {
        if operations.is_empty() || operations.iter().any(|op| length(op) == 0) {
            return Err(Error::Unsupported);
        }
        self.prepare().await?;
        self.configure(config)?;
        let mut abort = AbortOnDrop { id: self.id, armed: true };
        let result = self.run(operations).await;
        abort.armed = false;
        self.id.regs().intr_mask().write(|_| {});
        // The next transaction finds out whether the bus came free.
        if result == Err(Error::Timeout) {
            let _ = self.recover();
        }
        result
    }
}

/// Stops a transaction whose future is dropped, for the next one to finish.
struct AbortOnDrop {
    id: I2cId,
    armed: bool,
}

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        let regs = self.id.regs();
        regs.intr_mask().write(|_| {});
        regs.enable().modify(|w| w.set_abort(true));
        ABORTED[self.id as usize].store(true, Ordering::Release);
    }
}

struct Timing {
    high: u32,
    low: u32,
    spike: u32,
    hold: u32,
}

impl Timing {
    /// SCL low for 60% of the period, and SDA held for 300 ns after SCL
    /// falls, or 120 ns in fast mode plus.
    fn new(frequency_hz: u32) -> hal::Result<Self> {
        if frequency_hz == 0 || frequency_hz > MAX_FREQUENCY_HZ {
            return Err(Error::Unsupported);
        }
        let period = (PERI_CLOCK_HZ + frequency_hz / 2) / frequency_hz;
        let low = period * 3 / 5;
        let high = period - low;
        let hold = if frequency_hz < MAX_FREQUENCY_HZ {
            PERI_CLOCK_HZ * 3 / 10_000_000 + 1
        } else {
            PERI_CLOCK_HZ * 3 / 25_000_000 + 1
        };
        if !(8..=0xffff).contains(&high) || !(8..=0xffff).contains(&low) || hold + 2 > low {
            return Err(Error::Unsupported);
        }
        // The register has 8 bits, which low frequencies would exceed.
        let spike = (low / 16).clamp(1, 0xff);
        Ok(Self { high, low, spike, hold })
    }
}

fn init(id: I2cId) {
    let regs = id.regs();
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

fn length(operation: &Operation<'_>) -> usize {
    match operation {
        Operation::Write(data) => data.len(),
        Operation::Read(data) => data.len(),
    }
}

fn delay(d: Duration) {
    let start = Instant::now();
    while start.elapsed() < d {}
}

unsafe fn handler(index: *mut ()) {
    let index = index as usize;
    let id = if index == 0 { I2cId::I2c0 } else { I2cId::I2c1 };
    id.regs().intr_mask().write(|_| {});
    WAKE[index].signal(());
}
