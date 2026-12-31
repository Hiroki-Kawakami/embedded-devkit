/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::task::{Poll, Waker};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use devkit::device::usb::{AnyHostController, HostPort};
use devkit::executor::{block_on, timeout};
use devkit::hal::usb::{ControlData, HostController, HostEvent, Pipe, PipeConfig};
use devkit::{IoBuffer, IoSlice, IoSliceMut, hal};

use super::*;
use crate::descriptor::*;
use crate::request::*;
use crate::tests::use_heap;
use crate::{EndpointType, Setup, Speed};

const TIMEOUT: Duration = Duration::from_secs(10);

const DEVICE: [u8; 18] = [18, 1, 0, 2, 0, 0, 0, 32, 0x09, 0x12, 1, 0, 0, 1, 0, 1, 0, 1];
/// An interface that has endpoints in both of its alternates, and one that has
/// one the controller does not support.
#[rustfmt::skip]
const CONFIG: [u8; 71] = [
    9, 2, 71, 0, 2, 7, 0, 0x80, 50,
    9, 4, 0, 0, 2, 0xff, 0, 0, 0,
    7, 5, 0x81, 2, 64, 0, 0,
    7, 5, 0x02, 2, 64, 0, 0,
    9, 4, 0, 1, 1, 0xff, 0, 0, 0,
    7, 5, 0x83, 3, 8, 0, 10,
    9, 4, 1, 0, 2, 0xff, 0, 0, 0,
    7, 5, 0x04, 2, 64, 0, 0,
    7, 5, 0x85, 1, 64, 0, 1,
];

/// Answers what the host tests themselves do not, or `None` to stall.
type Answer = fn(&Setup) -> Option<&'static [u8]>;

#[derive(Default)]
pub(crate) struct State {
    /// In place of `CONFIG`.
    pub config: Option<&'static [u8]>,
    pub answer: Option<Answer>,
    is_started: bool,
    is_connected: bool,
    events: VecDeque<HostEvent>,
    /// The bus resets, and the requests as their number and value.
    pub log: Vec<Option<(u8, u16)>>,
    /// How many requests are still to fail.
    failures: usize,
    /// Unplugs the device at this request.
    unplug_at: Option<u8>,
    address: u8,
    pipes: Vec<Option<PipeConfig>>,
    cleared: Vec<Pipe>,
    pub data: VecDeque<u8>,
    wakers: Vec<Waker>,
}

impl State {
    fn set_connected(&mut self, on: bool) {
        self.is_connected = on;
        self.address = 0;
        self.data.clear();
        self.events.push_back(if on { HostEvent::Connected } else { HostEvent::Disconnected });
    }

    pub fn open_pipes(&self) -> Vec<(u8, u8, u16)> {
        self.pipes.iter().flatten().map(|pipe| (pipe.address, pipe.endpoint, pipe.max_packet)).collect()
    }
}

#[derive(Clone, Default)]
pub(crate) struct Fake(Arc<Mutex<State>>);

