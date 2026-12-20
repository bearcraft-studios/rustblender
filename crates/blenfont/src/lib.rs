// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Text and icons as pictures.
//!
//! Ported from source/blender/blenfont (v5.3.1). Fonts are set up as Blender sets them up: Inter for
//! the interface, DejaVu Sans Mono where every character has the same width, and the Noto fonts
//! for what those two don't have. Instead of a font with a state that is changed before each call
//! (`BLF_size`, `BLF_enable`), every function takes a [`Style`].
//!
//! Nothing here knows the GPU: [`text::Run`] says which glyph goes where, [`Fonts::glyph_by_id`]
//! has its pixels, and the crate `interface` draws them.
//!
//! Left out so far: rotated text, kerning tables (none of the bundled fonts is asked for one),
//! text to curves, thumbnails of fonts, and drawing without smooth edges as FreeType does it
//! (here a pixel is simply on from half coverage).

mod face;
mod geometry;
mod geometry_table;
mod glyph;
mod icon_table;
mod icons;
mod raster;
mod svg;
mod svg_colors;
mod svg_raster;
pub mod text;
pub mod unicode;

pub use face::FontMetrics;
pub use glyph::{Glyph, GlyphId};
pub use icons::{Icon, Kind as IconKind};
pub use svg::Svg;

use face::Face;
use glyph::Caches;
use std::borrow::Cow;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

/// `FontFlags`.
pub mod flag {
    /// Characters or lines that would be cut off are left out.
    pub const CLIPPING: u32 = 1 << 1;
    /// No smooth edges.
    pub const MONOCHROME: u32 = 1 << 7;
    pub const HINTING_NONE: u32 = 1 << 8;
    pub const HINTING_SLIGHT: u32 = 1 << 9;
    pub const HINTING_FULL: u32 = 1 << 10;
    pub const BOLD: u32 = 1 << 11;
    pub const ITALIC: u32 = 1 << 12;
    /// Every character gets the same width, whatever the font.
    pub const MONOSPACED: u32 = 1 << 13;
    /// A font others may borrow characters from.
    pub const DEFAULT: u32 = 1 << 14;
    /// Small glyphs are drawn at places between pixels.
    pub const SUBPIXEL_AA: u32 = 1 << 18;
    /// No looking in other fonts for what this one doesn't have.
    pub const NO_FALLBACK: u32 = 1 << 19;

    /// What changes how glyphs look.
    pub(crate) const DRAWN: u32 =
        MONOCHROME | HINTING_NONE | HINTING_SLIGHT | HINTING_FULL | BOLD | ITALIC | MONOSPACED;
}

/// A loaded font.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontId(usize);

/// How to draw a piece of text.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    pub font: FontId,
    /// In pixels, from baseline to baseline more or less.
    pub size: f32,
    /// 100 (thin) to 900 (black); 400 is normal.
    pub weight: i32,
    /// See [`flag`].
    pub flags: u32,
}

impl Style {
    #[must_use]
    pub fn with(self, flags: u32) -> Style {
        Style { flags: self.flags | flags, ..self }
    }
}

/// One font of the stack, read when it is first needed.
struct Font {
    file: Cow<'static, [u8]>,
    face: OnceLock<Option<Face>>,
    /// Which blocks of Unicode it covers, where known without reading it.
    coverage: Option<[u32; 4]>,
    flags: u32,
}

/// The fonts and all that was drawn with them.
pub struct Fonts {
    fonts: Vec<Font>,
    caches: Mutex<Caches>,
}

macro_rules! bundled {
    ($name:literal) => {
        Cow::Borrowed(include_bytes!(concat!("../../../assets/fonts/", $name)).as_slice())
    };
}

impl Default for Fonts {
    fn default() -> Self {
        Self::bundled()
    }
}

impl Fonts {
    /// The interface's font.
    pub const UI: FontId = FontId(0);
    /// The font with characters of equal width.
    pub const MONO: FontId = FontId(1);

