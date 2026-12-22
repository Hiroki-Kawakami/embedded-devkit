/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::alloc::Global;
use alloc::vec::Vec;
use core::alloc::Allocator;
use core::ptr;

use crate::color::{Color, mul8};
use crate::effect::{CornerMask, Radius, RingMask, Shadow, ShadowTile, Shape, corner_at};
use crate::geom::{Corners, Rect, Sides};
use crate::glyph_cache::GlyphCache;
use crate::list::{DisplayList, MAX_CLIPS, Op};
use crate::mask_cache::MaskCache;
use crate::math::{direction, sqrt};
use crate::pixel::Pixel;
use crate::raster::{Raster, RasterTarget};
use crate::surface::Surface;
use crate::text::PlacedGlyph;

const NOT_VISIBLE: u32 = u32::MAX;

/// What round clips keep while they are open. One per thread drawing; it grows
/// to what the frames need and stays.
pub struct ClipStore<A: Allocator = Global> {
    saved: Vec<u8, A>,
}

impl ClipStore<Global> {
    pub fn new() -> Self {
        Self::new_in(Global)
    }
}

impl Default for ClipStore<Global> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A: Allocator> ClipStore<A> {
    pub fn new_in(alloc: A) -> Self {
        Self { saved: Vec::new_in(alloc) }
    }
}

#[derive(Clone, Copy)]
struct RoundClip {
    rect: Rect,
    corner: CornerMask,
    area: Rect,
    start: usize,
}

impl RoundClip {
    /// Each corner within `area`: the part, and its mask at the part's top left.
    fn corners(&self) -> [(Rect, *const u8, isize); 4] {
        let r = self.corner.radius();
        let rect = self.rect;
        corner_tiles(&rect, &self.corner).map(|(x, y, mask, mask_stride)| {
            let part = Rect::new(x, y, r, r).intersect(&self.area);
            if part.is_empty() || !self.corner.corners().contains(corner_at(x != rect.x, y != rect.y)) {
                return (Rect::default(), mask, mask_stride);
            }
            let skip = isize::from(part.y - y) * mask_stride + isize::from(part.x - x);
            (part, unsafe { mask.offset(skip) }, mask_stride)
        })
    }
}

fn open_round_clip<P: Pixel, A: Allocator>(surface: &Surface, clip: RoundClip, store: &mut ClipStore<A>) -> Option<RoundClip> {
    let corners = clip.corners();
    let bytes: usize = corners.iter().filter(|c| !c.0.is_empty()).map(|c| surface.cells(&c.0).area() as usize * P::BYTES).sum();
    if bytes == 0 || store.saved.try_reserve(bytes).is_err() {
        return None;
    }
    for (part, _, _) in corners {
        if !part.is_empty() {
            surface.save::<P, A>(&part, &mut store.saved);
        }
    }
    Some(clip)
}

fn close_round_clip<P: Pixel, A: Allocator>(surface: &Surface, clip: &RoundClip, store: &mut ClipStore<A>) {
    let mut at = clip.start;
    for (part, mask, mask_stride) in clip.corners() {
        if !part.is_empty() {
            surface.restore::<P>(&part, unsafe { store.saved.as_ptr().add(at) }, mask, mask_stride);
            at += surface.cells(&part).area() as usize * P::BYTES;
        }
    }
    store.saved.truncate(clip.start);
}

/// The masks of a frame, resolved by one thread so that any number of threads
/// can then `draw` without locks.
pub struct Prepared<A: Allocator = Global> {
    glyphs: Vec<*const u8, A>,
    starts: Vec<u32, A>,
    /// By the slots of the operations; null if not needed or missing.
    shapes: Vec<*const u8, A>,
    missing: u32,
}

unsafe impl<A: Allocator + Send> Send for Prepared<A> {}
unsafe impl<A: Allocator + Sync> Sync for Prepared<A> {}

impl Prepared<Global> {
    pub fn new() -> Self {
        Self::new_in(Global)
    }
}

