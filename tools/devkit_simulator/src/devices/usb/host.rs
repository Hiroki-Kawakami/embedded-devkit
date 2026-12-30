/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The host controller. What is plugged into it stays there across resets.
 */

use std::collections::{HashMap, VecDeque};
use std::io;
use std::net::TcpStream;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::thread;
use std::time::{Duration, Instant};

use super::client::{Connection, Target};
use super::host_protocol as protocol;
use super::usbip::{self, ECONNRESET, ENODEV, ENOENT, EOVERFLOW, EPIPE, ESHUTDOWN, Imported, Submit};
use crate::bus::Device;
use crate::clock::Waiter;
use crate::memory::Memory;
use crate::part::{Answer, Board, Call, Command, Part, Value};

const ENABLE: u32 = protocol::ENABLE as u32;
const CONNECTED: u32 = protocol::CONNECTED as u32;
const EVENTS: u32 = protocol::EVENTS as u32;
const PORT: u32 = protocol::PORT as u32;
const RESET: u32 = protocol::RESET as u32;
const SPEED: u32 = protocol::SPEED as u32;
const DONE: u32 = protocol::DONE as u32;
const SLOTS: u32 = protocol::SLOTS as u32;
const SLOT_STRIDE: u32 = protocol::SLOT_STRIDE as u32;
const SLOT_ENDPOINT: u32 = protocol::SLOT_ENDPOINT as u32;
const SLOT_BUFFER: u32 = protocol::SLOT_BUFFER as u32;
const SLOT_LENGTH: u32 = protocol::SLOT_LENGTH as u32;
const SLOT_SETUP_LOW: u32 = protocol::SLOT_SETUP_LOW as u32;
const SLOT_SETUP_HIGH: u32 = protocol::SLOT_SETUP_HIGH as u32;
const SLOT_COMMAND: u32 = protocol::SLOT_COMMAND as u32;
const SLOT_STATUS: u32 = protocol::SLOT_STATUS as u32;
const SLOT_MOVED: u32 = protocol::SLOT_MOVED as u32;

const ENDPOINT_IN: u32 = 0x80;
const SET_ADDRESS: [u8; 2] = [0x00, 0x05];
/// While the server does not have the device, in real time.
const RETRY: Duration = Duration::from_millis(100);
/// For a server to see that the device was let go of.
const RELEASE: Duration = Duration::from_secs(1);

/// The port, whose program can be another one after a reset.
#[derive(Default)]
pub struct UsbHost {
    shared: Mutex<Shared>,
}

#[derive(Default)]
struct Shared {
    target: Option<Target>,
    port: Option<Arc<Port>>,
}

impl UsbHost {
    /// Plugs a device of a USB/IP server in, as soon as there is one. It stays
    /// until `detach`: after a reset, or if the server was gone, it comes again.
    pub fn attach_later(&self, address: &str, bus_id: Option<&str>) {
        self.plug(Target::new(address, bus_id), None);
    }

    /// As `attach_later`, but only if there is one now. What was plugged in is
    /// taken out first.
    pub fn attach(&self, address: &str, bus_id: Option<&str>) -> Result<(), String> {
        let _ = self.detach();
        let target = Target::new(address, bus_id);
        let end = Instant::now() + RELEASE;
        loop {
            match target.import()? {
                Some(connection) => {
                    self.plug(target, Some(connection));
                    return Ok(());
                }
                None if Instant::now() >= end => return Err(target.refused()),
                None => thread::sleep(RETRY),
            }
        }
    }

    pub fn detach(&self) -> Result<(), String> {
        let mut shared = self.shared.lock().unwrap();
        shared.target.take().ok_or("there is no USB device")?;
        if let Some(port) = &shared.port {
            port.change(|state| state.plug(None));
        }
        Ok(())
    }

    fn plug(&self, target: Target, connection: Option<Connection>) {
        let mut shared = self.shared.lock().unwrap();
        shared.target = Some(target.clone());
        if let Some(port) = &shared.port {
            port.plug(target, connection);
        }
    }
}

impl Part for UsbHost {
    fn start(&self, board: Board) -> Result<Arc<dyn Device>, String> {
        let mut shared = self.shared.lock().unwrap();
        let port = Arc::new_cyclic(|this| Port {
            this: this.clone(),
            board,
            state: Mutex::default(),
            changed: Condvar::new(),
        });
        port.change(|state| state.plug(shared.target.clone()));
        shared.port = Some(port.clone());
        Ok(port)
    }

