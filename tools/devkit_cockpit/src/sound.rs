/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Plays the sound of the simulator on the host.
 */

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use lorius::audio::{self, Device, Gain, GainControl, Graph, Meter, MeterReader, NodeId, Section, fifo};
use lorius::media_interposer::{self, AudioReader, FlowId, FlowKind, Instance, SamplesMut};

/// How much later than usual a block may come without a gap.
const LATENCY: Duration = Duration::from_millis(10);
const CAPACITY: Duration = Duration::from_secs(1);
/// How long a flow is waited for at once.
const POLL: Duration = Duration::from_millis(100);
/// Longer than what was written lasts, once a flow is over.
const TAIL: Duration = Duration::from_millis(300);

struct Output {
    _graph: Graph,
    section: Section,
    /// What each flow is connected to.
    mix: NodeId,
    gain: GainControl,
    meter: MeterReader,
}

impl Output {
    fn open() -> audio::Result<Self> {
        let graph = Graph::new()?;
        let section = graph.output(Device::Default)?;
        let ((gain, control), (meter, reader)) = (Gain::new(0.0), Meter::new());
        let mix = section.edit(|edit| {
            let mix = edit.add_mixer(&[]);
            let gain = edit.add_after(mix, gain);
            let meter = edit.add_after(gain, meter);
            edit.connect(meter, edit.output());
            mix
        })?;
        Ok(Self { _graph: graph, section, mix, gain: control, meter: reader })
    }
}

#[derive(Default)]
struct Shared {
    /// `None` if there cannot be one, which is told once.
    output: OnceLock<Option<Output>>,
    gain: Mutex<f32>,
    /// Counts the flows. Only the last one goes on.
    flows: AtomicU64,
}

impl Shared {
    /// Opens it first, which takes a while.
    fn output(&self) -> Option<&Output> {
        let open = || Output::open().inspect_err(|error| eprintln!("cockpit: there is no sound: {error}")).ok();
        let output = self.output.get_or_init(open).as_ref()?;
        output.gain.set(*self.gain.lock().unwrap());
        Some(output)
    }
}

/// Clones are the same one.
#[derive(Clone, Default)]
pub struct Sound(Arc<Shared>);

impl Sound {
    /// Gets ready, so that nothing of the first flow is missed.
    pub fn open(&self) {
        let shared = self.0.clone();
        thread::spawn(move || shared.output().is_some());
    }

    /// `gain` multiplies the samples.
    pub fn set_gain(&self, gain: f32) {
        let mut last = self.0.gain.lock().unwrap();
        *last = gain;
        if let Some(Some(output)) = self.0.output.get() {
            output.gain.set(gain);
        }
    }

    /// The highest samples of the left and the right since the last call.
    pub fn peaks(&self) -> [f32; 2] {
        match self.0.output.get() {
            Some(Some(output)) => [0, 1].map(|channel| output.meter.level(channel).peak),
            _ => [0.0; 2],
        }
    }

    /// In place of the flow before.
    pub fn play(&self, domain: &str, flow: FlowId) {
        let (shared, domain) = (self.0.clone(), domain.to_owned());
        let number = shared.flows.fetch_add(1, Ordering::Relaxed) + 1;
        thread::spawn(move || {
            let reader = Instance::new(Path::new(&domain)).and_then(|instance| instance.create_audio_reader(&flow));
            let played = match (reader, shared.output()) {
                (Ok(reader), Some(output)) => {
                    let is_last = || shared.flows.load(Ordering::Relaxed) == number;
                    play(output, &reader, is_last).map_err(|error| error.to_string())
                }
                (Err(error), _) => Err(error.to_string()),
                (_, None) => Ok(()),
            };
            if let Err(error) = played {
                eprintln!("cockpit: cannot play the sound: {error}");
            }
        });
    }
}

/// Until the flow is over.
fn play(output: &Output, reader: &AudioReader, is_last: impl Fn() -> bool) -> audio::Result<()> {
    let FlowKind::Audio(flow) = &reader.definition().kind else { return Ok(()) };
    let (channels, block) = (flow.channels as usize, u64::from(flow.max_write));
    let block_time = Duration::from_secs_f64(f64::from(flow.max_write) / f64::from(flow.sample_rate));
    let (mut writer, source) = fifo(channels, flow.sample_rate, CAPACITY)?;
    let source = source.live(block_time + LATENCY);
    let node = output.section.edit(|edit| {
        let node = edit.add(source);
        edit.connect(node, output.mix);
        node
    })?;
    let mut samples = vec![0f32; block as usize * channels];
    let mut next = 0;
    loop {
        let there = reader.available();
        next = there.start.max(next);
        // Waits for a sample if there is none.
        let count = there.end.saturating_sub(next).clamp(1, block);
        let samples = &mut samples[..count as usize * channels];
        match reader.read(next, SamplesMut::Interleaved(samples), POLL) {
            Ok(()) => {
                writer.write(samples);
                next += count;
            }
            Err(media_interposer::Error::SamplesUnavailable(_)) => {}
            Err(_) if reader.is_active() && is_last() => {}
            Err(_) => break,
        }
    }
    thread::sleep(TAIL);
    output.section.edit(|edit| edit.remove(node))
}
