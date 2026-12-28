/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The frames of the display, for another process that shows them.
 */

use std::path::Path;

use lorius_media_interposer::{
    Alpha, ColorSpace, FlowDefinition, FlowId, FlowKind, FlowWriter, IndexMode, Instance, PixelFormat, Result, Storage,
    VideoFormat,
};

use crate::pixels::Format;

/// What a window needs at least.
const MAX_HOLD: u32 = 3;

pub struct Picture {
    size: (u32, u32),
    id: FlowId,
    domain: String,
    /// `None` if it could not be made, which is told once.
    writer: Option<FlowWriter>,
    next: u64,
}

fn writer(domain: &Path, id: &FlowId, width: u32, height: u32) -> Result<FlowWriter> {
    let instance = Instance::new(domain)?;
    // Those that killed simulators left.
    instance.garbage_collect_flows()?;
    let format = VideoFormat {
        width,
        height,
        pixel_format: PixelFormat::Bgra8,
        alpha: Alpha::Opaque,
        color: ColorSpace::SRGB,
        yuv: None,
    };
    let definition = FlowDefinition {
        id: id.clone(),
        kind: FlowKind::Video(format),
        storage: Storage::Host,
        max_hold: MAX_HOLD,
        history: 0,
        index: IndexMode::Sequential,
        clock: None,
        grain_rate: None,
    };
    Ok(instance.create_flow_writer(&definition)?.0)
}

impl Picture {
    pub fn new(domain: &Path, width: u32, height: u32) -> Self {
        let id = FlowId::random();
        let writer = writer(domain, &id, width, height)
            .inspect_err(|error| eprintln!("simulator: cannot show the screen: {error}"))
            .ok();
        Self { size: (width, height), id, domain: domain.display().to_string(), writer, next: 0 }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn flow(&self) -> String {
        self.id.to_string()
    }

    pub fn domain(&self) -> String {
        self.domain.clone()
    }

    /// Shows a frame, of ARGB8888 with its width and height, or black.
    pub fn show(&mut self, frame: Option<(u32, u32, Vec<u32>)>) {
        let Some(writer) = &self.writer else { return };
        let Ok(mut grain) = writer.open_grain(self.next) else { return };
        self.next += 1;
        let pixels = grain.payload_mut();
        match frame {
            Some((width, height, words)) if (width, height) == self.size => Format::Argb8888.encode(&words, pixels),
            _ => pixels.fill(0),
        }
        grain.commit();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn frames_are_those_of_the_flow() {
        let domain = std::env::temp_dir().join(format!("devkit-picture-{}", std::process::id()));
        let mut picture = Picture::new(&domain, 2, 1);
        let id = picture.flow().parse().unwrap();
        let reader = Instance::new(&domain).unwrap().create_flow_reader(&id).unwrap();
        for (frame, expected) in [
            (Some((2, 1, vec![0xff10_2030, 0xff40_5060])), [0x30, 0x20, 0x10, 0xff, 0x60, 0x50, 0x40, 0xff]),
            (None, [0; 8]),
        ] {
            picture.show(frame);
            assert_eq!(reader.get_latest(Duration::from_secs(5)).unwrap().payload().unwrap(), expected);
        }
        drop((reader, picture));
        let _ = std::fs::remove_dir_all(&domain);
    }
}
