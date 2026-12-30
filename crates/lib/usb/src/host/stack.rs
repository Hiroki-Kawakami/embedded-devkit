/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::collections::VecDeque;
use alloc::sync::{Arc, Weak};
use alloc::vec::Vec;
use core::future::{Future, poll_fn};
use core::pin::pin;
use core::task::{Poll, Waker};

use devkit::device::usb::{AnyHostController, HostPort};
use devkit::hal::usb::HostEvent;
use devkit::sync::{Mutex, Signal};
use devkit::thread::{self, JoinHandle};
use devkit::time::Duration;
use devkit::{error, executor, info};

use super::Device;
use super::enumeration::Enumerator;

/// For the contacts of a plug to settle, of USB 2.0.
const DEBOUNCE: Duration = Duration::from_millis(100);

#[derive(Clone, Debug)]
pub enum Event {
    /// It is configured, with its first configuration.
    Arrived(Device),
    Left(Device),
}

#[derive(Default)]
struct Queue {
    events: VecDeque<Event>,
    waker: Option<Waker>,
}

#[derive(Default)]
struct Devices {
    present: Vec<Device>,
    watches: Vec<Weak<Mutex<Queue>>>,
}

impl Devices {
    fn publish(&mut self, event: Event) {
        self.watches.retain(|watch| {
            let Some(queue) = watch.upgrade() else { return false };
            let mut queue = queue.lock();
            queue.events.push_back(event.clone());
            queue.waker.take().into_iter().for_each(Waker::wake);
            true
        });
    }
}

struct Shared {
    controller: AnyHostController,
    devices: Mutex<Devices>,
    stop: Signal<()>,
}

/// A port that enumerates what is plugged into it. It goes on without this.
pub struct Host {
    shared: Arc<Shared>,
    thread: JoinHandle<()>,
}

impl Host {
    pub fn start(port: HostPort) -> Result<Self, thread::SpawnError> {
        let shared =
            Arc::new(Shared { controller: port.controller, devices: Mutex::new(Devices::default()), stop: Signal::new() });
        let thread = thread::Builder::new().name("usb_host").config(devkit_config::usb::HOST_THREAD).spawn({
            let shared = shared.clone();
            move || executor::block_on(shared.run())
        })?;
        Ok(Self { shared, thread })
    }

    pub fn devices(&self) -> Vec<Device> {
        self.shared.devices.lock().present.clone()
    }

    /// The devices there are, as `Arrived`, and then what comes and goes.
    pub fn watch(&self) -> Watch {
        let mut devices = self.shared.devices.lock();
        let events = devices.present.iter().cloned().map(Event::Arrived).collect();
        let queue = Arc::new(Mutex::new(Queue { events, waker: None }));
        devices.watches.push(Arc::downgrade(&queue));
        Watch(queue)
    }

    /// Lets go of the devices, as if they were unplugged, and ends the thread.
    /// The port can be taken again once the last `Device` is dropped.
    pub fn stop(self) {
        self.shared.stop.signal(());
        self.thread.join();
    }
}

/// Events queue up until they are read. After `Host::stop`, none come.
pub struct Watch(Arc<Mutex<Queue>>);

impl Watch {
    pub async fn next(&mut self) -> Event {
        poll_fn(|cx| {
            let mut queue = self.0.lock();
            match queue.events.pop_front() {
                Some(event) => Poll::Ready(event),
                None => {
                    queue.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}

impl Shared {
    async fn run(&self) {
        if let Err(error) = self.controller.start().await {
            error!("usb: the port does not start: {error:?}");
            self.stop.wait_async().await;
        } else {
            let mut events = pin!(self.follow());
            let mut stop = pin!(self.stop.wait_async());
            poll_fn(|cx| match stop.as_mut().poll(cx) {
                Poll::Ready(()) => Poll::Ready(()),
                Poll::Pending => events.as_mut().poll(cx),
            })
            .await;
        }
        self.controller.stop().await;
        self.leave();
    }

    async fn follow(&self) {
        let mut enumerator = Enumerator::new(self.controller.clone());
        let mut next = None;
        loop {
            let event = match next.take() {
                Some(event) => event,
                None => self.controller.event().await,
            };
            self.leave();
            if event == HostEvent::Disconnected {
                continue;
            }
            if let Ok(event) = executor::timeout(DEBOUNCE, self.controller.event()).await {
                next = Some(event);
                continue;
            }
            match enumerator.enumerate().await {
                Ok(device) => self.arrive(device),
                Err(error) => error!("usb: a device cannot be used: {error:?}"),
            }
        }
    }

    fn arrive(&self, device: Device) {
        let descriptor = device.descriptor();
        info!(
            "usb: device {}: {:04x}:{:04x} {}, {:?} speed",
            device.address(),
            descriptor.vendor_id,
            descriptor.product_id,
            device.product(),
            device.speed()
        );
        let mut devices = self.devices.lock();
        devices.present.push(device.clone());
        devices.publish(Event::Arrived(device));
    }

    fn leave(&self) {
        let mut devices = self.devices.lock();
        for device in core::mem::take(&mut devices.present) {
            info!("usb: device {} is gone", device.address());
            device.set_gone();
            devices.publish(Event::Left(device));
        }
    }
}
