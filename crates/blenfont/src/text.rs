// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Laying out text: where each glyph goes, how wide a text is, where lines break, and what is
//! under a place.
//!
//! Ported from blenfont/intern/blf_font.cc (v5.3.1). Like there, text runs from left to right and
//! letters don't join: no shaping. Positions are from the baseline's left end, up is positive.
//! Text is UTF-8 and ends at a NUL.

use crate::glyph::{CacheKey, Caches, Glyph, GlyphId};
use crate::unicode::{is_breaking_space, is_optional_break_after, is_optional_break_before, wcwidth};
use crate::{Fonts, Style, flag};
use std::sync::Arc;

/// How lines may break (`BLFWrapMode`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Wrap {
    /// Only at spaces and line feeds.
    #[default]
    Minimal,
    /// Also after some signs, and between the characters of Chinese and Japanese.
    Typographical,
    /// As for paths: after separators, before dots, dashes and underscores.
    Path,
    /// Anywhere, if nothing else fits.
    HardLimit,
}

/// A glyph and where the pen is for it; its bitmap goes to `x + pos[0]`, its top to `y + pos[1]`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub glyph: GlyphId,
    pub x: i32,
    pub y: i32,
}

/// `ResultBLF`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Info {
    pub lines: i32,
    /// Where the pen ends up.
    pub width: i32,
}

/// Text ready to draw.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub glyphs: Vec<Placed>,
    pub info: Info,
}

/// A box in whole pixels: x from, x to, y from, y to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Bounds {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl Bounds {
    pub fn width(&self) -> i32 {
        self.xmax - self.xmin
    }

    pub fn height(&self) -> i32 {
        self.ymax - self.ymin
    }
}

const fn floor(v: i32) -> i32 {
    v >> 6
}

const fn ceil(v: i32) -> i32 {
    (v + 63) >> 6
}

/// The text up to its first NUL.
fn until_nul(text: &str) -> &str {
    text.split('\0').next().unwrap_or_default()
}

/// Steps through text glyph by glyph (`GlyphStepData`).
struct Stepper<'a> {
    fonts: &'a Fonts,
    caches: &'a mut Caches,
    style: &'a Style,
    text: &'a str,
    /// The last glyph that isn't a combining mark.
    previous: Option<Arc<Glyph>>,
    at: usize,
    /// Where the current glyph goes, and where the pen is after it.
    pen: i32,
    right: i32,
    base: i32,
    offset_y: i32,
    top: i32,
    bottom: i32,
}

impl<'a> Stepper<'a> {
    fn new(fonts: &'a Fonts, caches: &'a mut Caches, style: &'a Style, text: &'a str) -> Self {
        Stepper {
            fonts,
            caches,
            style,
            text,
            previous: None,
            at: 0,
            pen: 0,
            right: 0,
            base: 0,
            offset_y: 0,
            top: 0,
            bottom: 0,
        }
    }

    /// `blf_glyph_step_reset_for_newline`.
    fn start_line(&mut self, at: usize) {
        self.at = at;
        self.previous = None;
        (self.pen, self.right, self.base, self.offset_y, self.top, self.bottom) = (0, 0, 0, 0, 0, 0);
    }

    /// What lies between two glyphs (`blf_kerning`): what hinting cut off the last one's advance.
    fn between(previous: Option<&Glyph>) -> i32 {
        previous.map_or(0, |p| -p.rsb_delta)
    }

    /// The next character, and its glyph if it has one (`blf_glyph_step`).
    fn step(&mut self) -> Option<(char, Option<Arc<Glyph>>)> {
        let c = self.text.get(self.at..)?.chars().next()?;
        self.at += c.len_utf8();
        let before = self.right;
        let mut glyph = self.fonts.glyph(self.style, self.caches, u32::from(c), 0);
        if let Some(g) = glyph.take() {
            if self.style.flags & flag::MONOSPACED == 0 {
                self.right += Self::between(self.previous.as_deref());
                if self.style.flags & flag::SUBPIXEL_AA == 0 {
                    self.right = (self.right + 32) & !63;
                }
                glyph = self.fonts.glyph_at(self.style, self.caches, g, self.right);
            } else {
                glyph = Some(g);
            }
        }
        if let Some(g) = &glyph {
            if g.combining {
                self.place_mark(g, before);
            } else {
                self.base = self.right;
                self.pen = self.right;
                self.right += g.advance;
                self.previous = Some(g.clone());
                self.offset_y = 0;
                (self.bottom, self.top) = (g.bounds[1], g.bounds[3]);
            }
        }
        Some((c, glyph))
    }

