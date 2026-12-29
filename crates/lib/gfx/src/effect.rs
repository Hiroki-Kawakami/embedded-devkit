/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use crate::geom::{Corners, Rect};
use crate::math::turns;

const SUBSAMPLES: i32 = 4;
const BOX_PASSES: usize = 3;

/// How round the corners of a rectangle are; 0 leaves them square.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Radius {
    px: u16,
    corners: Corners,
}

impl Radius {
    pub const fn new(px: u16) -> Self {
        Self { px, corners: Corners::ALL }
    }

    /// The same rounding only `corners`; the others stay square.
    pub const fn only(self, corners: Corners) -> Self {
        Self { corners, ..self }
    }

    pub const fn px(&self) -> u16 {
        self.px
    }

    pub const fn corners(&self) -> Corners {
        self.corners
    }
}

impl From<u16> for Radius {
    fn from(px: u16) -> Self {
        Self::new(px)
    }
}

/// The blurred outline of a rounded rectangle. Like CSS `box-shadow` it reaches
/// `blur` px outside the rectangle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shadow {
    pub blur: u16,
    pub radius: Radius,
}

impl Shadow {
    pub fn new(blur: u16, radius: impl Into<Radius>) -> Self {
        Self { blur, radius: radius.into() }
    }
}

/// A ring `stroke` px wide inside a circle of `radius`, for arcs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ring {
    pub radius: u16,
    pub stroke: u16,
}

/// What a mask is made from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// The top corners of an outline, side by side. A stroke as wide as the
    /// radius fills them.
    Corner { radius: u16, stroke: u16 },
    /// The coverage and the angle of each pixel.
    Ring(Ring),
    /// Drawn as nine slices.
    Shadow { blur: u16, radius: u16 },
}

impl Shape {
    pub(crate) fn len(&self) -> usize {
        match *self {
            Self::Corner { radius, .. } => usize::from(radius) * 2 * usize::from(radius),
            Self::Ring(ring) => usize::from(ring.radius) * 2 * usize::from(ring.radius) * 2 * 3,
            Self::Shadow { blur, radius } => shadow_side(shadow_margin(blur, radius)).pow(2),
        }
    }

    /// How long the `line` of `make` has to be.
    pub(crate) fn line(&self) -> usize {
        match *self {
            Self::Shadow { blur, radius } => shadow_side(shadow_margin(blur, radius)),
            _ => 0,
        }
    }

    /// Into `out`, zeros `len` long.
    pub(crate) fn make(&self, out: &mut [u8], line: &mut [u8]) {
        match *self {
            Self::Corner { radius, stroke } => make_corner(radius, stroke, out),
            Self::Ring(ring) => make_ring(ring, out),
            Self::Shadow { blur, radius } => make_shadow(blur, radius, out, line),
        }
    }
}

/// Of the pixel whose near edges are `(x, y)` from the center.
fn ring_coverage(x: i32, y: i32, radius: u16, stroke: u16) -> u8 {
    let limit = |r: i32| (r * SUBSAMPLES * 2) * (r * SUBSAMPLES * 2);
    let (outer, inner) = (limit(i32::from(radius)), limit((i32::from(radius) - i32::from(stroke)).max(0)));
    let mut inside = 0;
    for sy in 0..SUBSAMPLES {
        for sx in 0..SUBSAMPLES {
            let dx = x * SUBSAMPLES * 2 + sx * 2 + 1;
            let dy = y * SUBSAMPLES * 2 + sy * 2 + 1;
            let distance = dx * dx + dy * dy;
            inside += i32::from(distance <= outer && distance > inner);
        }
    }
    (inside * 255 / (SUBSAMPLES * SUBSAMPLES)) as u8
}

fn make_corner(radius: u16, stroke: u16, out: &mut [u8]) {
    let r = usize::from(radius);
    for (y, row) in out.chunks_exact_mut(r * 2).enumerate() {
        for x in 0..r {
            let coverage = ring_coverage((r - 1 - x) as i32, (r - 1 - y) as i32, radius, stroke);
            row[x] = coverage;
            row[r * 2 - 1 - x] = coverage;
        }
    }
}

fn make_ring(ring: Ring, out: &mut [u8]) {
    let r = i32::from(ring.radius);
    let side = usize::from(ring.radius) * 2;
    for (i, pixel) in out.chunks_exact_mut(3).enumerate() {
        let (x, y) = ((i % side) as i32 - r, (i / side) as i32 - r);
        let angle = (turns(x as f32 + 0.5, y as f32 + 0.5) * 65536.0) as u32 as u16;
        pixel[0] = ring_coverage(x, y, ring.radius, ring.stroke);
        pixel[1..].copy_from_slice(&angle.to_le_bytes());
    }
}

const fn shadow_margin(blur: u16, radius: u16) -> u16 {
    blur * 2 + radius
}

