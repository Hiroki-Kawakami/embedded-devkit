/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::alloc::Allocator;

use devkit::device::display::View;
use devkit::heap::Caps;
use devkit_gfx::{Argb8888, ClipStore, Color, DisplayList, GlyphCache, ImageFormat, MaskCache, Prepared, Radius, Rect, Rgb565, Rotation, Size, Surface, draw};
use media_engine::{Placement, Transform};

use crate::animate::faded;
use crate::canvas::Canvas;
use crate::copies::{Copies, packed_image, packed_target};
use crate::error::{Error, Result};
use crate::node::{NONE, NodeContent, NodeIndex};
use crate::presence::Snapshot;
use crate::presenter::{view_image, view_target};
use crate::style::Shadow;
use crate::theme::{Palette, Transition};
use crate::tree::{Tree, shadow_extent};
use crate::zoom::{Picture, Zoom};

const BAND_ROWS: i16 = 32;
/// How many bands are drawn or copied at a time.
pub(crate) const BANDS: usize = 2;

/// The framebuffer that is shown, and how the picture is turned in it.
#[derive(Clone, Copy)]
pub(crate) struct Shown<'a> {
    pub(crate) view: &'a View,
    pub(crate) rotation: Rotation,
}

/// What a node passes to what it contains.
#[derive(Clone, Copy)]
struct Inherited {
    opacity: u8,
    foreground: Option<Color>,
}

pub(crate) fn dim(color: Color, opacity: u8) -> Color {
    color.with_opacity(opacity)
}

impl Tree {
    /// `(dx, dy)` is the origin of `id`'s parent content on the screen.
    #[allow(clippy::too_many_arguments)]
    fn paint_node<'a>(&'a self, id: NodeIndex, dx: i32, dy: i32, clip: Rect, inherited: Inherited, regions: &[Rect], list: &mut DisplayList<'a, Caps>) {
        let node = &self.nodes[id as usize];
        let pose = node.pose.filter(|_| self.capturing.get() != id);
        let (shift_x, shift_y) = match pose {
            Some(_) => node.shift(),
            None => node.translate,
        };
        let x = dx + i32::from(node.rect.x) + i32::from(shift_x);
        let y = dy + i32::from(node.rect.y) + i32::from(shift_y);
        let reach = pose.map_or(0, |p| i32::from(p.reach));
        if y - reach >= i32::from(clip.bottom()) || y + i32::from(node.rect.h) + 64 + reach <= i32::from(clip.y) {
            return;
        }
        let (sx, sy) = (x as i16, y as i16);
        let rect = Rect::new(sx, sy, node.rect.w, node.rect.h);
        let style = &node.style;
        let theme = self.slots[usize::from(node.owner)].theme;
        let palette = theme.palette(self.color_mode);
        let fades = node.fades.as_deref();
        let styled = fades.and_then(|f| f.opacity.as_ref()).map(|fade| fade.opacity(style.opacity.unwrap_or(255))).or(style.opacity);
        let own = node.opacity.or(styled);
        let opacity = own.map_or(inherited.opacity, |o| Color::rgba(0, 0, 0, inherited.opacity).with_opacity(o).a);
        let opacity = pose.map_or(opacity, |p| Color::rgba(0, 0, 0, opacity).with_opacity(p.opacity).a);
        if let Some(pose) = pose
            && pose.scale != 1.0
            && let Some(snapshot) = self.snapshot_of(id)
        {
            let margin = shadow_extent(style);
            let (w, h) = snapshot.size();
            let (sw, sh) = ((f32::from(w) * pose.scale) as i16, (f32::from(h) * pose.scale) as i16);
            let at = (sx - margin + (w - sw) / 2, sy - margin + (h - sh) / 2);
            snapshot.set(pose.scale, opacity);
            list.raster(Rect::new(at.0, at.1, sw, sh).intersect(&clip), at, snapshot);
            return;
        }
        let foreground = faded(fades.and_then(|f| f.foreground.as_ref()), style.foreground.map(|role| palette.color(role)));
        let down = Inherited { opacity, foreground: foreground.or(inherited.foreground) };

