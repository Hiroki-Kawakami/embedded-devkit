/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * Where a picture lands that is scaled, turned and mirrored, and what is left
 * of it inside an area. `Placed` is used in interrupt context, where floating
 * point is not allowed.
 */

use devkit_gfx::{Rect, Rotation};

use crate::Yuv;
use crate::error::{Error, Result};

const SCALE_ONE: u32 = 16;
const MAX_SCALE: f32 = 256.0;

/// How a picture is laid into a target: `src_rect` of it is scaled, turned
/// counter-clockwise, then mirrored, and its top left put at `at` of the
/// target's logical picture. What leaves the area of the target is cut off, to
/// whole pixels of the source.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// `None` for all of the picture.
    pub src_rect: Option<Rect>,
    pub at: (i16, i16),
    pub rotation: Rotation,
    /// In steps of 1/16, from 1/16 to less than 256.
    pub scale_x: f32,
    pub scale_y: f32,
    pub mirror_x: bool,
    pub mirror_y: bool,
    /// Of the target, if it is YUV.
    pub yuv: Yuv,
}

impl Placement {
    /// All of the picture, as it is, with its top left at `at`.
    pub fn at(x: i16, y: i16) -> Self {
        Self {
            src_rect: None,
            at: (x, y),
            rotation: Rotation::R0,
            scale_x: 1.0,
            scale_y: 1.0,
            mirror_x: false,
            mirror_y: false,
            yuv: Yuv::default(),
        }
    }
}

impl Default for Placement {
    fn default() -> Self {
        Self::at(0, 0)
    }
}

fn sixteenths(scale: f32) -> Result<u32> {
    if !(1.0 / SCALE_ONE as f32..MAX_SCALE).contains(&scale) {
        return Err(Error::InvalidArgument);
    }
    Ok((scale * SCALE_ONE as f32) as u32)
}

fn scaled(pixels: u32, scale: u32) -> u32 {
    pixels * scale / SCALE_ONE
}

fn quarter_turns(rotation: Rotation) -> usize {
    match rotation {
        Rotation::R0 => 0,
        Rotation::R90 => 1,
        Rotation::R180 => 2,
        Rotation::R270 => 3,
    }
}

pub(crate) fn turn_further(rotation: Rotation, by: Rotation) -> Rotation {
    match (quarter_turns(rotation) + quarter_turns(by)) % 4 {
        0 => Rotation::R0,
        1 => Rotation::R90,
        2 => Rotation::R180,
        _ => Rotation::R270,
    }
}

/// What is cut off a rectangle: left, top, right, bottom.
type Edges = [u32; 4];

/// A `Placement` in integers, of a part of the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    pub src: Rect,
    pub at: (i16, i16),
    /// In sixteenths.
    pub scale_x: u32,
    pub scale_y: u32,
    pub rotation: Rotation,
    pub mirror_x: bool,
    pub mirror_y: bool,
}

impl Placed {
    pub fn new(placement: &Placement, picture: Rect) -> Result<Self> {
        let src = placement.src_rect.unwrap_or(picture);
        if src.is_empty() || !picture.contains(&src) {
            return Err(Error::InvalidArgument);
        }
        let placed = Self {
            src,
            at: placement.at,
            scale_x: sixteenths(placement.scale_x)?,
            scale_y: sixteenths(placement.scale_y)?,
            rotation: placement.rotation,
            mirror_x: placement.mirror_x,
            mirror_y: placement.mirror_y,
        };
        let (width, height) = placed.landed_size();
        let fits = |at: i16, size: u32| size != 0 && i32::from(at) + size as i32 <= i32::from(i16::MAX);
        if width > i16::MAX as u32 || height > i16::MAX as u32 || !fits(placed.at.0, width) || !fits(placed.at.1, height) {
            return Err(Error::InvalidArgument);
        }
        Ok(placed)
    }

    /// Every so many rows of the source end on a whole row.
    pub fn row_step(&self) -> u32 {
        SCALE_ONE >> self.scale_y.trailing_zeros().min(SCALE_ONE.trailing_zeros())
    }

    fn scaled_size(&self) -> (u32, u32) {
        (scaled(self.src.w as u32, self.scale_x), scaled(self.src.h as u32, self.scale_y))
    }