impl Fake {
    pub fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = self.0.lock().unwrap();
        let result = change(&mut state);
        state.wakers.drain(..).for_each(Waker::wake);
        result
    }

    fn wait<T>(&self, mut ready: impl FnMut(&mut State) -> Option<T>) -> impl Future<Output = T> {
        poll_fn(move |cx| {
            let mut state = self.0.lock().unwrap();
            match ready(&mut state) {
                Some(result) => Poll::Ready(result),
                None => {
                    state.wakers.push(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
    }

    pub fn plug(&self, on: bool) {
        self.change(|state| state.set_connected(on));
    }

    pub fn host(&self) -> Host {
        use_heap();
        Host::start(HostPort { controller: AnyHostController::new(self.clone()) }).unwrap()
    }

    fn requests(&self) -> Vec<Option<(u8, u16)>> {
        self.change(|state| state.log.clone())
    }

    /// Waits for what the host does by itself.
    pub fn until(&self, condition: impl Fn(&State) -> bool) {
        let end = Instant::now() + TIMEOUT;
        while !self.change(|state| condition(state)) {
            assert!(Instant::now() < end, "the host does not go on");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

impl HostController for Fake {
    const SPEED: Speed = Speed::Full;

    async fn start(&self) -> hal::Result<()> {
        self.change(|state| state.is_started = true);
        Ok(())
    }

    async fn stop(&self) {
        self.change(|state| (state.is_started, state.is_connected) = (false, false));
    }

    async fn event(&self) -> HostEvent {
        self.wait(|state| state.events.pop_front()).await
    }

    fn is_connected(&self) -> bool {
        self.change(|state| state.is_connected)
    }

    async fn reset(&self) -> hal::Result<Speed> {
        self.change(|state| {
            state.log.push(None);
            state.address = 0;
            if state.is_connected { Ok(Speed::Full) } else { Err(hal::Error::Closed) }
        })
    }

    fn open(&self, config: &PipeConfig) -> hal::Result<Pipe> {
        if config.kind == EndpointType::Isochronous {
            return Err(hal::Error::Unsupported);
        }
        self.change(|state| {
            state.pipes.push(Some(*config));
            Ok(Pipe(state.pipes.len() as u8 - 1))
        })
    }

    fn close(&self, pipe: Pipe) {
        self.change(|state| assert!(state.pipes[usize::from(pipe.0)].take().is_some()));
    }

    fn clear(&self, pipe: Pipe) {
        self.change(|state| state.cleared.push(pipe));
    }

    async fn control(&self, pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> hal::Result<usize> {
        self.change(|state| {
            state.log.push(Some((setup.request, setup.value)));
            if state.unplug_at == Some(setup.request) {
                state.unplug_at = None;
                state.set_connected(false);
            }
            if !state.is_connected {
                return Err(hal::Error::Closed);
            }
            if state.failures > 0 {
                state.failures -= 1;
                return Err(hal::Error::Bus);
            }
            assert_eq!(state.pipes[usize::from(pipe.0)].unwrap().address, state.address);
            let answer: &[u8] = match (setup.request, setup.value.to_be_bytes()) {
                (REQ_SET_ADDRESS, [_, address]) => {
                    state.address = address;
                    &[]
                }
                (REQ_GET_DESCRIPTOR, [DESC_DEVICE, 0]) => &DEVICE,
                (REQ_GET_DESCRIPTOR, [DESC_CONFIG, 0]) => state.config.unwrap_or(&CONFIG),
                (REQ_GET_DESCRIPTOR, [DESC_STRING, 0]) => &[4, 3, 9, 4],
                (REQ_GET_DESCRIPTOR, [DESC_STRING, 1]) if setup.index == 0x409 => &[6, 3, b'H', 0, b'i', 0],
                (REQ_SET_CONFIGURATION | REQ_SET_INTERFACE | REQ_CLEAR_FEATURE, _) => &[],
                _ => state.answer.and_then(|answer| answer(setup)).ok_or(hal::Error::Stall)?,
            };
            let len = answer.len().min(setup.length.into());
            if let ControlData::In(mut buffer) = data {
                buffer[..len].copy_from_slice(&answer[..len]);
            }
            Ok(len)
        })
    }

    async fn write(&self, _pipe: Pipe, data: IoSlice<'_>, _zlp: bool) -> hal::Result<()> {
        self.change(|state| state.data.extend(&data[..]));
        Ok(())
    }

    async fn read(&self, _pipe: Pipe, mut buffer: IoSliceMut<'_>) -> hal::Result<usize> {
        self.wait(|state| {
            if !state.is_connected {
                return Some(Err(hal::Error::Closed));
            }
            let len = buffer.len().min(state.data.len());
            buffer.iter_mut().zip(state.data.drain(..len)).for_each(|(out, byte)| *out = byte);
            (len != 0).then_some(Ok(len))
        })
        .await
    }
}

fn next(watch: &mut Watch) -> Event {
    block_on(timeout(TIMEOUT, watch.next())).expect("no device comes or goes")
}

pub(crate) fn arrived(watch: &mut Watch) -> Device {
    match next(watch) {
        Event::Arrived(device) => device,
        Event::Left(device) => panic!("{device:?} left"),
    }
}

fn left(watch: &mut Watch) -> Device {
    match next(watch) {
        Event::Left(device) => device,
        Event::Arrived(device) => panic!("{device:?} arrived"),
    }
}

fn descriptor(kind: u8, index: u8) -> Option<(u8, u16)> {
    Some((REQ_GET_DESCRIPTOR, u16::from_be_bytes([kind, index])))
}

#[test]
fn devices_come_and_go() {
    let fake = Fake::default();
    let host = fake.host();
    let mut watch = host.watch();
    assert!(host.devices().is_empty());
    fake.plug(true);
    let device = arrived(&mut watch);
    assert_eq!((device.address(), device.speed(), device.descriptor().vendor_id), (1, Speed::Full, 0x1209));
    assert_eq!((device.manufacturer(), device.product(), device.serial()), ("", "Hi", ""));
    assert_eq!(device.configuration().bytes(), CONFIG);
    let expected = [
        None,
        descriptor(DESC_DEVICE, 0),
        Some((REQ_SET_ADDRESS, 1)),
        descriptor(DESC_DEVICE, 0),
        descriptor(DESC_CONFIG, 0),
        descriptor(DESC_CONFIG, 0),
        descriptor(DESC_STRING, 0),
        descriptor(DESC_STRING, 1),
        Some((REQ_SET_CONFIGURATION, 7)),
    ];
    assert_eq!(fake.requests(), expected);
    assert_eq!(fake.change(|state| state.open_pipes()), [(1, 0, 32)]);

    // One that watches later is told of it, too.
    assert_eq!(arrived(&mut host.watch()).id(), device.id());
    assert_eq!(host.devices().len(), 1);
    assert!(!device.is_gone());
    fake.plug(false);
    block_on(device.gone());
    assert_eq!(left(&mut watch).id(), device.id());
    assert!(host.devices().is_empty());
    assert_eq!(device.claim(0).err(), Some(Error::NoDevice));

    fake.plug(true);
    let next = arrived(&mut watch);
    assert_eq!(next.address(), 2);
    assert_ne!(next.id(), device.id());
    drop(device);
    assert_eq!(fake.change(|state| state.open_pipes()), [(2, 0, 32)]);
}

#[test]
fn a_device_that_does_not_answer_is_tried_again() {
    let fake = Fake::default();
    let host = fake.host();
    let mut watch = host.watch();
    fake.change(|state| state.failures = 1);
    fake.plug(true);
    arrived(&mut watch);
    let start = [None, descriptor(DESC_DEVICE, 0), None, descriptor(DESC_DEVICE, 0), None];
    assert_eq!(fake.requests()[..5], start);
    assert_eq!(fake.requests()[5], Some((REQ_SET_ADDRESS, 1)));

    // It is given up at last, until it is plugged in again.
    fake.plug(false);
    left(&mut watch);
    fake.change(|state| (state.failures, state.log) = (3, Vec::new()));
    fake.plug(true);
    fake.until(|state| state.failures == 0 && state.open_pipes().is_empty());
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(fake.requests().len(), 6);
    assert!(host.devices().is_empty());
    fake.plug(false);
    fake.plug(true);
    arrived(&mut watch);
}

#[test]
fn a_device_can_be_unplugged_at_any_time() {
    let fake = Fake::default();
    let host = fake.host();
    let mut watch = host.watch();
    for request in [REQ_GET_DESCRIPTOR, REQ_SET_ADDRESS, REQ_SET_CONFIGURATION] {
        fake.change(|state| (state.unplug_at, state.log) = (Some(request), Vec::new()));
        fake.plug(true);
        fake.until(|state| state.unplug_at.is_none() && state.open_pipes().is_empty());
        assert_eq!(fake.requests().iter().filter(|entry| entry.is_none()).count(), 1);
    }
    // While its contacts bounce, nothing is sent to it.
    fake.change(|state| state.log = Vec::new());
    [true, false, true, false].into_iter().for_each(|on| fake.plug(on));
    fake.until(|state| state.events.is_empty());
    assert!(fake.requests().is_empty());
    fake.plug(true);
    arrived(&mut watch);
    assert_eq!(host.devices().len(), 1);
}

#[test]
fn an_interface_is_claimed_by_one() {
    let fake = Fake::default();
    let host = fake.host();
    fake.plug(true);
    let device = arrived(&mut host.watch());
    assert_eq!(device.claim(2).err(), Some(Error::NotFound));
    // Nothing of it stays open.
    assert_eq!(device.claim(1).err(), Some(Error::Unsupported));
    assert_eq!(fake.change(|state| state.open_pipes().len()), 1);

    let mut interface = device.claim(0).unwrap();
    assert_eq!(device.claim(0).err(), Some(Error::InUse));
    assert!(interface.endpoint(0x83).is_none());
    let [input, output] = [0x81, 0x02].map(|address| interface.endpoint(address).unwrap());
    let mut buffer = IoBuffer::new(64).unwrap();
    buffer[..5].copy_from_slice(b"hello");
    block_on(output.write(buffer.slice(..5))).unwrap();
    assert_eq!(block_on(output.read(&mut buffer)), Err(Error::InvalidArgument));
    assert_eq!(block_on(input.write(&buffer)), Err(Error::InvalidArgument));
    buffer.fill(0);
    assert_eq!(block_on(input.read(&mut buffer)), Ok(5));
    assert_eq!(buffer[..6], *b"hello\0");

    block_on(input.clear_halt()).unwrap();
    assert_eq!(fake.requests().last(), Some(&Some((REQ_CLEAR_FEATURE, FEATURE_ENDPOINT_HALT))));
    assert_eq!(fake.change(|state| state.cleared.len()), 1);

    assert_eq!(block_on(interface.set_alternate(1)), Err(Error::InUse));
    drop((input, output));
    assert_eq!(block_on(interface.set_alternate(2)), Err(Error::NotFound));
    block_on(interface.set_alternate(1)).unwrap();
    assert_eq!(fake.requests().last(), Some(&Some((REQ_SET_INTERFACE, 1))));
    assert_eq!(fake.change(|state| state.open_pipes()), [(1, 0, 32), (1, 0x83, 8)]);

    // The endpoint has the interface for as long as it is there, and the pipe
    // is the same for the next.
    let endpoint = interface.endpoint(0x83).unwrap();
    drop(interface);
    assert_eq!(device.claim(0).err(), Some(Error::InUse));
    drop(endpoint);
    let opened = fake.change(|state| state.pipes.len());
    let interface = device.claim(0).unwrap();
    assert_eq!((interface.alternate(), fake.change(|state| state.pipes.len())), (1, opened));

    let endpoint = interface.endpoint(0x83).unwrap();
    let reading = std::thread::spawn(move || block_on(endpoint.read(&mut IoBuffer::new(8).unwrap())));
    fake.plug(false);
    assert_eq!(reading.join().unwrap(), Err(Error::NoDevice));
    drop((interface, device));
    fake.until(|state| state.open_pipes().is_empty());
}

#[test]
fn requests_have_the_length_of_their_data() {
    let fake = Fake::default();
    let host = fake.host();
    fake.plug(true);
    let device = arrived(&mut host.watch());
    let mut buffer = IoBuffer::new(18).unwrap();
    let get = standard(REQ_TYPE_IN, REQ_GET_DESCRIPTOR, 0x0100, 0, 18);
    assert_eq!(block_on(device.control_in(&get, buffer.slice_mut(..8))), Err(Error::InvalidArgument));
    assert_eq!(block_on(device.control_in(&get, &mut buffer)), Ok(18));
    assert_eq!(buffer[..], DEVICE);
    assert_eq!(block_on(device.control_out(&get, &buffer)), Err(Error::InvalidArgument));
    assert_eq!(block_on(device.control_none(&get)), Err(Error::InvalidArgument));
    let unknown = standard(REQ_TYPE_IN, REQ_GET_STATUS, 0, 0, 18);
    assert_eq!(block_on(device.control_in(&unknown, &mut buffer)), Err(Error::Stall));
}

#[test]
fn the_controller_is_free_after_the_last_device() {
    let fake = Fake::default();
    let host = fake.host();
    let mut watch = host.watch();
    fake.plug(true);
    let device = arrived(&mut watch);
    host.stop();
    assert!(!fake.change(|state| state.is_started));
    assert!(device.is_gone());
    assert_eq!(left(&mut watch).id(), device.id());
    assert_eq!(Arc::strong_count(&fake.0), 2);
    drop((device, watch));
    assert_eq!(Arc::strong_count(&fake.0), 1);
}
