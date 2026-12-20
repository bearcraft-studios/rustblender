// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Glyphs as bitmaps, and which font one comes from.
//!
//! Ported from blenfont/intern/blf_glyph.cc (v5.3.1).

use crate::face::{Face, HintMode, LoadedGlyph, Scaler, SizeMetrics};
use crate::raster::Coverage;
use crate::unicode::{GAMMA, coverage_bit, wcwidth};
use crate::{FontId, Fonts, Style, flag};
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// The number of a glyph's bitmap; the same as long as the fonts live.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct GlyphId(pub u32);

/// A character or an icon, drawn at a size.
#[derive(Clone, Debug)]
pub struct Glyph {
    pub id: GlyphId,
    pub code: u32,
    /// In 64ths of a pixel: x from, y from, x to, y to.
    pub bounds: [i32; 4],
    /// How far it takes the pen, in 64ths of a pixel.
    pub advance: i32,
    pub(crate) subpixel: i32,
    /// Drawn over the character before it.
    pub combining: bool,
    pub(crate) rsb_delta: i32,
    /// From the pen to the bitmap's left and top edge.
    pub pos: [i32; 2],
    pub size: [i32; 2],
    /// 1: coverage; 4: colours.
    pub channels: u32,
    /// Rows from the top.
    pub bitmap: Vec<u8>,
}

/// What a set of glyphs was drawn with.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct CacheKey {
    font: FontId,
    size: u32,
    weight: i32,
    flags: u32,
}

impl CacheKey {
    pub fn new(style: &Style) -> Self {
        CacheKey {
            font: style.font,
            size: style.size.to_bits(),
            weight: style.weight,
            flags: style.flags & flag::DRAWN,
        }
    }
}

#[derive(Default)]
pub(crate) struct GlyphCache {
    /// The size of a column when every character gets one.
    pub fixed_width: i32,
    glyphs: FxHashMap<(u32, i32), Option<Arc<Glyph>>>,
    scalers: FxHashMap<FontId, Option<Scaler>>,
}

/// Everything drawn so far.
#[derive(Default)]
pub(crate) struct Caches {
    pub glyphs: Vec<Arc<Glyph>>,
    pub by_style: FxHashMap<CacheKey, GlyphCache>,
    pub icons: FxHashMap<(u16, u32, bool), Arc<Glyph>>,
}

impl Caches {
    /// Gives a new glyph its number.
    pub fn add(&mut self, mut g: Glyph) -> Arc<Glyph> {
        g.id = GlyphId(self.glyphs.len() as u32);
        let g = Arc::new(g);
        self.glyphs.push(g.clone());
        g
    }
}

pub(crate) fn hint_mode(flags: u32) -> HintMode {
    if flags & flag::HINTING_NONE != 0 {
        HintMode::None
    } else if flags & flag::HINTING_FULL != 0 {
        HintMode::Full
    } else {
        HintMode::Slight
    }
}

/// To 16.16.
fn fix16(v: f64) -> i32 {
    (v * 65536.0).round() as i32
}

/// `blf_glyph_transform_weight`.
fn transform_weight(g: &mut LoadedGlyph, m: &SizeMetrics, width: f32, monospaced: bool) {
    let change = (m.height as f32 * (width * 0.000225)) as i32;
    g.outline.embolden_x(change);
    if monospaced {
        // Wider strokes in the same column need a nudge to the left.
        g.outline.translate(change / -2, 0);
    } else if g.linear_advance != 0 {
        g.advance += change / 2;
    }
}

/// `blf_glyph_transform_slant`.
fn transform_slant(g: &mut LoadedGlyph, m: &SizeMetrics, degrees: f32) {
    g.outline.transform([fix16(1.0), fix16(f64::from(degrees * 0.0225)), 0, fix16(1.0)]);
    if degrees < 0.0 {
        // To the left it could run into the characters before.
        g.outline.translate((m.height as f32 * degrees * -0.01) as i32, 0);
    }
}