    fn landed_size(&self) -> (u32, u32) {
        let (width, height) = self.scaled_size();
        if self.rotation.swaps_axes() { (height, width) } else { (width, height) }
    }

    pub fn landed(&self) -> Rect {
        let (width, height) = self.landed_size();
        Rect::new(self.at.0, self.at.1, width as i16, height as i16)
    }

    /// Edges of the scaled source, as those of what lands.
    fn turn(&self, edges: Edges) -> Edges {
        let mut landed = edges;
        landed.rotate_left(quarter_turns(self.rotation));
        self.mirror(&mut landed);
        landed
    }

    fn turn_back(&self, mut landed: Edges) -> Edges {
        self.mirror(&mut landed);
        landed.rotate_right(quarter_turns(self.rotation));
        landed
    }

    fn mirror(&self, edges: &mut Edges) {
        if self.mirror_x {
            edges.swap(0, 2);
        }
        if self.mirror_y {
            edges.swap(1, 3);
        }
    }

    /// `part` of `src`, where it lands as a part of the whole.
    pub fn part(&self, part: Rect) -> Self {
        let (width, height) = self.scaled_size();
        let left = scaled((part.x - self.src.x) as u32, self.scale_x);
        let top = scaled((part.y - self.src.y) as u32, self.scale_y);
        let right = width - left - scaled(part.w as u32, self.scale_x);
        let bottom = height - top - scaled(part.h as u32, self.scale_y);
        let [x, y, ..] = self.turn([left, top, right, bottom]);
        Self { src: part, at: (self.at.0 + x as i16, self.at.1 + y as i16), ..*self }
    }