    /// The bundled fonts in the order Blender loads them (`BLF_load_font_stack`), with what each
    /// covers, so that it is read only when needed (`static_face_details`).
    pub fn bundled() -> Fonts {
        type Entry = (Cow<'static, [u8]>, Option<[u32; 4]>);
        let rest: [Entry; 22] = [
            (bundled!("Noto Sans CJK Regular.woff2"), Some(CJK_COVERAGE)),
            (bundled!("NotoEmoji-VariableFont_wght.woff2"), Some([0x8000_0003, 0x0024_1E4A, 0x1400_0000, 0x0400_0000])),
            (bundled!("NotoSansArabic-VariableFont_wdth,wght.woff2"), Some([1 << 13, 1 << 31, 1 << 3, 0])),
            (bundled!("NotoSansArmenian-VariableFont_wdth,wght.woff2"), Some([1 << 10, 0, 0, 0])),
            (bundled!("NotoSansBengali-VariableFont_wdth,wght.woff2"), Some([1 << 16, 0, 0, 0])),
            (bundled!("NotoSansDevanagari-Regular.woff2"), Some([1 << 15, 0, 0, 0])),
            (bundled!("NotoSansEthiopic-Regular.woff2"), Some([0, 0, 1 << 11, 0])),
            (bundled!("NotoSansGeorgian-VariableFont_wdth,wght.woff2"), Some([1 << 26, 0, 0, 0])),
            (bundled!("NotoSansGujarati-Regular.woff2"), Some([1 << 18, 0, 0, 0])),
            (bundled!("NotoSansGurmukhi-VariableFont_wdth,wght.woff2"), Some([1 << 17, 0, 0, 0])),
            (bundled!("NotoSansHebrew-Regular.woff2"), Some([1 << 11, 0, 0, 0])),
            (bundled!("NotoSansJavanese-Regular.woff2"), Some([0x8000_0003, 0x2000, 0, 0])),
            (bundled!("NotoSansKannada-VariableFont_wdth,wght.woff2"), Some([1 << 22, 0, 0, 0])),
            (bundled!("NotoSansKhmer-VariableFont_wdth,wght.woff2"), Some([0, 0, 1 << 16, 0])),
            (bundled!("NotoSansMalayalam-VariableFont_wdth,wght.woff2"), Some([1 << 23, 0, 0, 0])),
            (bundled!("NotoSansMath-Regular.woff2"), Some([0, 1 << 6, 0, 0])),
            (bundled!("NotoSansMyanmar-Regular.woff2"), Some([0, 0, 1 << 10, 0])),
            (bundled!("NotoSansSymbols-VariableFont_wght.woff2"), Some([0x3, 0x0200_E4B4, 0, 0])),
            (bundled!("NotoSansSymbols2-Regular.woff2"), Some([0x8000_0003, 0x0200_E3E4, 0x0004_0020, 0x0580_A048])),
            (bundled!("NotoSansTamil-VariableFont_wdth,wght.woff2"), Some([1 << 20, 0, 0, 0])),
            (bundled!("NotoSansTelugu-VariableFont_wdth,wght.woff2"), Some([1 << 21, 0, 0, 0])),
            (bundled!("NotoSansThai-VariableFont_wdth,wght.woff2"), Some([1 << 24, 0, 0, 0])),
        ];
        let mut fonts = Fonts { fonts: Vec::new(), caches: Mutex::default() };
        fonts.push(bundled!("Inter.woff2"), None, flag::DEFAULT);
        fonts.push(bundled!("DejaVuSansMono.woff2"), None, flag::DEFAULT | flag::MONOSPACED);
        for (file, coverage) in rest {
            fonts.push(file, coverage, flag::DEFAULT);
        }
        fonts
    }

    fn push(&mut self, file: Cow<'static, [u8]>, coverage: Option<[u32; 4]>, flags: u32) -> FontId {
        self.fonts.push(Font { file, face: OnceLock::new(), coverage, flags });
        FontId(self.fonts.len() - 1)
    }

    /// Adds a font from a file's contents, for text only: no other font borrows from it.
    pub fn load(&mut self, file: Vec<u8>) -> Result<FontId, String> {
        let face = Face::new(&file)?;
        let fixed = if face.fixed_width { flag::MONOSPACED } else { 0 };
        let id = self.push(Cow::Owned(file), None, fixed);
        if let Some(f) = self.font(id) {
            let _ = f.face.set(Some(face));
        }
        Ok(id)
    }

    /// A style of a font as Blender starts with: the font's own weight, the preferences' defaults.
    pub fn style(&self, font: FontId, size: f32) -> Style {
        let weight = self.face(font).map_or(400, |f| f.metrics.weight as i32);
        let flags = self.font(font).map_or(0, |f| f.flags & flag::MONOSPACED) | flag::SUBPIXEL_AA;
        // Sizes are 64ths of a pixel (`blf_font_size`).
        Style { font, size: (size * 64.0).round() / 64.0, weight, flags }
    }

    /// A font's facts, if it can be read.
    pub fn metrics(&self, font: FontId) -> Option<FontMetrics> {
        self.face(font).map(|f| f.metrics)
    }

    /// The pixels of a glyph a run of text names.
    pub fn glyph_by_id(&self, id: GlyphId) -> Option<Arc<Glyph>> {
        self.caches().glyphs.get(id.0 as usize).cloned()
    }

    fn caches(&self) -> MutexGuard<'_, Caches> {
        self.caches.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn font(&self, id: FontId) -> Option<&Font> {
        self.fonts.get(id.0)
    }

    fn ids(&self) -> impl Iterator<Item = FontId> {
        (0..self.fonts.len()).map(FontId)
    }

    fn face(&self, id: FontId) -> Option<&Face> {
        let font = self.font(id)?;
        let read = || Face::new(&font.file).inspect_err(|e| log::error!("a font can't be read: {e}")).ok();
        font.face.get_or_init(read).as_ref()
    }

    fn unicode_ranges(&self, id: FontId) -> [u32; 4] {
        match self.font(id) {
            Some(Font { coverage: Some(c), .. }) => *c,
            _ => self.face(id).map_or([0; 4], |f| f.unicode_ranges),
        }
    }

    /// A font that claims everything, only to show that a character is missing.
    fn is_last_resort(&self, id: FontId) -> bool {
        let [a, b, c, d] = self.unicode_ranges(id);
        a == u32::MAX && b == u32::MAX && c == u32::MAX && d >= 0x7FF_FFFF
    }
}

/// Jamo; CJK symbols, kana, bopomofo, compatibility jamo, "CJK miscellaneous", enclosed letters,
/// compatibility, Hangul; ideographs; compatibility forms, half and full width forms.
const CJK_COVERAGE: [u32; 4] = [
    1 << 28,
    1 << 16 | 1 << 17 | 1 << 18 | 1 << 19 | 1 << 20 | 1 << 21 | 1 << 22 | 1 << 23 | 1 << 24 | 1 << 27 | 1 << 29,
    1 << 1 | 1 << 4,
    0,
];