/// `blf_glyph_transform_width`.
fn transform_width(g: &mut LoadedGlyph, factor: f32) {
    let scale = factor + 1.0;
    g.outline.transform([fix16(f64::from(scale)), 0, 0, fix16(1.0)]);
    g.advance = (f64::from(g.advance) * f64::from(scale)) as i32;
}

/// `blf_glyph_transform_monospace`.
fn transform_monospace(g: &mut LoadedGlyph, width: i32) {
    let current = g.linear_advance;
    let target = i64::from(width) << 16;
    if target < current {
        let embolden = ((current - target) >> 13) as i32;
        // Wider strokes make up for the narrowing.
        g.outline.embolden_x(embolden);
        let scale = (target - i64::from(embolden << 9)) as f32 / current as f32;
        g.outline.transform([fix16(f64::from(scale)), 0, 0, fix16(1.0)]);
    } else if target > current {
        g.outline.translate(((target - current) >> 11) as i32, 0);
    }
    g.advance = width << 6;
}

impl Fonts {
    /// The font a character is drawn from, and its glyph there (`blf_glyph_index_from_charcode`).
    fn glyph_index(&self, font: FontId, code: u32) -> Option<(FontId, u32)> {
        let index = |id: FontId| self.face(id).map(|f| f.glyph_index(code)).filter(|i| *i != 0);
        if let Some(i) = index(font) {
            return Some((font, i));
        }
        let own = self.font(font)?;
        if own.flags & flag::NO_FALLBACK != 0 {
            return None;
        }
        let others = || self.ids().filter(|id| *id != font).filter_map(|id| Some((id, self.font(id)?)));
        let covered = |id: FontId, bit: u32| {
            let word = self.unicode_ranges(id).get(bit as usize / 32).copied().unwrap_or_default();
            word & 1 << (bit % 32) != 0
        };
        // First the fonts that say they cover the character's block.
        let bit = coverage_bit(code);
        for (id, f) in others() {
            let unfit = own.flags & flag::MONOSPACED == 0 && f.flags & flag::MONOSPACED != 0;
            if f.flags & flag::DEFAULT == 0 || unfit || self.is_last_resort(id) || bit.is_some_and(|b| !covered(id, b))
            {
                continue;
            }
            if let Some(i) = index(id) {
                return Some((id, i));
            }
        }
        // Then the rest.
        for (id, f) in others() {
            if f.flags & flag::DEFAULT != 0
                && bit.is_some_and(|b| !covered(id, b))
                && let Some(i) = index(id)
            {
                return Some((id, i));
            }
        }
        None
    }

    /// A character's glyph, `subpixel` 64ths of a pixel to the right (`blf_glyph_ensure`).
    pub(crate) fn glyph(&self, style: &Style, caches: &mut Caches, code: u32, subpixel: i32) -> Option<Arc<Glyph>> {
        if code < 32 {
            // Other control characters show as space.
            return if matches!(code, 10 | 13) { None } else { self.glyph(style, caches, 32, 0) };
        }
        let key = CacheKey::new(style);
        let cache = caches.by_style.entry(key).or_insert_with(|| self.new_cache(style));
        if let Some(g) = cache.glyphs.get(&(code, subpixel)) {
            return g.clone();
        }
        let g = match self.glyph_index(style.font, code) {
            Some((font, index)) => self.render(style, cache, font, index, code, subpixel).map(|g| caches.add(g)),
            None => {
                // The icon for a character nobody has.
                let icon = self.icon_in(caches, 1, style.size, false);
                icon.map(|g| caches.add(Glyph { code, ..(*g).clone() }))
            }
        };
        if let Some(cache) = caches.by_style.get_mut(&key) {
            cache.glyphs.insert((code, subpixel), g.clone());
        }
        g
    }

