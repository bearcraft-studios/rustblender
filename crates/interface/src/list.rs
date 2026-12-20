// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the drawing helpers of source/blender/editors/interface/interface_draw.cc and
// interface_widgets.cc (v5.3.1).

//! What to draw, as plain numbers: widgets, glyphs and coloured shapes in their order.
//!
//! Blender sends these to the GPU as it goes, in small batches. Here they are written down first,
//! so that layout and looks can be tested without a GPU, and then drawn all at once. Coordinates
//! are a region's pixels, y up; colours are display values with plain (not premultiplied) opacity.

use blenfont::text::Run;
use blenfont::{Glyph, GlyphId};
use bytemuck::{Pod, Zeroable};

/// Which corners are round.
pub mod corner {
    pub const TOP_LEFT: u32 = 1;
    pub const TOP_RIGHT: u32 = 2;
    pub const BOTTOM_RIGHT: u32 = 4;
    pub const BOTTOM_LEFT: u32 = 8;
    pub const NONE: u32 = 0;
    pub const ALL: u32 = 15;
    pub const TOP: u32 = TOP_LEFT | TOP_RIGHT;
    pub const BOTTOM: u32 = BOTTOM_LEFT | BOTTOM_RIGHT;
}

/// The little signs inside widgets (`ROUNDBOX_TRIA_*`).
pub mod tria {
    pub const NONE: f32 = 0.0;
    pub const ARROWS: f32 = 1.0;
    pub const SCROLL: f32 = 2.0;
    pub const MENU: f32 = 3.0;
    pub const CHECK: f32 = 4.0;
    pub const HOLD_ACTION_ARROW: f32 = 5.0;
    pub const DASH: f32 = 6.0;
}

/// x from, x to, y from, y to (`rctf`).
pub type Rect = [f32; 4];
pub type Color = [f32; 4];

/// A round box with an outline, an edge of light below and up to two signs
/// (`WidgetBaseParameters`, with the layout the shader reads).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Widget {
    /// Without the outline.
    pub recti: Rect,
    pub rect: Rect,
    pub radi: f32,
    pub rad: f32,
    pub faci: [f32; 2],
    /// 1 for round, from the bottom left one counter-clockwise.
    pub round_corners: [f32; 4],
    pub inner1: Color,
    pub inner2: Color,
    pub outline: Color,
    pub emboss: Color,
    pub tria: Color,
    pub tria1_center: [f32; 2],
    pub tria2_center: [f32; 2],
    pub tria1_size: f32,
    pub tria2_size: f32,
    /// Above 0 the colour runs from bottom to top, else from left to right.
    pub shade_dir: f32,
    /// Share of the width that is drawn; negative for a checker board below the colour.
    pub alpha_discard: f32,
    pub tria_type: f32,
    pub _pad: [f32; 3],
}

/// How a glyph's shadow looks (`FontShadowType`).
pub mod shadow {
    pub const NONE: u32 = 0;
    pub const BLUR_3X3: u32 = 3;
    pub const BLUR_5X5: u32 = 5;
    pub const OUTLINE: u32 = 6;
}

/// A glyph's picture: where it goes and what it is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphQuad {
    pub glyph: GlyphId,
    /// Left, top, right, bottom.
    pub position: [i32; 4],
    pub color: Color,
    /// See [`shadow`].
    pub shadow: u32,
    pub size: [i32; 2],
    pub channels: u32,
}

/// Two triangles: points 0 1 2 and 2 1 3. A triangle has its last point twice.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Solid {
    pub points: [[f32; 2]; 4],
    pub colors: [Color; 4],
}

/// One quad to draw: what it is, and where that is in its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item(pub u32);

impl Item {
    pub const WIDGET: u32 = 0;
    pub const TRIA1: u32 = 1;
    pub const TRIA2: u32 = 2;
    pub const GLYPH: u32 = 3;
    pub const SOLID: u32 = 4;
    /// A piece of a soft shadow: a `Solid` with how dark and how far out instead of colours.
    pub const SHADOW: u32 = 5;

    fn new(kind: u32, index: usize) -> Item {
        Item(kind << 28 | (index as u32 & 0x0FFF_FFFF))
    }

