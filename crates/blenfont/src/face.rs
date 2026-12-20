// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! A font file: its measures, its variations, and glyphs as outlines.
//!
//! Ported from blenfont/intern/blf_font.cc and blf_glyph.cc (v5.3.1). Where Blender asks FreeType,
//! skrifa (a Rust port of FreeType's scaling and hinting) answers.

use crate::raster::{Outline, Tag, div_fix, mul_div, mul_fix};
use skrifa::instance::{Location, LocationRef, Size};
use skrifa::outline::{
    DrawSettings, Engine, GlyphStyles, HintingInstance, HintingOptions, OutlineGlyphFormat, OutlinePen, SmoothMode,
    Target,
};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};
use std::sync::OnceLock;

/// Facts about a face that don't depend on the size (`FontMetrics`, what is used of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontMetrics {
    /// The font's own weight: 400 is normal.
    pub weight: f32,
    /// Clockwise degrees; 0 is upright.
    pub slant: f32,
    /// 1 is normal, 2 twice as wide.
    pub width: f32,
    pub spacing: f32,
    pub units_per_em: i32,
    pub ascender: i32,
    pub descender: i32,
    pub line_height: i32,
    pub max_advance: i32,
}

/// A face's measures at a size, in 64ths of a pixel (`FT_Size_Metrics`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SizeMetrics {
    /// Font units to 64ths of a pixel, 16.16.
    pub scale: i32,
    pub ppem: i32,
    pub ascender: i32,
    pub descender: i32,
    pub height: i32,
    pub max_advance: i32,
}

#[derive(Clone, Copy, Debug)]
struct Axis {
    tag: [u8; 4],
    min: f32,
    max: f32,
}

/// How a glyph is fitted to the pixels.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum HintMode {
    /// Not at all.
    None,
    /// Up and down only: what Blender does unless told otherwise.
    Slight,
    Full,
}

/// A glyph's outline with how far it takes the pen, all in 64ths of a pixel.
pub(crate) struct LoadedGlyph {
    pub outline: Outline,
    pub advance: i32,
    /// The advance without hinting, 16.16 pixels.
    pub linear_advance: i64,
    /// How much hinting moved the right end.
    pub rsb_delta: i32,
}

pub(crate) struct Face {
    data: Vec<u8>,
    pub metrics: FontMetrics,
    /// All digits and letters are equally wide, says the font.
    pub fixed_width: bool,
    pub unicode_ranges: [u32; 4],
    axes: Vec<Axis>,
    styles: OnceLock<GlyphStyles>,
}

/// A face set to a size and its variations, ready to give glyphs.
pub(crate) struct Scaler {
    size: f32,
    location: Location,
    hinting: Option<HintingInstance>,
    /// Fitted by the automatic hinter, up and down only.
    light: bool,
    /// The face was drawn with its axes at these: weight, slant, width, spacing.
    pub set: [f32; 4],
}

impl Face {
    /// Takes a font file: TrueType, OpenType, WOFF or WOFF2.
    pub fn new(file: &[u8]) -> Result<Face, String> {
        let data = match file.get(..4) {
            Some(b"wOF2") => wuff::decompress_woff2(file).map_err(|e| format!("WOFF2: {e:?}"))?,
            Some(b"wOFF") => wuff::decompress_woff1(file).map_err(|e| format!("WOFF: {e:?}"))?,
            _ => file.to_vec(),
        };
        let font = FontRef::new(&data).map_err(|e| e.to_string())?;
        if font.charmap().mappings().next().is_none() {
            return Err("the font has no table of characters".to_owned());
        }
        let metrics = read_metrics(&font);
        let os2 = font.os2().ok();
        let unicode_ranges = os2.as_ref().map_or([0; 4], |t| {
            [t.ul_unicode_range_1(), t.ul_unicode_range_2(), t.ul_unicode_range_3(), t.ul_unicode_range_4()]
        });
        let fixed_width = font.post().is_ok_and(|t| t.is_fixed_pitch() != 0);
        let axes = font
            .axes()
            .iter()
            .map(|a| Axis { tag: a.tag().into_bytes(), min: a.min_value(), max: a.max_value() })
            .collect();
        Ok(Face { metrics, fixed_width, unicode_ranges, axes, styles: OnceLock::new(), data })
    }

