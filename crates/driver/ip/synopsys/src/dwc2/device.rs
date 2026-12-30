/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The DWC2 as a device, moving data by its internal DMA.
 */

use core::ptr;
use core::sync::atomic::{Ordering, fence};

use devkit::hal::usb::{EndpointType, Event, Setup, Speed};
use devkit::hal::{Error, Result};
use devkit::sync::{Signal, Spinlock};

use super::regs::*;
use super::{
    ALL_TX_FIFOS, Memory, Parameters, Phy, flush_rx, flush_tx, force_mode, reset_core, select_phy, settle,
};

/// What the DMA memory holds besides the buffers of the endpoints: SETUP
/// packets, then the data of EP0.
const SETUP_BUFFER: usize = 0;
const EP0_BUFFER: usize = 64;
const FIRST_BUFFER: usize = 128;
const BUFFER_ALIGN: usize = 64;
/// What a bulk endpoint moves between two interrupts, if there is room.
const FULL_SPEED_CHUNK: usize = 512;
const HIGH_SPEED_CHUNK: usize = 4096;
const FULL_SPEED_MAX_PACKET: usize = 64;
const HIGH_SPEED_MAX_PACKET: usize = 1024;
const EP0_MAX_PACKET: usize = 64;
const MAX_ENDPOINTS: usize = 16;
const SLOTS: usize = 2 * MAX_ENDPOINTS;
const EP0_IN: usize = 0;
const EP0_OUT: usize = 1;

const TX_FIFO_MIN_WORDS: usize = 16;
const SETUP_COUNT: u32 = 3;
const SPEED_HIGH: u32 = 0;
const SPEED_FULL_48MHZ: u32 = 3;
const BURST_INCR4: u32 = 3;
/// For both PHYs.
const TURNAROUND: u32 = 5;

const PENDING_RESET: u8 = 1 << 0;
const PENDING_SETUP: u8 = 1 << 1;
const PENDING_SUSPEND: u8 = 1 << 2;
const PENDING_RESUME: u8 = 1 << 3;

#[derive(Clone, Copy)]
struct Slot {
    buffer: usize,
    size: usize,
    max_packet: usize,
    tx_fifo: u32,
    tx_words: usize,
    /// Of an OUT transfer: the length it was started with, then received.
    length: usize,
}

const NO_SLOT: Slot = Slot { buffer: 0, size: 0, max_packet: 0, tx_fifo: 0, tx_words: 0, length: 0 };

struct State {
    pending: u8,
    /// Between a bus reset and the end of its speed detection.
    resetting: bool,
    speed: Speed,
    setup: [u8; 8],
    /// Whether EP0 is in the status stage, out and in.
    status_out: bool,
    status_in: bool,
    /// By slot: transfers done, endpoints open.
    done: u32,
    open: u32,
    /// Closed since the transfer began, even if open again.
    closed: u32,
    next_buffer: usize,
    rx_words: usize,
    /// The TX FIFOs are taken from the top of the FIFO memory down.
    tx_bottom: usize,
    next_tx_fifo: u32,
    slots: [Slot; SLOTS],
    memory: Memory,
}

// The memory is only accessed under the lock.
unsafe impl Send for State {}

/// The controller, and what its interrupt wakes. The SoC gives its interrupt
/// to `handler` with a pointer to it.
pub struct Controller {
    regs: Dwc2,
    parameters: Parameters,
    state: Spinlock<State>,
    events: Signal<()>,
    wakes: [Signal<()>; SLOTS],
}

fn slot(address: u8) -> usize {
    (address as usize & 0xf) * 2 + if address & 0x80 != 0 { 0 } else { 1 }
}

impl Controller {
    /// # Safety
    /// `address` must be that of a DWC2 made with `parameters`.
    pub const unsafe fn new(address: usize, parameters: Parameters) -> Self {
        assert!(parameters.endpoints <= MAX_ENDPOINTS);
        Self {
            regs: unsafe { Dwc2::new(address) },
            parameters,
            state: Spinlock::new(State {
                pending: 0,
                resetting: false,
                speed: Speed::Full,
                setup: [0; 8],
                status_out: false,
                status_in: false,
                done: 0,
                open: 0,
                closed: 0,
                next_buffer: FIRST_BUFFER,
                rx_words: 0,
                tx_bottom: 0,
                next_tx_fifo: 1,
                slots: [NO_SLOT; SLOTS],
                memory: Memory { cpu: ptr::null_mut(), dma: 0, len: 0 },
            }),
            events: Signal::new(),
            wakes: [const { Signal::new() }; SLOTS],
        }
    }

