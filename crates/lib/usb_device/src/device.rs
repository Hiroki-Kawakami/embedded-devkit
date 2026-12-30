/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::pin::pin;
use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use core::task::Poll;

use devkit::device::usb::{Controller, DevicePort};
use devkit::hal::usb::Event;
use devkit::hal::{self, Error};
use devkit::sync::Signal;
use devkit::thread::{self, JoinHandle};
use devkit::time::Duration;
use devkit::{executor, info};

use crate::descriptors::{
    DESC_CONFIG, DESC_DEVICE, DESC_DEVICE_QUALIFIER, DESC_OTHER_SPEED_CONFIG, DESC_STRING, Descriptors,
    EP0_MAX_PACKET, EndpointInfo, has_alternate,
};
use crate::{DeviceInfo, Function, Setup, Speed};

const MIN_CONTROL_BYTES: usize = 1024;
/// Long enough for the host to see the device gone, so that it enumerates
/// afresh when it comes back.
const DISCONNECT_HOLD: Duration = Duration::from_millis(100);
const CONFIGURATION_VALUE: u8 = 1;
const STATUS_SELF_POWERED: u8 = 0x01;
const STATUS_HALTED: u8 = 0x01;
const FEATURE_ENDPOINT_HALT: u16 = 0x00;

const REQ_GET_STATUS: u8 = 0x00;
const REQ_CLEAR_FEATURE: u8 = 0x01;
const REQ_SET_FEATURE: u8 = 0x03;
const REQ_SET_ADDRESS: u8 = 0x05;
const REQ_GET_DESCRIPTOR: u8 = 0x06;
const REQ_GET_CONFIGURATION: u8 = 0x08;
const REQ_SET_CONFIGURATION: u8 = 0x09;
const REQ_GET_INTERFACE: u8 = 0x0a;
const REQ_SET_INTERFACE: u8 = 0x0b;

const REQ_TYPE_MASK: u8 = 0x60;
const REQ_TYPE_STANDARD: u8 = 0x00;
const REQ_RECIPIENT_MASK: u8 = 0x1f;
const REQ_RECIPIENT_DEVICE: u8 = 0x00;
const REQ_RECIPIENT_INTERFACE: u8 = 0x01;
const REQ_RECIPIENT_ENDPOINT: u8 = 0x02;

/// A device being put together: functions are added, then it starts.
pub struct Device {
    controller: Controller,
    descriptors: Descriptors,
    functions: Vec<Arc<dyn Function>>,
}

impl Device {
    /// With the `DeviceInfo` of the board.
    pub fn new(port: DevicePort) -> Self {
        Self { controller: port.controller, descriptors: Descriptors::new(port.info), functions: Vec::new() }
    }

    pub fn info(&self) -> &DeviceInfo {
        &self.descriptors.info
    }

    /// Before the first `add`: the strings of the device are numbered then.
    pub fn info_mut(&mut self) -> &mut DeviceInfo {
        assert!(self.functions.is_empty(), "the device's info changed after a function was added");
        &mut self.descriptors.info
    }

    /// Functions are described in the order they are added. Returns it shared
    /// with the device. `InvalidArgument` if it declared something wrong.
    pub fn add<F: Function>(&mut self, mut function: F) -> hal::Result<Arc<F>> {
        if self.functions.is_empty() {
            self.descriptors = Descriptors::new(self.descriptors.info.clone());
        }
        if !self.descriptors.describe(&mut function, self.functions.len(), &self.controller) {
            return Err(Error::InvalidArgument);
        }
        let function = Arc::new(function);
        self.functions.push(function.clone());
        Ok(function)
    }

    /// Starts the thread that runs the device, and connects it.
    pub fn start(self) -> Result<Running, thread::SpawnError> {
        let control_bytes = self.descriptors.largest().max(MIN_CONTROL_BYTES);
        let shared = Arc::new(Shared {
            configuration: AtomicU8::new(0),
            suspended: AtomicBool::new(false),
            high_speed: AtomicBool::new(false),
            stop: Signal::new(),
        });
        let controller = self.controller.clone();
        let state = State {
            interfaces: self.descriptors.owners.len(),
            controller: self.controller,
            descriptors: self.descriptors,
            functions: self.functions,
            alternates: Vec::new(),
            control: vec![0; control_bytes],
            speed: Speed::Full,
            shared: shared.clone(),
        };
        let thread = thread::Builder::new()
            .name("usb")
            .config(devkit_config::usb_device::THREAD)
            .spawn(move || executor::block_on(state.run()))?;
        Ok(Running { controller, shared, thread })
    }
}

