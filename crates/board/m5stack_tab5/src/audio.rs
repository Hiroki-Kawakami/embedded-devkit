/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The codec, with the speaker and the headphone jack, and the ADC of the
 * microphones.
 */

use alloc::sync::Arc;

use devkit::device::audio::{
    AudioDevice, AudioInput, InputConfig, InputRouting, InputRoutingInfo, Inputs, Jack, OutputRouting,
    OutputRoutingInfo, Outputs, PinDetect, Polled, Source,
};
use devkit::device::{self, Event};
use devkit::executor::sleep;
use devkit::hal::gpio::OutputPin;
use devkit::hal::i2c::Device;
use devkit::hal::i2s::{Receiver, SharedBus, Transmitter};
use devkit::sync::Mutex;
use devkit::time::Duration;
use devkit_audio::output::{Correction, Filter, Output, OutputConfig, VolumeControl};
use driver_es7210::{Es7210, MIC1, MIC2, MIC3, MIC4};
use driver_es8388::{Es8388, LOUT1, ROUT1};
use driver_i2s_audio::{Buffer, I2sAudio, I2sAudioInput};
use driver_pi4ioe::{Input as ExpanderInput, Output as ExpanderOutput, Pi4ioe};
use soc_esp32p4::i2c::I2c;
use soc_esp32p4::i2s::{Config, I2s};

use crate::{HEADPHONE_DETECT, SPEAKER_ENABLE};

const I2S: Config = Config { mclk: Some(30), bclk: 27, ws: 29, mclk_multiple: 256, slot_bits: 32 };
const DATA_OUT: usize = 26;
const DATA_IN: usize = 28;
const BUFFER: Buffer = Buffer { block: Duration::from_millis(5), blocks: 6 };
const MICROPHONE_GAIN_DB: f32 = 24.0;
/// Of the left output of the codec.
const REFERENCE_GAIN_DB: f32 = 0.0;
const DETECT_PERIOD: Duration = Duration::from_millis(200);
/// The amplifier drops what it gets in this time after it is turned on.
const AMPLIFIER_START: Duration = Duration::from_millis(150);

/// Each time the codec turns its outputs on or off, headphones click, which
/// this keeps out of the gaps between streams.
const OUTPUT: OutputConfig =
    OutputConfig { volume: VolumeControl::Software, close_delay: Duration::from_secs(5) };
/// The speaker is on the left output only.
const SPEAKER: Correction = Correction { filters: &[], mono: true };
const HEADPHONE: Correction = Correction {
    filters: &[
        Filter::HighPass { hz: 50.0, q: 0.707 },
        Filter::LowShelf { hz: 150.0, q: 0.707, db: 10.0 },
        Filter::Peaking { hz: 1000.0, q: 0.8, db: -4.0 },
        Filter::Peaking { hz: 2500.0, q: 1.0, db: -3.0 },
    ],
    mono: false,
};

/// The headphones are on the outputs of the codec, the speaker on an amplifier
/// after one of them.
struct Routing {
    amplifier: Mutex<ExpanderOutput<I2c>>,
    jack: PinDetect<ExpanderInput<I2c>, Polled>,
}

impl OutputRouting for Routing {
    const INFO: OutputRoutingInfo = OutputRoutingInfo {
        outputs: Outputs::SPEAKER.union(Outputs::HEADPHONE),
        detectable: Outputs::HEADPHONE,
        always_on: Outputs::HEADPHONE,
    };

    async fn set(&self, on: Outputs) -> device::Result<()> {
        let speaker = on.contains(Outputs::SPEAKER);
        self.amplifier.lock_async().await.set(speaker).await?;
        if speaker {
            sleep(AMPLIFIER_START).await;
        }
        Ok(())
    }

    async fn run(&self, jack: &Jack) {
        self.jack.run(jack).await;
    }
}

struct Microphones;

impl InputRouting for Microphones {
    const INFO: InputRoutingInfo = InputRoutingInfo {
        modes: &[&[Source::MICROPHONE_LEFT, Source::MICROPHONE_RIGHT, Source::HEADSET, Source::REFERENCE]],
    };

    async fn open(&self, config: &InputConfig<'_>, inputs: &mut Inputs) -> device::Result<()> {
        for &source in config.sources {
            match source {
                Source::MICROPHONE_LEFT => inputs.add(MIC1, MICROPHONE_GAIN_DB),
                Source::MICROPHONE_RIGHT => inputs.add(MIC2, MICROPHONE_GAIN_DB),
                Source::HEADSET => inputs.add(MIC4, MICROPHONE_GAIN_DB),
                Source::REFERENCE => inputs.add(MIC3, REFERENCE_GAIN_DB),
                _ => return Err(device::Error::Unsupported),
            }
        }
        Ok(())
    }
}

pub(crate) fn bus() -> device::Result<Arc<SharedBus<I2s>>> {
    Ok(I2s::new(&I2S)?)
}

pub(crate) async fn init_input(bus: &Arc<SharedBus<I2s>>, adc: Device<I2c>) -> device::Result<()> {
    let adc = Es7210::new(adc).await?;
    AudioInput::register(I2sAudioInput::new(Receiver::new(bus, DATA_IN)?, adc, BUFFER)?, Microphones)?;
    Ok(())
}

pub(crate) async fn init_output(
    bus: &Arc<SharedBus<I2s>>,
    codec: Device<I2c>,
    expander: &Arc<Pi4ioe<I2c>>,
) -> device::Result<()> {
    let codec = Es8388::new(codec, LOUT1 | ROUT1).await?;
    let line = Transmitter::new(bus, DATA_OUT)?;
    let routing = Routing {
        amplifier: Mutex::new(expander.output(SPEAKER_ENABLE)?),
        jack: PinDetect::polled(expander.input(HEADPHONE_DETECT)?, true, Outputs::HEADPHONE, DETECT_PERIOD),
    };
    let audio = AudioDevice::register(I2sAudio::new(line, codec, BUFFER)?, routing)?;

    let output = Output::of(&audio);
    if let Err(error) = output.configure(&OUTPUT) {
        devkit::error!("audio output: {error:?}");
    }
    output.set_correction(&SPEAKER);
    let watch = AudioDevice::watch(move |device, event| {
        if device.id() != audio.id() {
            return;
        }
        match event {
            Event::HeadphoneInserted => output.set_correction(&HEADPHONE),
            Event::HeadphoneRemoved => output.set_correction(&SPEAKER),
            _ => {}
        }
    });
    // Runs for good.
    core::mem::forget(watch);
    Ok(())
}
