/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Without any hardware: nothing is supported.
 */

use core::future::Future;
use core::marker::PhantomData;
use core::pin::Pin;
use core::task::{Context, Poll};

use crate::decoder::{Frame, Laying};
use crate::error::{Error, Result};
use crate::operation::{Operation, Region};

pub struct Slot;

impl Slot {
    pub const fn new() -> Self {
        Self
    }
}

pub enum Job {}

impl Future for Job {
    type Output = Result<()>;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<()>> {
        match *self {}
    }
}

pub unsafe fn submit(_: &Operation, _: *mut Slot) -> Result<Job> {
    Err(Error::Unsupported)
}

pub fn init_decoder() -> Result<()> {
    Err(Error::Unsupported)
}

pub struct Decoding<'a>(PhantomData<&'a ()>);

impl<'a> Decoding<'a> {
    pub unsafe fn new(_: &Frame<'a>) -> Result<Self> {
        Err(Error::Unsupported)
    }

    pub async fn next(&mut self) -> Result<Option<u16>> {
        Err(Error::Unsupported)
    }
}

pub fn release_strip(_: u16) {}

pub struct Rendering<'a>(PhantomData<&'a ()>);

impl<'a> Rendering<'a> {
    pub unsafe fn new(_: &Frame<'a>, _: Laying, _: &Region) -> Result<Self> {
        Err(Error::Unsupported)
    }

    pub async fn finish(&mut self) -> Result<()> {
        Err(Error::Unsupported)
    }
}