    /// Sets up the controller that the SoC has just reset and clocked, as a
    /// device that is not connected. From a thread. `memory` is at least 1 KB;
    /// 4 KB, or 16 KB at high speed, let a few bulk endpoints move several
    /// packets at once.
    pub fn init(&self, memory: Memory) -> Result<()> {
        let regs = self.regs;
        let phy = self.parameters.phy;
        assert!(memory.len >= FIRST_BUFFER + FULL_SPEED_CHUNK);
        self.state.with(|state| {
            state.memory = memory;
            state.pending = 0;
            state.resetting = false;
            state.open = 0;
            state.done = 0;
            state.slots = [NO_SLOT; SLOTS];
        });
        select_phy(regs, phy);
        reset_core(regs)?;
        regs.pcgcctl().write(|w| w.0 = 0);
        select_phy(regs, phy);
        regs.gusbcfg().modify(|w| w.set_turnaround(TURNAROUND));
        force_mode(regs, false);
        regs.dctl().modify(|w| w.set_soft_disconnect(true));
        // Without VBUS sensing, the core is told that VBUS is there.
        regs.gotgctl().modify(|w| {
            w.set_bvalid_override_en(true);
            w.set_bvalid_override(true);
        });
        regs.dcfg().modify(|w| {
            w.set_speed(if phy == Phy::Utmi16 { SPEED_HIGH } else { SPEED_FULL_48MHZ });
            w.set_stall_nonzero_status(true);
        });
        self.state.with(|state| self.reset_fifos(state));
        regs.gintsts().write(|w| w.0 = u32::MAX);
        regs.gintmsk().write(|w| {
            w.set_bus_reset(true);
            w.set_enumeration_done(true);
            w.set_suspend(true);
            w.set_wakeup(true);
            w.set_in_endpoints(true);
            w.set_out_endpoints(true);
        });
        regs.gahbcfg().write(|w| {
            w.set_burst(BURST_INCR4);
            w.set_dma_en(true);
            w.set_global_int_en(true);
        });
        Ok(())
    }

    pub fn connect(&self) {
        self.regs.dctl().modify(|w| w.set_soft_disconnect(false));
    }

    pub fn disconnect(&self) {
        self.regs.dctl().modify(|w| w.set_soft_disconnect(true));
        self.close_all();
    }

    pub async fn event(&self) -> Event {
        loop {
            let event = self.state.with(|state| {
                if state.pending & PENDING_RESET != 0 {
                    state.pending &= !PENDING_RESET;
                    return Some(Event::Reset(state.speed));
                }
                if state.pending & PENDING_SETUP != 0 {
                    state.pending &= !PENDING_SETUP;
                    return Some(Event::Setup(Setup::from_bytes(state.setup)));
                }
                for (flag, event) in [(PENDING_SUSPEND, Event::Suspend), (PENDING_RESUME, Event::Resume)] {
                    if state.pending & flag != 0 {
                        state.pending &= !flag;
                        return Some(event);
                    }
                }
                None
            });
            if let Some(event) = event {
                return event;
            }
            self.events.wait_async().await;
        }
    }

    pub async fn control_in(&self, data: &[u8], zlp: bool) -> Result<()> {
        let mut offset = 0;
        loop {
            let len = (data.len() - offset).min(EP0_MAX_PACKET);
            self.start_ep0(EP0_IN, |state| {
                state.status_in = false;
                copy_in(state.memory, EP0_BUFFER, &data[offset..offset + len]);
                self.start_in(state, 0, EP0_BUFFER, len, 1);
            })?;
            self.wait(EP0_IN, ep0_aborted).await?;
            offset += len;
            if len == 0 || (offset == data.len() && !(zlp && len == EP0_MAX_PACKET)) {
                break;
            }
        }
        // The status stage. A SETUP may come instead, so it goes where those do.
        self.start_ep0(EP0_OUT, |state| {
            state.status_out = true;
            self.start_out(state, 0, SETUP_BUFFER, EP0_MAX_PACKET, 1);
        })
    }