    /// Cut down to what lands inside `area`: to rows that are multiples of
    /// `row_step` from the top, and to even coordinates with `even`. `None` if
    /// nothing is left.
    pub fn clip(&self, area: Rect, row_step: u32, even: bool) -> Option<Self> {
        let landed = self.landed();
        if area.contains(&landed) {
            return Some(*self);
        }
        let inside = landed.intersect(&area);
        if inside.is_empty() {
            return None;
        }
        let [left, top, right, bottom] = self.turn_back([
            (inside.x - landed.x) as u32,
            (inside.y - landed.y) as u32,
            (landed.right() - inside.right()) as u32,
            (landed.bottom() - inside.bottom()) as u32,
        ]);
        let (x, y, width, height) = (self.src.x as u32, self.src.y as u32, self.src.w as u32, self.src.h as u32);
        let (scaled_width, scaled_height) = self.scaled_size();
        let first = |cut: u32, scale: u32| (cut * SCALE_ONE).div_ceil(scale);
        let end = |to: u32, scale: u32, limit: u32| (to * SCALE_ONE / scale).min(limit);
        let (mut x0, mut x1) = (first(left, self.scale_x), end(scaled_width - right, self.scale_x, width));
        let mut y0 = first(top, self.scale_y).next_multiple_of(row_step);
        let mut y1 = end(scaled_height - bottom, self.scale_y, height);
        if y1 < height {
            y1 -= y1 % row_step;
        }
        if even {
            x0 += (x + x0) % 2;
            x1 -= (x + x1) % 2;
            y0 += (y + y0) % 2;
            y1 -= (y + y1) % 2;
        }
        if x1 <= x0 || y1 <= y0 || scaled(x1 - x0, self.scale_x) == 0 || scaled(y1 - y0, self.scale_y) == 0 {
            return None;
        }
        Some(self.part(Rect::new((x + x0) as i16, (y + y0) as i16, (x1 - x0) as i16, (y1 - y0) as i16)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TURNS: [Rotation; 4] = [Rotation::R0, Rotation::R90, Rotation::R180, Rotation::R270];

    fn placed(width: i16, height: i16, placement: &Placement) -> Result<Placed> {
        Placed::new(placement, Rect::new(0, 0, width, height))
    }

    /// Where a pixel of the source lands without scaling.
    fn landing(p: &Placed, x: i16, y: i16) -> (i16, i16) {
        let Rect { w, h, .. } = p.src;
        let (x, y) = (x - p.src.x, y - p.src.y);
        let (mut u, mut v) = match p.rotation {
            Rotation::R0 => (x, y),
            Rotation::R90 => (y, w - 1 - x),
            Rotation::R180 => (w - 1 - x, h - 1 - y),
            Rotation::R270 => (h - 1 - y, x),
        };
        let landed = p.landed();
        if p.mirror_x {
            u = landed.w - 1 - u;
        }
        if p.mirror_y {
            v = landed.h - 1 - v;
        }
        (landed.x + u, landed.y + v)
    }

    #[test]
    fn a_cut_picture_lands_where_it_did_and_fills_the_area() {
        let area = Rect::new(2, 1, 4, 3);
        for rotation in TURNS {
            for (mirror_x, mirror_y) in [(false, false), (true, false), (false, true), (true, true)] {
                let whole = placed(6, 5, &Placement { rotation, mirror_x, mirror_y, ..Placement::at(1, -1) }).unwrap();
                let cut = whole.clip(area, 1, false).unwrap();
                let case = format!("{rotation:?} {mirror_x} {mirror_y}");
                assert_eq!(cut.landed(), whole.landed().intersect(&area), "{case}");
                for y in cut.src.y..cut.src.bottom() {
                    for x in cut.src.x..cut.src.right() {
                        assert_eq!(landing(&cut, x, y), landing(&whole, x, y), "{case} ({x}, {y})");
                    }
                }
            }
        }
    }

    #[test]
    fn a_picture_inside_the_area_stays_whole_and_one_outside_is_gone() {
        let p = placed(4, 4, &Placement::at(2, 2)).unwrap();
        assert_eq!(p.clip(Rect::new(0, 0, 6, 6), 1, false), Some(p));
        assert_eq!(p.clip(Rect::new(6, 0, 6, 6), 1, false), None);
    }

    #[test]
    fn a_scaled_picture_is_cut_to_whole_source_pixels() {
        let placement = Placement { scale_x: 2.5, scale_y: 2.5, ..Placement::at(-3, 0) };
        let p = placed(10, 10, &placement).unwrap();
        assert_eq!(p.landed(), Rect::new(-3, 0, 25, 25));
        let cut = p.clip(Rect::new(0, 0, 20, 20), 1, false).unwrap();
        assert_eq!(cut.src, Rect::new(2, 0, 7, 8));
        assert_eq!(cut.landed(), Rect::new(2, 0, 17, 20));
    }

    #[test]
    fn cuts_stay_on_even_coordinates() {
        let p = placed(16, 16, &Placement::at(-3, -5)).unwrap();
        let cut = p.clip(Rect::new(0, 0, 8, 8), 1, true).unwrap();
        assert_eq!(cut.src, Rect::new(4, 6, 6, 6));
    }

    #[test]
    fn parts_between_whole_rows_cover_what_lands() {
        for rotation in TURNS {
            let placement = Placement { rotation, scale_x: 0.75, scale_y: 0.75, ..Placement::at(5, 7) };
            let whole = placed(48, 64, &placement).unwrap();
            assert_eq!(whole.row_step(), 4);
            let parts = (0..4).map(|n| whole.part(Rect::new(0, n * 16, 48, 16)).landed());
            assert_eq!(parts.clone().map(|r| r.area()).sum::<u32>(), whole.landed().area());
            assert_eq!(parts.reduce(|a, b| a.union(&b)), Some(whole.landed()), "{rotation:?}");
        }
    }

    #[test]
    fn row_steps_follow_from_the_scale() {
        for (scale, step) in [(1.0, 1), (0.5, 2), (0.0625, 16), (1.3125, 16), (3.25, 4), (32.0, 1)] {
            assert_eq!(placed(64, 64, &Placement { scale_y: scale, ..Placement::default() }).unwrap().row_step(), step);
        }
    }

    #[test]
    fn what_cannot_land_is_refused() {
        let refused = |placement: Placement| placed(8, 8, &placement).err() == Some(Error::InvalidArgument);
        for scale in [0.0, -1.0, 0.06, 256.0, f32::NAN] {
            assert!(refused(Placement { scale_x: scale, ..Placement::default() }), "{scale}");
        }
        assert!(refused(Placement { scale_x: 0.0625, ..Placement::default() }));
        assert!(refused(Placement { src_rect: Some(Rect::new(4, 0, 5, 8)), ..Placement::default() }));
        assert!(refused(Placement { src_rect: Some(Rect::new(4, 0, 0, 8)), ..Placement::default() }));
        assert!(refused(Placement::at(i16::MAX - 4, 0)));
    }
}