struct Shared {
    configuration: AtomicU8,
    suspended: AtomicBool,
    high_speed: AtomicBool,
    stop: Signal<()>,
}

/// The device that `start` started.
pub struct Running {
    controller: Controller,
    shared: Arc<Shared>,
    thread: JoinHandle<()>,
}

impl Running {
    /// Whether there is a host at the cable, or `None` if the port cannot
    /// tell: then the device is suspended once the host is gone.
    pub fn is_attached(&self) -> Option<bool> {
        self.controller.is_attached()
    }

    pub fn is_configured(&self) -> bool {
        self.shared.configuration.load(Ordering::Relaxed) != 0
    }

    pub fn is_suspended(&self) -> bool {
        self.shared.suspended.load(Ordering::Relaxed)
    }

    pub fn speed(&self) -> Speed {
        if self.shared.high_speed.load(Ordering::Relaxed) { Speed::High } else { Speed::Full }
    }

    /// Disconnects, ends the thread and the tasks of the functions, and
    /// returns once the host has had time to see the device gone.
    pub fn stop(self) {
        self.shared.stop.signal(());
        self.thread.join();
        thread::sleep(DISCONNECT_HOLD);
    }
}

struct State {
    controller: Controller,
    descriptors: Descriptors,
    functions: Vec<Arc<dyn Function>>,
    interfaces: usize,
    alternates: Vec<u8>,
    control: Vec<u8>,
    speed: Speed,
    shared: Arc<Shared>,
}

impl State {
    async fn run(mut self) {
        let spawner = executor::local_spawner().await;
        for function in &self.functions {
            if let Some(task) = function.clone().run() {
                spawner.spawn_local(task);
            }
        }
        self.alternates = vec![0; self.interfaces];
        self.controller.connect();
        loop {
            let event = {
                let mut event = pin!(self.controller.event());
                let mut stop = pin!(self.shared.stop.wait_async());
                poll_fn(|cx| {
                    if stop.as_mut().poll(cx).is_ready() {
                        return Poll::Ready(None);
                    }
                    event.as_mut().poll(cx).map(Some)
                })
                .await
            };
            match event {
                None => break,
                // The reset that follows is what matters.
                Some(Event::Attached) => {}
                Some(Event::Detached) => self.unconfigure(),
                Some(Event::Reset(speed)) => {
                    self.unconfigure();
                    self.speed = speed;
                    self.shared.high_speed.store(speed == Speed::High, Ordering::Relaxed);
                }
                Some(Event::Suspend) => self.suspend(),
                Some(Event::Resume) => self.resume(),
                Some(Event::Setup(setup)) => self.setup(&setup).await,
            }
        }
        self.unconfigure();
        self.controller.disconnect();
    }

    async fn setup(&mut self, setup: &Setup) {
        let handled = if setup.request_type & REQ_TYPE_MASK == REQ_TYPE_STANDARD {
            self.standard(setup).await
        } else {
            self.function_request(setup).await
        };
        if !handled {
            self.controller.control_stall();
        }
    }

    async fn reply(&mut self, length: usize, setup: &Setup) -> bool {
        let requested = setup.length as usize;
        let length = length.min(requested);
        let zlp = length < requested && length.is_multiple_of(EP0_MAX_PACKET as usize);
        // A SETUP or a reset that cut the transfer is handled as the next event.
        let _ = self.controller.control_in(&self.control[..length], zlp).await;
        true
    }

    async fn send(&mut self, data: &[u8], setup: &Setup) -> bool {
        let length = data.len().min(self.control.len());
        self.control[..length].copy_from_slice(&data[..length]);
        self.reply(length, setup).await
    }

