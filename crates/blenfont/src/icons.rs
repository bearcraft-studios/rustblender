// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Icons: their numbers and names, and drawing them from SVG files at any size.
//!
//! Ported from `blf_glyph_cache_add_svg` in blenfont/intern/blf_glyph.cc (v5.3.1).

use crate::Fonts;
use crate::glyph::{Caches, Glyph, GlyphId};
use crate::icon_table::ICONS;
use crate::svg::Svg;
use std::sync::Arc;

/// What an icon stands for, which decides the theme colour it gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Plain,
    Blank,
    Scene,
    Collection,
    Object,
    ObjectData,
    Modifier,
    Shading,
    Folder,
    Fund,
    /// Has colours of its own.
    Color,
    /// Drawn by code.
    Vector,
}

/// An icon's number (`BIFIconID`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Icon(pub u16);

impl Icon {
    pub fn named(name: &str) -> Option<Icon> {
        ICONS.iter().position(|i| i.0 == name).map(|i| Icon(i as u16))
    }

    pub fn name(self) -> &'static str {
        ICONS.get(usize::from(self.0)).map_or("", |i| i.0)
    }

    pub fn kind(self) -> Kind {
        ICONS.get(usize::from(self.0)).map_or(Kind::Plain, |i| i.1)
    }

    /// Every icon there is.
    pub fn all() -> impl Iterator<Item = Icon> {
        (0..ICONS.len() as u16).map(Icon)
    }

    /// The picture; that of `NONE` for an icon without one.
    fn svg(self) -> &'static str {
        let of = |i: usize| ICONS.get(i).map(|i| i.2).filter(|s| !s.is_empty());
        of(usize::from(self.0)).or_else(|| of(0)).unwrap_or_default()
    }
}

/// `srgb_to_grayscale_byte`.
fn gray(rgb: [u8; 3]) -> u8 {
    let [r, g, b] = rgb.map(u32::from);
    ((54 * r + 182 * g + 19 * b) / 255) as u8
}

/// An icon's picture at a size: one byte of coverage for each pixel, or four of colour.
fn draw(icon: Icon, size: f32, color: bool) -> Glyph {
    let code = 0x10_0000 + u32::from(icon.0);
    let mut g = Glyph {
        id: GlyphId(0),
        code,
        bounds: [0; 4],
        advance: 0,
        subpixel: 0,
        combining: false,
        rsb_delta: 0,
        pos: [0; 2],
        size: [0; 2],
        channels: if color { 4 } else { 1 },
        bitmap: Vec::new(),
    };
    let Some(svg) = Svg::parse(icon.svg()).filter(|s| s.width > 0.0 && s.height > 0.0) else { return g };
    let scale = size / 1600.0;
    let (w, h) = ((svg.width * scale).ceil() as i32, (svg.height * scale).ceil() as i32);
    let scale = w as f32 / svg.width;
    let rgba = svg.rasterize(scale, w, h);
    g.pos = [
        (((size - svg.width * scale) / 2.0).round() as i32).max((-100.0 * scale) as i32),
        (((size + h as f32) / 2.0).ceil() as i32).max(h - (100.0 * scale) as i32),
    ];
    g.size = [w, h];
    g.advance = w * 64;
    g.bounds = [0, 0, w * 64, h * 64];
    g.bitmap = if color {
        rgba
    } else {
        let coverage = |[r, g, b, a]: &[u8; 4]| (f32::from(gray([*r, *g, *b])) * (f32::from(*a) / 255.0)) as u8;
        rgba.as_chunks().0.iter().map(coverage).collect()
    };
    g
}

impl Fonts {
    pub(crate) fn icon_in(&self, caches: &mut Caches, icon: u16, size: f32, color: bool) -> Option<Arc<Glyph>> {
        let key = (icon, size.to_bits(), color);
        if let Some(g) = caches.icons.get(&key) {
            return Some(g.clone());
        }
        let g = caches.add(draw(Icon(icon), size, color));
        caches.icons.insert(key, g.clone());
        Some(g)
    }

    /// An icon at a size in pixels; in its own colours, or as coverage to be given one.
    pub fn icon(&self, icon: Icon, size: f32, color: bool) -> Option<Arc<Glyph>> {
        // Sizes are 64ths, as for text.
        let size = (size * 64.0).round() / 64.0;
        self.icon_in(&mut self.caches(), icon.0, size, color)
    }
}

impl Fonts {
    /// A tool's icon in its own colours; `inverted` for light themes.
    pub fn tool_icon(&self, icon: Icon, size: i32, inverted: bool) -> Option<Arc<Glyph>> {
        let caches = &mut self.caches();
        let key = (icon.0, (size as f32).to_bits(), inverted);
        if let Some(g) = caches.icons.get(&key) {
            return Some(g.clone());
        }
        let g = caches.add(Glyph {
            id: GlyphId(0),
            code: 0x10_0000 + u32::from(icon.0),
            bounds: [0, 0, size * 64, size * 64],
            advance: size * 64,
            subpixel: 0,
            combining: false,
            rsb_delta: 0,
            pos: [0, size],
            size: [size; 2],
            channels: 4,
            bitmap: crate::geometry::rasterize(icon, size, inverted),
        });
        caches.icons.insert(key, g.clone());
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_the_originals() {
        assert_eq!(Icon::named("NONE"), Some(Icon::NONE));
        assert_eq!(Icon::named("BLANK1"), Some(Icon::BLANK1));
        assert_eq!(Icon(5).name(), "AUTOMERGE_OFF");
        assert_eq!(Icon::named("OBJECT_DATA").map(Icon::kind), Some(Kind::Object));
    }
}
