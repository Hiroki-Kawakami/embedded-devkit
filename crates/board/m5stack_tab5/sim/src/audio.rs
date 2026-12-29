/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The codec, with the speaker and the headphone jack.
 */

use devkit::device;
use devkit::device::audio::{AudioDevice, Outputs};
use devkit::hal::i2s::{SharedBus, Transmitter};
use devkit::time::Duration;
use devkit_audio::output::{Output, OutputConfig, VolumeControl};
use driver_i2s_audio::{Buffer, I2sAudio, Routing, RoutingInfo};
use driver_sim_audio::{SimAudio, set_outputs};

const BUFFER: Buffer = Buffer { block: Duration::from_millis(5), blocks: 6 };
const OUTPUT: OutputConfig =
    OutputConfig { volume: VolumeControl::Software, close_delay: Duration::from_secs(5) };

struct Amplifier;

impl Routing for Amplifier {
    const INFO: RoutingInfo =
        RoutingInfo { outputs: Outputs::SPEAKER.union(Outputs::HEADPHONE), always_on: Outputs::HEADPHONE };

    async fn set(&self, on: Outputs) -> device::Result<()> {
        set_outputs(on | Self::INFO.always_on);
        Ok(())
    }
}

pub(crate) fn init() -> device::Result<()> {
    let SimAudio { bus, codec, detect } = SimAudio::new(8000..=96_000)?;
    let line = Transmitter::new(&SharedBus::new(bus), ())?;
    let audio = AudioDevice::register(I2sAudio::new(line, codec, Amplifier, BUFFER)?.with_detect(detect))?;
    if let Err(error) = Output::of(&audio).configure(&OUTPUT) {
        devkit::error!("audio output: {error:?}");
    }
    Ok(())
}