    pub async fn control_out(&self, buffer: &mut [u8]) -> Result<usize> {
        let mut received = 0;
        while received < buffer.len() {
            self.start_ep0(EP0_OUT, |state| {
                state.status_out = false;
                self.start_out(state, 0, EP0_BUFFER, EP0_MAX_PACKET, 1);
            })?;
            self.wait(EP0_OUT, ep0_aborted).await?;
            let (len, take) = self.state.with(|state| {
                let len = state.slots[EP0_OUT].length;
                let take = len.min(buffer.len() - received);
                copy_out(state.memory, EP0_BUFFER, &mut buffer[received..received + take]);
                (len, take)
            });
            received += take;
            if len < EP0_MAX_PACKET {
                break;
            }
        }
        Ok(received)
    }

    pub fn control_ack(&self) {
        let _ = self.start_ep0(EP0_IN, |state| {
            state.status_in = true;
            self.start_in(state, 0, EP0_BUFFER, 0, 1);
        });
    }

    pub fn control_stall(&self) {
        self.state.with(|state| {
            if !ep0_aborted(state, EP0_IN) {
                // The next SETUP clears both.
                self.regs.diepctl(0).modify(|w| w.set_stall(true));
                self.regs.doepctl(0).modify(|w| w.set_stall(true));
                self.arm_setup(state);
            }
        });
    }

    /// The core takes it after the status stage by itself.
    pub fn set_address(&self, address: u8) {
        self.regs.dcfg().modify(|w| w.set_address(address.into()));
    }

    /// `Unsupported` for isochronous endpoints and more than one packet in a
    /// microframe, or without FIFO or DMA memory left for it.
    pub fn open(&self, address: u8, kind: EndpointType, max_packet: u16) -> Result<()> {
        let n = address as usize & 0x7f;
        let max_packet = usize::from(max_packet);
        if n == 0 || n >= self.parameters.endpoints || kind == EndpointType::Control || max_packet == 0 {
            return Err(Error::InvalidArgument);
        }
        let index = slot(address);
        let input = address & 0x80 != 0;
        self.state.with(|state| {
            let (limit, chunk) = if state.speed == Speed::High {
                (HIGH_SPEED_MAX_PACKET, HIGH_SPEED_CHUNK)
            } else {
                (FULL_SPEED_MAX_PACKET, FULL_SPEED_CHUNK)
            };
            if kind == EndpointType::Isochronous || max_packet > limit {
                return Err(Error::Unsupported);
            }
            let mut entry = state.slots[index];
            if entry.size < max_packet {
                let chunk = if kind == EndpointType::Bulk { chunk } else { max_packet };
                let left = state.memory.len - state.next_buffer;
                let size = [chunk, max_packet]
                    .map(|size| size.next_multiple_of(BUFFER_ALIGN))
                    .into_iter()
                    .find(|&size| size <= left)
                    .ok_or(Error::Unsupported)?;
                entry.buffer = state.next_buffer;
                entry.size = size;
                state.next_buffer += size;
            }
            let words = max_packet.div_ceil(4);
            if input && entry.tx_words < words {
                if state.next_tx_fifo as usize >= self.parameters.tx_fifos {
                    return Err(Error::Unsupported);
                }
                let one = words.max(TX_FIFO_MIN_WORDS);
                let twice = if kind == EndpointType::Bulk { 2 * words } else { one };
                let words = [twice.max(one), one]
                    .into_iter()
                    .find(|&words| state.rx_words + words <= state.tx_bottom)
                    .ok_or(Error::Unsupported)?;
                state.tx_bottom -= words;
                entry.tx_fifo = state.next_tx_fifo;
                entry.tx_words = words;
                state.next_tx_fifo += 1;
                self.regs.dieptxf(entry.tx_fifo as usize).write(|w| {
                    w.set_start(state.tx_bottom as u32);
                    w.set_words(words as u32);
                });
            }
            if !input {
                let needed = self.rx_words_for(max_packet);
                if needed > state.rx_words {
                    if needed > state.tx_bottom {
                        return Err(Error::Unsupported);
                    }
                    state.rx_words = needed;
                    self.regs.grxfsiz().write(|w| w.0 = needed as u32);
                }
            }
            entry.max_packet = max_packet;
            state.slots[index] = entry;
            let control = if input { self.regs.diepctl(n) } else { self.regs.doepctl(n) };
            control.write(|w| {
                w.set_max_packet(max_packet as u32);
                w.set_active(true);
                w.set_kind(kind as u32);
                w.set_data0(true);
                w.set_tx_fifo(entry.tx_fifo);
                w.set_set_nak(true);
            });
            state.open |= 1 << index;
            state.done &= !(1 << index);
            self.regs.daintmsk().modify(|w| w.0 |= daint_bit(address));
            Ok(())
        })
    }