    fn commands(&self) -> &'static [Command] {
        &[
            Command {
                name: "usb_attach",
                arguments: &["address text", "?bus_id text"],
                data: None,
                about: "Plugs in a USB device of the USB/IP server at ADDRESS, which can have a port. Without BUS_ID, \
                        it is 1-1.",
            },
            Command { name: "usb_detach", arguments: &[], data: None, about: "Takes the USB device out." },
        ]
    }

    fn is_ready(&self) -> bool {
        self.shared.lock().unwrap().port.as_ref().is_some_and(|port| port.state.lock().unwrap().is_enabled)
    }

    fn execute(&self, call: &Call) -> Result<Answer, String> {
        match (&call.name[..], &call.arguments[..]) {
            ("usb_attach", [Value::Str(address)]) => self.attach(address, None)?,
            ("usb_attach", [Value::Str(address), Value::Str(bus_id)]) => self.attach(address, Some(bus_id))?,
            ("usb_detach", []) => self.detach()?,
            _ => return Err(format!("the USB host does not take `{call}`")),
        }
        Ok(Answer::default())
    }
}

#[derive(Default)]
struct Slot {
    endpoint: u32,
    buffer: u32,
    length: u32,
    setup: [u32; 2],
    status: u32,
    moved: u32,
    sequence: Option<u32>,
}

/// What the server still has to answer.
enum Pending {
    /// `slot` is `None` if it was cancelled.
    Submit { is_in: bool, slot: Option<usize> },
    Unlink { target: u32 },
}

struct Link {
    device: Imported,
    commands: Sender<Vec<u8>>,
    pending: HashMap<u32, Pending>,
    last_sequence: u32,
}

impl Link {
    /// The server may be gone, which who reads its replies finds.
    fn send(&mut self, pending: Pending, command: impl FnOnce(u32) -> Vec<u8>) -> u32 {
        self.last_sequence = self.last_sequence.wrapping_add(1);
        let _ = self.commands.send(command(self.last_sequence));
        self.pending.insert(self.last_sequence, pending);
        self.last_sequence
    }
}

#[derive(Default)]
struct State {
    is_enabled: bool,
    is_stopped: bool,
    target: Option<Target>,
    /// Changes with what is plugged in, to tell who keeps it there.
    plug_id: u32,
    link: Option<Link>,
    /// While there may be a device. Never waits, as nobody knows when it does
    /// something next.
    busy: Option<Waiter>,
    /// Whether the bus was reset since the device came.
    is_reset: bool,
    reset: u32,
    speed: u32,
    events: u32,
    port: VecDeque<u32>,
    done: u32,
    slots: [Slot; protocol::SLOT_COUNT],
}

impl State {
    fn tell(&mut self, event: u32) {
        self.port.push_back(event);
        self.events |= protocol::EVENT_PORT;
    }

    /// In place of what is there. Nothing keeps it there yet.
    fn plug(&mut self, target: Option<Target>) {
        self.unlink();
        self.plug_id = self.plug_id.wrapping_add(1);
        self.target = target;
        self.busy = None;
    }

    /// The device is gone.
    fn unlink(&mut self) {
        if self.link.take().is_some() {
            (0..self.slots.len()).for_each(|slot| self.end(slot, protocol::STATUS_CLOSED, 0));
            self.is_reset = false;
            self.tell(protocol::PORT_DISCONNECTED);
        }
    }

    fn reset(&mut self) {
        for slot in 0..self.slots.len() {
            self.cancel(slot);
            self.end(slot, protocol::STATUS_CLOSED, 0);
        }
        self.is_reset = self.link.is_some();
        self.speed = match &self.link {
            Some(Link { device: Imported { speed: usbip::SPEED_LOW, .. }, .. }) => protocol::SPEED_LOW,
            Some(Link { device: Imported { speed: usbip::SPEED_FULL, .. }, .. }) => protocol::SPEED_FULL,
            _ => protocol::SPEED_HIGH,
        };
        self.reset = if self.is_reset { protocol::RESET_OK } else { protocol::RESET_CLOSED };
        self.events |= protocol::EVENT_PORT;
    }

    /// Nothing if no transfer runs.
    fn end(&mut self, slot: usize, status: u32, moved: usize) {
        let state = &mut self.slots[slot];
        if state.status == protocol::STATUS_RUNNING {
            (state.status, state.moved, state.sequence) = (status, moved as u32, None);
            self.done |= 1 << slot;
            self.events |= protocol::EVENT_DONE;
        }
    }