        let radius = Radius::new(u16::from(style.radius)).only(style.corners);
        if let Some(Shadow { y: down, blur, color }) = style.shadow {
            list.shadow(rect.offset(0, i16::from(down)), devkit_gfx::Shadow::new(u16::from(blur), radius), dim(palette.color(color), opacity));
        }
        if let Some(fill) = faded(fades.and_then(|f| f.background.as_ref()), style.background.map(|role| palette.color(role))) {
            let color = dim(fill, opacity);
            if style.radius > 0 {
                list.round_rect(rect, radius, color);
            } else {
                list.fill(rect, color);
            }
        }
        let width = i16::from(style.border_width);
        let outline = faded(fades.and_then(|f| f.border.as_ref()), style.border_color.map(|role| palette.color(role)));
        let border = outline.filter(|_| width > 0).map(|color| dim(color, opacity));
        let round_clip = style.clip && style.radius > 0 && rect.w.min(rect.h) >= i16::from(style.radius) * 2 && matches!(node.content, NodeContent::Box | NodeContent::Child(_));
        if !round_clip && let Some(color) = border {
            list.border(rect, radius, width, style.border_sides, color);
        }
        if style.scroll_border.is_some_and(|target| self.scrolled_away(node.owner, target)) {
            list.fill(Rect::new(sx, rect.bottom() - 1, rect.w, 1), dim(palette.divider, opacity));
        }

        if id == self.overlay && self.scrim > 0 {
            list.fill(rect.intersect(&clip), Color { a: self.scrim, ..self.scrim_color() });
        }