    pub fn close(&self, address: u8) {
        let n = address as usize & 0x7f;
        if n == 0 || n >= self.parameters.endpoints {
            return;
        }
        let index = slot(address);
        self.state.with(|state| self.close_endpoint(state, address));
        self.wakes[index].signal(());
    }

    fn close_all(&self) {
        for n in 1..self.parameters.endpoints as u8 {
            self.close(0x80 | n);
            self.close(n);
        }
    }

    pub fn set_stall(&self, address: u8, stall: bool) {
        let n = address as usize & 0x7f;
        if n == 0 || n >= self.parameters.endpoints {
            return;
        }
        let control = if address & 0x80 != 0 { self.regs.diepctl(n) } else { self.regs.doepctl(n) };
        self.state.with(|_| {
            control.modify(|w| {
                w.set_stall(stall);
                if !stall {
                    w.set_data0(true);
                }
            });
        });
    }

    pub fn is_stalled(&self, address: u8) -> bool {
        let n = address as usize & 0x7f;
        if n == 0 || n >= self.parameters.endpoints {
            return false;
        }
        let control = if address & 0x80 != 0 { self.regs.diepctl(n) } else { self.regs.doepctl(n) };
        control.read().stall()
    }

    pub async fn write(&self, address: u8, data: &[u8], zlp: bool) -> Result<()> {
        let n = address as usize & 0x7f;
        let index = slot(address);
        if address & 0x80 == 0 || n == 0 || n >= self.parameters.endpoints {
            return Err(Error::InvalidArgument);
        }
        self.state.with(|state| state.closed &= !(1 << index));
        let mut offset = 0;
        loop {
            let started = self.state.with(|state| {
                if endpoint_aborted(state, index) {
                    return Err(Error::Closed);
                }
                // Also while the interrupt has not taken the end of the last one.
                if self.regs.diepctl(n).read().enable() || self.regs.diepint(n).read().complete() {
                    return Ok(None);
                }
                let entry = state.slots[index];
                let len = (data.len() - offset).min(entry.size);
                // Whole packets, but for the end of the data.
                let len = if offset + len < data.len() { len - len % entry.max_packet } else { len };
                state.done &= !(1 << index);
                copy_in(state.memory, entry.buffer, &data[offset..offset + len]);
                self.start_in(state, n, entry.buffer, len, len.div_ceil(entry.max_packet).max(1));
                Ok(Some((len, len != 0 && len % entry.max_packet == 0)))
            })?;
            self.wait(index, endpoint_aborted).await?;
            let Some((len, full)) = started else { continue };
            offset += len;
            if len == 0 || (offset == data.len() && !(zlp && full)) {
                return Ok(());
            }
        }
    }

    pub async fn read(&self, address: u8, buffer: &mut [u8]) -> Result<usize> {
        let n = address as usize & 0x7f;
        let index = slot(address);
        if address & 0x80 != 0 || n == 0 || n >= self.parameters.endpoints || buffer.is_empty() {
            return Err(Error::InvalidArgument);
        }
        let max_packet = self.state.with(|state| {
            state.closed &= !(1 << index);
            state.slots[index].max_packet
        });
        if max_packet == 0 {
            return Err(Error::Closed);
        }
        if !buffer.len().is_multiple_of(max_packet) {
            return Err(Error::InvalidArgument);
        }
        let mut received = 0;
        while received < buffer.len() {
            let started = self.state.with(|state| {
                if endpoint_aborted(state, index) {
                    return Err(Error::Closed);
                }
                if self.regs.doepctl(n).read().enable() || self.regs.doepint(n).read().complete() {
                    return Ok(None);
                }
                let entry = state.slots[index];
                let len = (buffer.len() - received).min(entry.size - entry.size % max_packet);
                state.done &= !(1 << index);
                self.start_out(state, n, entry.buffer, len, len / max_packet);
                Ok(Some(len))
            })?;
            self.wait(index, endpoint_aborted).await?;
            // What a dropped future started is thrown away.
            let Some(wanted) = started else { continue };
            let len = self.state.with(|state| {
                let entry = state.slots[index];
                let len = entry.length.min(wanted);
                copy_out(state.memory, entry.buffer, &mut buffer[received..received + len]);
                len
            });
            received += len;
            if len < wanted {
                break;
            }
        }
        Ok(received)
    }

