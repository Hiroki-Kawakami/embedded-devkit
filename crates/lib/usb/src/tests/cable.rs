/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The controllers of a host and of a device that are plugged into each other,
 * to run one stack against the other.
 */

use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::string::String;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::vec::Vec;

use devkit::device::usb::{AnyHostController, Controller, DeviceInfo, DevicePort, HostPort};
use devkit::hal::usb::{ControlData, DeviceController, Event, HostController, HostEvent, Pipe, PipeConfig};
use devkit::hal::{Error, Result};
use devkit::{IoSlice, IoSliceMut};

use super::use_heap;
use crate::device::Device;
use crate::host::Host;
use crate::{EndpointType, Setup, Speed};

#[derive(Default)]
struct Endpoint {
    max_packet: usize,
    /// A close ends the transfers from before.
    closings: u32,
    is_stalled: bool,
    /// A packet on its way to the host, or from it.
    packet: Option<Vec<u8>>,
    /// The device takes a packet, also if whoever asked for it is gone.
    is_armed: bool,
}

#[derive(Default)]
enum Control {
    #[default]
    Idle,
    /// With what the host sends.
    Running(Vec<u8>),
    Done(Result<Vec<u8>>),
}

#[derive(Default)]
struct State {
    is_plugged: bool,
    is_host_on: bool,
    is_device_on: bool,
    host_events: VecDeque<HostEvent>,
    device_events: VecDeque<Event>,
    control: Control,
    /// By `slot`.
    endpoints: [Endpoint; 32],
    pipes: Vec<PipeConfig>,
    wakers: Vec<Waker>,
}

impl State {
    fn is_connected(&self) -> bool {
        self.is_plugged && self.is_host_on && self.is_device_on
    }

    fn connect(&mut self, change: impl FnOnce(&mut Self)) {
        let before = self.is_connected();
        change(self);
        match (before, self.is_connected()) {
            (false, true) => self.host_events.push_back(HostEvent::Connected),
            (true, false) => {
                self.host_events.push_back(HostEvent::Disconnected);
                self.device_events.push_back(Event::Detached);
                self.control = Control::Idle;
            }
            _ => {}
        }
    }

    fn open_endpoint(&mut self, address: u8, closings: u32) -> Result<&mut Endpoint> {
        let endpoint = &mut self.endpoints[slot(address)];
        if endpoint.max_packet == 0 || endpoint.closings != closings { Err(Error::Closed) } else { Ok(endpoint) }
    }
}

fn slot(address: u8) -> usize {
    usize::from(address & 0x0f) | usize::from(address >> 7) << 4
}

#[derive(Clone)]
pub struct Cable<const HIGH: bool>(Arc<Mutex<State>>);

impl<const HIGH: bool> Cable<HIGH> {
    pub fn new() -> Self {
        use_heap();
        Self(Arc::new(Mutex::new(State { is_plugged: true, ..State::default() })))
    }

    pub fn host(&self) -> Host {
        Host::start(HostPort { controller: AnyHostController::new(self.clone()) }).unwrap()
    }

    pub fn device(&self) -> Device {
        let info = DeviceInfo { product: String::from("Thing"), ..DeviceInfo::default() };
        Device::new(DevicePort { controller: Controller::new(self.clone()), info })
    }

    pub fn plug(&self, on: bool) {
        self.change(|state| state.connect(|state| state.is_plugged = on));
    }

    const SPEED: Speed = if HIGH { Speed::High } else { Speed::Full };

    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = self.0.lock().unwrap();
        let result = change(&mut state);
        let wakers: Vec<_> = state.wakers.drain(..).collect();
        drop(state);
        wakers.into_iter().for_each(Waker::wake);
        result
    }

    /// `ready` changes nothing before it returns something.
    fn wait<T>(&self, mut ready: impl FnMut(&mut State) -> Option<T>) -> impl Future<Output = T> {
        poll_fn(move |cx| {
            let mut state = self.0.lock().unwrap();
            let Some(result) = ready(&mut state) else {
                state.wakers.push(cx.waker().clone());
                return Poll::Pending;
            };
            let wakers: Vec<_> = state.wakers.drain(..).collect();
            drop(state);
            wakers.into_iter().for_each(Waker::wake);
            Poll::Ready(result)
        })
    }

    fn end_control(&self, result: Result<Vec<u8>>) {
        self.change(|state| {
            if matches!(state.control, Control::Running(_)) {
                state.control = Control::Done(result);
            }
        });
    }
}

