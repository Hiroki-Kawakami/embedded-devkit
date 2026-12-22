/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * 2D rendering into memory: shapes, text and images.
 */

#![cfg_attr(not(test), no_std)]
#![feature(core_float_math)]
#![feature(vec_repeat)]

extern crate alloc;

mod color;
mod copy;
mod damage;
mod effect;
mod font;
pub mod format;
mod geom;
mod glyph_cache;
mod image;
mod list;
mod mask_cache;
mod math;
mod pixel;
mod raster;
mod render;
pub mod simd;
mod slot;
mod surface;
mod target;
mod text;

pub use color::Color;
pub use copy::copy;
pub use damage::Damage;
pub use effect::{Radius, Ring, Shadow};
pub use font::Font;
pub use format::ImageFormat;
pub use geom::{Corners, Rect, Rotation, Sides, Size};
pub use glyph_cache::GlyphCache;
pub use image::{Image, ImageBuf, ImageResource, ImageSource};
pub use list::{DisplayList, Op, overlap};
pub use mask_cache::MaskCache;
pub use pixel::{Argb8888, Bgr888, L8, Pixel, Rgb565};
pub use raster::{Raster, RasterTarget};
pub use render::{ClipStore, Prepared, draw, draw_from};
pub use slot::ResourceSlot;
pub use surface::Surface;
pub use target::Target;
pub use text::{Align, Elide, FontChain, Overflow, PlacedGlyph, TextOptions, TextRun};

#[cfg(test)]
mod tests;