    /// In one critical section with the interrupt, so that a SETUP or a reset
    /// cannot come between the check and the start.
    fn start_ep0(&self, slot: usize, start: impl FnOnce(&mut State)) -> Result<()> {
        self.state.with(|state| {
            if ep0_aborted(state, slot) {
                return Err(Error::Closed);
            }
            state.done &= !(1 << slot);
            start(state);
            Ok(())
        })
    }

    async fn wait(&self, slot: usize, aborted: fn(&State, usize) -> bool) -> Result<()> {
        loop {
            let done = self.state.with(|state| {
                if state.done & (1 << slot) != 0 {
                    state.done &= !(1 << slot);
                    Some(Ok(()))
                } else if aborted(state, slot) {
                    Some(Err(Error::Closed))
                } else {
                    None
                }
            });
            if let Some(done) = done {
                return done;
            }
            self.wakes[slot].wait_async().await;
        }
    }

    fn start_in(&self, state: &State, n: usize, buffer: usize, len: usize, packets: usize) {
        fence(Ordering::SeqCst);
        self.regs.dieptsiz(n).write(|w| {
            w.set_bytes(len as u32);
            w.set_packets(packets as u32);
        });
        self.regs.diepdma(n).write(|w| w.0 = state.memory.dma + buffer as u32);
        self.regs.diepctl(n).modify(|w| {
            w.set_clear_nak(true);
            w.set_enable(true);
        });
    }

    fn start_out(&self, state: &mut State, n: usize, buffer: usize, len: usize, packets: usize) {
        state.slots[2 * n + 1].length = len;
        fence(Ordering::SeqCst);
        self.regs.doeptsiz(n).write(|w| {
            w.set_bytes(len as u32);
            w.set_packets(packets as u32);
            if n == 0 {
                w.set_count(SETUP_COUNT);
            }
        });
        self.regs.doepdma(n).write(|w| w.0 = state.memory.dma + buffer as u32);
        self.regs.doepctl(n).modify(|w| {
            w.set_active(true);
            w.set_clear_nak(true);
            w.set_enable(true);
        });
    }

    /// Lets EP0 take a SETUP, unless it is already taking something.
    fn arm_setup(&self, state: &State) {
        if self.regs.doepctl(0).read().enable() {
            return;
        }
        self.regs.doeptsiz(0).write(|w| w.set_count(SETUP_COUNT));
        self.regs.doepdma(0).write(|w| w.0 = state.memory.dma + SETUP_BUFFER as u32);
        self.regs.doepctl(0).modify(|w| {
            w.set_active(true);
            w.set_enable(true);
        });
    }

    fn rx_words_for(&self, max_packet: usize) -> usize {
        // SETUP packets, two of the largest packet, and the status of each.
        14 + 2 * (max_packet.div_ceil(4) + 1) + 2 * self.parameters.endpoints
    }

    /// Divides the FIFO memory anew: RX, the TX FIFO of EP0, and at the top the
    /// DMA addresses of the endpoints.
    fn reset_fifos(&self, state: &mut State) {
        flush_tx(self.regs, ALL_TX_FIFOS);
        flush_rx(self.regs);
        let top = self.parameters.fifo_words - 2 * self.parameters.endpoints;
        state.rx_words = self.rx_words_for(EP0_MAX_PACKET);
        state.tx_bottom = top - TX_FIFO_MIN_WORDS;
        state.next_tx_fifo = 1;
        state.next_buffer = FIRST_BUFFER;
        state.slots = [NO_SLOT; SLOTS];
        self.regs.gdfifocfg().write(|w| w.0 = (top as u32) << 16 | top as u32);
        self.regs.grxfsiz().write(|w| w.0 = state.rx_words as u32);
        self.regs.gnptxfsiz().write(|w| {
            w.set_start(state.tx_bottom as u32);
            w.set_words(TX_FIFO_MIN_WORDS as u32);
        });
    }