    fn font(&self) -> Option<FontRef<'_>> {
        FontRef::new(&self.data).ok()
    }

    /// The glyph of a character; 0 for none.
    pub fn glyph_index(&self, code: u32) -> u32 {
        self.font().and_then(|f| f.charmap().map(code)).map_or(0, GlyphId::to_u32)
    }

    pub fn size(&self, size: f32) -> SizeMetrics {
        let m = &self.metrics;
        let pixels = ((size * 64.0) as i32).max(64);
        let scale = div_fix(i64::from(pixels), i64::from(m.units_per_em.max(1))) as i32;
        let round = |v: i32| (v + 32) & !63;
        SizeMetrics {
            scale,
            ppem: (pixels + 32) >> 6,
            ascender: (mul_fix(m.ascender, scale) + 63) & !63,
            descender: mul_fix(m.descender, scale) & !63,
            height: round(mul_fix(m.line_height, scale)),
            max_advance: round(mul_fix(m.max_advance, scale)),
        }
    }

    /// The advance of a character without hinting, whole pixels, at the font's own variations.
    pub fn plain_advance(&self, glyph: u32, size: f32) -> i32 {
        let units = self.advance_units(glyph, LocationRef::default());
        (mul_div(i64::from(units), i64::from(self.size(size).scale), 64) >> 16) as i32
    }

    fn advance_units(&self, glyph: u32, location: LocationRef<'_>) -> i32 {
        let Some(font) = self.font() else { return 0 };
        font.glyph_metrics(Size::unscaled(), location).advance_width(GlyphId::new(glyph)).unwrap_or_default().round()
            as i32
    }

    /// Sets size and variations as `blf_glyph_render` does: `target` has the weight, slant, width
    /// and spacing that are wanted; what an axis can give of them is in the scaler's `set`.
    pub fn scaler(&self, size: f32, target: [f32; 4], hint: HintMode) -> Option<Scaler> {
        let font = self.font()?;
        let m = &self.metrics;
        let mut set = [m.weight, m.slant, m.width, m.spacing];
        let mut settings: Vec<(&str, f32)> = Vec::new();
        // The tag, what the axis is given, and what that is in our terms.
        let wishes: [(&str, f32, f32); 4] = [
            ("wght", target[0], 1.0),
            ("slnt", -target[1], -1.0),
            ("wdth", target[2] * 100.0, 0.01),
            ("spac", target[3], 1.0),
        ];
        for ((tag, value, back), set) in wishes.into_iter().zip(&mut set) {
            if let Some(axis) = self.axes.iter().find(|a| a.tag == tag.as_bytes()) {
                let value = ((value * 65536.0).round() / 65536.0).clamp(axis.min, axis.max);
                settings.push((tag, value));
                *set = if tag == "wdth" { value / 100.0 } else { value * back };
            }
        }
        // The size in points, for fonts that are drawn differently when small.
        if let Some(axis) = self.axes.iter().find(|a| &a.tag == b"opsz") {
            settings.push(("opsz", size.clamp(axis.min, axis.max)));
        }
        let location = font.axes().location(settings);
        let outlines = font.outline_glyphs();
        let cubic = matches!(outlines.format(), Some(OutlineGlyphFormat::Cff | OutlineGlyphFormat::Cff2));
        let options = match hint {
            HintMode::None => None,
            // A font with curves of the third order fits itself lightly already.
            HintMode::Slight if cubic => Some((Engine::Interpreter, SmoothMode::Light)),
            HintMode::Slight => Some((
                Engine::Auto(Some(self.styles.get_or_init(|| GlyphStyles::new(&outlines)).clone())),
                SmoothMode::Light,
            )),
            HintMode::Full => Some((Engine::AutoFallback, SmoothMode::Normal)),
        };
        let hinting = match options {
            None => None,
            Some((engine, mode)) => {
                let target = Target::Smooth { mode, symmetric_rendering: true, preserve_linear_metrics: false };
                let options = HintingOptions { engine, target };
                Some(HintingInstance::new(&outlines, Size::new(size), LocationRef::from(&location), options).ok()?)
            }
        };
        let light = hint == HintMode::Slight && !cubic;
        Some(Scaler { size, location, hinting, light, set })
    }

    /// `blf_glyph_load`.
    pub fn load(&self, scaler: &Scaler, glyph: u32) -> Option<LoadedGlyph> {
        let font = self.font()?;
        let outlines = font.outline_glyphs();
        let location = LocationRef::from(&scaler.location);
        let units = self.advance_units(glyph, location);
        let scale = self.size(scaler.size).scale;
        let exact = mul_fix(units, scale);
        let mut pen = Pen::default();
        let mut advance = exact;
        if let Some(drawing) = outlines.get(GlyphId::new(glyph)) {
            let settings = match &scaler.hinting {
                Some(h) => DrawSettings::hinted(h, false),
                None => DrawSettings::unhinted(Size::new(scaler.size), location),
            };
            let got = drawing.draw(settings, &mut pen).ok()?;
            if scaler.hinting.is_some() {
                // Fitted outlines have whole advances, whatever fits them.
                let exact = got.advance_width.map_or(exact, |a| (a * 64.0).round() as i32);
                advance = (exact + 32) & !63;
            }
        }
        let outline = pen.finish();
        // Nothing to fit, nothing to make up for: a space is as wide as its rounded advance.
        let light = !outline.is_empty() && scaler.light;
        Some(LoadedGlyph {
            outline,
            advance,
            linear_advance: mul_div(i64::from(units), i64::from(scale), 64),
            rsb_delta: if light { advance - exact } else { 0 },
        })
    }
}

