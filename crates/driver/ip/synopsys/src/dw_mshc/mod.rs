/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DW_mshc: commands to the cards of its slots, and their data through its
 * internal DMA.
 */

pub mod regs;

use core::ptr;

use devkit::cache;
use devkit::executor;
use devkit::hal::{Error, Result};
use devkit::sync::{Signal, critical};
use devkit::time::{Duration, Instant};

use regs::*;

/// What one descriptor moves at most; its field has 13 bits.
pub const DESCRIPTOR_MAX: usize = 4096;
const RESET_TIMEOUT: Duration = Duration::from_millis(100);
const START_TIMEOUT: Duration = Duration::from_millis(20);
const COMMAND_ERRORS: u32 = RESPONSE_ERROR | RESPONSE_CRC | RESPONSE_TIMEOUT | HARDWARE_LOCKED;
const DATA_ERRORS: u32 = DATA_CRC | DATA_TIMEOUT | HOST_TIMEOUT | START_BIT | END_BIT;
const TRANSFER_EVENTS: u32 = COMMAND_ERRORS | DATA_ERRORS | COMMAND_DONE | DATA_OVER;

/// A DMA descriptor, which the controller reads and writes past the CPU's
/// caches.
#[repr(C, align(16))]
pub struct Descriptor([u32; 4]);

impl Descriptor {
    pub const EMPTY: Self = Self([0; 4]);
}

/// Memory for descriptors that the SoC gives: where the CPU writes them
/// without its caches, and the address that the controller reads them at.
#[derive(Clone, Copy)]
pub struct Descriptors {
    pub cpu: *mut Descriptor,
    pub dma: u32,
    pub count: usize,
}

unsafe impl Send for Descriptors {}
unsafe impl Sync for Descriptors {}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    One,
    Four,
    Eight,
}

/// The response that a command expects.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Response {
    None,
    Short { crc: bool },
    Long,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Command {
    pub index: u8,
    pub argument: u32,
    pub response: Response,
    /// 80 clocks before it, for a card that starts.
    pub init: bool,
    /// Ends the data of the command before, without waiting for it.
    pub stop: bool,
}

/// Data of a command, at an address that the DMA reaches, and that does not
/// share cache lines with other memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Data {
    pub address: usize,
    pub len: usize,
    pub block_size: usize,
    pub write: bool,
    /// Wait for the end by the interrupt, rather than by polling.
    pub interrupt: bool,
}

/// A controller with `SLOTS` slots, and what its interrupt wakes. The SoC gives
/// its interrupt to `handler`, with a pointer to this.
pub struct Controller<const SLOTS: usize> {
    regs: Mshc,
    wake: Signal<()>,
    card_interrupts: [Signal<()>; SLOTS],
}

/// Masks what it saw, for the waiting task to look at.
pub unsafe fn handler<const SLOTS: usize>(controller: *mut ()) {
    let controller = unsafe { &*controller.cast::<Controller<SLOTS>>() };
    let pending = controller.regs.mintsts().read().0;
    critical(|| controller.regs.intmask().modify(|w| w.0 &= !pending));
    for (slot, signal) in controller.card_interrupts.iter().enumerate() {
        if pending & sdio(slot) != 0 {
            signal.signal(());
        }
    }
    if pending & TRANSFER_EVENTS != 0 {
        controller.wake.signal(());
    }
}

impl<const SLOTS: usize> Controller<SLOTS> {
    /// # Safety
    /// `address` must be that of a DW_mshc.
    pub const unsafe fn new(address: usize) -> Self {
        Self { regs: unsafe { Mshc::new(address) }, wake: Signal::new(), card_interrupts: [const { Signal::new() }; SLOTS] }
    }

    /// Resets what it runs, with its interrupts masked and on, and the DMA on.
    /// After a reset of it, with its clock running.
    pub fn init(&self) -> Result<()> {
        let regs = self.regs;
        regs.ctrl().modify(|w| {
            w.set_controller_reset(true);
            w.set_fifo_reset(true);
            w.set_dma_reset(true);
        });
        self.wait_reset()?;
        regs.intmask().write(|w| w.0 = 0);
        regs.rintsts().write(|w| w.0 = u32::MAX);
        regs.idinten().write(|w| w.0 = 0);
        regs.idsts().write(|w| w.0 = DMA_ALL);
        regs.bmod().write(|w| w.set_sw_reset(true));
        regs.ctrl().modify(|w| w.set_int_enable(true));
        regs.tmout().write(|w| {
            w.set_response_timeout(0xff);
            w.set_data_timeout(0xff_ffff);
        });
        Ok(())
    }