    /// Ends what the endpoint does, so that the DMA no longer touches its
    /// buffer.
    fn disable_in(&self, n: usize) {
        let regs = self.regs;
        if !regs.diepctl(n).read().enable() {
            return;
        }
        regs.diepctl(n).modify(|w| w.set_set_nak(true));
        settle("NAKing an IN endpoint", || regs.diepint(n).read().in_nak_effective());
        regs.diepctl(n).modify(|w| {
            w.set_set_nak(true);
            w.set_disable(true);
        });
        settle("disabling an IN endpoint", || regs.diepint(n).read().disabled());
        regs.diepint(n).write(|w| {
            w.set_disabled(true);
            w.set_in_nak_effective(true);
        });
    }

    fn disable_out(&self, n: usize) {
        let regs = self.regs;
        if !regs.doepctl(n).read().enable() {
            return;
        }
        regs.dctl().modify(|w| w.set_set_out_nak(true));
        settle("NAKing the OUT endpoints", || regs.gintsts().read().out_nak_effective());
        regs.doepctl(n).modify(|w| {
            w.set_set_nak(true);
            w.set_disable(true);
        });
        settle("disabling an OUT endpoint", || regs.doepint(n).read().disabled());
        regs.doepint(n).write(|w| w.set_disabled(true));
        regs.dctl().modify(|w| w.set_clear_out_nak(true));
    }

    fn close_endpoint(&self, state: &mut State, address: u8) {
        let n = address as usize & 0x7f;
        let index = slot(address);
        if state.open & (1 << index) == 0 {
            return;
        }
        self.regs.daintmsk().modify(|w| w.0 &= !daint_bit(address));
        if address & 0x80 != 0 {
            self.disable_in(n);
            flush_tx(self.regs, state.slots[index].tx_fifo);
            self.regs.diepctl(n).write(|w| w.set_set_nak(true));
            self.regs.diepint(n).write(|w| w.0 = u32::MAX);
        } else {
            self.disable_out(n);
            self.regs.doepctl(n).write(|w| w.set_set_nak(true));
            self.regs.doepint(n).write(|w| w.0 = u32::MAX);
        }
        state.open &= !(1 << index);
        state.closed |= 1 << index;
    }

    fn bus_reset(&self, state: &mut State) {
        let regs = self.regs;
        for n in 1..self.parameters.endpoints as u8 {
            self.close_endpoint(state, 0x80 | n);
            self.close_endpoint(state, n);
        }
        self.disable_in(0);
        state.pending = 0;
        state.resetting = true;
        state.done = 0;
        state.status_in = false;
        state.status_out = false;
        regs.daintmsk().write(|w| w.0 = daint_bit(0x80) | daint_bit(0));
        regs.diepmsk().write(|w| w.set_complete(true));
        regs.doepmsk().write(|w| {
            w.set_complete(true);
            w.set_setup_done(true);
        });
        self.reset_fifos(state);
        regs.dcfg().modify(|w| w.set_address(0));
        // EP0's size of 64 is 0.
        regs.diepctl(0).modify(|w| w.set_max_packet(0));
        regs.doepctl(0).modify(|w| w.set_max_packet(0));
        self.arm_setup(state);
    }

    /// A SETUP ends the transfer before it.
    fn take_setup(&self, state: &mut State) {
        // Where the DMA is after the packet.
        let end = self.regs.doepdma(0).read().0.wrapping_sub(state.memory.dma) as usize;
        let mut setup = [0; 8];
        if (8..=state.memory.len).contains(&end) {
            copy_out(state.memory, end - 8, &mut setup);
        } else {
            devkit::error!("USB: a SETUP outside the DMA memory");
        }
        state.setup = setup;
        state.pending |= PENDING_SETUP;
        state.status_in = false;
        state.status_out = false;
        self.disable_in(0);
        // Without a data stage, nothing else arms EP0 before the next one.
        if setup[6] == 0 && setup[7] == 0 {
            self.arm_setup(state);
        }
    }