    /// The server is told, and its answer has no effect.
    fn cancel(&mut self, slot: usize) {
        let (Some(link), Some(target)) = (&mut self.link, self.slots[slot].sequence.take()) else { return };
        if let Some(Pending::Submit { slot, .. }) = link.pending.get_mut(&target) {
            *slot = None;
        }
        let id = link.device.id;
        link.send(Pending::Unlink { target }, |sequence| usbip::unlink(id, sequence, target));
    }

    fn start(&mut self, memory: &Memory, slot: usize, zero_packet: bool) -> Option<()> {
        self.cancel(slot);
        let &mut Slot { endpoint, buffer, length, setup, .. } = &mut self.slots[slot];
        let length = length as usize;
        if length != 0 {
            memory.find(buffer, length)?;
        }
        self.slots[slot].status = protocol::STATUS_RUNNING;
        let Some(link) = self.link.as_mut().filter(|_| self.is_reset) else {
            self.end(slot, protocol::STATUS_CLOSED, 0);
            return Some(());
        };
        let is_in = endpoint & ENDPOINT_IN != 0;
        let endpoint = (endpoint & 0xf) as u8;
        let setup: [u8; 8] = if endpoint == 0 { setup.map(u32::to_le_bytes).concat().try_into().unwrap() } else { [0; 8] };
        // The server has done that, and the address is between it and the device.
        if endpoint == 0 && setup[..2] == SET_ADDRESS {
            self.end(slot, protocol::STATUS_OK, 0);
            return Some(());
        }
        let mut data = vec![0; if is_in { 0 } else { length }];
        if !data.is_empty() {
            memory.read(buffer, &mut data)?;
        }
        let id = link.device.id;
        let sequence = link.send(Pending::Submit { is_in, slot: Some(slot) }, |sequence| {
            let submit = Submit { sequence, endpoint, is_in, length, zero_packet, is_isochronous: false, setup, data };
            usbip::submit(id, &submit)
        });
        self.slots[slot].sequence = Some(sequence);
        Some(())
    }

    fn complete(&mut self, memory: &Memory, slot: usize, status: i32, data: Option<&[u8]>, length: usize) -> io::Result<()> {
        if length > self.slots[slot].length as usize {
            return Err(usbip::invalid(format!("{length} bytes moved, which are more than there were")));
        }
        if let Some(data) = data.filter(|data| !data.is_empty()) {
            // It was there as the transfer started.
            let _ = memory.write(self.slots[slot].buffer, data);
        }
        let status = match -status {
            0 => protocol::STATUS_OK,
            EPIPE => protocol::STATUS_STALL,
            EOVERFLOW => protocol::STATUS_OVERFLOW,
            ESHUTDOWN | ENODEV | ENOENT => protocol::STATUS_CLOSED,
            _ => protocol::STATUS_ERROR,
        };
        self.end(slot, status, length);
        Ok(())
    }
}

struct Port {
    this: Weak<Self>,
    board: Board,
    state: Mutex<State>,
    /// Who keeps the device there may have to stop.
    changed: Condvar,
}