impl Default for Prepared<Global> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A: Allocator + Clone> Prepared<A> {
    pub fn new_in(alloc: A) -> Self {
        Self { glyphs: Vec::new_in(alloc.clone()), starts: Vec::new_in(alloc.clone()), shapes: Vec::new_in(alloc), missing: 0 }
    }

    /// Glyphs and other masks that did not fit their cache. What needs one is
    /// not drawn, and a round clip stays square.
    pub fn missing(&self) -> u32 {
        self.missing
    }

    /// Resolves the masks inside `regions`. They stay valid until the next
    /// `prepare` on `glyphs` or `masks`, and only `regions` may then be drawn.
    pub fn prepare<G: Allocator + Clone, M: Allocator + Clone, L: Allocator>(
        &mut self,
        list: &DisplayList<'_, L>,
        regions: &[Rect],
        glyphs: &mut GlyphCache<G>,
        masks: &mut MaskCache<M>,
    ) {
        glyphs.begin_frame();
        masks.begin_frame();
        self.glyphs.clear();
        self.starts.clear();
        self.starts.resize(list.text_ops() as usize, NOT_VISIBLE);
        self.shapes.clear();
        self.shapes.resize(list.masks() as usize, ptr::null());
        self.missing = 0;
        for op in list.ops() {
            if !regions.iter().any(|r| r.intersects(&op.bounds())) {
                continue;
            }
            let mut shape = |slot: u32, shape: Shape| {
                let mask = masks.get(shape);
                self.missing += u32::from(mask.is_none());
                self.shapes[slot as usize] = mask.unwrap_or(ptr::null());
            };
            match *op {
                Op::RoundRect { radius, slot, .. } | Op::Gradient { radius, slot, .. } | Op::PushRoundClip { radius, slot, .. } if radius.px() > 0 => {
                    shape(slot, Shape::Corner { radius: radius.px(), stroke: radius.px() });
                }
                Op::Border { radius, stroke, slot, .. } if radius.px() > 0 => {
                    shape(slot, Shape::Corner { radius: radius.px(), stroke: (stroke.max(0) as u16).min(radius.px()) });
                }
                Op::Shadow { shadow: Shadow { blur, radius }, slot, .. } => {
                    shape(slot, Shape::Shadow { blur, radius: radius.px() });
                    shape(slot + 1, Shape::Shadow { blur, radius: if radius.corners() == Corners::ALL { radius.px() } else { 0 } });
                }
                Op::Arc { ring, slot, .. } => shape(slot, Shape::Ring(ring)),
                Op::Text { x, y, glyphs: run, slot, .. } => {
                    self.starts[slot as usize] = self.glyphs.len() as u32;
                    for g in run {
                        let rect = Rect::new(g.x + x, g.y + y, i16::from(g.w), i16::from(g.h));
                        let mask = if regions.iter().any(|r| r.intersects(&rect)) {
                            let mask = glyphs.get(g.font, g.glyph);
                            self.missing += u32::from(mask.is_none());
                            mask.unwrap_or(ptr::null())
                        } else {
                            ptr::null()
                        };
                        self.glyphs.push(mask);
                    }
                }
                _ => {}
            }
        }
    }
}

impl<A: Allocator> Prepared<A> {
    fn shape(&self, slot: u32) -> Option<*const u8> {
        Some(self.shapes[slot as usize]).filter(|mask| !mask.is_null())
    }

    fn corner(&self, radius: Radius, slot: u32) -> Option<CornerMask> {
        let data = if radius.px() == 0 { ptr::null() } else { self.shape(slot)? };
        Some(unsafe { CornerMask::new(radius, data) })
    }

    fn shadow(&self, shadow: Shadow, slot: u32) -> Option<ShadowMask> {
        let Shadow { blur, radius } = shadow;
        let square = if radius.corners() == Corners::ALL { radius.px() } else { 0 };
        let (round, square) = unsafe { (ShadowTile::new(blur, radius.px(), self.shape(slot)?), ShadowTile::new(blur, square, self.shape(slot + 1)?)) };
        Some(ShadowMask { shadow, round, square })
    }
}