    /// Centres a mark over or under the character it belongs to, several on top of each other.
    fn place_mark(&mut self, g: &Glyph, before: i32) {
        self.right = before;
        let base_center = (floor(self.base) + floor(before)) / 2;
        self.pen = (base_center - (g.pos[0] + g.size[0] / 2)) * 64;
        self.offset_y = 0;
        let Some(base) = &self.previous else { return };
        let (low, high) = (g.bounds[1], g.bounds[3]);
        let gap = (self.style.size * 64.0).round() as i32 / 16;
        if (low + high) / 2 > (base.bounds[1] + base.bounds[3]) / 2 {
            self.top += gap;
            self.offset_y = self.top - low;
            // Not down, or only half as far.
            if (gap > 0) != (self.offset_y > 0) {
                let back = -self.offset_y / 2;
                self.top += back;
                self.offset_y += back;
            }
            self.top += high - low;
        } else {
            self.bottom -= gap;
            self.offset_y = self.bottom - high;
            if (gap > 0) == (self.offset_y > 0) {
                self.bottom -= self.offset_y;
                self.offset_y = 0;
            }
            self.bottom -= high - low;
        }
    }
}

impl Fonts {
    fn add_run(&self, caches: &mut Caches, style: &Style, text: &str, y: i32, run: &mut Run) {
        let mut step = Stepper::new(self, caches, style, text);
        while let Some((_, g)) = step.step() {
            if let Some(g) = g.filter(|g| g.size[0] > 0 && g.size[1] > 0) {
                run.glyphs.push(Placed { glyph: g.id, x: floor(step.pen), y: floor(y + step.offset_y) });
            }
        }
        run.info = Info { lines: 1, width: floor(step.right) };
    }

    /// The glyphs of a text in one line (`blf_font_draw`).
    pub fn run(&self, style: &Style, text: &str) -> Run {
        let mut run = Run::default();
        self.add_run(&mut self.caches(), style, until_nul(text), 0, &mut run);
        run
    }

    /// The same in lines of at most `width` pixels (-1: any width), the first on the baseline.
    pub fn run_wrapped(&self, style: &Style, text: &str, width: i32, mode: Wrap) -> Run {
        let mut run = Run::default();
        let info =
            self.wrap_apply(style, text, width, mode, |caches, line, y| self.add_run(caches, style, line, y, &mut run));
        run.info = info;
        run
    }

    fn bounds_at(&self, caches: &mut Caches, style: &Style, text: &str, y: i32) -> (Bounds, Info) {
        let mut step = Stepper::new(self, caches, style, text);
        let mut b: Option<[i32; 4]> = None;
        while let Some((_, g)) = step.step() {
            let Some(g) = g else { continue };
            let xmin = step.pen.min(step.pen + g.bounds[0]);
            // With equal widths only those count.
            let xmax =
                if style.flags & flag::MONOSPACED != 0 { step.right } else { step.right.max(step.pen + g.bounds[2]) };
            let (ymin, ymax) = (g.bounds[1] + y + step.offset_y, g.bounds[3] + y + step.offset_y);
            b = Some(b.map_or([xmin, xmax, ymin, ymax], |b| {
                [b[0].min(xmin), b[1].max(xmax), b[2].min(ymin), b[3].max(ymax)]
            }));
        }
        let [xmin, xmax, ymin, ymax] = b.unwrap_or_default();
        let bounds = Bounds { xmin: floor(xmin), xmax: ceil(xmax), ymin: floor(ymin), ymax: ceil(ymax) };
        (bounds, Info { lines: 1, width: floor(step.right) })
    }

    /// The box around a text (`BLF_boundbox`).
    pub fn bounds(&self, style: &Style, text: &str) -> (Bounds, Info) {
        self.bounds_at(&mut self.caches(), style, until_nul(text), 0)
    }

    /// The box around a text in lines.
    pub fn bounds_wrapped(&self, style: &Style, text: &str, width: i32, mode: Wrap) -> (Bounds, Info) {
        let mut all: Option<Bounds> = None;
        let info = self.wrap_apply(style, text, width, mode, |caches, line, y| {
            let b = self.bounds_at(caches, style, line, y).0;
            all = Some(all.map_or(b, |a| Bounds {
                xmin: a.xmin.min(b.xmin),
                xmax: a.xmax.max(b.xmax),
                ymin: a.ymin.min(b.ymin),
                ymax: a.ymax.max(b.ymax),
            }));
        });
        (all.unwrap_or_default(), info)
    }

    /// How wide a text is (`BLF_width`).
    pub fn width(&self, style: &Style, text: &str) -> i32 {
        self.bounds(style, text).0.width()
    }

    /// How high a text is (`BLF_height`).
    pub fn height(&self, style: &Style, text: &str) -> i32 {
        self.bounds(style, text).0.height()
    }