impl<const HIGH: bool> DeviceController for Cable<HIGH> {
    const SPEED: Speed = Self::SPEED;

    fn connect(&self) {
        self.change(|state| state.connect(|state| state.is_device_on = true));
    }

    fn disconnect(&self) {
        self.change(|state| state.connect(|state| state.is_device_on = false));
    }

    async fn event(&self) -> Event {
        self.wait(|state| state.device_events.pop_front()).await
    }

    async fn control_in(&self, data: &[u8], _zlp: bool) -> Result<()> {
        self.end_control(Ok(data.into()));
        Ok(())
    }

    async fn control_out(&self, buffer: &mut [u8]) -> Result<usize> {
        self.change(|state| {
            let Control::Running(data) = &state.control else { return Err(Error::Closed) };
            buffer[..data.len()].copy_from_slice(data);
            Ok(data.len())
        })
    }

    fn control_ack(&self) {
        self.end_control(Ok(Vec::new()));
    }

    fn control_stall(&self) {
        self.end_control(Err(Error::Stall));
    }

    fn set_address(&self, _address: u8) {}

    fn open(&self, address: u8, _kind: EndpointType, max_packet: u16, _interval: u8) -> Result<()> {
        self.change(|state| {
            let endpoint = &mut state.endpoints[slot(address)];
            *endpoint = Endpoint { max_packet: max_packet.into(), closings: endpoint.closings, ..Endpoint::default() };
        });
        Ok(())
    }

    fn close(&self, address: u8) {
        self.change(|state| {
            let endpoint = &mut state.endpoints[slot(address)];
            *endpoint = Endpoint { closings: endpoint.closings + 1, ..Endpoint::default() };
        });
    }

    fn set_stall(&self, address: u8, stall: bool) {
        self.change(|state| state.endpoints[slot(address)].is_stalled = stall);
    }

    fn is_stalled(&self, address: u8) -> bool {
        self.change(|state| state.endpoints[slot(address)].is_stalled)
    }

    async fn write(&self, address: u8, data: &[u8], zlp: bool) -> Result<()> {
        let (closings, max_packet) = self.change(|state| {
            let endpoint = &state.endpoints[slot(address)];
            (endpoint.closings, endpoint.max_packet)
        });
        if max_packet == 0 {
            return Err(Error::Closed);
        }
        let mut packets: Vec<&[u8]> = data.chunks(max_packet).collect();
        if data.is_empty() || zlp && data.len().is_multiple_of(max_packet) {
            packets.push(&[]);
        }
        for packet in packets {
            self.wait(|state| match state.open_endpoint(address, closings) {
                Ok(endpoint) if endpoint.packet.is_some() => None,
                Ok(endpoint) => {
                    endpoint.packet = Some(packet.into());
                    Some(Ok(()))
                }
                Err(error) => Some(Err(error)),
            })
            .await?;
            self.wait(|state| match state.open_endpoint(address, closings) {
                Ok(endpoint) => endpoint.packet.is_none().then_some(Ok(())),
                Err(error) => Some(Err(error)),
            })
            .await?;
        }
        Ok(())
    }

    async fn read(&self, address: u8, buffer: &mut [u8]) -> Result<usize> {
        let (closings, max_packet) = self.change(|state| {
            let endpoint = &state.endpoints[slot(address)];
            (endpoint.closings, endpoint.max_packet)
        });
        if max_packet == 0 {
            return Err(Error::Closed);
        }
        assert!(!buffer.is_empty() && buffer.len().is_multiple_of(max_packet));
        let take = || {
            self.wait(move |state| match state.open_endpoint(address, closings) {
                Ok(endpoint) => {
                    let packet = endpoint.packet.take()?;
                    endpoint.is_armed = false;
                    Some(Ok(packet))
                }
                Err(error) => Some(Err(error)),
            })
        };
        // What a dropped future waited for is thrown away.
        if self.change(|state| state.open_endpoint(address, closings).map(|endpoint| endpoint.is_armed))? {
            take().await?;
        }
        let mut len = 0;
        while len < buffer.len() {
            self.change(|state| state.open_endpoint(address, closings).map(|endpoint| endpoint.is_armed = true))?;
            let packet = take().await?;
            buffer[len..len + packet.len()].copy_from_slice(&packet);
            len += packet.len();
            if packet.len() < max_packet {
                break;
            }
        }
        Ok(len)
    }
}

