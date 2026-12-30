/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB controller as a full-speed device.
 */

pub mod regs;

use core::ptr::with_exposed_provenance_mut;

use devkit::hal::usb::{EndpointType, Event, Setup, Speed};
use devkit::hal::{Error, Result};
use devkit::reg::{RW, Reg};
use devkit::sync::{Signal, Spinlock};
use regs::BufferControl;

use crate::AliasBits;

const DPRAM_SIZE: usize = 0x1000;
const EP0_BUFFER: usize = 0x100;
const FIRST_BUFFER: u16 = 0x180;
const BUFFER_ALIGN: u16 = 64;
const EP0_MAX_PACKET: usize = 64;
const MAX_PACKET: u16 = 64;
const MAX_ISOCHRONOUS_PACKET: u16 = 1023;
const USB_CLOCK_HZ: u32 = 48_000_000;
const SLOTS: usize = 32;
const EP0_IN: usize = 0;
const EP0_OUT: usize = 1;

const PENDING_RESET: u8 = 1 << 0;
const PENDING_SETUP: u8 = 1 << 1;
const PENDING_SUSPEND: u8 = 1 << 2;
const PENDING_RESUME: u8 = 1 << 3;

#[derive(Clone, Copy)]
struct Slot {
    buffer: u16,
    size: u16,
    max_packet: u16,
}

struct State {
    pending: u8,
    /// By slot: transfers done, endpoints open, the next DATA PID being DATA1.
    done: u32,
    open: u32,
    pid: u32,
    /// Closed since the transfer began, even if open again.
    closed: u32,
    address: Option<u8>,
    next_buffer: u16,
    slots: [Slot; SLOTS],
}

/// The controller, and what its interrupt wakes. The SoC gives its interrupt
/// to `handler` with a pointer to it.
pub struct Controller {
    regs: regs::Usb,
    dpram: regs::Dpram,
    dpram_address: usize,
    /// Of clk_sys, for one of clk_usb.
    available_delay: u32,
    state: Spinlock<State>,
    events: Signal<()>,
    wakes: [Signal<()>; SLOTS],
}

fn slot(address: u8) -> usize {
    (address as usize & 0xf) * 2 + if address & 0x80 != 0 { 0 } else { 1 }
}

impl Controller {
    /// # Safety
    /// `regs` and `dpram` must be the addresses of the controller's registers
    /// and its DPSRAM. `sys_clock_hz` is that of clk_sys.
    pub const unsafe fn new(regs: usize, dpram: usize, sys_clock_hz: u32) -> Self {
        Self {
            regs: unsafe { regs::Usb::new(regs) },
            dpram: unsafe { regs::Dpram::new(dpram) },
            dpram_address: dpram,
            available_delay: sys_clock_hz.div_ceil(USB_CLOCK_HZ),
            state: Spinlock::new(State {
                pending: 0,
                done: 0,
                open: 0,
                pid: 0,
                closed: 0,
                address: None,
                next_buffer: FIRST_BUFFER,
                slots: [Slot { buffer: 0, size: 0, max_packet: 0 }; SLOTS],
            }),
            events: Signal::new(),
            wakes: [const { Signal::new() }; SLOTS],
        }
    }

    /// Sets up the controller that the SoC has just reset, clocked at 48 MHz,
    /// as a device that is not connected.
    pub fn init(&self) {
        for offset in (0..DPRAM_SIZE).step_by(4) {
            unsafe { with_exposed_provenance_mut::<u32>(self.dpram_address + offset).write_volatile(0) };
        }
        self.state.with(|state| {
            state.pending = 0;
            state.done = 0;
            state.open = 0;
            state.address = None;
            state.next_buffer = FIRST_BUFFER;
        });
        self.regs.usb_muxing().write(|w| {
            w.set_to_phy(true);
            w.set_softcon(true);
        });
        // Without a VBUS detect circuit, the controller is told that VBUS is there.
        self.regs.usb_pwr().write(|w| {
            w.set_vbus_detect(true);
            w.set_vbus_detect_override_en(true);
        });
        // A write rather than a modify: it also clears PHY_ISO where there is
        // one, which is set from reset and keeps the PHY isolated.
        self.regs.main_ctrl().write(|w| w.set_controller_en(true));
        self.regs.sie_ctrl().write(|w| w.set_ep0_int_1buf(true));
        self.regs.inte().write(|w| {
            w.set_buff_status(true);
            w.set_bus_reset(true);
            w.set_dev_suspend(true);
            w.set_dev_resume_from_host(true);
            w.set_setup_req(true);
        });
    }

