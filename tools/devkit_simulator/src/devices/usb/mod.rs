/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The USB controller of driver_sim_usb, whose bus is a USB/IP server.
 */

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};

use super::usb_protocol as protocol;
use crate::bus::Device;
use crate::clock::Waiter;
use crate::memory::Memory;
use crate::part::{Board, Part};

mod server;
mod usbip;

use protocol::{ENDPOINT_COUNT, IN};
use usbip::{ECONNRESET, EOVERFLOW, EPIPE, EPROTO, ESHUTDOWN, Reply, Submit};

const HIGH_SPEED: u32 = protocol::HIGH_SPEED as u32;
const CONNECT: u32 = protocol::CONNECT as u32;
const ATTACHED: u32 = protocol::ATTACHED as u32;
const EVENTS: u32 = protocol::EVENTS as u32;
const BUS: u32 = protocol::BUS as u32;
const SETUP_LOW: u32 = protocol::SETUP_LOW as u32;
const SETUP_HIGH: u32 = protocol::SETUP_HIGH as u32;
const DONE: u32 = protocol::DONE as u32;
const CONTROL: u32 = protocol::CONTROL as u32;
const ENDPOINTS: u32 = protocol::ENDPOINTS as u32;
const ENDPOINT_STRIDE: u32 = protocol::ENDPOINT_STRIDE as u32;
const ENDPOINT_MAX_PACKET: u32 = protocol::ENDPOINT_MAX_PACKET as u32;
const ENDPOINT_BUFFER: u32 = protocol::ENDPOINT_BUFFER as u32;
const ENDPOINT_LENGTH: u32 = protocol::ENDPOINT_LENGTH as u32;
const ENDPOINT_COMMAND: u32 = protocol::ENDPOINT_COMMAND as u32;
const ENDPOINT_STATUS: u32 = protocol::ENDPOINT_STATUS as u32;
const ENDPOINT_RECEIVED: u32 = protocol::ENDPOINT_RECEIVED as u32;
const ENDPOINT_STALL: u32 = protocol::ENDPOINT_STALL as u32;

const SETUP_IN: u8 = 0x80;

/// The port, whose program can be another one after a reset.
#[derive(Default)]
pub struct Usb {
    port: Arc<Mutex<Option<Arc<Port>>>>,
}

impl Usb {
    /// Lets USB/IP clients at this address use the device of the program. Returns
    /// the address, whose port is another one if it was 0.
    pub fn listen(&self, address: &str) -> Result<SocketAddr, String> {
        server::listen(address, self.port.clone())
    }
}

impl Part for Usb {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let port = Arc::new(Port { board, state: Mutex::default() });
        *self.port.lock().unwrap() = Some(port.clone());
        Ok(port)
    }
}

/// What the host wants to move.
struct Urb {
    sequence: u32,
    length: usize,
    /// To the host it grows, up to `length`.
    data: Vec<u8>,
    /// How much of `data` the device took.
    taken: usize,
    /// Whether a zero-length packet is still to come.
    zero_packet: bool,
}

/// What the program wants to move.
struct Transfer {
    address: u32,
    length: usize,
    moved: usize,
    zero_packet: bool,
}

#[derive(Default)]
struct Endpoint {
    max_packet: usize,
    is_stalled: bool,
    buffer: u32,
    length: u32,
    transfer: Option<Transfer>,
    status: u32,
    received: u32,
    urbs: VecDeque<Urb>,
}

struct ControlUrb {
    sequence: u32,
    setup: [u8; 8],
    length: usize,
    data: Vec<u8>,
    /// Whether the program has the SETUP, so that what it does is about it.
    is_taken: bool,
}

impl ControlUrb {
    fn is_in(&self) -> bool {
        self.setup[0] & SETUP_IN != 0
    }
}

struct Attachment {
    id: u32,
    replies: Sender<Reply>,
    /// Never waits, as nobody knows when the host does something next.
    _busy: Waiter,
}

#[derive(Default)]
struct State {
    is_high_speed: bool,
    is_connected: bool,
    is_stopped: bool,
    attachment: Option<Attachment>,
    last_id: u32,
    events: u32,
    bus: VecDeque<u32>,
    setup: [u8; 8],
    done: u32,
    endpoints: [Endpoint; ENDPOINT_COUNT],
    /// The first one is what the program is asked for.
    controls: VecDeque<ControlUrb>,
}

impl State {
    fn reply(&self, reply: Reply) {
        if let Some(attachment) = &self.attachment {
            // The client may be gone.
            let _ = attachment.replies.send(reply);
        }
    }

    fn complete(&self, sequence: u32, status: i32, length: usize, data: Vec<u8>) {
        self.reply(Reply::Submit { sequence, status: -status, length, data });
    }