const fn shadow_side(margin: u16) -> usize {
    margin as usize * 2 + 1
}

fn make_shadow(blur: u16, radius: u16, out: &mut [u8], line: &mut [u8]) {
    let side = shadow_side(shadow_margin(blur, radius));
    let inset = usize::from(blur);
    let inner = side - inset * 2;
    let r = i32::from(radius);
    for y in 0..inner {
        for x in 0..inner {
            let dx = (r - x.min(inner - 1 - x) as i32).max(0);
            let dy = (r - y.min(inner - 1 - y) as i32).max(0);
            if dx == 0 || dy == 0 || dx * dx + dy * dy <= r * r {
                out[(y + inset) * side + x + inset] = 255;
            }
        }
    }
    let width = (usize::from(blur) * 94 / 100).max(1) | 1;
    for _ in 0..BOX_PASSES {
        for y in 0..side {
            box_blur(out, y * side, 1, side, width, line);
        }
        for x in 0..side {
            box_blur(out, x, side, side, width, line);
        }
    }
}

fn box_blur(data: &mut [u8], start: usize, step: usize, count: usize, width: usize, line: &mut [u8]) {
    let half = width / 2;
    for (i, v) in line.iter_mut().enumerate().take(count) {
        *v = data[start + i * step];
    }
    let at = |i: isize| u32::from(line[i.clamp(0, count as isize - 1) as usize]);
    let mut sum: u32 = (-(half as isize)..=half as isize).map(at).sum();
    for i in 0..count {
        data[start + i * step] = ((sum + width as u32 / 2) / width as u32) as u8;
        sum += at((i + half + 1) as isize);
        sum -= at(i as isize - half as isize);
    }
}

/// The mask of a `Shape::Corner` and the corners it is for. Its data is null
/// when the radius is 0.
#[derive(Clone, Copy)]
pub(crate) struct CornerMask {
    radius: Radius,
    data: *const u8,
}

impl CornerMask {
    /// `data` is that of the shape, unless the radius is 0.
    pub(crate) unsafe fn new(radius: Radius, data: *const u8) -> Self {
        Self { radius, data }
    }

    pub(crate) fn radius(&self) -> i16 {
        self.radius.px as i16
    }

    pub(crate) fn corners(&self) -> Corners {
        self.radius.corners
    }

    pub(crate) fn data(&self) -> *const u8 {
        self.data
    }

    pub(crate) fn coverage(&self, rect: &Rect, x: i16, y: i16) -> u8 {
        let r = self.radius();
        let (column, right) = if x < rect.x + r {
            (x - rect.x, false)
        } else if x >= rect.right() - r {
            (r + x - (rect.right() - r), true)
        } else {
            return 255;
        };
        let (row, low) = if y < rect.y + r {
            (y - rect.y, false)
        } else if y >= rect.bottom() - r {
            (rect.bottom() - 1 - y, true)
        } else {
            return 255;
        };
        if !self.radius.corners.contains(corner_at(right, low)) {
            return 255;
        }
        unsafe { *self.data.add(row as usize * r as usize * 2 + column as usize) }
    }
}

pub(crate) const fn corner_at(right: bool, low: bool) -> Corners {
    match (right, low) {
        (false, false) => Corners::TOP_LEFT,
        (true, false) => Corners::TOP_RIGHT,
        (false, true) => Corners::BOTTOM_LEFT,
        (true, true) => Corners::BOTTOM_RIGHT,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct RingMask {
    pub(crate) ring: Ring,
    data: *const u8,
}

impl RingMask {
    /// `data` is that of the shape.
    pub(crate) unsafe fn new(ring: Ring, data: *const u8) -> Self {
        Self { ring, data }
    }

    /// Coverage and angle of the pixel at `(x, y)` from the top left.
    #[inline(always)]
    pub(crate) fn at(&self, x: usize, y: usize) -> (u8, u16) {
        let i = (y * usize::from(self.ring.radius) * 2 + x) * 3;
        debug_assert!(i < Shape::Ring(self.ring).len());
        unsafe { (*self.data.add(i), u16::from_le_bytes([*self.data.add(i + 1), *self.data.add(i + 2)])) }
    }
}

/// A square mask of `margin` px, one in the middle and `margin` again.
#[derive(Clone, Copy)]
pub(crate) struct ShadowTile {
    pub(crate) margin: u16,
    pub(crate) data: *const u8,
}

impl ShadowTile {
    /// `data` is that of the shape.
    pub(crate) unsafe fn new(blur: u16, radius: u16, data: *const u8) -> Self {
        Self { margin: shadow_margin(blur, radius), data }
    }

    pub(crate) fn side(&self) -> usize {
        shadow_side(self.margin)
    }

    pub(crate) fn at(&self, x: usize, y: usize) -> *const u8 {
        debug_assert!(x < self.side() && y < self.side());
        unsafe { self.data.add(y * self.side() + x) }
    }
}
