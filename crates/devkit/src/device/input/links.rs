/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::recognizer::configure;
use super::reports::Sink;
use super::{Input, Watch};
use crate::device::Event;
use crate::sync::Mutex;

/// Keeps a sink attached to the devices that it accepts, as they come and go.
pub(super) struct Links {
    sink: Arc<dyn Sink>,
    inputs: Arc<Mutex<Vec<Input>>>,
    watch: Option<Watch>,
}

impl Links {
    pub fn new(sink: Arc<dyn Sink>) -> Self {
        let inputs = Arc::new(Mutex::new(Vec::<Input>::new()));
        let watch = {
            let (sink, inputs) = (sink.clone(), inputs.clone());
            Input::watch(move |input, event| match event {
                Event::DeviceAdded if sink.accepts(input.info()) => {
                    input.driver().reports().attach(&sink);
                    inputs.lock().push(input.clone());
                    configure(input);
                }
                Event::DeviceRemoved => {
                    inputs.lock().retain(|i| i.id() != input.id());
                    input.driver().reports().detach(&sink);
                }
                _ => {}
            })
        };
        Self { sink, inputs, watch: Some(watch) }
    }
}

impl Drop for Links {
    fn drop(&mut self) {
        drop(self.watch.take());
        let inputs = core::mem::take(&mut *self.inputs.lock());
        for input in inputs {
            input.driver().reports().detach(&self.sink);
            configure(&input);
        }
    }
}