        let [left, top, right, bottom] = style.padding;
        let (cx, cy) = (x + i32::from(left), y + i32::from(top));
        match &node.content {
            NodeContent::Text(text) => {
                let color = dim(down.foreground.unwrap_or(palette.text), opacity);
                if let Some(edit) = &text.edit {
                    let content = Rect::new(cx as i16, cy as i16, rect.w - left - right, rect.h - top - bottom);
                    let scroll = text.scroll(content.w);
                    list.push_clip(content.intersect(&clip));
                    list.text(cx as i16 - scroll, cy as i16, &text.run, color);
                    let line = text.font.line_height();
                    let at = |byte: u32| text.run.caret(text.shown_byte(byte) as usize).unwrap_or((0, 0));
                    if let Some((from, to)) = edit.underline {
                        let (a, b) = (at(from), at(to));
                        let underline = Rect::new(cx as i16 - scroll + a.0, cy as i16 + a.1 + line - 2, b.0 - a.0, 2);
                        list.fill(underline, dim(palette.color(theme.widgets.text_field.underline_color), opacity));
                    }
                    if self.caret_visible(id) {
                        let (x, y) = at(edit.cursor);
                        list.fill(Rect::new(cx as i16 - scroll + x, cy as i16 + y, 2, line), dim(palette.color(theme.widgets.text_field.caret_color), opacity));
                    }
                    list.pop_clip();
                } else {
                    list.text(cx as i16, cy as i16, &text.run, color);
                }
            }
            NodeContent::Image { image, tint } => list.image(cx as i16, cy as i16, image.image(), dim(*tint, opacity)),
            NodeContent::External(_) => self.external_split.set(list.ops().len()),
            NodeContent::Progress(progress) => self.paint_progress(progress, rect, style.radius, down.foreground, opacity, palette, list),
            NodeContent::Canvas(canvas) => {
                let viewport = rect.intersect(&clip);
                let Some(host) = &self.slots[usize::from(node.owner)].host else { return };
                list.push_clip(viewport);
                let mut target = Canvas {
                    list,
                    regions,
                    theme: self.slots[usize::from(node.owner)].theme,
                    colors: *palette,
                    origin: (cx as i16, cy as i16),
                    size: (rect.w - left - right, rect.h - top - bottom),
                    opacity,
                    clips: 0,
                };
                unsafe { (canvas.draw.call)(canvas.draw.function, host.component(), &mut target) };
                target.finish();
                list.pop_clip();
            }
            NodeContent::Scroll(scroll) => {
                let viewport = rect.intersect(&clip);
                list.push_clip(viewport);
                self.paint_children(id, cx, cy - scroll.offset, viewport, down, regions, list);
                self.paint_scrollbar(id, rect, opacity, palette, list);
                list.pop_clip();
            }
            NodeContent::Collection(l) => {
                let viewport = rect.intersect(&clip);
                list.push_clip(viewport);
                for &(index, item) in &l.items {
                    let (px, py) = l.grid.place(index as usize);
                    self.paint_node(item, x + px, y + py - l.offset, viewport, down, regions, list);
                }
                self.paint_scrollbar(id, rect, opacity, palette, list);
                list.pop_clip();
            }
            NodeContent::Navigator(nav) if self.transit(id).is_some_and(|t| t.zoom.is_some()) => {
                let viewport = rect.intersect(&clip);
                list.push_clip(viewport);
                let main = nav.main();
                if nav.split.is_some() && main != NONE {
                    self.paint_node(main, x, y, viewport, down, regions, list);
                }
                if let Some(zoom) = self.transit(id).and_then(|t| t.zoom.as_deref()) {
                    list.raster(zoom.area, (zoom.area.x, zoom.area.y), zoom);
                }
                self.paint_split_divider(id, rect, viewport, opacity, palette, list);
                list.pop_clip();
            }
            NodeContent::Navigator(nav) if nav.split.is_some() => {
                let side = self.detail_left(id);
                let main = nav.main();
                let viewport = rect.intersect(&clip);
                let right = Rect::new(rect.x + side, rect.y, rect.w - side, rect.h).intersect(&viewport);
                list.push_clip(viewport);
                if main != NONE {
                    self.paint_node(main, x, y, viewport, down, regions, list);
                }
                // Slides stay out of the main screen.
                list.push_clip(right);
                let mut child = node.first_child;
                while child != NONE {
                    if child != main {
                        self.paint_node(child, x, y, right, down, regions, list);
                    }
                    child = self.nodes[child as usize].next;
                }
                list.pop_clip();
                self.paint_split_divider(id, rect, viewport, opacity, palette, list);
                list.pop_clip();
            }
            _ if round_clip => {
                list.push_round_clip(rect, radius);
                self.paint_children(id, x, y, rect.intersect(&clip), down, regions, list);
                list.pop_round_clip();
                // After what is inside, which would cover it.
                if let Some(color) = border {
                    list.border(rect, radius, width, style.border_sides, color);
                }
            }
            _ if style.clip => {
                let viewport = rect.intersect(&clip);
                list.push_clip(viewport);
                self.paint_children(id, x, y, viewport, down, regions, list);
                list.pop_clip();
            }
            _ => self.paint_children(id, x, y, clip, down, regions, list),
        }
        if self.zoom_split.get().0 == id {
            self.zoom_split.set((id, list.ops().len()));
        }
    }

    fn paint_split_divider(&self, id: NodeIndex, rect: Rect, viewport: Rect, opacity: u8, palette: &Palette, list: &mut DisplayList<'_, Caps>) {
        let node = &self.nodes[id as usize];
        let NodeContent::Navigator(nav) = &node.content else { return };
        let Some(side) = nav.split else { return };
        let t = &self.slots[usize::from(node.owner)].theme.widgets.navigator;
        list.fill(Rect::new(rect.x + side, rect.y, t.divider_width, rect.h).intersect(&viewport), dim(palette.color(t.divider_color), opacity));
    }

    fn paint_scrollbar(&self, id: NodeIndex, rect: Rect, opacity: u8, palette: &Palette, list: &mut DisplayList<'_, Caps>) {
        let shown = self.scrollbar_opacity(id);
        let Some(bar) = self.scrollbar_rect(id, rect).filter(|_| shown > 0) else { return };
        let t = &self.slots[usize::from(self.nodes[id as usize].owner)].theme.widgets.scrollbar;
        list.round_rect(bar, (t.width / 2) as u16, dim(dim(palette.color(t.color), shown), opacity));
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_children<'a>(&'a self, id: NodeIndex, dx: i32, dy: i32, clip: Rect, inherited: Inherited, regions: &[Rect], list: &mut DisplayList<'a, Caps>) {
        let mut child = self.nodes[id as usize].first_child;
        while child != NONE {
            self.paint_node(child, dx, dy, clip, inherited, regions, list);
            child = self.nodes[child as usize].next;
        }
    }

    /// `regions` are what the frame repaints.
    pub(crate) fn paint<'a>(&'a self, regions: &[Rect], list: &mut DisplayList<'a, Caps>) {
        list.reserve(self.nodes.len());
        self.paint_node(self.root, 0, 0, self.area, Inherited { opacity: 255, foreground: None }, regions, list);
    }

    pub(crate) fn zoom_pending(&self) -> bool {
        self.navigators.iter().any(|&nav| self.transit(nav).is_some_and(|t| t.kind == Transition::Zoom && t.zoom.is_none()))
    }

    /// Takes the pictures of zooms starting this frame; without `copies`, with
    /// the CPU alone. With them, what `shown` still has of a screen is taken
    /// from there. One that gets no pictures changes screens at once.
    pub(crate) fn capture_zooms<C: Allocator + Clone>(
        &mut self,
        masks: &mut MaskCache<Caps>,
        cache: &mut GlyphCache<C>,
        mut copies: Option<&mut Copies<BANDS>>,
        shown: Option<Shown<'_>>,
    ) {
        for nav in self.navigators.clone() {
            if !self.transit(nav).is_some_and(|t| t.kind == Transition::Zoom && t.zoom.is_none()) {
                continue;
            }
            let Some(zoom) = self.zoom_pictures(nav, masks, cache, copies.as_deref_mut(), shown) else {
                devkit::warn!("ui: no pictures for a zoom, changing screens at once");
                self.finish_transit(nav);
                continue;
            };
            if let Some(transit) = self.transit_mut(nav) {
                transit.zoom = Some(Box::new(zoom));
                transit.skip_tick = true;
            }
        }
    }

    fn zoom_pictures<C: Allocator + Clone>(
        &self,
        nav: NodeIndex,
        masks: &mut MaskCache<Caps>,
        cache: &mut GlyphCache<C>,
        mut copies: Option<&mut Copies<BANDS>>,
        panel: Option<Shown<'_>>,
    ) -> Option<Zoom> {
        let node = &self.nodes[nav as usize];
        let NodeContent::Navigator(navigator) = &node.content else { return None };
        let transit = self.transit(nav)?;
        let side = self.detail_left(nav);
        let area = Rect::new(node.screen.x + side, node.screen.y, node.screen.w - side, node.screen.h).intersect(&self.area);
        if area.is_empty() {
            return None;
        }
        let background = self.slots[usize::from(node.owner)].theme.palette(self.color_mode).background;
        let mut entering = Picture::allocate(area, self.half_pictures)?;
        let mut leaving = Picture::allocate(area, self.half_pictures)?;
        let shown = self.shown_bands(nav, area, &transit.stale);
        self.take_picture(navigator.shown(), area, background, masks, cache, &mut entering, copies.as_deref_mut(), None, &[])?;
        self.take_picture(transit.leaving, area, background, masks, cache, &mut leaving, copies, panel, &shown)?;
        Zoom::new(area, entering, leaving, background, transit.forward)
    }

    /// Which bands of `area` the panel shows as the screens of `nav` drew
    /// them: nothing painted over them, and not in `stale`.
    fn shown_bands(&self, nav: NodeIndex, area: Rect, stale: &[Rect]) -> Vec<bool> {
        self.zoom_split.set((nav, usize::MAX));
        let mut list = DisplayList::new_in(self.caps);
        self.paint(&[area], &mut list);
        let (_, split) = self.zoom_split.replace((NONE, 0));
        let mut shown = Vec::new();
        let mut y = 0;
        while y < area.h {
            let band = Rect::new(area.x, area.y + y, area.w, BAND_ROWS.min(area.h - y));
            let covered = split == usize::MAX || devkit_gfx::overlap(list.ops(), split, &band).is_some() || stale.iter().any(|r| r.intersects(&band));
            shown.push(!covered);
            y += BAND_ROWS;
        }
        shown
    }

    /// Bands `shown` come from `panel` through `copies`, the rest is drawn.
    #[allow(clippy::too_many_arguments)]
    fn take_picture<C: Allocator + Clone>(
        &self,
        id: NodeIndex,
        area: Rect,
        background: Color,
        masks: &mut MaskCache<Caps>,
        cache: &mut GlyphCache<C>,
        picture: &mut Picture,
        copies: Option<&mut Copies<BANDS>>,
        panel: Option<Shown<'_>>,
        shown: &[bool],
    ) -> Option<()> {
        let node = &self.nodes[id as usize];
        let dx = i32::from(node.screen.x) - i32::from(node.rect.x) - i32::from(node.translate.0);
        let dy = i32::from(node.screen.y) - i32::from(node.rect.y) - i32::from(node.translate.1);
        let mut list = DisplayList::new_in(self.caps);
        list.fill(area, background);
        self.paint_node(id, dx, dy, area, Inherited { opacity: 255, foreground: None }, &[area], &mut list);
        let mut prepared = Prepared::new_in(self.caps);
        prepared.prepare(&list, &[area], cache, masks);
        let mut clips = ClipStore::new_in(self.caps);
        let width = picture.width as usize;
        let stride = width * size_of::<u16>();
        let half = picture.half;
        let Some(copies) = copies else {
            for band in bands_of(area) {
                let memory = unsafe { picture.as_mut_ptr().add(picture.scaled(band.y - area.y) as usize * width) };
                let surface = unsafe { picture_surface(half, memory.cast(), stride, band) };
                draw::<Rgb565, _, _, _>(&list, &prepared, &mut clips, &surface);
            }
            return Some(());
        };
        let count = width * picture.scaled(BAND_ROWS) as usize;
        let mut memory: [_; BANDS] = [band_memory(count)?, band_memory(count)?];
        let mut draw_band = |memory: *mut u8, band: Rect| {
            let surface = unsafe { picture_surface(half, memory, stride, band) };
            draw::<Rgb565, _, _, _>(&list, &prepared, &mut clips, &surface);
        };
        let copied = copy_bands(copies, area, picture, &mut memory, panel, shown, &mut draw_band);
        // `memory` and `picture` are in use until then, also after an error.
        let finished = copies.finish(stalled);
        if let Err(err) = copied.and(finished) {
            devkit::error!("ui: zoom picture: {err:?}");
            return None;
        }
        Some(())
    }
}