impl<const HIGH: bool> HostController for Cable<HIGH> {
    const SPEED: Speed = Self::SPEED;

    async fn start(&self) -> Result<()> {
        self.change(|state| state.connect(|state| state.is_host_on = true));
        Ok(())
    }

    async fn stop(&self) {
        self.change(|state| state.connect(|state| state.is_host_on = false));
    }

    async fn event(&self) -> HostEvent {
        self.wait(|state| state.host_events.pop_front()).await
    }

    fn is_connected(&self) -> bool {
        self.change(|state| state.is_connected())
    }

    async fn reset(&self) -> Result<Speed> {
        self.change(|state| {
            if !state.is_connected() {
                return Err(Error::Closed);
            }
            state.device_events.push_back(Event::Reset(Self::SPEED));
            Ok(Self::SPEED)
        })
    }

    fn open(&self, config: &PipeConfig) -> Result<Pipe> {
        self.change(|state| {
            state.pipes.push(*config);
            Ok(Pipe(state.pipes.len() as u8 - 1))
        })
    }

    fn close(&self, _pipe: Pipe) {}

    fn clear(&self, _pipe: Pipe) {}

    async fn control(&self, _pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> Result<usize> {
        self.change(|state| {
            if !state.is_connected() {
                return Err(Error::Closed);
            }
            let sent = if let ControlData::Out(data) = &data { data.to_vec() } else { Vec::new() };
            state.control = Control::Running(sent);
            state.device_events.push_back(Event::Setup(*setup));
            Ok(())
        })?;
        let result = self.wait(|state| {
            if !state.is_connected() {
                return Some(Err(Error::Closed));
            }
            match std::mem::take(&mut state.control) {
                Control::Done(result) => Some(result),
                other => {
                    state.control = other;
                    None
                }
            }
        });
        let result = result.await?;
        let len = result.len().min(setup.length.into());
        if let ControlData::In(mut buffer) = data {
            buffer[..len].copy_from_slice(&result[..len]);
        }
        Ok(len)
    }

    async fn write(&self, pipe: Pipe, data: IoSlice<'_>, zlp: bool) -> Result<()> {
        let PipeConfig { endpoint, max_packet, .. } = self.change(|state| state.pipes[usize::from(pipe.0)]);
        let mut packets: Vec<&[u8]> = data.chunks(max_packet.into()).collect();
        if data.is_empty() || zlp && data.len().is_multiple_of(max_packet.into()) {
            packets.push(&[]);
        }
        for packet in packets {
            self.wait(|state| {
                if !state.is_connected() {
                    return Some(Err(Error::Closed));
                }
                let endpoint = &mut state.endpoints[slot(endpoint)];
                if endpoint.is_stalled {
                    return Some(Err(Error::Stall));
                }
                if !endpoint.is_armed || endpoint.packet.is_some() {
                    return None;
                }
                endpoint.packet = Some(packet.into());
                Some(Ok(()))
            })
            .await?;
        }
        Ok(())
    }

    async fn read(&self, pipe: Pipe, mut buffer: IoSliceMut<'_>) -> Result<usize> {
        let PipeConfig { endpoint, max_packet, .. } = self.change(|state| state.pipes[usize::from(pipe.0)]);
        let mut len = 0;
        while len < buffer.len() {
            let packet = self.wait(|state| {
                if !state.is_connected() {
                    return Some(Err(Error::Closed));
                }
                let endpoint = &mut state.endpoints[slot(endpoint)];
                if endpoint.is_stalled { Some(Err(Error::Stall)) } else { endpoint.packet.take().map(Ok) }
            });
            let packet = packet.await?;
            if packet.len() > buffer.len() - len {
                return Err(Error::Overflow);
            }
            buffer[len..len + packet.len()].copy_from_slice(&packet);
            len += packet.len();
            if packet.len() < max_packet.into() {
                break;
            }
        }
        Ok(len)
    }
}
