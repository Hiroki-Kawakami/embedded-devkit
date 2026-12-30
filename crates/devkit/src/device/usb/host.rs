/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::sync::Arc;

use super::Operation;
use crate::hal;
use crate::hal::usb::{ControlData, HostController, HostEvent, Pipe, PipeConfig, Setup, Speed};
use crate::{IoSlice, IoSliceMut};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HostRole {
    /// The fastest it runs at.
    pub speed: Speed,
}

/// A port that was taken as a host.
pub struct HostPort {
    pub controller: AnyHostController,
}

/// A host controller of any type. Clones are of the same one, which is dropped
/// with the last of them.
#[derive(Clone)]
pub struct AnyHostController(Arc<dyn DynHostController>);

trait DynHostController: Send + Sync {
    fn speed(&self) -> Speed;
    fn start(&self) -> Operation<'_, hal::Result<()>>;
    fn stop(&self) -> Operation<'_, ()>;
    fn event(&self) -> Operation<'_, HostEvent>;
    fn is_connected(&self) -> bool;
    fn reset(&self) -> Operation<'_, hal::Result<Speed>>;
    fn open(&self, config: &PipeConfig) -> hal::Result<Pipe>;
    fn close(&self, pipe: Pipe);
    fn clear(&self, pipe: Pipe);
    fn control<'a>(&'a self, pipe: Pipe, setup: &'a Setup, data: ControlData<'a>) -> Operation<'a, hal::Result<usize>>;
    fn write<'a>(&'a self, pipe: Pipe, data: IoSlice<'a>, zlp: bool) -> Operation<'a, hal::Result<()>>;
    fn read<'a>(&'a self, pipe: Pipe, buffer: IoSliceMut<'a>) -> Operation<'a, hal::Result<usize>>;
}

struct Bound<C>(C);

impl<C: HostController> DynHostController for Bound<C> {
    fn speed(&self) -> Speed {
        C::SPEED
    }

    fn start(&self) -> Operation<'_, hal::Result<()>> {
        Box::pin(self.0.start())
    }

    fn stop(&self) -> Operation<'_, ()> {
        Box::pin(self.0.stop())
    }

    fn event(&self) -> Operation<'_, HostEvent> {
        Box::pin(self.0.event())
    }

    fn is_connected(&self) -> bool {
        self.0.is_connected()
    }

    fn reset(&self) -> Operation<'_, hal::Result<Speed>> {
        Box::pin(self.0.reset())
    }

    fn open(&self, config: &PipeConfig) -> hal::Result<Pipe> {
        self.0.open(config)
    }

    fn close(&self, pipe: Pipe) {
        self.0.close(pipe);
    }

    fn clear(&self, pipe: Pipe) {
        self.0.clear(pipe);
    }

    fn control<'a>(&'a self, pipe: Pipe, setup: &'a Setup, data: ControlData<'a>) -> Operation<'a, hal::Result<usize>> {
        Box::pin(self.0.control(pipe, setup, data))
    }

    fn write<'a>(&'a self, pipe: Pipe, data: IoSlice<'a>, zlp: bool) -> Operation<'a, hal::Result<()>> {
        Box::pin(self.0.write(pipe, data, zlp))
    }

    fn read<'a>(&'a self, pipe: Pipe, buffer: IoSliceMut<'a>) -> Operation<'a, hal::Result<usize>> {
        Box::pin(self.0.read(pipe, buffer))
    }
}

/// See `HostController` for what these do.
impl AnyHostController {
    pub fn new<C: HostController>(controller: C) -> Self {
        Self(Arc::new(Bound(controller)))
    }

    pub fn speed(&self) -> Speed {
        self.0.speed()
    }

    pub async fn start(&self) -> hal::Result<()> {
        self.0.start().await
    }

    pub async fn stop(&self) {
        self.0.stop().await;
    }

    pub async fn event(&self) -> HostEvent {
        self.0.event().await
    }

    pub fn is_connected(&self) -> bool {
        self.0.is_connected()
    }

    pub async fn reset(&self) -> hal::Result<Speed> {
        self.0.reset().await
    }

    pub fn open(&self, config: &PipeConfig) -> hal::Result<Pipe> {
        self.0.open(config)
    }

    pub fn close(&self, pipe: Pipe) {
        self.0.close(pipe);
    }

    pub fn clear(&self, pipe: Pipe) {
        self.0.clear(pipe);
    }

    pub async fn control(&self, pipe: Pipe, setup: &Setup, data: ControlData<'_>) -> hal::Result<usize> {
        self.0.control(pipe, setup, data).await
    }

    pub async fn write(&self, pipe: Pipe, data: IoSlice<'_>, zlp: bool) -> hal::Result<()> {
        self.0.write(pipe, data, zlp).await
    }

    pub async fn read(&self, pipe: Pipe, buffer: IoSliceMut<'_>) -> hal::Result<usize> {
        self.0.read(pipe, buffer).await
    }
}