    /// Clocks the card of `slot` from the controller's clock divided by
    /// `2 * divider`, or not divided for 0, and lets it stop between commands.
    pub fn set_clock(&self, slot: usize, divider: u8) -> Result<()> {
        let regs = self.regs;
        regs.clkena().modify(|w| w.set_cclk_enable(w.cclk_enable() & !(1 << slot)));
        self.update_clock(slot)?;
        let shift = 8 * slot;
        regs.clkdiv().modify(|w| w.0 = w.0 & !(0xff << shift) | u32::from(divider) << shift);
        regs.clksrc().modify(|w| w.0 = w.0 & !(3 << (2 * slot)) | (slot as u32 & 3) << (2 * slot));
        self.update_clock(slot)?;
        regs.clkena().modify(|w| {
            w.set_cclk_enable(w.cclk_enable() | 1 << slot);
            w.set_lp_enable(w.lp_enable() | 1 << slot);
        });
        self.update_clock(slot)
    }

    /// How long the card may take for data, in cycles of its clock. All slots
    /// share it, so it is set for each command.
    pub fn set_data_timeout(&self, cycles: u32) {
        self.regs.tmout().modify(|w| w.set_data_timeout(cycles.min(0xff_ffff)));
    }

    pub fn set_width(&self, slot: usize, width: Width) {
        let bit = 1 << slot;
        self.regs.ctype().modify(|w| match width {
            Width::One => {
                w.set_card_width(w.card_width() & !bit);
                w.set_card_width_8(w.card_width_8() & !bit);
            }
            Width::Four => {
                w.set_card_width(w.card_width() | bit);
                w.set_card_width_8(w.card_width_8() & !bit);
            }
            Width::Eight => w.set_card_width_8(w.card_width_8() | bit),
        });
    }

    /// Runs `command` on the card of `slot`, with `data` if any, and returns
    /// its response. Descriptors must be enough for `data`, a descriptor for
    /// each 4 KB. `Timeout` if the card does not respond, `Bus` for CRC and
    /// other errors on the bus.
    ///
    /// # Safety
    /// The memory of `data` must stay valid until this returns or its future
    /// is dropped.
    pub async unsafe fn command(
        &self,
        slot: usize,
        command: &Command,
        data: Option<&Data>,
        descriptors: &Descriptors,
    ) -> Result<[u32; 4]> {
        let regs = self.regs;
        if let Some(data) = data {
            if data.len == 0 || data.block_size == 0 || data.len % data.block_size != 0 || (data.len >= 4 && data.len % 4 != 0) {
                return Err(Error::InvalidArgument);
            }
            if data.len.div_ceil(DESCRIPTOR_MAX) > descriptors.count {
                return Err(Error::InvalidArgument);
            }
            // Also before a read: a line that the CPU wrote to could be evicted
            // over what the DMA has written.
            cache::writeback(data.address as *const u8, data.len);
            unsafe { self.prepare_dma(data, descriptors) };
        }
        let interrupt = data.is_some_and(|data| data.interrupt);
        regs.rintsts().write(|w| w.0 = TRANSFER_EVENTS);
        if interrupt {
            self.wake.try_take();
            critical(|| regs.intmask().modify(|w| w.0 |= TRANSFER_EVENTS));
        }
        let stop = StopOnDrop(self, data.map(|_| slot));
        let mut cmd = Cmd(0);
        cmd.set_cmd_index(u32::from(command.index));
        cmd.set_response_expect(command.response != Response::None);
        cmd.set_response_long(command.response == Response::Long);
        cmd.set_check_response_crc(matches!(command.response, Response::Short { crc: true } | Response::Long));
        cmd.set_wait_complete(!command.init && !command.stop);
        cmd.set_stop_abort_cmd(command.stop);
        cmd.set_send_init(command.init);
        if let Some(data) = data {
            cmd.set_data_expected(true);
            cmd.set_rw(data.write);
        }
        let result = match self.start(slot, cmd, command.argument) {
            Ok(()) => {
                let last = data.map(|data| descriptors.cpu.wrapping_add(data.len.div_ceil(DESCRIPTOR_MAX) - 1).addr());
                self.finish(last, interrupt).await
            }
            Err(error) => Err(error),
        };
        core::mem::forget(stop);
        if interrupt {
            critical(|| regs.intmask().modify(|w| w.0 &= !TRANSFER_EVENTS));
        }
        if data.is_some() {
            if result.is_err() {
                self.stop_dma();
                self.recover(slot);
            } else {
                regs.idsts().write(|w| w.0 = DMA_ALL);
            }
        }
        regs.rintsts().write(|w| w.0 = TRANSFER_EVENTS);
        result?;
        if let Some(data) = data
            && !data.write
        {
            unsafe { cache::invalidate(data.address as *const u8, data.len) };
        }
        Ok(match command.response {
            Response::Long => [0, 1, 2, 3].map(|i| regs.resp(i).read().0),
            Response::None => [0; 4],
            Response::Short { .. } => [regs.resp(0).read().0, 0, 0, 0],
        })
    }