/// `blf_font_metrics`, and what FreeType makes of the tables (`sfnt_load_face`).
fn read_metrics(font: &FontRef<'_>) -> FontMetrics {
    let units_per_em = font.head().map_or(1000, |t| i32::from(t.units_per_em()));
    let mut m = FontMetrics {
        weight: 400.0,
        slant: 0.0,
        width: 1.0,
        spacing: 0.0,
        units_per_em,
        ascender: 0,
        descender: 0,
        line_height: 0,
        max_advance: 0,
    };
    let os2 = font.os2().ok();
    if let Some(t) = &os2 {
        if (1..=1000).contains(&t.us_weight_class()) {
            m.weight = f32::from(t.us_weight_class());
        }
        let widths = [0.5, 0.625, 0.75, 0.875, 1.0, 1.125, 1.25, 1.5, 2.0];
        let class = usize::from(t.us_width_class());
        m.width = class.checked_sub(1).and_then(|i| widths.get(i)).copied().unwrap_or(1.0);
        if m.weight == 400.0 && t.fs_selection().bits() & 0x20 != 0 {
            m.weight = 700.0;
        }
    }
    if let Ok(t) = font.post() {
        // The table counts counter-clockwise.
        m.slant = -(t.italic_angle().to_f64() as f32);
    }
    let mut gap = 0;
    if let Ok(t) = font.hhea() {
        m.ascender = i32::from(t.ascender().to_i16());
        m.descender = i32::from(t.descender().to_i16());
        gap = i32::from(t.line_gap().to_i16());
        m.max_advance = i32::from(t.advance_width_max().to_u16());
    }
    if let Some(t) = &os2 {
        let typographic =
            (i32::from(t.s_typo_ascender()), i32::from(t.s_typo_descender()), i32::from(t.s_typo_line_gap()));
        // The font asks for these, or has no others.
        if t.fs_selection().bits() & 0x80 != 0 || (m.ascender == 0 && m.descender == 0 && typographic != (0, 0, 0)) {
            (m.ascender, m.descender, gap) = typographic;
        } else if m.ascender == 0 && m.descender == 0 {
            (m.ascender, m.descender) = (i32::from(t.us_win_ascent()), -i32::from(t.us_win_descent()));
        }
    }
    m.line_height = m.ascender - m.descender + gap;
    m
}

/// Collects an outline's points.
#[derive(Default)]
struct Pen {
    outline: Outline,
}

fn fixed(x: f32, y: f32) -> [i32; 2] {
    [(x * 64.0).round() as i32, (y * 64.0).round() as i32]
}

impl Pen {
    fn push(&mut self, p: [i32; 2], tag: Tag) {
        if let Some(c) = self.outline.contours.last_mut() {
            c.push((p, tag));
        }
    }

    /// skrifa writes out the points between two control points. FreeType works them out only when
    /// it draws, after moving the outline, where half a unit rounds the other way: so they are
    /// taken out again.
    fn drop_implied(&mut self, next: [i32; 2]) {
        if let Some(c) = self.outline.contours.last_mut()
            && let [.., (a, Tag::Conic), (p, Tag::On)] = c.as_slice()
            && *p == [(a[0] + next[0]) / 2, (a[1] + next[1]) / 2]
        {
            c.pop();
        }
    }

    fn finish(mut self) -> Outline {
        for c in &mut self.outline.contours {
            // The last point is the first one again.
            if c.len() > 1 && c.first().map(|p| p.0) == c.last().map(|p| p.0) && matches!(c.last(), Some((_, Tag::On)))
            {
                c.pop();
            }
            if let ([(first, Tag::On), (b, Tag::Conic), ..], Some((a, Tag::Conic))) = (c.as_slice(), c.last())
                && *first == [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
            {
                c.remove(0);
            }
        }
        self.outline.contours.retain(|c| c.len() > 1);
        self.outline
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.outline.contours.push(vec![(fixed(x, y), Tag::On)]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push(fixed(x, y), Tag::On);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.drop_implied(fixed(cx, cy));
        self.push(fixed(cx, cy), Tag::Conic);
        self.push(fixed(x, y), Tag::On);
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.push(fixed(ax, ay), Tag::Cubic);
        self.push(fixed(bx, by), Tag::Cubic);
        self.push(fixed(x, y), Tag::On);
    }

    fn close(&mut self) {}
}
