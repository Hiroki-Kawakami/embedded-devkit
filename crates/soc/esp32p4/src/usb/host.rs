/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::ptr;

use devkit::hal;
use devkit::hal::usb::{ControlData, HostController, HostEvent, Pipe, PipeConfig, Setup, Speed};
use devkit::{IoSlice, IoSliceMut, executor};
use driver_synopsys::dwc2::host::handler;

use super::{FullSpeed, Handler, HighSpeed, Pins, Port, Role, Supply};

/// A controller as a host. It has its PHY and the 5 V only while it is started.
/// It stops when dropped, but only `stop` switches the 5 V off.
pub struct UsbHost<P: Port> {
    port: P,
    supply: &'static Supply,
}

impl UsbHost<FullSpeed> {
    /// Handles the interrupt on the calling core. From a thread.
    pub fn full_speed(pins: Pins, supply: &'static Supply) -> hal::Result<Self> {
        Ok(Self { port: FullSpeed::new(pins, handler_of::<FullSpeed>())?, supply })
    }
}

impl UsbHost<HighSpeed> {
    /// Handles the interrupt on the calling core. From a thread.
    pub fn high_speed(supply: &'static Supply) -> hal::Result<Self> {
        Ok(Self { port: HighSpeed::new(handler_of::<HighSpeed>())?, supply })
    }
}

fn handler_of<P: Port>() -> Handler {
    (handler, ptr::from_ref(P::host()).cast_mut().cast())
}

impl<P: Port> Drop for UsbHost<P> {
    fn drop(&mut self) {
        P::host().stop();
        self.port.detach();
    }
}

impl<P: Port> HostController for UsbHost<P> {
    const SPEED: Speed = P::SPEED;

    async fn start(&self) -> hal::Result<()> {
        self.port.attach(Role::Host);
        executor::sleep(P::UNPLUGGED).await;
        P::host().start().await?;
        self.supply.switch(true).await
    }

    async fn stop(&self) {
        P::host().stop();
        executor::sleep(P::UNPLUGGED).await;
        self.port.detach();
        if let Err(error) = self.supply.switch(false).await {
            devkit::error!("USB: the 5 V stay on: {error:?}");
        }
    }

    async fn event(&self) -> HostEvent {
        P::host().event().await
    }

    fn is_connected(&self) -> bool {
        P::host().is_connected()
    }

    async fn reset(&self) -> hal::Result<Speed> {
        P::host().reset().await
    }

    fn open(&self, config: &PipeConfig) -> hal::Result<Pipe> {
        P::host().open(config)
    }

    fn close(&self, pipe: Pipe) {
        P::host().close(pipe);
    }

    fn clear(&self, pipe: Pipe) {
        P::host().clear(pipe);
    }

    async fn control(&self, pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> hal::Result<usize> {
        P::host().control(pipe, setup, data).await
    }

    async fn write(&self, pipe: Pipe, data: IoSlice<'_>, zlp: bool) -> hal::Result<()> {
        P::host().write(pipe, data, zlp).await
    }

    async fn read(&self, pipe: Pipe, buffer: IoSliceMut<'_>) -> hal::Result<usize> {
        P::host().read(pipe, buffer).await
    }
}