    /// Whether a card holds DAT0 low, busy after a command.
    pub fn data_busy(&self) -> bool {
        self.regs.status().read().data_busy()
    }

    pub fn clear_card_interrupt(&self, slot: usize) {
        critical(|| self.regs.intmask().modify(|w| w.0 &= !sdio(slot)));
        self.regs.rintsts().write(|w| w.0 = sdio(slot));
        self.card_interrupts[slot].try_take();
    }

    /// Returns once the card of `slot` interrupts after `clear_card_interrupt`.
    pub async fn wait_card_interrupt(&self, slot: usize) {
        critical(|| self.regs.intmask().modify(|w| w.0 |= sdio(slot)));
        self.card_interrupts[slot].wait_async().await;
    }

    fn start(&self, slot: usize, mut cmd: Cmd, argument: u32) -> Result<()> {
        let regs = self.regs;
        self.wait_taken()?;
        regs.cmdarg().write(|w| w.0 = argument);
        cmd.set_card_num(slot as u32);
        cmd.set_use_hold_reg(true);
        cmd.set_start_command(true);
        regs.cmd().write(|w| *w = cmd);
        self.wait_taken()
    }

    /// `last` is the address of the last descriptor of the data, if there is
    /// data.
    async fn finish(&self, last: Option<usize>, interrupt: bool) -> Result<()> {
        let done = if last.is_some() { COMMAND_DONE | DATA_OVER } else { COMMAND_DONE };
        let mut deadline = Deadline::after(Duration::from_secs(1));
        loop {
            let status = self.regs.rintsts().read().0;
            if status & RESPONSE_TIMEOUT != 0 || status & (DATA_TIMEOUT | HOST_TIMEOUT) != 0 {
                return Err(Error::Timeout);
            }
            if status & (COMMAND_ERRORS | DATA_ERRORS) != 0 {
                return Err(Error::Bus);
            }
            if status & done == done {
                self.regs.rintsts().write(|w| w.0 = done);
                return last.map_or(Ok(()), |last| self.wait_dma(last));
            }
            if interrupt {
                // Only for what is still to come: the end of the command stays
                // in RINTSTS until that of the data.
                let events = TRANSFER_EVENTS & !status;
                critical(|| self.regs.intmask().modify(|w| w.0 = w.0 & !TRANSFER_EVENTS | events));
                if self.regs.rintsts().read().0 & events == 0
                    && executor::timeout(Duration::from_secs(1), self.wake.wait_async()).await.is_err()
                {
                    return Err(Error::Timeout);
                }
            } else if deadline.passed() {
                return Err(Error::Timeout);
            }
        }
    }

    unsafe fn prepare_dma(&self, data: &Data, descriptors: &Descriptors) {
        let regs = self.regs;
        let count = data.len.div_ceil(DESCRIPTOR_MAX);
        for i in 0..count {
            let offset = i * DESCRIPTOR_MAX;
            let len = (data.len - offset).min(DESCRIPTOR_MAX);
            let last = i + 1 == count;
            let mut flags = DESC_OWNED | DESC_CHAINED;
            if i == 0 {
                flags |= DESC_FIRST;
            }
            if last {
                flags |= DESC_LAST;
            }
            let next = if last { 0 } else { descriptors.dma + ((i + 1) * size_of::<Descriptor>()) as u32 };
            let words = [flags, len.next_multiple_of(4) as u32, (data.address + offset) as u32, next];
            unsafe { ptr::write_volatile(descriptors.cpu.add(i), Descriptor(words)) };
        }
        regs.bytcnt().write(|w| w.0 = data.len as u32);
        regs.blksiz().write(|w| w.0 = data.block_size as u32);
        regs.dbaddr().write(|w| w.0 = descriptors.dma);
        regs.idsts().write(|w| w.0 = DMA_ALL);
        regs.ctrl().modify(|w| {
            w.set_dma_enable(true);
            w.set_use_internal_dma(true);
        });
        regs.bmod().modify(|w| {
            w.set_enable(true);
            w.set_fb(true);
        });
        regs.pldmnd().write(|w| w.0 = 1);
    }