    #[must_use]
    pub fn kind(self) -> u32 {
        self.0 >> 28
    }

    #[must_use]
    pub fn index(self) -> usize {
        (self.0 & 0x0FFF_FFFF) as usize
    }
}

/// Text's shadow: kind, offset and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextShadow {
    pub kind: u32,
    pub offset: [i32; 2],
    pub color: Color,
}

/// A list of things to draw, from back to front.
#[derive(Clone, Debug, Default)]
pub struct DrawList {
    pub items: Vec<Item>,
    pub widgets: Vec<Widget>,
    pub glyphs: Vec<GlyphQuad>,
    pub solids: Vec<Solid>,
    /// From an item on, only inside a rectangle of whole pixels (x from, x to, y from, y to).
    pub clips: Vec<(usize, Option<[i32; 4]>)>,
}

/// `cornervec` of the shadow's shader.
const SHADOW_CORNERS: [[f32; 2]; 36] = [
    [0.0, 1.0],
    [0.02, 0.805],
    [0.067, 0.617],
    [0.169, 0.45],
    [0.293, 0.293],
    [0.45, 0.169],
    [0.617, 0.076],
    [0.805, 0.02],
    [1.0, 0.0],
    [-1.0, 0.0],
    [-0.805, 0.02],
    [-0.617, 0.067],
    [-0.45, 0.169],
    [-0.293, 0.293],
    [-0.169, 0.45],
    [-0.076, 0.617],
    [-0.02, 0.805],
    [0.0, 1.0],
    [0.0, -1.0],
    [-0.02, -0.805],
    [-0.067, -0.617],
    [-0.169, -0.45],
    [-0.293, -0.293],
    [-0.45, -0.169],
    [-0.617, -0.076],
    [-0.805, -0.02],
    [-1.0, 0.0],
    [1.0, 0.0],
    [0.805, -0.02],
    [0.617, -0.067],
    [0.45, -0.169],
    [0.293, -0.293],
    [0.169, -0.45],
    [0.076, -0.617],
    [0.02, -0.805],
    [0.0, -1.0],
];

/// Where the edges of a triangle are drawn for a smooth look (`ui_pixel_jitter`).
const JITTER: [[f32; 2]; 8] = [
    [0.468813, -0.481430],
    [-0.155755, -0.352820],
    [0.219306, -0.238501],
    [-0.393286, -0.110949],
    [-0.024699, 0.013908],
    [0.343805, 0.147431],
    [-0.272855, 0.269918],
    [0.095909, 0.388710],
];

fn round_corners(corners: u32) -> [f32; 4] {
    [corner::BOTTOM_LEFT, corner::BOTTOM_RIGHT, corner::TOP_RIGHT, corner::TOP_LEFT]
        .map(|c| if corners & c != 0 { 1.0 } else { 0.0 })
}

impl Widget {
    /// A box over a rectangle of whole pixels (`widget_init` and `round_box_edges`): `pixel` is the
    /// width of its outline.
    #[must_use]
    pub fn round_box(corners: u32, rect: [i32; 4], rad: f32, pixel: f32) -> Widget {
        let mut w = Widget { shade_dir: 1.0, alpha_discard: 1.0, ..Widget::zeroed() };
        w.set_box(corners, rect, rad, pixel);
        w
    }

    /// `round_box__edges`.
    pub fn set_box(&mut self, corners: u32, rect: [i32; 4], rad: f32, pixel: f32) {
        let [x0, x1, y0, y1] = rect.map(|v| v as f32);
        let both = |a: u32, b: u32| corners & a == a || corners & b == b;
        // Two corners above each other share the height.
        let across = if both(corner::TOP, corner::BOTTOM) { 1 } else { 2 };
        let down =
            if both(corner::TOP_LEFT | corner::BOTTOM_LEFT, corner::TOP_RIGHT | corner::BOTTOM_RIGHT) { 1 } else { 2 };
        let least = ((rect[1] - rect[0]) * across).min((rect[3] - rect[2]) * down) as f32;
        let mut radi = rad - pixel;
        self.rad = if 2.0 * rad > least { 0.5 * least } else { rad };
        if 2.0 * (radi + 1.0) > least {
            radi = 0.5 * least - pixel;
        }
        self.radi = radi;
        self.rect = [x0, x1, y0, y1];
        self.recti = [x0 + pixel, x1 - pixel, y0 + pixel, y1 - pixel];
        let share = |a: f32, b: f32| if a == b { 0.0 } else { 1.0 / (b - a) };
        self.faci = [share(self.recti[0], self.recti[1]), share(self.recti[2], self.recti[3])];
        self.round_corners = round_corners(corners);
    }
}