fn bands_of(area: Rect) -> impl Iterator<Item = Rect> {
    (0..area.h).step_by(BAND_ROWS as usize).map(move |y| Rect::new(area.x, area.y + y, area.w, BAND_ROWS.min(area.h - y)))
}

fn stalled() {
    devkit::error!("ui: zoom picture stalled");
}

/// May return with copies in flight.
fn copy_bands(
    copies: &mut Copies<BANDS>,
    area: Rect,
    picture: &mut Picture,
    memory: &mut [Vec<u16, Caps>; BANDS],
    panel: Option<Shown<'_>>,
    shown: &[bool],
    draw_band: &mut dyn FnMut(*mut u8, Rect),
) -> Result<()> {
    let is_shown = |band: usize| panel.is_some() && shown.get(band).copied().unwrap_or(false);
    let size = Size::new(picture.width as u16, picture.height as u16);
    let pixels = picture.as_mut_ptr().cast::<u8>();
    let (mut y, mut turn) = (0, 0);
    while y < area.h {
        let band = (y / BAND_ROWS) as usize;
        let at = Placement::at(0, picture.scaled(y));
        if copies.is_full() {
            copies.finish_one(stalled)?;
        }
        if is_shown(band)
            && let Some(panel) = panel
        {
            let end = (band..).find(|&band| !is_shown(band)).unwrap_or(band + 1);
            let bottom = (end as i16 * BAND_ROWS).min(area.h);
            let block = Rect::new(area.x, area.y + y, area.w, bottom - y);
            let op = from_panel(&panel, block, Placement { scale_x: picture.scale(), scale_y: picture.scale(), ..at })?;
            unsafe { copies.start(&op, packed_target(pixels, ImageFormat::Rgb565, size)?) }?;
            y = bottom;
            continue;
        }
        let rows = BAND_ROWS.min(area.h - y);
        let lines = picture.scaled(y + rows) - picture.scaled(y);
        if lines > 0 {
            let memory = memory[turn].as_mut_ptr().cast();
            turn = (turn + 1) % BANDS;
            draw_band(memory, Rect::new(area.x, area.y + y, area.w, rows));
            let image = unsafe { packed_image(memory, ImageFormat::Rgb565, Size::new(size.width, lines as u16)) };
            unsafe { copies.start(&Transform::new(image, at), packed_target(pixels, ImageFormat::Rgb565, size)?) }?;
        }
        y += rows;
    }
    Ok(())
}