    fn out_endpoint(&self, state: &mut State, n: usize, wake: &mut u32) {
        let status = self.regs.doepint(n).read();
        self.regs.doepint(n).write(|w| *w = status);
        if n == 0 && status.setup_done() {
            self.take_setup(state);
            *wake |= 1 << EP0_IN | 1 << EP0_OUT;
            return;
        }
        if status.complete() && !status.setup_received() && !status.status_phase() {
            let index = 2 * n + 1;
            let left = self.regs.doeptsiz(n).read().bytes() as usize;
            state.slots[index].length = state.slots[index].length.saturating_sub(left);
            state.done |= 1 << index;
            *wake |= 1 << index;
            if n == 0 && state.status_out {
                state.status_out = false;
                self.arm_setup(state);
            }
        }
    }

    fn in_endpoint(&self, state: &mut State, n: usize, wake: &mut u32) {
        let status = self.regs.diepint(n).read();
        self.regs.diepint(n).write(|w| *w = status);
        if status.complete() {
            let index = 2 * n;
            state.done |= 1 << index;
            *wake |= 1 << index;
            if n == 0 && state.status_in {
                state.status_in = false;
                self.arm_setup(state);
            }
        }
    }
}

fn daint_bit(address: u8) -> u32 {
    let n = u32::from(address & 0x7f);
    if address & 0x80 != 0 { 1 << n } else { 1 << (16 + n) }
}

fn ep0_aborted(state: &State, _slot: usize) -> bool {
    state.resetting || state.pending & (PENDING_RESET | PENDING_SETUP) != 0
}

fn endpoint_aborted(state: &State, slot: usize) -> bool {
    state.open & !state.closed & (1 << slot) == 0
}

fn copy_in(memory: Memory, offset: usize, data: &[u8]) {
    assert!(offset + data.len() <= memory.len);
    unsafe { ptr::copy_nonoverlapping(data.as_ptr(), memory.cpu.add(offset), data.len()) };
}

fn copy_out(memory: Memory, offset: usize, data: &mut [u8]) {
    assert!(offset + data.len() <= memory.len);
    fence(Ordering::SeqCst);
    unsafe { ptr::copy_nonoverlapping(memory.cpu.add(offset), data.as_mut_ptr(), data.len()) };
}

/// # Safety
/// `controller` must point to the `Controller` of the interrupt.
pub unsafe fn handler(controller: *mut ()) {
    let this = unsafe { &*controller.cast::<Controller>() };
    let regs = this.regs;
    let mut wake = 0u32;
    let mut event = false;
    this.state.with(|state| {
        let ints = Gint(regs.gintsts().read().0 & regs.gintmsk().read().0);
        if ints.bus_reset() {
            regs.gintsts().write(|w| w.set_bus_reset(true));
            this.bus_reset(state);
            wake = u32::MAX;
        }
        if ints.enumeration_done() {
            regs.gintsts().write(|w| w.set_enumeration_done(true));
            state.speed = if regs.dsts().read().speed() == 0 { Speed::High } else { Speed::Full };
            state.resetting = false;
            state.pending |= PENDING_RESET;
            event = true;
        }
        if ints.suspend() {
            regs.gintsts().write(|w| w.set_suspend(true));
            state.pending |= PENDING_SUSPEND;
            event = true;
        }
        if ints.wakeup() {
            regs.gintsts().write(|w| w.set_wakeup(true));
            state.pending |= PENDING_RESUME;
            event = true;
        }
        if ints.in_endpoints() || ints.out_endpoints() {
            let daint = regs.daint().read().0 & regs.daintmsk().read().0;
            // IN first: a status stage ends before the SETUP after it.
            for n in 0..this.parameters.endpoints {
                if daint & (1 << n) != 0 {
                    this.in_endpoint(state, n, &mut wake);
                }
            }
            for n in 0..this.parameters.endpoints {
                if daint & (1 << (16 + n)) != 0 {
                    this.out_endpoint(state, n, &mut wake);
                }
            }
            event |= state.pending & PENDING_SETUP != 0;
        }
    });
    for (slot, signal) in this.wakes.iter().enumerate() {
        if wake & (1 << slot) != 0 {
            signal.signal(());
        }
    }
    if event {
        this.events.signal(());
    }
}