    async fn get_descriptor(&mut self, setup: &Setup) -> bool {
        let [index, kind] = setup.value.to_le_bytes();
        let other = if self.speed == Speed::High { Speed::Full } else { Speed::High };
        let high_speed_controller = self.controller.speed() == Speed::High;
        match kind {
            DESC_DEVICE => {
                let device = self.descriptors.device();
                self.send(&device, setup).await
            }
            DESC_CONFIG if index == 0 => {
                let config = self.descriptors.config(self.speed, DESC_CONFIG);
                self.send(&config, setup).await
            }
            DESC_STRING => {
                let length = self.descriptors.string(index, &mut self.control);
                length != 0 && self.reply(length, setup).await
            }
            DESC_DEVICE_QUALIFIER if high_speed_controller => {
                let qualifier = self.descriptors.qualifier();
                self.send(&qualifier, setup).await
            }
            DESC_OTHER_SPEED_CONFIG if high_speed_controller && index == 0 => {
                let config = self.descriptors.config(other, DESC_OTHER_SPEED_CONFIG);
                self.send(&config, setup).await
            }
            _ => false,
        }
    }

    async fn standard(&mut self, setup: &Setup) -> bool {
        let recipient = setup.request_type & REQ_RECIPIENT_MASK;
        let endpoint = setup.index as u8;
        let ep0 = endpoint & 0x7f == 0;
        let configured = self.shared.configuration.load(Ordering::Relaxed) != 0;
        let interface = setup.index as usize;
        match setup.request {
            REQ_GET_DESCRIPTOR if recipient == REQ_RECIPIENT_INTERFACE => self.reply_from_functions(setup).await,
            REQ_GET_DESCRIPTOR => recipient == REQ_RECIPIENT_DEVICE && self.get_descriptor(setup).await,
            REQ_SET_ADDRESS => {
                if recipient != REQ_RECIPIENT_DEVICE || setup.value > 127 {
                    return false;
                }
                self.controller.set_address(setup.value as u8);
                self.controller.control_ack();
                true
            }
            REQ_GET_CONFIGURATION => {
                let value = self.shared.configuration.load(Ordering::Relaxed);
                self.send(&[value], setup).await
            }
            REQ_SET_CONFIGURATION => {
                if !self.set_configuration(setup.value as u8) {
                    return false;
                }
                self.controller.control_ack();
                true
            }
            REQ_GET_STATUS => {
                let mut status = [0; 2];
                match recipient {
                    REQ_RECIPIENT_DEVICE => {
                        if self.descriptors.info.self_powered {
                            status[0] = STATUS_SELF_POWERED;
                        }
                    }
                    REQ_RECIPIENT_INTERFACE if configured && interface < self.interfaces => {}
                    REQ_RECIPIENT_ENDPOINT if ep0 || self.active_endpoint(endpoint).is_some() => {
                        if !ep0 && self.controller.is_stalled(endpoint) {
                            status[0] = STATUS_HALTED;
                        }
                    }
                    _ => return false,
                }
                self.send(&status, setup).await
            }
            REQ_CLEAR_FEATURE | REQ_SET_FEATURE => {
                if recipient != REQ_RECIPIENT_ENDPOINT || setup.value != FEATURE_ENDPOINT_HALT {
                    return false;
                }
                if !ep0 {
                    if self.active_endpoint(endpoint).is_none() {
                        return false;
                    }
                    self.controller.set_stall(endpoint, setup.request == REQ_SET_FEATURE);
                }
                self.controller.control_ack();
                true
            }
            REQ_GET_INTERFACE if recipient == REQ_RECIPIENT_INTERFACE && configured && interface < self.interfaces => {
                let alternate = self.alternates[interface];
                self.send(&[alternate], setup).await
            }
            REQ_SET_INTERFACE if recipient == REQ_RECIPIENT_INTERFACE && configured && interface < self.interfaces => {
                if !self.set_interface(interface as u8, setup.value as u8) {
                    return false;
                }
                self.controller.control_ack();
                true
            }
            _ => false,
        }
    }

    async fn function_request(&mut self, setup: &Setup) -> bool {
        let length = setup.length as usize;
        if setup.is_in() {
            return self.reply_from_functions(setup).await;
        }
        if length > self.control.len() {
            return false;
        }
        let received = if length == 0 {
            0
        } else {
            match self.controller.control_out(&mut self.control[..length]).await {
                Ok(received) => received,
                Err(_) => return true,
            }
        };
        let mut control = core::mem::take(&mut self.control);
        let handled = self.call_functions(setup, &mut control[..received]).is_some();
        self.control = control;
        if handled {
            self.controller.control_ack();
        }
        handled
    }