impl Tree {
    /// What `id` paints alone at `shown`, where it shows unmoved, and the area
    /// that takes.
    pub(crate) fn paint_alone<'a>(&'a self, id: NodeIndex, shown: Rect, list: &mut DisplayList<'a, Caps>) -> Rect {
        let node = &self.nodes[id as usize];
        let area = shown.expand(shadow_extent(&node.style));
        let dx = i32::from(shown.x) - i32::from(node.rect.x) - i32::from(node.translate.0);
        let dy = i32::from(shown.y) - i32::from(node.rect.y) - i32::from(node.translate.1);
        self.capturing.set(id);
        self.paint_node(id, dx, dy, area, Inherited { opacity: 255, foreground: None }, &[area], list);
        self.capturing.set(NONE);
        area
    }

    /// `id` as shown at `shown`, without what moves it in or out.
    pub(crate) fn snapshot<C: Allocator + Clone>(&self, id: NodeIndex, shown: Rect, masks: &mut MaskCache<Caps>, cache: &mut GlyphCache<C>) -> Option<Snapshot> {
        if shown.is_empty() {
            return None;
        }
        let mut list = DisplayList::new_in(self.caps);
        let area = self.paint_alone(id, shown, &mut list);
        let mut snapshot = Snapshot::allocate(area.w, area.h, self.half_pictures)?;
        let mut prepared = Prepared::new_in(self.caps);
        prepared.prepare(&list, &[area], cache, masks);
        let mut clips = ClipStore::new_in(self.caps);
        let columns = snapshot.scaled(area.w);
        let mut band = argb_band(columns * snapshot.scaled(BAND_ROWS))?;
        let mut y = 0;
        while y < area.h {
            let rows = BAND_ROWS.min(area.h - y);
            band.fill(0);
            let rect = Rect::new(area.x, area.y + y, area.w, rows);
            let surface = unsafe { picture_surface(snapshot.half(), band.as_mut_ptr().cast(), columns * size_of::<u32>(), rect) };
            draw::<Argb8888, _, _, _>(&list, &prepared, &mut clips, &surface);
            snapshot.store(&band, snapshot.scaled(y + rows) - snapshot.scaled(y))?;
            y += rows;
        }
        Some(snapshot)
    }
}