    /// `blf_glyph_cache_new`.
    pub(crate) fn new_cache(&self, style: &Style) -> GlyphCache {
        let width = self.face(style.font).map(|f| {
            let index = f.glyph_index(u32::from(b'0'));
            // The width of a zero, or half the height.
            if index != 0 { f.plain_advance(index, style.size) } else { (f.size(style.size).height / 2) >> 6 }
        });
        GlyphCache { fixed_width: width.unwrap_or_default().max(1), ..GlyphCache::default() }
    }

    /// `blf_glyph_render` and `blf_glyph_cache_add_glyph`.
    fn render(
        &self,
        style: &Style,
        cache: &mut GlyphCache,
        font: FontId,
        index: u32,
        code: u32,
        subpixel: i32,
    ) -> Option<Glyph> {
        let face: &Face = self.face(font)?;
        let own = self.face(style.font)?.metrics;
        let mut target = [style.weight as f32, own.slant, own.width, own.spacing];
        if style.flags & flag::BOLD != 0 {
            target[0] = (target[0] + 300.0).min(900.0);
        }
        if style.flags & flag::ITALIC != 0 {
            target[1] = (target[1] + 8.0).min(15.0);
        }
        // How it is fitted to pixels is up to the font the glyph is in, not to the one asked for it.
        let own_flags = if font == style.font { style.flags } else { self.font(font)?.flags };
        let scaler = cache.scalers.entry(font).or_insert_with(|| face.scaler(style.size, target, hint_mode(own_flags)));
        let scaler = scaler.as_ref()?;
        let mut g = face.load(scaler, index)?;
        let m = face.size(style.size);
        let monospaced = style.flags & flag::MONOSPACED != 0;
        let columns = wcwidth(code);
        if monospaced && style.font != font && columns > 0 {
            transform_monospace(&mut g, columns * cache.fixed_width);
        }
        // What the font's own axes couldn't give.
        let [weight, slant, width, spacing] = scaler.set;
        if weight != target[0] {
            transform_weight(&mut g, &m, target[0] - weight, monospaced);
        }
        if slant != target[1] {
            transform_slant(&mut g, &m, target[1] - slant);
        }
        if width != target[2] {
            transform_width(&mut g, target[2] - width);
        }
        if spacing != target[3] && g.advance > 0 {
            g.advance += ((target[3] - spacing) * m.height as f32 / 6.0) as i32;
        }
        g.outline.translate(subpixel, 0);
        let Coverage { left, top, width, height, mut pixels } = g.outline.coverage();
        if own_flags & flag::MONOCHROME != 0 {
            pixels.iter_mut().for_each(|p| *p = if *p >= 128 { 255 } else { 0 });
        } else {
            pixels.iter_mut().for_each(|p| *p = GAMMA.get(usize::from(*p)).copied().unwrap_or(*p));
        }
        Some(Glyph {
            id: GlyphId(0),
            code,
            bounds: g.outline.control_box(),
            advance: g.advance,
            subpixel,
            // Some fonts have digits or stops without a width, so the character counts too.
            combining: g.linear_advance == 0 && columns == 0,
            rsb_delta: g.rsb_delta,
            pos: [left, top],
            size: [width, height],
            channels: 1,
            bitmap: pixels,
        })
    }

    /// The glyph for where the pen is between two pixels (`blf_glyph_ensure_subpixel`).
    pub(crate) fn glyph_at(&self, style: &Style, caches: &mut Caches, g: Arc<Glyph>, pen_x: i32) -> Option<Arc<Glyph>> {
        if style.flags & flag::SUBPIXEL_AA == 0 || style.size > 35.0 || g.size[0] == 0 || g.combining {
            return Some(g);
        }
        // Four places up to 16 points, two above.
        let subpixel = pen_x & if style.size > 16.0 { 32 } else { 48 };
        if g.subpixel == subpixel { Some(g) } else { self.glyph(style, caches, g.code, subpixel) }
    }
}