    /// Cuts a text into lines (`BLF_string_wrap`).
    pub fn wrap<'t>(&self, style: &Style, text: &'t str, width: i32, mode: Wrap) -> Vec<&'t str> {
        let mut lines = Vec::new();
        self.wrap_apply(style, text, width, mode, |_, line, _| lines.push(line));
        lines
    }

    /// `blf_font_wrap_apply`: gives each line and its baseline to `line`.
    fn wrap_apply<'t>(
        &self,
        style: &Style,
        text: &'t str,
        width: i32,
        mode: Wrap,
        mut line: impl FnMut(&mut Caches, &'t str, i32),
    ) -> Info {
        let text = until_nul(text);
        let mut caches = self.caches();
        let width = if width == -1 { i32::MAX } else { width.saturating_mul(64) };
        let height = self.height_max(style) * 64;
        let (mut y, mut lines, mut line_width) = (0, 0, 0);
        // The line's start, and the last place to break: where the line ends, and the next starts.
        let (mut start, mut end, mut next) = (0usize, 0usize, 0usize);
        // Characters at the end of a line that aren't shown.
        let mut clip = 0usize;
        let mut previous: Option<u32> = None;
        let mut step = Stepper::new(self, &mut caches, style, text);
        loop {
            let at = step.at;
            let Some((c, glyph)) = step.step() else { break };
            let c = u32::from(c);
            let before = previous.unwrap_or(0);
            let overflows = glyph.is_some() && step.right >= width && step.pen != 0;
            let mut draw = false;
            if overflows && start != end {
                draw = true;
            } else if mode == Wrap::HardLimit && overflows && !glyph.as_ref().is_some_and(|g| g.combining) {
                (end, next, clip, draw) = (at, at, 0, true);
            } else if step.at >= text.len() {
                // A line feed at the very end isn't drawn.
                (end, next, clip, draw) = (step.at + usize::from(c != 10), step.at, 0, true);
            } else if c == 10 {
                (end, next, clip, draw) = (at + 1, step.at, 1, true);
            } else if c != 32 && before == 32 {
                (end, next, clip) = (at, at, 1);
            } else if mode == Wrap::Path {
                match char::from_u32(c) {
                    Some(std::path::MAIN_SEPARATOR | ' ' | '?' | '&' | '=') => {
                        (end, next, clip) = (step.at, step.at, 0)
                    }
                    Some('-' | '_' | '.' | '%') => (end, next, clip) = (at, at, 0),
                    _ => {}
                }
            } else if mode == Wrap::Typographical {
                if !is_breaking_space(c) && is_breaking_space(before) {
                    (end, next, clip) = (at, at, char::from_u32(before).map_or(0, char::len_utf8));
                } else if is_optional_break_after(c, before) {
                    (end, next, clip) = (step.at, step.at, 0);
                } else if is_optional_break_before(c, before) {
                    (end, next, clip) = (at, at, 0);
                }
            }
            if !draw {
                previous = glyph.map(|g| g.code);
                continue;
            }
            let shown = end.saturating_sub(clip).min(text.len()).max(start);
            line(step.caches, text.get(start..shown).unwrap_or_default(), y);
            line_width = step.right;
            start = end;
            step.start_line(next);
            y -= height;
            previous = None;
            lines += 1;
        }
        Info { lines, width: floor(line_width) }
    }

    /// How much of a text fits into a width: bytes, and how wide that is (`BLF_width_to_strlen`).
    pub fn fit(&self, style: &Style, text: &str, width: i32) -> (usize, i32) {
        let mut caches = self.caches();
        let mut step = Stepper::new(self, &mut caches, style, until_nul(text));
        let mut fits = (0, 0);
        while let Some((_, glyph)) = step.step() {
            if glyph.is_none() {
                continue;
            }
            if floor(step.right) >= width {
                break;
            }
            fits = (step.at, step.right);
        }
        (fits.0, floor(fits.1))
    }

    /// The same from the end: where the part that fits starts (`BLF_width_to_rstrlen`).
    pub fn fit_end(&self, style: &Style, text: &str, width: i32) -> (usize, i32) {
        let text = until_nul(text);
        let mut caches = self.caches();
        let mut glyph = |c: Option<char>| c.and_then(|c| self.glyph(style, &mut caches, u32::from(c), 0));
        let mut chars = text.char_indices().rev();
        let Some((mut i, last)) = chars.next() else { return (0, 0) };
        let mut g = glyph(Some(last));
        let (mut next, mut pen, mut fits) = (None, 0, 0);
        while i > 0 {
            let before = chars.next();
            let previous = glyph(before.map(|b| b.1));
            if let Some(g) = &g {
                if style.flags & flag::MONOSPACED == 0 {
                    pen += Stepper::between(previous.as_deref().filter(|p| !p.combining));
                    if style.flags & flag::SUBPIXEL_AA == 0 {
                        pen = (pen + 32) & !63;
                    }
                }
                pen += g.advance;
                if floor(pen) >= width {
                    break;
                }
            }
            next = Some(i);
            i = before.map_or(0, |b| b.0);
            g = previous;
            fits = pen;
        }
        (next.unwrap_or(i), floor(fits))
    }

    /// Each visible character's start in the text and its box, until `each` says false
    /// (`BLF_boundbox_foreach_glyph`).
    pub fn for_each_glyph(&self, style: &Style, text: &str, mut each: impl FnMut(usize, Bounds) -> bool) {
        let mut caches = self.caches();
        let mut step = Stepper::new(self, &mut caches, style, until_nul(text));
        loop {
            let at = step.at;
            let Some((_, glyph)) = step.step() else { return };
            let Some(g) = glyph.filter(|g| !g.combining) else { continue };
            let x = floor(step.pen);
            let [x0, y0, x1, y1] = g.bounds;
            if !each(at, Bounds { xmin: x + floor(x0), xmax: x + ceil(x1), ymin: floor(y0), ymax: ceil(y1) }) {
                return;
            }
        }
    }

    /// The character a place belongs to, for setting the text cursor
    /// (`BLF_str_offset_from_cursor_position`).
    pub fn offset_at(&self, style: &Style, text: &str, x: i32) -> usize {
        let text = until_nul(text);
        let mut found = None;
        self.for_each_glyph(style, text, |at, b| {
            let here = x < (b.xmin + b.xmax) / 2;
            if here {
                found = Some(at);
            }
            !here
        });
        let Some(mut at) = found else { return text.len() };
        // Not between a character and its marks.
        while at > 0 && text.get(at..).and_then(|t| t.chars().next()).is_some_and(|c| wcwidth(u32::from(c)) == 0) {
            at = text.get(..at).and_then(|t| t.char_indices().next_back()).map_or(0, |c| c.0);
        }
        at
    }

    fn bounds_of(&self, style: &Style, text: &str, offset: usize) -> Bounds {
        let mut found = Bounds::default();
        self.for_each_glyph(style, text, |at, b| {
            if at == offset {
                found = b;
            }
            at < offset
        });
        found
    }

    /// Where the text cursor stands in front of a character (`BLF_str_offset_to_cursor`).
    pub fn cursor_at(&self, style: &Style, text: &str, offset: usize, cursor_width: i32) -> i32 {
        let text = until_nul(text);
        if text.is_empty() {
            return 0;
        }
        // The edges of the characters on both sides; the one before by its last byte, as there.
        let previous = if offset > 0 { self.bounds_of(style, text, offset - 1) } else { Bounds::default() };
        let next = if offset < text.len() { self.bounds_of(style, text, offset) } else { Bounds::default() };
        if previous.width() == 0 && next.xmax != 0 {
            return next.xmin - cursor_width / 2;
        }
        if previous.width() != 0 && next.xmax == 0 {
            return previous.xmax - cursor_width / 2;
        }
        if previous.xmax != 0 && next.xmax != 0 {
            if next.xmin >= previous.xmax || next.xmin == next.xmax {
                return (previous.xmax + next.xmin - cursor_width) / 2;
            }
            return (next.xmax + previous.xmin - cursor_width) / 2;
        }
        if offset == 0 { -cursor_width } else { self.width(style, text) }
    }

    /// How far a text's first character takes the pen (`BLF_glyph_advance`).
    pub fn advance(&self, style: &Style, text: &str) -> i32 {
        let c = text.chars().next().unwrap_or('\0');
        self.glyph(style, &mut self.caches(), u32::from(c), 0).map_or(0, |g| floor(g.advance))
    }

    /// From baseline to baseline (`BLF_height_max`).
    pub fn height_max(&self, style: &Style) -> i32 {
        self.face(style.font).map_or(0, |f| floor(f.size(style.size).height)).max(1)
    }

    /// The widest character's width (`BLF_width_max`).
    pub fn width_max(&self, style: &Style) -> i32 {
        self.face(style.font).map_or(0, |f| floor(f.size(style.size).max_advance)).max(1)
    }

    /// How far characters go above the baseline (`BLF_ascender`).
    pub fn ascender(&self, style: &Style) -> i32 {
        self.face(style.font).map_or(0, |f| floor(f.size(style.size).ascender))
    }

    /// How far they go below, negative (`BLF_descender`).
    pub fn descender(&self, style: &Style) -> i32 {
        self.face(style.font).map_or(0, |f| floor(f.size(style.size).descender))
    }

    /// A column's width where all characters have the same (`BLF_fixed_width`).
    pub fn fixed_width(&self, style: &Style) -> i32 {
        let mut caches = self.caches();
        caches.by_style.entry(CacheKey::new(style)).or_insert_with(|| self.new_cache(style)).fixed_width
    }
}