    fn tell(&mut self, event: u32) {
        self.bus.push_back(event);
        self.events |= protocol::EVENT_BUS;
    }

    fn end_transfer(&mut self, slot: usize, status: u32) {
        let endpoint = &mut self.endpoints[slot];
        let received = endpoint.transfer.take().map_or(0, |transfer| transfer.moved);
        endpoint.received = if slot < IN { received as u32 } else { 0 };
        endpoint.status = status;
        self.done |= 1 << slot;
        self.events |= protocol::EVENT_DONE;
    }

    fn fail_urbs(&mut self, slot: usize, status: i32) {
        for urb in std::mem::take(&mut self.endpoints[slot].urbs) {
            self.complete(urb.sequence, status, 0, Vec::new());
        }
    }

    fn close(&mut self, slot: usize) {
        self.fail_urbs(slot, ESHUTDOWN);
        if self.endpoints[slot].transfer.is_some() {
            self.end_transfer(slot, protocol::STATUS_CLOSED);
        }
        self.endpoints[slot].max_packet = 0;
        self.endpoints[slot].is_stalled = false;
    }

    fn close_all(&mut self) {
        (0..ENDPOINT_COUNT).for_each(|slot| self.close(slot));
    }

    /// The host is gone. As on a real bus, that ends no transfer.
    fn drop_requests(&mut self) {
        (0..ENDPOINT_COUNT).for_each(|slot| self.fail_urbs(slot, ESHUTDOWN));
        for control in std::mem::take(&mut self.controls) {
            self.complete(control.sequence, ESHUTDOWN, 0, Vec::new());
        }
        self.bus.retain(|&event| event != protocol::BUS_SETUP);
    }

    fn begin_control(&mut self) {
        if !self.controls.is_empty() {
            self.tell(protocol::BUS_SETUP);
        }
    }

    fn end_control(&mut self, status: i32, data: Vec<u8>) {
        let Some(control) = self.controls.pop_front() else { return };
        let length = if status != 0 {
            0
        } else if control.is_in() {
            data.len()
        } else {
            control.data.len()
        };
        self.complete(control.sequence, status, length, data);
        self.begin_control();
    }

    fn taken_control(&self) -> Option<&ControlUrb> {
        self.controls.front().filter(|control| control.is_taken)
    }

    fn submit(&mut self, memory: &Memory, submit: Submit) {
        let Submit { sequence, endpoint, is_in, length, zero_packet, is_isochronous, setup, data } = submit;
        if endpoint == 0 {
            self.controls.push_back(ControlUrb { sequence, setup, length, data, is_taken: false });
            if self.controls.len() == 1 {
                self.begin_control();
            }
            return;
        }
        let slot = usize::from(endpoint) + if is_in { IN } else { 0 };
        let Endpoint { max_packet, is_stalled, urbs, .. } = &mut self.endpoints[slot];
        if *max_packet == 0 || is_isochronous {
            return self.complete(sequence, EPROTO, 0, Vec::new());
        }
        if *is_stalled {
            return self.complete(sequence, EPIPE, 0, Vec::new());
        }
        let zero_packet = !is_in && (length == 0 || zero_packet && length.is_multiple_of(*max_packet));
        urbs.push_back(Urb { sequence, length, data, taken: 0, zero_packet });
        self.process(memory, slot);
    }

    /// Whether it was not done yet.
    fn unlink(&mut self, target: u32) -> bool {
        if let Some(at) = self.controls.iter().position(|control| control.sequence == target) {
            self.controls.remove(at);
            if at == 0 {
                self.bus.retain(|&event| event != protocol::BUS_SETUP);
                self.begin_control();
            }
            return true;
        }
        let has = |endpoint: &Endpoint| endpoint.urbs.iter().any(|urb| urb.sequence == target);
        let Some(endpoint) = self.endpoints.iter_mut().find(|endpoint| has(endpoint)) else { return false };
        endpoint.urbs.retain(|urb| urb.sequence != target);
        true
    }

    fn start_transfer(&mut self, memory: &Memory, slot: usize, zero_packet: bool) -> Option<()> {
        let &mut Endpoint { buffer: address, length, max_packet, .. } = &mut self.endpoints[slot];
        let length = length as usize;
        if length != 0 {
            memory.find(address, length)?;
        }
        if slot == 0 || slot == IN {
            return self.move_control(memory, slot, address, length);
        }
        self.endpoints[slot].transfer = None;
        if max_packet == 0 {
            self.end_transfer(slot, protocol::STATUS_CLOSED);
            return Some(());
        }
        let zero_packet = slot >= IN && (length == 0 || zero_packet && length.is_multiple_of(max_packet));
        self.endpoints[slot].transfer = Some(Transfer { address, length, moved: 0, zero_packet });
        self.endpoints[slot].status = protocol::STATUS_RUNNING;
        self.process(memory, slot);
        Some(())
    }