    async fn reply_from_functions(&mut self, setup: &Setup) -> bool {
        let mut control = core::mem::take(&mut self.control);
        let length = self.call_functions(setup, &mut control);
        self.control = control;
        match length {
            Some(length) => self.reply(length.min(self.control.len()), setup).await,
            None => false,
        }
    }

    fn call_functions(&self, setup: &Setup, data: &mut [u8]) -> Option<usize> {
        let configured = self.shared.configuration.load(Ordering::Relaxed) != 0;
        match setup.request_type & REQ_RECIPIENT_MASK {
            REQ_RECIPIENT_INTERFACE => {
                let interface = setup.index as u8 as usize;
                if !configured || interface >= self.interfaces {
                    return None;
                }
                self.functions[self.descriptors.owners[interface]].control(setup, data)
            }
            REQ_RECIPIENT_ENDPOINT => {
                let endpoint = self.active_endpoint(setup.index as u8)?;
                self.functions[self.descriptors.owners[endpoint.interface as usize]].control(setup, data)
            }
            REQ_RECIPIENT_DEVICE => self.functions.iter().find_map(|function| function.control(setup, data)),
            _ => None,
        }
    }

    fn endpoints(&self) -> &[EndpointInfo] {
        &self.descriptors.configs[self.speed as usize].endpoints
    }

    fn active_endpoint(&self, address: u8) -> Option<EndpointInfo> {
        if self.shared.configuration.load(Ordering::Relaxed) == 0 {
            return None;
        }
        self.endpoints()
            .iter()
            .find(|e| e.address == address && e.alternate == self.alternates[e.interface as usize])
            .copied()
    }

    fn open_alternate(&self, interface: u8, alternate: u8) {
        for endpoint in self.endpoints() {
            if endpoint.interface == interface
                && endpoint.alternate == alternate
                && let Err(error) =
                    self.controller.open(endpoint.address, endpoint.kind, endpoint.max_packet, endpoint.interval)
            {
                devkit::error!("endpoint {:#04x}: {error:?}", endpoint.address);
            }
        }
    }

    fn close_alternate(&self, interface: u8) {
        for endpoint in self.endpoints() {
            if endpoint.interface == interface && endpoint.alternate == self.alternates[interface as usize] {
                self.controller.close(endpoint.address);
            }
        }
    }

    fn unconfigure(&mut self) {
        if self.shared.configuration.load(Ordering::Relaxed) == 0 {
            return;
        }
        self.shared.suspended.store(false, Ordering::Relaxed);
        for interface in 0..self.interfaces {
            self.close_alternate(interface as u8);
        }
        self.shared.configuration.store(0, Ordering::Relaxed);
        for function in &self.functions {
            function.unconfigured();
        }
    }

    fn suspend(&mut self) {
        if self.shared.configuration.load(Ordering::Relaxed) == 0 || self.shared.suspended.load(Ordering::Relaxed) {
            return;
        }
        self.shared.suspended.store(true, Ordering::Relaxed);
        for function in &self.functions {
            function.suspended();
        }
    }

    fn resume(&mut self) {
        if !self.shared.suspended.load(Ordering::Relaxed) {
            return;
        }
        self.shared.suspended.store(false, Ordering::Relaxed);
        for function in &self.functions {
            function.resumed();
        }
    }

    fn set_configuration(&mut self, value: u8) -> bool {
        if value != 0 && value != CONFIGURATION_VALUE {
            return false;
        }
        self.unconfigure();
        if value == 0 {
            return true;
        }
        self.alternates.fill(0);
        for interface in 0..self.interfaces {
            self.open_alternate(interface as u8, 0);
        }
        self.shared.configuration.store(value, Ordering::Relaxed);
        for function in &self.functions {
            function.configured();
        }
        info!("configured");
        true
    }

    fn set_interface(&mut self, interface: u8, alternate: u8) -> bool {
        if !has_alternate(&self.descriptors.configs[self.speed as usize], interface, alternate) {
            return false;
        }
        let index = interface as usize;
        let previous = self.alternates[index];
        self.close_alternate(interface);
        self.alternates[index] = alternate;
        self.open_alternate(interface, alternate);
        if self.functions[self.descriptors.owners[index]].set_alternate(interface, alternate) {
            return true;
        }
        self.close_alternate(interface);
        self.alternates[index] = previous;
        self.open_alternate(interface, previous);
        false
    }
}
