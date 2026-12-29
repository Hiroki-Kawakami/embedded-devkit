/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * What the program plays, for another process that makes it heard.
 */

use std::path::{Path, PathBuf};

use lorius_media_interposer::{
    AudioFlow, AudioWriter, FlowDefinition, FlowId, FlowKind, IndexMode, Instance, Result, SampleFormat, Samples,
    Storage,
};

use crate::devices::AudioFormat;

/// Of a second, that readers can be late by.
const HISTORY: u32 = 2;

struct Flow {
    format: AudioFormat,
    /// Of a block.
    frames: usize,
    /// `None` if it could not be made, which is told once.
    writer: Option<AudioWriter>,
}

pub struct Sound {
    domain: PathBuf,
    flow: Option<Flow>,
}

fn writer(domain: &Path, id: &FlowId, format: &AudioFormat, frames: usize) -> Result<AudioWriter> {
    let instance = Instance::new(domain)?;
    // Those that killed simulators left.
    instance.garbage_collect_flows()?;
    let max_write = frames as u32;
    let audio = AudioFlow {
        sample_rate: format.rate,
        channels: format.channels.into(),
        layout: None,
        format: match format.bits {
            16 => SampleFormat::S16,
            24 => SampleFormat::S24,
            _ => SampleFormat::S32,
        },
        history: (format.rate / HISTORY).max(max_write),
        max_write,
    };
    let definition = FlowDefinition {
        id: id.clone(),
        kind: FlowKind::Audio(audio),
        storage: Storage::Host,
        max_hold: 0,
        history: 0,
        index: IndexMode::Sequential,
        clock: None,
        grain_rate: None,
    };
    Ok(instance.create_audio_writer(&definition)?.0)
}

fn write(writer: &mut AudioWriter, format: &AudioFormat, block: &[u8]) -> Result<()> {
    let index = writer.next_index();
    if format.bits == 16 {
        let samples: Vec<i16> = block.as_chunks().0.iter().map(|sample| i16::from_le_bytes(*sample)).collect();
        return writer.write(index, None, Samples::Interleaved(&samples));
    }
    let bytes = format.bits as usize / 8;
    let word = |sample: &[u8]| {
        let mut word = [0; 4];
        word[4 - bytes..].copy_from_slice(sample);
        i32::from_le_bytes(word)
    };
    let samples: Vec<i32> = block.chunks_exact(bytes).map(word).collect();
    writer.write(index, None, Samples::Interleaved(&samples))
}

impl Sound {
    pub fn new(domain: PathBuf) -> Self {
        Self { domain, flow: None }
    }

    /// Returns the flow and its domain if it is another one from this block on.
    pub fn play(&mut self, format: &AudioFormat, block: &[u8]) -> Option<(String, String)> {
        let frames = block.len() / format.frame_bytes();
        let is_same = |flow: &&mut Flow| flow.format == *format && flow.frames == frames;
        let mut made = None;
        let flow = match self.flow.as_mut().filter(is_same) {
            Some(flow) => flow,
            None => {
                let id = FlowId::random();
                let writer = writer(&self.domain, &id, format, frames)
                    .inspect_err(|error| eprintln!("simulator: cannot pass on the sound: {error}"))
                    .ok();
                made = writer.is_some().then(|| (id.to_string(), self.domain.display().to_string()));
                self.flow.insert(Flow { format: *format, frames, writer })
            }
        };
        if let Some(writer) = &mut flow.writer
            && let Err(error) = write(writer, format, block)
        {
            eprintln!("simulator: the sound: {error}");
            flow.writer = None;
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use lorius_media_interposer::SamplesMut;

    use super::*;

    #[test]
    fn each_format_has_a_flow() {
        let domain = std::env::temp_dir().join(format!("devkit-sound-{}", std::process::id()));
        let mut sound = Sound::new(domain.clone());
        let mut hear = |format: AudioFormat, block: &[u8]| {
            let (id, _) = sound.play(&format, block).unwrap();
            assert_eq!(sound.play(&format, block), None);
            let reader = Instance::new(&domain).unwrap().create_audio_reader(&id.parse().unwrap()).unwrap();
            assert_eq!(reader.available(), 0..2 * (block.len() / format.frame_bytes()) as u64);
            let mut samples = vec![0f32; block.len() / format.frame_bytes() * format.channels as usize];
            reader.read(0, SamplesMut::Interleaved(&mut samples), Duration::ZERO).unwrap();
            samples
        };
        let stereo = AudioFormat { rate: 48_000, bits: 16, channels: 2 };
        assert_eq!(hear(stereo, &[0, 0x40, 0, 0xc0]), [0.5, -0.5]);
        let mono = AudioFormat { rate: 8000, bits: 24, channels: 1 };
        assert_eq!(hear(mono, &[0, 0, 0x40, 0, 0, 0xc0]), [0.5, -0.5]);
        assert_eq!(hear(AudioFormat { bits: 32, ..mono }, &[0, 0, 0, 0x40]), [0.5]);
        let _ = std::fs::remove_dir_all(&domain);
    }
}