    /// The data stage, which the host is always ready for.
    fn move_control(&mut self, memory: &Memory, slot: usize, address: u32, length: usize) -> Option<()> {
        let Some(control) = self.taken_control().filter(|control| control.is_in() == (slot == IN)) else {
            self.end_transfer(slot, protocol::STATUS_CLOSED);
            return Some(());
        };
        if slot == IN {
            let mut data = vec![0; length.min(control.length)];
            if !data.is_empty() {
                memory.read(address, &mut data)?;
            }
            self.end_transfer(slot, protocol::STATUS_OK);
            self.end_control(0, data);
        } else {
            let received = length.min(control.data.len());
            if received != 0 {
                memory.write(address, &control.data[..received])?;
            }
            self.end_transfer(slot, protocol::STATUS_OK);
            self.endpoints[slot].received = received as u32;
        }
        Some(())
    }

    fn process(&mut self, memory: &Memory, slot: usize) {
        let step = if slot < IN { Self::receive } else { Self::send };
        while step(self, memory, slot) {}
    }

    /// Moves packets from the first URB to the transfer, until one of them ends.
    fn receive(&mut self, memory: &Memory, slot: usize) -> bool {
        let Endpoint { transfer, urbs, max_packet, .. } = &mut self.endpoints[slot];
        let (Some(transfer), Some(urb)) = (transfer, urbs.front_mut()) else { return false };
        let len = (urb.length - urb.taken).min(transfer.length - transfer.moved);
        let is_short = if len == 0 {
            urb.zero_packet = false;
            true
        } else {
            // It was there as the transfer started.
            let _ = memory.write(transfer.address + transfer.moved as u32, &urb.data[urb.taken..urb.taken + len]);
            urb.taken += len;
            transfer.moved += len;
            urb.taken == urb.length && !urb.length.is_multiple_of(*max_packet)
        };
        let is_transfer_done = is_short || transfer.moved == transfer.length;
        if urb.taken == urb.length && !urb.zero_packet {
            let (sequence, length) = (urb.sequence, urb.length);
            urbs.pop_front();
            self.complete(sequence, 0, length, Vec::new());
        }
        if is_transfer_done {
            self.end_transfer(slot, protocol::STATUS_OK);
        }
        true
    }

    /// As `receive`, from the transfer to the first URB.
    fn send(&mut self, memory: &Memory, slot: usize) -> bool {
        let Endpoint { transfer, urbs, max_packet, .. } = &mut self.endpoints[slot];
        let (Some(transfer), Some(urb)) = (transfer, urbs.front_mut()) else { return false };
        let (left, room) = (transfer.length - transfer.moved, urb.length - urb.data.len());
        // A packet is not split between requests.
        let len = if left <= room { left } else { room - room % *max_packet };
        let mut status = 0;
        let is_short = if left == 0 {
            transfer.zero_packet = false;
            true
        } else if len == 0 {
            transfer.moved += left.min(*max_packet);
            status = EOVERFLOW;
            true
        } else {
            let start = urb.data.len();
            urb.data.resize(start + len, 0);
            // It was there as the transfer started.
            let _ = memory.read(transfer.address + transfer.moved as u32, &mut urb.data[start..]);
            transfer.moved += len;
            !len.is_multiple_of(*max_packet)
        };
        let is_transfer_done = transfer.moved == transfer.length && !transfer.zero_packet;
        if is_short || urb.data.len() == urb.length {
            let Urb { sequence, data, .. } = urbs.pop_front().unwrap();
            self.complete(sequence, status, data.len(), data);
        }
        if is_transfer_done {
            self.end_transfer(slot, protocol::STATUS_OK);
        }
        true
    }
}

struct Port {
    board: Board,
    state: Mutex<State>,
}