impl Port {
    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = self.state.lock().unwrap();
        let result = change(&mut state);
        self.board.line.set(state.events != 0);
        self.changed.notify_all();
        result
    }

    fn plug(&self, target: Target, connection: Option<Connection>) {
        self.change(|state| {
            state.plug(Some(target));
            self.keep(state, connection);
        });
    }

    /// Has the device be there from now on, if the program looks for one.
    fn keep(&self, state: &mut State, connection: Option<Connection>) {
        let (true, false, Some(target)) = (state.is_enabled, state.is_stopped, state.target.clone()) else { return };
        let (plug, port) = (state.plug_id, self.this.upgrade().unwrap());
        state.busy = Some(Waiter::new(self.board.clock.clone()));
        thread::spawn(move || port.run_plug(plug, &target, connection));
    }

    fn run_plug(&self, plug: u32, target: &Target, mut connection: Option<Connection>) {
        let mut last_error = None;
        let mut tell = |error: String| {
            if last_error.as_ref() != Some(&error) {
                eprintln!("simulator: USB/IP: {error}");
                last_error = Some(error);
            }
        };
        while self.is_plugged(plug) {
            match connection.take().map_or_else(|| target.import(), |connection| Ok(Some(connection))) {
                Ok(Some(Connection { device, commands, mut replies })) => {
                    self.with_plug(plug, |state| {
                        state.link = Some(Link { device, commands, pending: HashMap::new(), last_sequence: 0 });
                        state.tell(protocol::PORT_CONNECTED);
                    });
                    if let Err(error) = self.relay(plug, &mut replies) {
                        tell(error.to_string());
                    }
                    self.with_plug(plug, State::unlink);
                }
                Ok(None) => tell(target.refused()),
                Err(error) => tell(error),
            }
            let state = self.state.lock().unwrap();
            drop(self.changed.wait_timeout_while(state, RETRY, |state| state.plug_id == plug).unwrap());
        }
    }

    fn is_plugged(&self, plug: u32) -> bool {
        self.state.lock().unwrap().plug_id == plug
    }

    fn with_plug<T>(&self, plug: u32, change: impl FnOnce(&mut State) -> T) -> Option<T> {
        self.change(|state| (state.plug_id == plug).then(|| change(state)))
    }

    /// Until the server or the plug is gone.
    fn relay(&self, plug: u32, replies: &mut TcpStream) -> io::Result<()> {
        while let Some(reply) = usbip::read_reply_header(replies)? {
            let pending = self.with_plug(plug, |state| state.link.as_mut()?.pending.remove(&reply.sequence));
            let Some(pending) = pending else { return Ok(()) };
            match pending {
                Some(Pending::Submit { is_in, slot }) if !reply.is_unlink => {
                    let data = is_in.then(|| usbip::read_data(replies, reply.length)).transpose()?;
                    let Some(slot) = slot else { continue };
                    self.with_plug(plug, |state| {
                        // It may have been cancelled meanwhile.
                        if state.slots[slot].sequence != Some(reply.sequence) {
                            return Ok(());
                        }
                        state.complete(&self.board.memory, slot, reply.status, data.as_deref(), reply.length)
                    })
                    .unwrap_or(Ok(()))?;
                }
                Some(Pending::Unlink { target }) if reply.is_unlink => {
                    // Else it was answered before.
                    if reply.status == -ECONNRESET {
                        self.with_plug(plug, |state| state.link.as_mut().map(|link| link.pending.remove(&target)));
                    }
                }
                _ => return Err(usbip::invalid(format!("an answer to {}, which was not asked", reply.sequence))),
            }
        }
        Ok(())
    }
}

impl Device for Port {
    fn read(&self, offset: u32) -> Option<u32> {
        self.change(|state| {
            Some(match offset {
                CONNECTED => state.link.is_some().into(),
                EVENTS => state.events,
                PORT => state.port.pop_front().unwrap_or(protocol::PORT_NONE),
                RESET => state.reset,
                SPEED => state.speed,
                DONE => std::mem::take(&mut state.done),
                SLOTS.. => {
                    let slot = state.slots.get(((offset - SLOTS) / SLOT_STRIDE) as usize)?;
                    match (offset - SLOTS) % SLOT_STRIDE {
                        SLOT_STATUS => slot.status,
                        SLOT_MOVED => slot.moved,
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
                ENABLE => {
                    let is_enabled = value & 1 != 0;
                    if state.is_enabled == is_enabled {
                        return Some(());
                    }
                    state.is_enabled = is_enabled;
                    state.plug(state.target.clone());
                    state.port.clear();
                    self.keep(state, None);
                }
                EVENTS => state.events &= !value,
                RESET => state.reset(),
                SLOTS.. => {
                    let index = ((offset - SLOTS) / SLOT_STRIDE) as usize;
                    let slot = state.slots.get_mut(index)?;
                    match (offset - SLOTS) % SLOT_STRIDE {
                        SLOT_ENDPOINT => slot.endpoint = value,
                        SLOT_BUFFER => slot.buffer = value,
                        SLOT_LENGTH => slot.length = value,
                        SLOT_SETUP_LOW => slot.setup[0] = value,
                        SLOT_SETUP_HIGH => slot.setup[1] = value,
                        SLOT_COMMAND => match value {
                            protocol::COMMAND_START | protocol::COMMAND_START_ZERO => {
                                state.start(&self.board.memory, index, value == protocol::COMMAND_START_ZERO)?;
                            }
                            protocol::COMMAND_CANCEL => {
                                state.cancel(index);
                                state.end(index, protocol::STATUS_CLOSED, 0);
                            }
                            _ => return None,
                        },
                        _ => return None,
                    }
                }
                _ => return None,
            }
            Some(())
        })
    }

    /// The device sees the host gone.
    fn stop(&self) {
        self.change(|state| {
            state.is_stopped = true;
            state.plug(None);
        });
    }
}