struct ShadowMask {
    shadow: Shadow,
    round: ShadowTile,
    /// For the corners that are not round.
    square: ShadowTile,
}

fn start_op(ops: &[Op<'_>], area: &Rect) -> usize {
    let mut depth = 0usize;
    for (i, op) in ops.iter().enumerate().rev() {
        match op {
            Op::PopClip => depth += 1,
            Op::PopRoundClip => depth += 1,
            Op::PushClip(_) | Op::PushRoundClip { .. } => depth = depth.saturating_sub(1),
            _ if depth == 0 && op.is_opaque() && op.bounds().contains(area) => return i,
            _ => {}
        }
    }
    0
}

fn draw_round_rect<P: Pixel>(s: &Surface, rect: &Rect, corner: &CornerMask, clip: &Rect, color: Color) {
    let r = corner.radius();
    let right = rect.right() - r;
    let low = rect.bottom() - r;
    for (x, y, mask, stride) in corner_tiles(rect, corner) {
        let tile = Rect::new(x, y, r, r);
        if corner.corners().contains(corner_at(x == right, y == low)) {
            s.mask::<P>(&tile, clip, mask, stride, color);
        } else {
            s.fill::<P>(&tile, clip, color);
        }
    }
    s.fill::<P>(&Rect::new(rect.x + r, rect.y, rect.w - r * 2, r), clip, color);
    s.fill::<P>(&Rect::new(rect.x, rect.y + r, rect.w, rect.h - r * 2), clip, color);
    s.fill::<P>(&Rect::new(rect.x + r, low, rect.w - r * 2, r), clip, color);
}

fn corner_tiles(rect: &Rect, corner: &CornerMask) -> [(i16, i16, *const u8, isize); 4] {
    let r = corner.radius();
    let stride = isize::from(r) * 2;
    let data = corner.data();
    let last_row = unsafe { data.offset(isize::from((r - 1).max(0)) * stride) };
    let (right, low) = (rect.right() - r, rect.bottom() - r);
    [
        (rect.x, rect.y, data, stride),
        (right, rect.y, unsafe { data.add(r as usize) }, stride),
        (rect.x, low, last_row, -stride),
        (right, low, unsafe { last_row.add(r as usize) }, -stride),
    ]
}

/// A rounded corner draws its arc only where both sides meeting there are on;
/// with one, that side stops where the arc would start.
fn draw_border<P: Pixel>(s: &Surface, rect: &Rect, corner: &CornerMask, stroke: i16, sides: Sides, clip: &Rect, color: Color) {
    let (left, top) = (sides.contains(Sides::LEFT), sides.contains(Sides::TOP));
    let (right, bottom) = (sides.contains(Sides::RIGHT), sides.contains(Sides::BOTTOM));
    let r = corner.radius();
    if r > 0 {
        let band = stroke.min(r);
        for (x, y, mask, mask_stride) in corner_tiles(rect, corner) {
            let (east, south) = (x != rect.x, y != rect.y);
            let across = if south { bottom } else { top };
            let along = if east { right } else { left };
            if corner.corners().contains(corner_at(east, south)) {
                if across && along {
                    s.mask::<P>(&Rect::new(x, y, r, r), clip, mask, mask_stride, color);
                }
                continue;
            }
            let row = if south { y + r - band } else { y };
            if across {
                s.fill::<P>(&Rect::new(x, row, r, band), clip, color);
            }
            if along {
                let column = if east { x + r - band } else { x };
                let skip = if across { band } else { 0 };
                let from = if south { y } else { y + skip };
                s.fill::<P>(&Rect::new(column, from, band, r - skip), clip, color);
            }
        }
    }
    if top {
        s.fill::<P>(&Rect::new(rect.x + r, rect.y, rect.w - r * 2, stroke), clip, color);
    }
    if bottom {
        s.fill::<P>(&Rect::new(rect.x + r, rect.bottom() - stroke, rect.w - r * 2, stroke), clip, color);
    }
    let above = if r > 0 { r } else if top { stroke } else { 0 };
    let below = if r > 0 { r } else if bottom { stroke } else { 0 };
    if left {
        s.fill::<P>(&Rect::new(rect.x, rect.y + above, stroke, rect.h - above - below), clip, color);
    }
    if right {
        s.fill::<P>(&Rect::new(rect.right() - stroke, rect.y + above, stroke, rect.h - above - below), clip, color);
    }
}

fn draw_shadow<P: Pixel>(s: &Surface, rect: &Rect, mask: &ShadowMask, clip: &Rect, color: Color) {
    let outer = rect.expand(mask.shadow.blur as i16);
    let m = mask.round.margin as i16;
    let center = usize::from(mask.round.margin);
    let corner = |which: Corners, east: bool, south: bool| {
        let tile = if mask.shadow.radius.corners().contains(which) { &mask.round } else { &mask.square };
        let tm = tile.margin as i16;
        let far = usize::from(tile.margin) + 1;
        let (x, mx) = if east { (outer.right() - tm, far) } else { (outer.x, 0) };
        let (y, my) = if south { (outer.bottom() - tm, far) } else { (outer.y, 0) };
        if tm > 0 {
            s.mask::<P>(&Rect::new(x, y, tm, tm), clip, tile.at(mx, my), tile.side() as isize, color);
        }
        tm
    };
    let top_left = corner(Corners::TOP_LEFT, false, false);
    let top_right = corner(Corners::TOP_RIGHT, true, false);
    let bottom_left = corner(Corners::BOTTOM_LEFT, false, true);
    let bottom_right = corner(Corners::BOTTOM_RIGHT, true, true);
    if m == 0 {
        return;
    }
    let low = outer.bottom() - m;
    s.mask::<P>(&Rect::new(outer.x, outer.y + top_left, m, outer.h - top_left - bottom_left), clip, mask.round.at(0, center), 0, color);
    s.mask::<P>(&Rect::new(outer.right() - m, outer.y + top_right, m, outer.h - top_right - bottom_right), clip, mask.round.at(center + 1, center), 0, color);
    for i in 0..m {
        let u = i as usize;
        let above = color.with_opacity(unsafe { *mask.round.at(center, u) });
        let under = color.with_opacity(unsafe { *mask.round.at(center, center + 1 + u) });
        s.fill::<P>(&Rect::new(outer.x + top_left, outer.y + i, outer.w - top_left - top_right, 1), clip, above);
        s.fill::<P>(&Rect::new(outer.x + bottom_left, low + i, outer.w - bottom_left - bottom_right, 1), clip, under);
    }
}

const SPAN: usize = 64;

/// Paints `r` with the color and coverage `pixel` gives for each pixel.
fn draw_pixels<P: Pixel>(s: &Surface, r: &Rect, solid: bool, base: Color, mut pixel: impl FnMut(i16, i16) -> (Color, u8)) {
    let packed = P::pack(base);
    let mut alphas = [0u8; SPAN];
    let cells = s.cells(r);
    for v in cells.y..cells.bottom() {
        let y = s.logical_y(v);
        let mut u = cells.x;
        while u < cells.right() {
            let n = (cells.right() - u).min(SPAN as i16);
            let row = s.at::<P>(u, v);
            for i in 0..n {
                let (color, coverage) = pixel(s.logical_x(u + i), y);
                let a = mul8(color.a, coverage);
                if solid {
                    alphas[i as usize] = a;
                } else if a != 0 {
                    unsafe { P::blend_mask(row.add(i as usize * P::BYTES), &a, 1, P::pack(color)) };
                }
            }
            if solid {
                unsafe { P::blend_mask(row, alphas.as_ptr(), n as usize, packed) };
            }
            u += n;
        }
    }
}

fn same_rgb(a: Color, b: Color) -> bool {
    (a.r, a.g, a.b) == (b.r, b.g, b.b)
}

/// The color `at` px into a gradient `length` px long.
fn shade(from: Color, to: Color, at: i16, length: i16) -> Color {
    from.mix(to, ((i32::from(at) * 2 + 1) * 255 / (i32::from(length) * 2)) as u8)
}

fn draw_gradient<P: Pixel>(s: &Surface, rect: &Rect, corner: &CornerMask, from: Color, to: Color, vertical: bool, clip: &Rect) {
    let r = rect.intersect(clip);
    if vertical {
        for y in r.y..r.bottom() {
            draw_round_rect::<P>(s, rect, corner, &Rect::new(r.x, y, r.w, 1), shade(from, to, y - rect.y, rect.h));
        }
    } else {
        draw_columns::<P>(s, rect, corner, from, to, &r);
    }
}

const COLUMNS: usize = 256;

/// The rows of a horizontal gradient are the same but for the corners, so the
/// pixels of one are made once.
fn draw_columns<P: Pixel>(s: &Surface, rect: &Rect, corner: &CornerMask, from: Color, to: Color, r: &Rect) {
    let mut pixels = [0u32; COLUMNS];
    let pixels = pixels.as_mut_ptr().cast::<u8>();
    let mut alphas = [0u8; COLUMNS];
    let cells = s.cells(r);
    let radius = corner.radius();
    let mut start = cells.x;
    while start < cells.right() {
        let n = (cells.right() - start).min(COLUMNS as i16) as usize;
        for (i, alpha) in alphas[..n].iter_mut().enumerate() {
            let color = shade(from, to, s.logical_x(start + i as i16) - rect.x, rect.w);
            unsafe { P::fill(pixels.add(i * P::BYTES), 1, P::pack(color)) };
            *alpha = color.a;
        }
        let opaque = alphas[..n].iter().all(|&a| a == 255);
        for v in cells.y..cells.bottom() {
            let y = s.logical_y(v);
            let row = s.at::<P>(start, v);
            let blend = |i: usize, alpha: u8| unsafe {
                P::blend_mask(row.add(i * P::BYTES), &alpha, 1, P::load(pixels.add(i * P::BYTES)));
            };
            let (mut first, mut last) = (0, n);
            if y < rect.y + radius || y >= rect.bottom() - radius {
                let covered = |i: usize| corner.coverage(rect, s.logical_x(start + i as i16), y);
                let within = |i: usize| (rect.x + radius..rect.right() - radius).contains(&s.logical_x(start + i as i16));
                while first < last && !within(first) {
                    blend(first, mul8(alphas[first], covered(first)));
                    first += 1;
                }
                while first < last && !within(last - 1) {
                    last -= 1;
                    blend(last, mul8(alphas[last], covered(last)));
                }
            }
            if opaque {
                unsafe { ptr::copy_nonoverlapping(pixels.add(first * P::BYTES), row.add(first * P::BYTES), (last - first) * P::BYTES) };
            } else {
                for i in first..last {
                    blend(i, alphas[i]);
                }
            }
        }
        start += n as i16;
    }
}

const STROKE_ROW: usize = 1024;

struct Segment {
    ax: f32,
    ay: f32,
    dx: f32,
    dy: f32,
    inverse: f32,
}

struct Stroke {
    outer: f32,
    outer2: f32,
    inner2: f32,
    thin: u32,
    alpha: u8,
}

impl Stroke {
    fn across(&self, (ax, ay): (f32, f32), (bx, by): (f32, f32), py: f32) -> Option<(Segment, f32, f32)> {
        if ay.min(by) - self.outer > py || ay.max(by) + self.outer < py {
            return None;
        }
        let (dx, dy) = (bx - ax, by - ay);
        let (mut from, mut to) = (0.0f32, 1.0f32);
        if dy != 0.0 {
            let inverse_dy = 1.0 / dy;
            let (t0, t1) = ((py - self.outer - ay) * inverse_dy, (py + self.outer - ay) * inverse_dy);
            (from, to) = (t0.min(t1).max(0.0), t0.max(t1).min(1.0));
        }
        let (x0, x1) = (ax + dx * from, ax + dx * to);
        let length2 = dx * dx + dy * dy;
        let inverse = if length2 > 0.0 { 1.0 / length2 } else { 0.0 };
        Some((Segment { ax, ay, dx, dy, inverse }, x0.min(x1) - self.outer, x0.max(x1) + self.outer))
    }

    fn cover(&self, segment: &Segment, alphas: &mut [u8], from: usize, to: usize, x0: f32, step: f32, py: f32) {
        let ey = py - segment.ay;
        for (k, slot) in alphas[from..to].iter_mut().enumerate() {
            let ex = x0 + (from + k) as f32 * step - segment.ax;
            let t = ((ex * segment.dx + ey * segment.dy) * segment.inverse).clamp(0.0, 1.0);
            let (qx, qy) = (segment.dx * t - ex, segment.dy * t - ey);
            let distance2 = qx * qx + qy * qy;
            if distance2 >= self.outer2 {
                continue;
            }
            let coverage = if distance2 <= self.inner2 { 255 } else { ((self.outer - sqrt(distance2)).clamp(0.0, 1.0) * 255.0) as u32 };
            *slot = (*slot).max(mul8(self.alpha, (coverage * self.thin / 255) as u8));
        }
    }
}

/// Each pixel takes the coverage of the nearest segment, so joins are not
/// painted twice.
fn draw_polyline<P: Pixel>(s: &Surface, origin: (i16, i16), points: &[(f32, f32)], width: f32, color: Color, bounds: &Rect, clip: &Rect) {
    let r = bounds.intersect(clip);
    if r.is_empty() || points.is_empty() || color.a == 0 {
        return;
    }
    let half = width / 2.0;
    let (outer, inner) = (half + 0.5, (half - 0.5).max(0.0));
    let stroke = Stroke { outer, outer2: outer * outer, inner2: inner * inner, thin: (width.min(1.0) * 255.0) as u32, alpha: color.a };
    let (ox, oy) = (f32::from(origin.0), f32::from(origin.1));
    let at = |i: usize| {
        let (x, y) = points[i.min(points.len() - 1)];
        (x + ox, y + oy)
    };
    let count = points.len().saturating_sub(1).max(1);
    let step = f32::from(1u8 << s.shift());
    let packed = P::pack(color);
    let mut alphas = [0u8; STROKE_ROW];
    let cells = s.cells(&r);
    let mut start = cells.x;
    while start < cells.right() {
        let n = (cells.right() - start).min(STROKE_ROW as i16) as usize;
        let x0 = f32::from(s.logical_x(start)) + 0.5;
        let (left, right) = (x0 - 0.5, x0 + (n - 1) as f32 * step + 0.5);
        for v in cells.y..cells.bottom() {
            let py = f32::from(s.logical_y(v)) + 0.5;
            let (mut first, mut last) = (n, 0);
            for i in 0..count {
                let Some((segment, l, r)) = stroke.across(at(i), at(i + 1), py) else { continue };
                if l > right || r < left {
                    continue;
                }
                let from = ((l - left) / step).max(0.0) as usize;
                let to = (((r - left) / step) as usize + 1).min(n);
                if from >= to {
                    continue;
                }
                stroke.cover(&segment, &mut alphas[..n], from, to, x0, step, py);
                (first, last) = (first.min(from), last.max(to));
            }
            if first < last {
                unsafe { P::blend_mask(s.at::<P>(start + first as i16, v), alphas[first..].as_ptr(), last - first, packed) };
                alphas[first..last].fill(0);
            }
        }
        start += n as i16;
    }
}

fn draw_arc<P: Pixel>(s: &Surface, rect: &Rect, mask: &RingMask, start: f32, sweep: f32, from: Color, to: Color, clip: &Rect) {
    let r = rect.intersect(clip);
    if r.is_empty() {
        return;
    }
    let whole = sweep >= 360.0;
    let first = start / 360.0;
    let span = (sweep.clamp(0.0, 360.0) / 360.0 * 65536.0) as u32;
    let base = ((first - first as i32 as f32 + 1.0) * 65536.0) as u32 & 0xffff;
    let radius = f32::from(mask.ring.radius);
    let half = f32::from(mask.ring.stroke) / 2.0;
    let center = radius - half;
    let cap = |t: f32| {
        let (dx, dy) = direction(t);
        (radius + dx * center, radius + dy * center)
    };
    let caps = [cap(first), cap(first + sweep / 360.0)];
    draw_pixels::<P>(s, &r, same_rgb(from, to), from, |x, y| {
        let (lx, ly) = ((x - rect.x) as usize, (y - rect.y) as usize);
        let (coverage, angle) = mask.at(lx, ly);
        if coverage == 0 {
            return (from, 0);
        }
        let past = (u32::from(angle).wrapping_sub(base)) & 0xffff;
        if whole || past <= span {
            let amount = if span == 0 { 0 } else { (past * 255 / span) as u8 };
            return (from.mix(to, amount), coverage);
        }
        let (px, py) = (lx as f32 + 0.5, ly as f32 + 0.5);
        let reach = |(cx, cy): (f32, f32)| {
            let distance = sqrt((px - cx) * (px - cx) + (py - cy) * (py - cy));
            ((half + 0.5 - distance).clamp(0.0, 1.0) * 255.0) as u8
        };
        let (near_start, near_end) = (reach(caps[0]), reach(caps[1]));
        match near_start >= near_end {
            true => (from, near_start.min(coverage)),
            false => (to, near_end.min(coverage)),
        }
    });
}

fn draw_text<P: Pixel>(s: &Surface, glyphs: &[PlacedGlyph], masks: &[*const u8], x: i16, y: i16, clip: &Rect, color: Color) {
    for (g, &mask) in glyphs.iter().zip(masks) {
        if !mask.is_null() {
            let rect = Rect::new(g.x + x, g.y + y, i16::from(g.w), i16::from(g.h));
            s.mask::<P>(&rect, clip, mask, isize::from(u8::from(g.w)), color);
        }
    }
}

/// Rasters the rows a surface at half size samples, at full size a piece at
/// a time over what is below, and keeps the sampled pixels.
fn sample_raster<P: Pixel>(s: &Surface, r: &Rect, origin: (i16, i16), raster: &dyn Raster) {
    let mut line = [0u32; SPAN * 2];
    let line_ptr = line.as_mut_ptr().cast::<u8>();
    let cells = s.cells(r);
    for v in cells.y..cells.bottom() {
        let mut u = cells.x;
        while u < cells.right() {
            let n = (cells.right() - u).min(SPAN as i16);
            let piece = Rect::new(s.logical_x(u), s.logical_y(v), n * 2 - 1, 1);
            let row = s.at::<P>(u, v);
            unsafe {
                for i in 0..n as usize {
                    ptr::copy_nonoverlapping(row.add(i * P::BYTES), line_ptr.add(i * 2 * P::BYTES), P::BYTES);
                }
                let full = Surface::new(line_ptr, SPAN * 2 * P::BYTES, piece);
                raster.raster(&mut RasterTarget::new::<P>(&full, piece, origin));
                for i in 0..n as usize {
                    ptr::copy_nonoverlapping(line_ptr.add(i * 2 * P::BYTES), row.add(i * P::BYTES), P::BYTES);
                }
            }
            u += n;
        }
    }
}

/// Paints `surface`'s area. Must lie within the regions given to `prepare`.
pub fn draw<P: Pixel, A: Allocator, L: Allocator, S: Allocator>(list: &DisplayList<'_, L>, prepared: &Prepared<A>, store: &mut ClipStore<S>, surface: &Surface) {
    let start = start_op(list.ops(), &surface.area());
    draw_ops::<P, A, L, S>(list, start, prepared, store, surface);
}

/// The same with only the operations from `first` on, in the clips open there.
/// Round clips open there stay square: what was under them is not drawn.
pub fn draw_from<P: Pixel, A: Allocator, L: Allocator, S: Allocator>(list: &DisplayList<'_, L>, first: usize, prepared: &Prepared<A>, store: &mut ClipStore<S>, surface: &Surface) {
    draw_ops::<P, A, L, S>(list, first, prepared, store, surface);
}

fn draw_ops<P: Pixel, A: Allocator, L: Allocator, S: Allocator>(list: &DisplayList<'_, L>, first: usize, prepared: &Prepared<A>, store: &mut ClipStore<S>, surface: &Surface) {
    let ops = list.ops();
    let area = surface.area();
    let mut clips = [area; MAX_CLIPS + 1];
    let mut rounds: [Option<RoundClip>; MAX_CLIPS + 1] = [None; MAX_CLIPS + 1];
    let mut depth = 0;
    for (i, op) in ops.iter().enumerate() {
        if i < first {
            match *op {
                Op::PushClip(rect) | Op::PushRoundClip { rect, .. } => {
                    clips[depth + 1] = clips[depth].intersect(&rect);
                    depth += 1;
                }
                Op::PopClip | Op::PopRoundClip => depth -= 1,
                _ => {}
            }
            continue;
        }
        let clip = clips[depth];
        match *op {
            Op::PushClip(rect) => {
                depth += 1;
                clips[depth] = clip.intersect(&rect);
                continue;
            }
            Op::PopClip => {
                depth -= 1;
                continue;
            }
            Op::PushRoundClip { rect, radius, slot } => {
                depth += 1;
                clips[depth] = clip.intersect(&rect);
                rounds[depth] = prepared.corner(radius, slot).and_then(|corner| {
                    open_round_clip::<P, S>(surface, RoundClip { rect, corner, area: clips[depth], start: store.saved.len() }, store)
                });
                continue;
            }
            Op::PopRoundClip => {
                if let Some(round) = rounds[depth].take() {
                    close_round_clip::<P, S>(surface, &round, store);
                }
                depth -= 1;
                continue;
            }
            _ => {}
        }
        if !op.bounds().intersects(&clip) {
            continue;
        }
        match *op {
            Op::Fill { rect, color } => surface.fill::<P>(&rect, &clip, color),
            Op::RoundRect { rect, radius, color, slot } => {
                if let Some(corner) = prepared.corner(radius, slot) {
                    draw_round_rect::<P>(surface, &rect, &corner, &clip, color);
                }
            }
            Op::Border { rect, radius, stroke, sides, color, slot } => {
                if let Some(corner) = prepared.corner(radius, slot) {
                    draw_border::<P>(surface, &rect, &corner, stroke, sides, &clip, color);
                }
            }
            Op::Shadow { rect, shadow, color, slot } => {
                if let Some(mask) = prepared.shadow(shadow, slot) {
                    draw_shadow::<P>(surface, &rect, &mask, &clip, color);
                }
            }
            Op::Gradient { rect, radius, from, to, vertical, slot } => {
                if let Some(corner) = prepared.corner(radius, slot) {
                    draw_gradient::<P>(surface, &rect, &corner, from, to, vertical, &clip);
                }
            }
            Op::Arc { rect, ring, start, sweep, from, to, slot } => {
                if let Some(data) = prepared.shape(slot) {
                    draw_arc::<P>(surface, &rect, &unsafe { RingMask::new(ring, data) }, start, sweep, from, to, &clip);
                }
            }
            Op::Line { from, to, width, color, bounds } => draw_polyline::<P>(surface, (0, 0), &[from, to], width, color, &bounds, &clip),
            Op::Polyline { origin, points, width, color, bounds } => draw_polyline::<P>(surface, origin, points, width, color, &bounds, &clip),
            Op::Image { x, y, image, tint } => surface.image::<P>(x, y, &image, &clip, tint),
            Op::Text { x, y, glyphs, color, slot, .. } => {
                let start = prepared.starts[slot as usize];
                if start != NOT_VISIBLE {
                    let masks = &prepared.glyphs[start as usize..start as usize + glyphs.len()];
                    draw_text::<P>(surface, glyphs, masks, x, y, &clip, color);
                }
            }
            Op::Raster { rect, origin, raster } if surface.shift() == 0 => {
                raster.raster(&mut RasterTarget::new::<P>(surface, rect.intersect(&clip), origin));
            }
            Op::Raster { rect, origin, raster } => sample_raster::<P>(surface, &rect.intersect(&clip), origin, raster),
            Op::PushClip(_) | Op::PopClip | Op::PushRoundClip { .. } | Op::PopRoundClip => {}
        }
    }
}