impl Port {
    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = self.state.lock().unwrap();
        let result = change(&mut state);
        self.update(&state);
        result
    }

    fn update(&self, state: &MutexGuard<State>) {
        self.board.line.set(state.events != 0);
    }

    /// Plugs a host in, which resets the bus. Its replies end once the device is
    /// gone. `None` if there is no device, or if it has a host.
    fn attach(&self) -> Option<(u32, Receiver<Reply>)> {
        self.change(|state| {
            if !state.is_connected || state.is_stopped || state.attachment.is_some() {
                return None;
            }
            let (replies, receiver) = channel();
            state.last_id += 1;
            let id = state.last_id;
            state.attachment = Some(Attachment { id, replies, _busy: Waiter::new(self.board.clock.clone()) });
            state.tell(protocol::BUS_ATTACHED);
            state.close_all();
            state.tell(protocol::BUS_RESET);
            Some((id, receiver))
        })
    }

    /// Nothing if that host is gone already.
    fn detach(&self, id: u32) {
        self.with_host(id, |state| {
            state.drop_requests();
            state.attachment = None;
            state.tell(protocol::BUS_DETACHED);
        });
    }

    fn submit(&self, id: u32, submit: Submit) {
        self.with_host(id, |state| state.submit(&self.board.memory, submit));
    }

    fn unlink(&self, id: u32, sequence: u32, target: u32) {
        self.with_host(id, |state| {
            let status = if state.unlink(target) { -ECONNRESET } else { 0 };
            state.reply(Reply::Unlink { sequence, status });
        });
    }

    fn with_host(&self, id: u32, change: impl FnOnce(&mut State)) {
        self.change(|state| {
            if state.attachment.as_ref().is_some_and(|attachment| attachment.id == id) {
                change(state);
            }
        });
    }

    fn is_high_speed(&self) -> bool {
        self.state.lock().unwrap().is_high_speed
    }
}

impl Device for Port {
    fn read(&self, offset: u32) -> Option<u32> {
        self.change(|state| {
            let setup = |at: usize| u32::from_le_bytes(state.setup[at..at + 4].try_into().unwrap());
            Some(match offset {
                ATTACHED => state.attachment.is_some().into(),
                EVENTS => state.events,
                BUS => {
                    let event = state.bus.pop_front().unwrap_or(protocol::BUS_NONE);
                    if event == protocol::BUS_SETUP
                        && let Some(control) = state.controls.front_mut()
                    {
                        control.is_taken = true;
                        state.setup = control.setup;
                    }
                    event
                }
                SETUP_LOW => setup(0),
                SETUP_HIGH => setup(4),
                DONE => std::mem::take(&mut state.done),
                ENDPOINTS.. => {
                    let at = offset - ENDPOINTS;
                    let endpoint = state.endpoints.get((at / ENDPOINT_STRIDE) as usize)?;
                    match at % ENDPOINT_STRIDE {
                        ENDPOINT_MAX_PACKET => endpoint.max_packet as u32,
                        ENDPOINT_STATUS => endpoint.status,
                        ENDPOINT_RECEIVED => endpoint.received,
                        ENDPOINT_STALL => endpoint.is_stalled.into(),
                        _ => return None,
                    }
                }
                _ => return None,
            })
        })
    }

    fn write(&self, offset: u32, value: u32) -> Option<()> {
        self.change(|state| {
            match offset {
                HIGH_SPEED => state.is_high_speed = value & 1 != 0,
                CONNECT => {
                    state.is_connected = value & 1 != 0;
                    if !state.is_connected {
                        state.drop_requests();
                        state.close_all();
                        state.attachment = None;
                        state.bus.clear();
                    }
                }
                EVENTS => state.events &= !value,
                CONTROL if state.taken_control().is_some() => match value {
                    protocol::CONTROL_ACK => state.end_control(0, Vec::new()),
                    protocol::CONTROL_STALL => state.end_control(EPIPE, Vec::new()),
                    _ => return None,
                },
                // The host has given up on it.
                CONTROL => {}
                ENDPOINTS.. => {
                    let (slot, register) = ((offset - ENDPOINTS) / ENDPOINT_STRIDE, (offset - ENDPOINTS) % ENDPOINT_STRIDE);
                    let slot = slot as usize;
                    let endpoint = state.endpoints.get_mut(slot)?;
                    match register {
                        ENDPOINT_MAX_PACKET => {
                            state.close(slot);
                            state.endpoints[slot].max_packet = value as usize;
                        }
                        ENDPOINT_BUFFER => endpoint.buffer = value,
                        ENDPOINT_LENGTH => endpoint.length = value,
                        ENDPOINT_COMMAND => match value {
                            protocol::COMMAND_START | protocol::COMMAND_START_ZERO => {
                                let zero_packet = value == protocol::COMMAND_START_ZERO;
                                state.start_transfer(&self.board.memory, slot, zero_packet)?;
                            }
                            protocol::COMMAND_CANCEL => endpoint.transfer = None,
                            _ => return None,
                        },
                        ENDPOINT_STALL => {
                            endpoint.is_stalled = value & 1 != 0;
                            if endpoint.is_stalled {
                                state.fail_urbs(slot, EPIPE);
                            }
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            }
            Some(())
        })
    }

    /// The host sees the device gone.
    fn stop(&self) {
        self.change(|state| {
            state.is_stopped = true;
            state.drop_requests();
            state.attachment = None;
        });
    }
}