impl DrawList {
    pub fn clear(&mut self) {
        self.items.clear();
        self.widgets.clear();
        self.glyphs.clear();
        self.solids.clear();
        self.clips.clear();
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Draws what follows only inside a rectangle, or everywhere again.
    pub fn clip(&mut self, rect: Option<[i32; 4]>) {
        match self.clips.last_mut() {
            Some(last) if last.0 == self.items.len() => last.1 = rect,
            Some(last) if last.1 == rect => {}
            _ => self.clips.push((self.items.len(), rect)),
        }
    }

    /// The rectangle things are cut to now.
    #[must_use]
    pub fn current_clip(&self) -> Option<[i32; 4]> {
        self.clips.last().and_then(|c| c.1)
    }

    pub fn widget(&mut self, w: Widget) {
        let i = self.widgets.len();
        self.items.push(Item::new(Item::WIDGET, i));
        if w.tria_type != tria::NONE {
            self.items.push(Item::new(Item::TRIA1, i));
            // These have only one.
            if w.tria_type != tria::MENU && w.tria_type != tria::HOLD_ACTION_ARROW {
                self.items.push(Item::new(Item::TRIA2, i));
            }
        }
        self.widgets.push(w);
    }

    fn solid_of(&mut self, kind: u32, points: [[f32; 2]; 4], colors: [Color; 4]) {
        self.items.push(Item::new(kind, self.solids.len()));
        self.solids.push(Solid { points, colors });
    }

    /// A rectangle in one colour (`immRectf`).
    pub fn rect(&mut self, [x0, x1, y0, y1]: Rect, color: Color) {
        self.solid_of(Item::SOLID, [[x0, y0], [x1, y0], [x0, y1], [x1, y1]], [color; 4]);
    }

    /// A rectangle with a colour at each corner: bottom left, bottom right, top left, top right.
    pub fn gradient(&mut self, [x0, x1, y0, y1]: Rect, colors: [Color; 4]) {
        self.solid_of(Item::SOLID, [[x0, y0], [x1, y0], [x0, y1], [x1, y1]], colors);
    }

    pub fn triangle(&mut self, [a, b, c]: [[f32; 2]; 3], color: Color) {
        self.solid_of(Item::SOLID, [a, b, c, c], [color; 4]);
    }

    /// A line one pixel wide, as the original's `GPU_PRIM_LINES` covers: without its last pixel.
    pub fn line_across(&mut self, x0: i32, x1: i32, y: i32, color: Color) {
        self.rect([x0 as f32, x1 as f32, y as f32, (y + 1) as f32], color);
    }

    pub fn line_up(&mut self, x: i32, y0: i32, y1: i32, color: Color) {
        self.rect([x as f32, (x + 1) as f32, y0 as f32, y1 as f32], color);
    }

    /// A triangle with smooth edges (`draw_anti_tria`).
    pub fn smooth_triangle(&mut self, points: [[f32; 2]; 3], color: Color) {
        let mut thin = color;
        thin[3] *= 1.0 / JITTER.len() as f32;
        for j in JITTER {
            self.triangle(points.map(|p| [p[0] + j[0], p[1] + j[1]]), thin);
        }
    }

    /// A small triangle that points right ('h'), up ('t') or down (`draw_icon_tri`).
    pub fn icon_triangle(&mut self, [x, y]: [f32; 2], direction: char, color: Color, unit: f32) {
        let (f3, f5, f7) = (0.05 * unit, 0.15 * unit, 0.25 * unit);
        self.smooth_triangle(
            match direction {
                'h' => [[x - f3, y - f5], [x - f3, y + f5], [x + f7, y]],
                't' => [[x - f5, y - f7], [x + f5, y - f7], [x, y + f3]],
                _ => [[x - f5, y + f3], [x + f5, y + f3], [x, y - f7]],
            },
            color,
        );
    }

    /// A round box of any colours (`draw_roundbox_4fv_ex`): `inner` at the top and at the bottom.
    pub fn round_box(
        &mut self,
        corners: u32,
        rect: Rect,
        inner: Option<[Color; 2]>,
        shade_dir: f32,
        outline: Option<Color>,
        width: f32,
        rad: f32,
    ) {
        let [x0, x1, y0, y1] = rect;
        let [inner1, inner2] = inner.unwrap_or_default();
        self.widget(Widget {
            recti: [x0 + width, x1 - width, y0 + width, y1 - width],
            rect,
            radi: rad,
            rad,
            round_corners: round_corners(corners),
            inner1,
            inner2,
            outline: outline.unwrap_or(inner1),
            shade_dir,
            alpha_discard: 1.0,
            ..Widget::zeroed()
        });
    }

    /// A round box in one colour, filled or only its edge (`draw_roundbox_4fv`).
    pub fn plain_round_box(&mut self, corners: u32, rect: Rect, filled: bool, rad: f32, color: Color, pixel: f32) {
        self.round_box(corners, rect, filled.then_some([color; 2]), 1.0, Some(color), pixel, rad);
    }

    /// A soft shadow around and below a box (`draw_dropshadow` and its shader).
    pub fn drop_shadow(
        &mut self,
        corners: u32,
        rect: Rect,
        radius: f32,
        width: f32,
        aspect: f32,
        alpha: f32,
        pixel: f32,
    ) {
        if width == 0.0 {
            return;
        }
        let width = width * smooth_min(aspect, 1.0, 0.5);
        let offset = width.min(rect[3] - rect[2] - 2.0 * radius);
        let outer = [rect[0] - width, rect[1] + width, rect[2] - width, rect[3] + width - offset];
        let (radsi, rads) = ((radius - pixel).max(0.0), radius + width - pixel);
        let round = round_corners(corners);
        let vertex = |corner: usize, step: usize, inner: bool| -> ([f32; 2], Color) {
            let shadow_width = rads - radsi;
            let width_top = outer[3] - rect[3];
            let rad_inner = radsi * round.get(corner).copied().unwrap_or_default();
            let rad_outer = rad_inner + shadow_width;
            let radius = if inner { rad_inner } else { rad_outer };
            // The top corners are the third and the fourth.
            let top_inner = inner && corner > 1;
            let shift = if top_inner { shadow_width - width_top } else { 0.0 };
            let side = [if corner == 0 || corner == 3 { 1.0 } else { -1.0 }, if corner < 2 { 1.0 } else { -1.0 }];
            let c = SHADOW_CORNERS.get(corner * 9 + step).copied().unwrap_or_default();
            let mut v = [rad_outer * c[0], rad_outer * c[1]];
            if top_inner && v[1] < shift - rad_outer {
                v = [0.0, v[1] + width_top];
            } else {
                let d = [v[0] - rad_outer * side[0], v[1] - (rad_outer * side[1] + shift)];
                let l = d[0].hypot(d[1]);
                v = [radius * (d[0] / l) + radius * side[0], radius * (d[1] / l) + radius * side[1]];
            }
            let r = if inner { rect } else { outer };
            v[0] += if corner == 0 || corner == 3 { r[0] } else { r[1] };
            v[1] += if corner < 2 { r[2] } else { r[3] };
            let strength = ((outer[3] - v[1]) / rad_outer + 0.1).min(1.0);
            (v, [if inner { strength } else { 0.0 }, if inner { 0.0 } else { 1.0 }, alpha, 0.0])
        };
        // The ring between inside and outside, then the inside from the bottom to the top.
        let ring = (0..4).flat_map(|c| (0..9).map(move |s| (c, s))).chain([(0, 0)]);
        let ring: Vec<_> = ring.map(|(c, s)| (vertex(c, s, true), vertex(c, s, false))).collect();
        let inside = [(0, 3), (1, 2)].into_iter().flat_map(|(a, b)| (0..9).map(move |s| ((a, s), (b, 8 - s))));
        let inside: Vec<_> = inside.map(|(a, b)| (vertex(a.0, a.1, true), vertex(b.0, b.1, true))).collect();
        for strip in [ring, inside] {
            for pair in strip.windows(2) {
                if let [(a, b), (c, d)] = *pair {
                    self.solid_of(Item::SHADOW, [a.0, b.0, c.0, d.0], [a.1, b.1, c.1, d.1]);
                }
            }
        }
    }

    fn glyph_quad(&mut self, g: &Glyph, x: i32, y: i32, color: Color, shadow: u32) {
        let (left, top) = (x + g.pos[0], y + g.pos[1]);
        self.items.push(Item::new(Item::GLYPH, self.glyphs.len()));
        self.glyphs.push(GlyphQuad {
            glyph: g.id,
            position: [left, top, left + g.size[0], top - g.size[1]],
            color,
            shadow,
            size: g.size,
            channels: g.channels,
        });
    }

    /// A glyph with its pen at `x`, `y` (`blf_glyph_draw`); the shadow is drawn first.
    pub fn glyph(&mut self, g: &Glyph, x: i32, y: i32, color: Color, shadow: Option<TextShadow>) {
        if g.size[0] <= 0 || g.size[1] <= 0 {
            return;
        }
        if let Some(s) = shadow {
            self.glyph_quad(g, x + s.offset[0], y + s.offset[1], s.color, s.kind);
        }
        self.glyph_quad(g, x, y, color, shadow::NONE);
    }

    /// Text with its first baseline at `x`, `y`. With `clip`, characters that are not wholly
    /// inside it are left out (`BLF_CLIPPING`).
    pub fn text(
        &mut self,
        fonts: &blenfont::Fonts,
        run: &Run,
        [x, y]: [i32; 2],
        color: Color,
        shadow: Option<TextShadow>,
        clip: Option<[i32; 4]>,
    ) {
        for p in &run.glyphs {
            let Some(g) = fonts.glyph_by_id(p.glyph) else { continue };
            let (px, py) = (x + p.x, y + p.y);
            if let Some([x0, x1, y0, y1]) = clip {
                // `blf_glyph_calc_rect_test`: the advance counts, so text may overlap the border a
                // little.
                let (from, to) = (px + g.pos[0].abs() + 1, px + (g.advance >> 6).min(g.size[0]));
                let (top, bottom) = (py, py - g.size[1]);
                if x0 > from || x1 < to || y0 > top || y1 < bottom {
                    continue;
                }
            }
            self.glyph(&g, px, py, color, shadow);
        }
    }
}

/// `smoothminf`.
fn smooth_min(a: f32, b: f32, c: f32) -> f32 {
    if c == 0.0 {
        return a.min(b);
    }
    let h = (c - (a - b).abs()).max(0.0) / c;
    a.min(b) - h * h * h * c * (1.0 / 6.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_are_the_shaders() {
        assert_eq!(size_of::<Widget>(), 12 * 16);
        assert_eq!(size_of::<Solid>(), 96);
    }

    #[test]
    fn corners_fit_into_small_boxes() {
        let w = Widget::round_box(corner::ALL, [0, 100, 0, 10], 20.0, 1.0);
        assert_eq!((w.rad, w.radi), (5.0, 4.0));
        // With one corner above and none below there is twice the room.
        let w = Widget::round_box(corner::TOP_LEFT, [0, 100, 0, 10], 20.0, 1.0);
        assert_eq!(w.rad, 10.0);
    }

    #[test]
    fn clips_come_and_go() {
        let mut l = DrawList::default();
        l.clip(Some([0, 1, 0, 1]));
        l.clip(Some([0, 5, 0, 5]));
        l.rect([0.0, 1.0, 0.0, 1.0], [1.0; 4]);
        l.clip(None);
        l.rect([0.0, 1.0, 0.0, 1.0], [1.0; 4]);
        assert_eq!(l.clips, [(0, Some([0, 5, 0, 5])), (1, None)]);
    }
}