    /// The end of the data on the bus may come before the DMA has written the
    /// last of it to memory, which it tells by handing the last descriptor
    /// back. IDSTS does not tell it while its interrupts are off.
    fn wait_dma(&self, last: usize) -> Result<()> {
        let mut deadline = Deadline::after(START_TIMEOUT);
        while unsafe { ptr::read_volatile(last as *const u32) } & DESC_OWNED != 0 {
            if deadline.passed() {
                devkit::error!("dw_mshc: the DMA did not end");
                return Err(Error::Timeout);
            }
        }
        Ok(())
    }

    fn stop_dma(&self) {
        let regs = self.regs;
        regs.ctrl().modify(|w| w.set_use_internal_dma(false));
        regs.bmod().modify(|w| {
            w.set_enable(false);
            w.set_fb(false);
        });
        regs.idsts().write(|w| w.0 = DMA_ALL);
    }

    /// After an error, so that the next command starts clean.
    fn recover(&self, slot: usize) {
        let regs = self.regs;
        // The controller too: amid a write it would wait for the rest of the
        // data, and take no command.
        regs.ctrl().modify(|w| {
            w.set_controller_reset(true);
            w.set_fifo_reset(true);
            w.set_dma_reset(true);
        });
        let _ = self.wait_reset();
        regs.bmod().write(|w| w.set_sw_reset(true));
        let _ = self.load_clocks(slot, false);
        regs.rintsts().write(|w| w.0 = TRANSFER_EVENTS);
        regs.idsts().write(|w| w.0 = DMA_ALL);
        // One that came during the reset may not have been seen.
        self.card_interrupts.iter().for_each(|signal| signal.signal(()));
    }

    fn update_clock(&self, slot: usize) -> Result<()> {
        self.load_clocks(slot, true)
    }

    fn load_clocks(&self, slot: usize, wait_complete: bool) -> Result<()> {
        let mut cmd = Cmd(0);
        cmd.set_update_clk_reg(true);
        cmd.set_wait_complete(wait_complete);
        self.start(slot, cmd, 0)
    }

    fn wait_taken(&self) -> Result<()> {
        let mut deadline = Deadline::after(START_TIMEOUT);
        while self.regs.cmd().read().start_command() {
            if deadline.passed() {
                devkit::error!("dw_mshc: a command was not taken");
                return Err(Error::Timeout);
            }
        }
        Ok(())
    }

    fn wait_reset(&self) -> Result<()> {
        let mut deadline = Deadline::after(RESET_TIMEOUT);
        loop {
            let ctrl = self.regs.ctrl().read();
            if !ctrl.controller_reset() && !ctrl.fifo_reset() && !ctrl.dma_reset() {
                return Ok(());
            }
            if deadline.passed() {
                devkit::error!("dw_mshc: the reset did not end");
                return Err(Error::Timeout);
            }
        }
    }
}

/// For loops that poll registers. Time is read once every so many polls: two
/// cores that read it back to back can keep each other from ever reading it.
struct Deadline {
    start: Instant,
    limit: Duration,
    polls: u32,
}

impl Deadline {
    fn after(limit: Duration) -> Self {
        Self { start: Instant::now(), limit, polls: 0 }
    }

    fn passed(&mut self) -> bool {
        self.polls = self.polls.wrapping_add(1);
        self.polls % 4096 == 0 && self.start.elapsed() > self.limit
    }
}

/// Stops the DMA of a command whose future is dropped, before its memory is.
/// Has the slot of a command with data.
struct StopOnDrop<'a, const SLOTS: usize>(&'a Controller<SLOTS>, Option<usize>);

impl<const SLOTS: usize> Drop for StopOnDrop<'_, SLOTS> {
    fn drop(&mut self) {
        critical(|| self.0.regs.intmask().modify(|w| w.0 &= !TRANSFER_EVENTS));
        if let Some(slot) = self.1 {
            self.0.stop_dma();
            self.0.recover(slot);
        }
    }
}