fn argb_band(count: usize) -> Option<Vec<u32, Caps>> {
    for caps in [Caps::INTERNAL, Caps::EXTERNAL] {
        let mut band = Vec::new_in(caps);
        if band.try_reserve_exact(count).is_ok() {
            band.resize(count, 0);
            return Some(band);
        }
    }
    None
}

fn band_memory(count: usize) -> Option<Vec<u16, Caps>> {
    for caps in [Caps::DMA | Caps::INTERNAL, Caps::EXTERNAL] {
        let mut band = Vec::new_in(caps);
        if band.try_reserve_exact(count).is_ok() {
            band.resize(count, 0);
            return Some(band);
        }
    }
    None
}

/// Draws pane rows into `ptr` with `stride`: at half size when `half`.
unsafe fn picture_surface(half: bool, ptr: *mut u8, stride: usize, band: Rect) -> Surface {
    if half { unsafe { Surface::half(ptr, stride, band) } } else { unsafe { Surface::new(ptr, stride, band) } }
}

/// `block` of the logical picture that `shown` has, turned back and laid by
/// `placement`.
fn from_panel(shown: &Shown<'_>, block: Rect, placement: Placement) -> Result<Transform<'static>> {
    let target = unsafe { view_target(shown.view) }.ok_or(Error::InvalidArgument)?;
    let stored = target.rotated(shown.rotation).stored_rect(block).ok_or(Error::InvalidArgument)?;
    let rotation = match shown.rotation {
        Rotation::R0 => Rotation::R0,
        Rotation::R90 => Rotation::R270,
        Rotation::R180 => Rotation::R180,
        Rotation::R270 => Rotation::R90,
    };
    let image = unsafe { view_image(shown.view) }.ok_or(Error::InvalidArgument)?;
    Ok(Transform::new(image, Placement { src_rect: Some(stored), rotation, ..placement }))
}