    pub fn connect(&self) {
        self.regs.sie_ctrl().set_bits(|w| w.set_pullup_en(true));
    }

    pub fn disconnect(&self) {
        self.regs.sie_ctrl().clear_bits(|w| w.set_pullup_en(true));
        for n in 1..16 {
            self.close(0x80 | n);
            self.close(n);
        }
    }

    pub async fn event(&self) -> Event {
        loop {
            let event = self.state.with(|state| {
                if state.pending & PENDING_RESET != 0 {
                    state.pending = 0;
                    state.next_buffer = FIRST_BUFFER;
                    for slot in &mut state.slots {
                        slot.size = 0;
                    }
                    return Some(Event::Reset(Speed::Full));
                }
                if state.pending & PENDING_SETUP != 0 {
                    state.pending &= !PENDING_SETUP;
                    let low = self.dpram.setup(0).read().to_le_bytes();
                    let high = self.dpram.setup(1).read().to_le_bytes();
                    let mut bytes = [0; 8];
                    bytes[..4].copy_from_slice(&low);
                    bytes[4..].copy_from_slice(&high);
                    return Some(Event::Setup(Setup::from_bytes(bytes)));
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
                if event == Event::Reset(Speed::Full) {
                    for n in 1..16 {
                        self.close(0x80 | n);
                        self.close(n);
                    }
                }
                return event;
            }
            self.events.wait_async().await;
        }
    }

    pub async fn control_in(&self, data: &[u8], zlp: bool) -> Result<()> {
        let mut pid = true;
        let mut offset = 0;
        loop {
            let len = (data.len() - offset).min(EP0_MAX_PACKET);
            self.start_ep0(EP0_IN, |this| {
                this.copy_in(EP0_BUFFER, &data[offset..offset + len]);
                buffer_control(len, true, pid)
            })?;
            self.wait(EP0_IN, ep0_aborted).await?;
            pid = !pid;
            offset += len;
            if len == 0 || (offset == data.len() && !(zlp && len == EP0_MAX_PACKET)) {
                break;
            }
        }
        self.start_ep0(EP0_OUT, |_| buffer_control(EP0_MAX_PACKET, false, true))
    }

    pub async fn control_out(&self, buffer: &mut [u8]) -> Result<usize> {
        let mut pid = true;
        let mut received = 0;
        while received < buffer.len() {
            self.start_ep0(EP0_OUT, |_| buffer_control(EP0_MAX_PACKET, false, pid))?;
            self.wait(EP0_OUT, ep0_aborted).await?;
            pid = !pid;
            let len = self.dpram.ep_out_buffer_control(0).read().length() as usize;
            let take = len.min(buffer.len() - received);
            self.copy_out(EP0_BUFFER, &mut buffer[received..received + take]);
            received += take;
            if len < EP0_MAX_PACKET {
                break;
            }
        }
        Ok(received)
    }

    pub fn control_ack(&self) {
        let _ = self.start_ep0(EP0_IN, |_| buffer_control(0, true, true));
    }

    pub fn control_stall(&self) {
        self.state.with(|state| {
            if !ep0_aborted(state, EP0_IN) {
                self.regs.ep_stall_arm().set_bits(|w| {
                    w.set_ep0_in(true);
                    w.set_ep0_out(true);
                });
                for control in [self.dpram.ep_in_buffer_control(0), self.dpram.ep_out_buffer_control(0)] {
                    control.write(|w| w.set_stall(true));
                }
            }
        });
    }

    pub fn set_address(&self, address: u8) {
        self.state.with(|state| state.address = Some(address));
    }

    pub fn open(&self, address: u8, kind: EndpointType, max_packet: u16) -> Result<()> {
        let n = address as usize & 0x7f;
        let limit = if kind == EndpointType::Isochronous { MAX_ISOCHRONOUS_PACKET } else { MAX_PACKET };
        if n == 0 || n >= 16 || kind == EndpointType::Control || max_packet == 0 {
            return Err(Error::InvalidArgument);
        }
        if max_packet > limit {
            return Err(Error::Unsupported);
        }
        let slot = slot(address);
        self.state.with(|state| {
            let entry = &mut state.slots[slot];
            if entry.size < max_packet {
                let size = max_packet.next_multiple_of(BUFFER_ALIGN);
                if state.next_buffer as usize + size as usize > DPRAM_SIZE {
                    return Err(Error::Unsupported);
                }
                entry.buffer = state.next_buffer;
                entry.size = size;
                state.next_buffer += size;
            }
            entry.max_packet = max_packet;
            self.buffer_control(slot).write(|w| w.0 = 0);
            self.endpoint_control(address).write(|w| {
                w.set_buffer_address(entry.buffer.into());
                w.set_endpoint_type(kind as u32);
                w.set_interrupt_per_buff(true);
                w.set_enable(true);
            });
            state.open |= 1 << slot;
            state.pid &= !(1 << slot);
            state.done &= !(1 << slot);
            Ok(())
        })
    }

    pub fn close(&self, address: u8) {
        let n = address as usize & 0x7f;
        if n == 0 || n >= 16 {
            return;
        }
        let slot = slot(address);
        self.state.with(|state| {
            self.endpoint_control(address).write(|w| w.0 = 0);
            self.buffer_control(slot).write(|w| w.0 = 0);
            state.open &= !(1 << slot);
            state.closed |= 1 << slot;
        });
        self.wakes[slot].signal(());
    }

    pub fn set_stall(&self, address: u8, stall: bool) {
        let n = address as usize & 0x7f;
        if n == 0 || n >= 16 {
            return;
        }
        let slot = slot(address);
        self.state.with(|state| {
            let control = self.buffer_control(slot);
            let mut value = control.read();
            value.set_stall(stall);
            if stall {
                control.write(|w| *w = value);
                return;
            }
            state.pid &= !(1 << slot);
            if value.available() {
                value.set_pid(false);
                value.set_available(false);
                state.pid |= 1 << slot;
                self.arm(control, value);
            } else {
                control.write(|w| w.0 = 0);
            }
        });
        self.wakes[slot].signal(());
    }

    pub fn is_stalled(&self, address: u8) -> bool {
        let n = address as usize & 0x7f;
        n != 0 && n < 16 && self.buffer_control(slot(address)).read().stall()
    }

    pub async fn write(&self, address: u8, data: &[u8], zlp: bool) -> Result<()> {
        let slot = slot(address);
        if address & 0x80 == 0 {
            return Err(Error::InvalidArgument);
        }
        self.state.with(|state| state.closed &= !(1 << slot));
        let mut offset = 0;
        loop {
            let len = self.start(slot, |this, entry| {
                let len = (data.len() - offset).min(entry.max_packet.into());
                this.copy_in(entry.buffer.into(), &data[offset..offset + len]);
                (len, true)
            });
            let len = match len? {
                Some(len) => len,
                None => {
                    self.wait(slot, endpoint_aborted).await?;
                    continue;
                }
            };
            self.wait(slot, endpoint_aborted).await?;
            offset += len;
            let full = self.state.with(|state| len == state.slots[slot].max_packet as usize);
            if len == 0 || (offset == data.len() && !(zlp && full)) {
                return Ok(());
            }
        }
    }

    pub async fn read(&self, address: u8, buffer: &mut [u8]) -> Result<usize> {
        let slot = slot(address);
        let max_packet = self.state.with(|state| {
            state.closed &= !(1 << slot);
            state.slots[slot].max_packet as usize
        });
        if address & 0x80 != 0 || max_packet == 0 || buffer.is_empty() || !buffer.len().is_multiple_of(max_packet) {
            return Err(if max_packet == 0 { Error::Closed } else { Error::InvalidArgument });
        }
        let mut received = 0;
        while received < buffer.len() {
            match self.start(slot, |_, entry| (entry.max_packet.into(), false))? {
                Some(_) => {}
                None => {
                    self.wait(slot, endpoint_aborted).await?;
                    continue;
                }
            }
            self.wait(slot, endpoint_aborted).await?;
            let len = (self.buffer_control(slot).read().length() as usize).min(max_packet);
            let buffer_offset = self.state.with(|state| state.slots[slot].buffer as usize);
            self.copy_out(buffer_offset, &mut buffer[received..received + len]);
            received += len;
            if len < max_packet {
                break;
            }
        }
        Ok(received)
    }

    /// In one critical section with the interrupt, so that a SETUP or a reset
    /// cannot come between the check and the arming.
    fn start_ep0(&self, slot: usize, fill: impl FnOnce(&Self) -> BufferControl) -> Result<()> {
        self.state.with(|state| {
            if ep0_aborted(state, slot) {
                return Err(Error::Closed);
            }
            state.done &= !(1 << slot);
            self.arm(self.buffer_control(slot), fill(self));
            Ok(())
        })
    }

    /// `fill` returns the length and whether the buffer holds data to send.
    /// `None` while the controller still has the one before.
    fn start(&self, slot: usize, fill: impl FnOnce(&Self, Slot) -> (usize, bool)) -> Result<Option<usize>> {
        self.state.with(|state| {
            if endpoint_aborted(state, slot) {
                return Err(Error::Closed);
            }
            let control = self.buffer_control(slot);
            if control.read().available() {
                return Ok(None);
            }
            state.done &= !(1 << slot);
            let (len, full) = fill(self, state.slots[slot]);
            self.arm(control, buffer_control(len, full, state.pid & (1 << slot) != 0));
            state.pid ^= 1 << slot;
            Ok(Some(len))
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

    /// The controller reads the other bits as AVAILABLE is set: they go first,
    /// at least one clk_usb before it.
    fn arm(&self, control: Reg<BufferControl, RW>, value: BufferControl) {
        control.write(|w| *w = value);
        for _ in 0..self.available_delay {
            core::hint::spin_loop();
        }
        control.write(|w| {
            *w = value;
            w.set_available(true);
        });
    }

    fn buffer_control(&self, slot: usize) -> Reg<BufferControl, RW> {
        if slot % 2 == 0 {
            self.dpram.ep_in_buffer_control(slot / 2)
        } else {
            self.dpram.ep_out_buffer_control(slot / 2)
        }
    }

    fn endpoint_control(&self, address: u8) -> Reg<regs::EpControl, RW> {
        let n = address as usize & 0xf;
        if address & 0x80 != 0 { self.dpram.ep_in_control(n) } else { self.dpram.ep_out_control(n) }
    }

    fn copy_in(&self, offset: usize, data: &[u8]) {
        let base = with_exposed_provenance_mut::<u8>(self.dpram_address + offset);
        for (i, &byte) in data.iter().enumerate() {
            unsafe { base.add(i).write_volatile(byte) };
        }
    }

    fn copy_out(&self, offset: usize, data: &mut [u8]) {
        let base = with_exposed_provenance_mut::<u8>(self.dpram_address + offset);
        for (i, byte) in data.iter_mut().enumerate() {
            *byte = unsafe { base.add(i).read_volatile() };
        }
    }
}

fn buffer_control(len: usize, full: bool, pid: bool) -> BufferControl {
    let mut value = BufferControl::default();
    value.set_length(len as u32);
    value.set_full(full);
    value.set_pid(pid);
    value
}

fn ep0_aborted(state: &State, _slot: usize) -> bool {
    state.pending & (PENDING_RESET | PENDING_SETUP) != 0
}

fn endpoint_aborted(state: &State, slot: usize) -> bool {
    state.open & !state.closed & (1 << slot) == 0
}

/// # Safety
/// `controller` must point to the `Controller` of the interrupt.
pub unsafe fn handler(controller: *mut ()) {
    let this = unsafe { &*controller.cast::<Controller>() };
    let ints = this.regs.ints().read();
    let mut wake = 0u32;
    let mut event = false;
    this.state.with(|state| {
        if ints.setup_req() {
            this.regs.sie_status().write(|w| w.set_setup_rec(true));
            // A SETUP ends the transfer before it, and clears the stall of EP0.
            this.dpram.ep_in_buffer_control(0).write(|w| w.0 = 0);
            this.dpram.ep_out_buffer_control(0).write(|w| w.0 = 0);
            state.pending |= PENDING_SETUP;
            wake |= 1 << EP0_IN | 1 << EP0_OUT;
            event = true;
        }
        if ints.buff_status() {
            let done = this.regs.buff_status().read().0;
            this.regs.buff_status().write(|w| w.0 = done);
            if done & (1 << EP0_IN) != 0
                && let Some(address) = state.address.take()
            {
                this.regs.addr_endp().write(|w| w.set_address(address.into()));
            }
            state.done |= done;
            wake |= done;
        }
        if ints.bus_reset() {
            this.regs.sie_status().write(|w| w.set_bus_reset(true));
            this.regs.addr_endp().write(|w| w.0 = 0);
            state.address = None;
            state.pending = PENDING_RESET;
            state.open = 0;
            wake = u32::MAX;
            event = true;
        }
        if ints.dev_suspend() {
            this.regs.sie_status().write(|w| w.set_suspended(true));
            state.pending |= PENDING_SUSPEND;
            event = true;
        }
        if ints.dev_resume_from_host() {
            this.regs.sie_status().write(|w| w.set_resume(true));
            state.pending |= PENDING_RESUME;
            event = true;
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
