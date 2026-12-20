// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/vfont_curve.cc (v5.3.1). The cursor and the selection come with
// the editing of text.

//! Text objects made into splines: each letter in its place, in lines, boxes and along a curve.

use crate::anim_enums::HD_VECT;
use crate::curve_bevlist::Nurb;
use crate::id_read::IdReader;
use crate::rig_enums::{CU_BEZIER, CU_NURB_CYCLIC, CU_POLY};
use crate::vfont::{Font, Metrics, VChar, bezt, char_from_outline};
use dna::{BPoint, BezTriple, CharInfo, TextBox};
use rustc_hash::FxHashMap;
use std::rc::Rc;

type Float2 = [f32; 2];

// `eCharInfoFlag`.
pub const CHINFO_BOLD: u8 = 1 << 0;
pub const CHINFO_ITALIC: u8 = 1 << 1;
pub const CHINFO_UNDERLINE: u8 = 1 << 2;
pub const CHINFO_SMALLCAPS: u8 = 1 << 4;

// `eCurveSpaceMode`.
const ALIGN_X_MIDDLE: u8 = 1;
const ALIGN_X_RIGHT: u8 = 2;
const ALIGN_X_JUSTIFY: u8 = 3;
const ALIGN_X_FLUSH: u8 = 4;
// `eCurveAlignY`.
const ALIGN_Y_TOP_BASELINE: u8 = 0;
const ALIGN_Y_TOP: u8 = 1;
const ALIGN_Y_CENTER: u8 = 2;
const ALIGN_Y_BOTTOM_BASELINE: u8 = 3;
const ALIGN_Y_BOTTOM: u8 = 4;
// `eCurveOverflow`.
const OVERFLOW_SCALE: u8 = 1;
const OVERFLOW_TRUNCATE: u8 = 2;

const NEWLINE: u32 = '\n' as u32;
const TAB: u32 = '\t' as u32;
const SPACE: u32 = ' ' as u32;
const HYPHEN: u32 = '-' as u32;

/// The curve a text runs along.
pub struct TextPath<'a> {
    /// How long its X axis is in the text's space.
    pub scale: f32,
    /// `BKE_anim_path_get_length`.
    pub length: f32,
    /// `BKE_where_on_path`: the place and the direction at a part of it (0 to 1).
    pub at: &'a dyn Fn(f32) -> ([f32; 3], [f32; 3]),
}

/// What a text object says.
pub struct Text<'a> {
    pub curve: &'a dna::Curve,
    /// The characters, with a zero at the end.
    pub text: Vec<u32>,
    /// For each of those its style.
    pub info: Vec<CharInfo>,
    pub boxes: Vec<TextBox>,
    /// Regular, bold, italic and both; those that are missing are the regular one.
    pub fonts: [Option<&'a dyn Font>; 4],
    pub path: Option<TextPath<'a>>,
    /// Text that is being edited shows what doesn't fit, too.
    pub is_edited: bool,
    /// Whether a character without a width goes onto the one before it (`BLI_wcwidth` is zero).
    pub is_mark: &'a dyn Fn(u32) -> bool,
}

impl<'a> Text<'a> {
    /// The text of a curve in a file, without fonts and path. `None` when it isn't text.
    #[must_use]
    pub fn read(r: &IdReader<'_>, curve: &'a dna::Curve, is_mark: &'a dyn Fn(u32) -> bool) -> Option<Self> {
        let mut text: Vec<u32> = r.string(curve.str).chars().map(u32::from).collect();
        text.truncate(usize::try_from(curve.len_char32).unwrap_or(0));
        text.push(0);
        let info: Vec<CharInfo> = r.structs(curve.strinfo, curve.len_char32 + 1);
        let boxes: Vec<TextBox> = r.structs(curve.tb, curve.totbox);
        let is_text = !boxes.is_empty() && !info.is_empty();
        is_text.then_some(Text { curve, text, info, boxes, fonts: [None; 4], path: None, is_edited: false, is_mark })
    }

    fn code(&self, i: usize) -> u32 {
        self.text.get(i).copied().unwrap_or(0)
    }

    fn info(&self, i: usize) -> CharInfo {
        self.info.get(i).copied().unwrap_or(CharInfo { kern: 0.0, mat_nr: 0, flag: 0, _pad: [0] })
    }

    /// The number of characters.
    fn len(&self) -> usize {
        self.text.len().saturating_sub(1)
    }
}

/// One spline of a text.
#[derive(Clone)]
pub struct TextSpline {
    /// The number of the letter; underlines have a thousand more.
    pub charidx: i32,
    pub material: i16,
    pub shape: TextShape,
}

#[derive(Clone)]
pub enum TextShape {
    /// A closed Bezier spline, shaded smoothly.
    Letter(Vec<BezTriple>),
    /// A closed line, shaded flat.
    Underline([BPoint; 4]),
}

impl TextSpline {
    /// As a spline of a curve, for its display lists. `resolu` is the curve's resolution.
    #[must_use]
    pub fn to_nurb(&self, resolu: usize) -> Nurb {
        let nurb = Nurb {
            flagu: CU_NURB_CYCLIC,
            pntsv: 1,
            resolu,
            charidx: self.charidx,
            mat_nr: self.material,
            ..Nurb::default()
        };
        match &self.shape {
            TextShape::Letter(points) => {
                Nurb { kind: CU_BEZIER, is_smooth: true, pntsu: points.len(), bezt: points.clone(), ..nurb }
            }
            TextShape::Underline(points) => Nurb { kind: CU_POLY, pntsu: points.len(), bp: points.to_vec(), ..nurb },
        }
    }
}

/// `CharTrans`: where a letter goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharPlace {
    pub offset: Float2,
    pub rotate: f32,
    pub line: i32,
    /// Its number in the line.
    pub in_line: i32,
    word: i32,
    /// A line ends here although the text has no new one.
    breaks: bool,
    /// The first that doesn't fit.
    pub is_overflow: bool,
    is_wrap: bool,
    pub is_smallcaps: bool,
}

/// `TempLineInfo`.
#[derive(Clone, Copy, Default)]
struct Line {
    x_min: f32,
    x_max: f32,
    chars: i32,
    spaces: i32,
}

/// `VFontToCurveIter`: text that has to fit is laid out several times.
struct Fitting {
    iteration: i32,
    scale: f32,
    /// The largest scale that is known to fit, and the smallest that doesn't.
    min: f32,
    max: f32,
    word_wrap: bool,
    status: Status,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Init,
    Bisect,
    ScaleOnce,
    Done,
}

const SCALE_ITERATIONS: i32 = 20;
const SCALE_THRESHOLD: f32 = 0.0001;

/// What a round of the layout found out.
struct Layout {
    chars: Vec<CharPlace>,
    font_size: f32,
    /// The size of the last box that was looked at.
    box_size: Float2,
    current_box: usize,
    lines: i32,
    /// The number of lines that fit, when not all do.
    last_line: Option<i32>,
    longest_line: f32,
}

fn safe_divide(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}

/// The letters of the fonts, as they are needed.
struct Chars<'t, 'a> {
    text: &'t Text<'a>,
    metrics: Metrics,
    known: FxHashMap<(usize, u32), Option<Rc<VChar>>>,
    /// For characters that no font has: a blank, and a box.
    placeholders: [Rc<VChar>; 2],
}

impl<'t, 'a> Chars<'t, 'a> {
    fn new(text: &'t Text<'a>) -> Self {
        let metrics = text.fonts.first().copied().flatten().map(Font::metrics).unwrap_or_default();
        Chars { text, metrics, known: FxHashMap::default(), placeholders: placeholders(&metrics).map(Rc::new) }
    }

    /// `vfont_from_charinfo`.
    fn font_of(&self, info: &CharInfo) -> usize {
        let at = usize::from(info.flag & CHINFO_BOLD != 0) + 2 * usize::from(info.flag & CHINFO_ITALIC != 0);
        if self.text.fonts.get(at).is_some_and(Option::is_some) { at } else { 0 }
    }

    fn placeholder(&self, charcode: u32) -> Rc<VChar> {
        let [blank, boxed] = &self.placeholders;
        Rc::clone(if charcode == SPACE { blank } else { boxed })
    }

    /// `vfont_char_ensure`, `vfont_char_find_or_placeholder`.
    fn ensure(&mut self, info: &CharInfo, charcode: u32) -> Rc<VChar> {
        let font = self.font_of(info);
        let source = self.text.fonts.get(font).copied().flatten();
        // Control characters are blanks, but for two that Blender's font code has no letter for.
        let letter = match charcode {
            0x10 | 0x13 => None,
            0..32 => Some(SPACE),
            _ => Some(charcode),
        };
        let char = self.known.entry((font, charcode)).or_insert_with(|| {
            let source = source?;
            Some(Rc::new(char_from_outline(&source.outline(letter?)?, source.metrics().scale)))
        });
        char.clone().unwrap_or_else(|| self.placeholder(charcode))
    }

    /// `vfont_char_width`.
    fn width(&self, char: &VChar, is_smallcaps: bool) -> f32 {
        if is_smallcaps { char.width * self.text.curve.smallcaps_scale } else { char.width }
    }
}

/// `vfont_placeholder_ensure`.
fn placeholders(metrics: &Metrics) -> [VChar; 2] {
    let em = metrics.em_ratio;
    let line_width = (0.05 * f64::from(em)) as f32;
    let (size_x, size_y) = (0.9_f32, 0.9 - (line_width * 2.0));
    let margin = ((1.0 - f64::from(size_x)) / 2.0) as f32;
    let width = 0.5 * em;
    let (x_min, x_max) = (width * margin, (f64::from(width) - f64::from(margin)) as f32);
    let (y_min, y_max) = (0.0_f32, metrics.ascent() * size_y);
    let ring = |[x0, x1]: Float2, [y0, y1]: Float2| {
        [[x0, y0], [x0, y1], [x1, y1], [x1, y0]].map(|at| bezt([0.0; 2], at, [0.0; 2], [HD_VECT; 2]))
    };
    let outer = ring([x_min, x_max], [y_min, y_max]).to_vec();
    let mut inner = ring([x_min + line_width, x_max - line_width], [y_min + line_width, y_max - line_width]).to_vec();
    inner.reverse();
    [VChar { width, ..VChar::default() }, VChar { splines: vec![outer, inner], width, ..VChar::default() }]
}

/// `vfont_char_apply_smallcaps`, and `towupper` in the layout: no locale is set, so both only know the letters of
/// ASCII, and others keep their full size.
fn smallcaps(charcode: u32, is_smallcaps: bool) -> u32 {
    match u8::try_from(charcode) {
        Ok(c) if is_smallcaps => c.to_ascii_uppercase().into(),
        _ => charcode,
    }
}

/// The space between letters.
#[derive(Clone, Copy)]
struct Spacing {
    extra: f32,
    /// Closer together than usual: by a part of each letter's width.
    contract: bool,
}

impl Spacing {
    fn of(cu: &dna::Curve) -> Self {
        let contract = cu.spacing < 1.0;
        Spacing { extra: if contract { cu.spacing - 1.0 } else { 0.5 * cu.spacing - 0.5 }, contract }
    }

    fn with(self, width: f32) -> f32 {
        if self.contract { self.extra * width } else { self.extra }
    }
}

/// The letter that marks go onto, and how far up and down there are some already.
struct Base {
    x: f32,
    char: Option<Rc<VChar>>,
    max: f32,
    min: f32,
}

impl Base {
    fn new(x: f32) -> Self {
        Base { x, char: None, max: 0.0, min: 0.0 }
    }

    /// How far a mark is moved up.
    fn add(&mut self, mark: &VChar, em_ratio: f32) -> f32 {
        let Some(base) = &self.char else { return 0.0 };
        let ([_, mark_min, _, mark_max], [_, y_min, _, y_max]) = (mark.bounds, base.bounds);
        let height = mark_max - mark_min;
        let gap = em_ratio / 16.0;
        if (mark_min + mark_max) * 0.5 > (y_min + y_max) / 2.0 {
            self.max += gap;
            let mut up = self.max - mark_min;
            if (gap > 0.0) != (up > 0.0) {
                let correction = -up * 0.5;
                self.max += correction;
                up += correction;
            }
            self.max += height;
            up
        } else {
            self.min -= gap;
            let mut up = self.min - mark_max;
            if (gap > 0.0) == (up > 0.0) {
                self.min -= up;
                up = 0.0;
            }
            self.min -= height;
            up
        }
    }
}

/// The first part of `vfont_to_curve`: where each letter goes.
fn layout(chars: &mut Chars<'_, '_>, fitting: &Fitting) -> Layout {
    let text = chars.text;
    let cu = text.curve;
    let font_size = cu.fsize * fitting.scale;
    let margin = [safe_divide(cu.xof, font_size), safe_divide(cu.yof, font_size)];
    // `textbox_scale`: a box in letter sizes.
    let scaled_box = |i: usize, scale: f32| {
        let b = text.boxes.get(i).copied().unwrap_or(TextBox { x: 0.0, y: 0.0, w: 0.0, h: 0.0 });
        TextBox { x: b.x * scale, y: b.y * scale, w: b.w * scale, h: b.h * scale }
    };
    let margin_x = |tb: &TextBox| margin[0] + tb.x;
    let margin_y = |tb: &TextBox| margin[1] + tb.y;
    let len = text.len();
    let linedist = cu.linedist;
    let spacing = Spacing::of(cu);

    let mut places = vec![CharPlace::default(); len + 1];
    let mut lines: Vec<Line> = Vec::new();
    // The first letter of each box.
    let mut box_starts = vec![0_usize; text.boxes.len() + 1];
    let mut current_box = 0;
    let mut tb = scaled_box(0, safe_divide(1.0, font_size));
    let use_textbox = tb.w != 0.0;
    let mut offset = [margin_x(&tb), margin_y(&tb)];
    let (mut line, mut in_line, mut spaces, mut word) = (0, 0, 0, 0);
    let mut last_line = None;
    let (mut current_length, mut longest_line) = (0.0_f32, 0.0_f32);
    let mut width = 0.0;
    let mut in_space = true;
    let mut base = Base::new(offset[0]);

    let mut i = 0;
    while i <= len {
        let info = text.info(i);
        let mut charcode = text.code(i);
        let Some(place) = places.get_mut(i) else { break };
        if info.flag & CHINFO_SMALLCAPS != 0 {
            charcode = smallcaps(charcode, true);
            place.is_smallcaps |= charcode != text.code(i);
        }
        let char = (charcode != NEWLINE && charcode != 0).then(|| chars.ensure(&info, charcode));
        let is_space = [SPACE, NEWLINE, TAB, '\r' as u32].contains(&charcode);
        word += i32::from(is_space && !in_space);
        in_space = is_space;
        place.word = word;
        width = char.as_ref().map_or(0.0, |c| chars.width(c, place.is_smallcaps));

        // Is the end of the box reached?
        let used = (offset[0] - tb.x) + width;
        if tb.w != 0.0 && !place.breaks && fitting.word_wrap && used > margin[0] + tb.w {
            let mut j = i;
            let mut broke = false;
            while text.code(j) != NEWLINE && !places.get(j).is_some_and(|p| p.breaks) {
                if j == 0 {
                    if i == len {
                        // Not even one letter fits.
                        tb.h = 0.0;
                    }
                    break;
                }
                let c = text.code(j);
                if c == SPACE || c == HYPHEN {
                    // Go back, and end the line there.
                    in_line -= (i - (j - 1)) as i32;
                    spaces += if c == SPACE { -1 } else { 1 };
                    i = j - 1;
                    if let Some(p) = places.get(i) {
                        (offset[0], word) = (p.offset[0], p.word);
                    }
                    if let Some(p) = places.get_mut(j) {
                        (p.breaks, p.is_wrap) = (true, true);
                        p.is_overflow |= tb.h == 0.0;
                    }
                    broke = true;
                    break;
                }
                j -= 1;
            }
            if broke {
                continue;
            }
        }
        let Some(place) = places.get_mut(i) else { break };
        let spacing_here = spacing.with(width);

        if charcode == NEWLINE || charcode == 0 || place.breaks {
            (place.offset, place.line, place.in_line) = (offset, line, in_line);
            offset[1] -= linedist;
            lines.push(Line { x_min: (offset[0] - spacing_here) - tb.x, x_max: tb.w, chars: in_line, spaces });
            if tb.h != 0.0 && -(offset[1] - tb.y) > (tb.h - linedist) - margin[1] {
                if text.boxes.len() > current_box + 1 {
                    current_box += 1;
                    if let Some(start) = box_starts.get_mut(current_box) {
                        *start = i + 1;
                    }
                    tb = scaled_box(current_box, 1.0 / font_size);
                    offset[1] = margin_y(&tb);
                } else if last_line.is_none() {
                    last_line = Some(line + 1);
                    place.is_overflow = true;
                }
            }
            current_length += offset[0] - margin_x(&tb);
            if place.breaks {
                current_length += width;
            } else {
                longest_line = current_length.max(longest_line);
                current_length = 0.0;
            }
            offset[0] = margin_x(&tb);
            base = Base::new(offset[0]);
            line += 1;
            (in_line, spaces) = (0, 0);
        } else if charcode == TAB {
            (place.offset, place.line, place.in_line) = (offset, line, in_line);
            in_line += 1;
            let tab = 2.0 * ((offset[0] - margin_x(&tb) + 0.01) / 2.0).ceil();
            offset[0] = margin_x(&tb) + tab;
            base = Base::new(offset[0]);
        } else {
            (place.line, place.in_line) = (line, in_line);
            in_line += 1;
            // `vfont_char_is_combining`.
            if let Some(mark) = char.as_ref().filter(|_| width == 0.0 && (text.is_mark)(charcode)) {
                let [x_min, _, x_max, _] = mark.bounds;
                let center = (base.x + offset[0]) * 0.5;
                place.offset = [center - (x_min + x_max) / 2.0, offset[1]];
                place.offset[1] += base.add(mark, chars.metrics.em_ratio);
            } else {
                place.offset = offset;
                let space = if charcode == SPACE { cu.wordspace } else { 1.0 };
                spaces += i32::from(charcode == SPACE);
                let [_, min, _, max] = char.as_ref().map_or([0.0; 4], |c| c.bounds);
                base = Base { x: offset[0], char, max, min };
                offset[0] += (width * space * (1.0 + (info.kern / 40.0))) + spacing_here;
            }
        }
        i += 1;
    }
    current_length += offset[0] + width - margin_x(&tb);
    longest_line = current_length.max(longest_line);

    align_x(text, &mut places, &mut lines, margin[0], use_textbox);
    if cu.align_y != ALIGN_Y_TOP_BASELINE {
        if tb.h == 0.0 {
            let up = rise(cu.align_y, &chars.metrics, line, linedist, None);
            places.iter_mut().for_each(|p| p.offset[1] += up);
        } else {
            for (b, starts) in box_starts.windows(2).enumerate() {
                let &[start, next] = starts else { break };
                let is_last = next == 0 || next == len + 1;
                let end = if is_last { len } else { next - 1 };
                let line_of = |i: usize| places.get(i).map_or(0, |p| p.line);
                let mut lines = line_of(end) - line_of(start) + 1;
                let truncated = cu.overflow == OVERFLOW_TRUNCATE && b + 1 == text.boxes.len();
                if let Some(last) = last_line.filter(|_| truncated) {
                    lines = last - line_of(start);
                }
                tb = scaled_box(b, 1.0 / font_size);
                let up = rise(cu.align_y, &chars.metrics, lines, linedist, Some(tb.h));
                if let Some(own) = places.get_mut(start..=end) {
                    own.iter_mut().for_each(|p| p.offset[1] += up);
                }
                if is_last {
                    break;
                }
            }
        }
    }
    Layout { chars: places, font_size, box_size: [tb.w, tb.h], current_box, lines: line, last_line, longest_line }
}

/// The horizontal alignment.
fn align_x(text: &Text<'_>, places: &mut [CharPlace], lines: &mut [Line], margin: f32, use_textbox: bool) {
    let mode = text.curve.spacemode;
    let left = |l: &Line| (l.x_max - l.x_min) + margin;
    let line_of = |lines: &[Line], p: &CharPlace| {
        usize::try_from(p.line).ok().and_then(|l| lines.get(l)).copied().unwrap_or_default()
    };
    match mode {
        ALIGN_X_RIGHT | ALIGN_X_MIDDLE => {
            for l in &mut *lines {
                l.x_min = if mode == ALIGN_X_MIDDLE { left(l) / 2.0 } else { left(l) };
            }
            places.iter_mut().for_each(|p| p.offset[0] += line_of(lines, p).x_min);
        }
        ALIGN_X_FLUSH if use_textbox => {
            for l in &mut *lines {
                l.x_min = left(l);
                if l.chars > 1 {
                    l.x_min /= (l.chars - 1) as f32;
                }
            }
            places.iter_mut().for_each(|p| p.offset[0] += p.in_line as f32 * line_of(lines, p).x_min);
        }
        ALIGN_X_JUSTIFY if use_textbox => {
            // Only in lines that were broken, at their spaces.
            let len = text.len();
            let breaks: Vec<bool> = places.iter().map(|p| p.breaks).collect();
            let broken = |i: usize| breaks.get(i) == Some(&true);
            let ends = |j: usize| text.code(j) == 0 || text.code(j) == NEWLINE || broken(j);
            let mut shift = 0.0;
            for (i, p) in places.iter_mut().enumerate() {
                let end = (i..len).find(|&j| ends(j)).unwrap_or(len);
                if text.code(end) != NEWLINE && broken(end) {
                    if text.code(i) == SPACE && !broken(i) {
                        let l = line_of(lines, p);
                        shift += left(&l) / l.spaces as f32;
                    }
                    p.offset[0] += shift;
                }
                if text.code(i) == NEWLINE || broken(i) {
                    shift = 0.0;
                }
            }
        }
        _ => {}
    }
}

/// The vertical alignment: how far all lines go up, in a box as high as `box_height` or in none.
fn rise(align: u8, metrics: &Metrics, lines: i32, linedist: f32, box_height: Option<f32>) -> f32 {
    // Lines start one below a box's top.
    const ORIGIN: f32 = 1.0;
    let below = (lines - 1) as f32 * linedist;
    match (align, box_height) {
        (ALIGN_Y_TOP, None) => -metrics.ascent(),
        (ALIGN_Y_TOP, Some(_)) => ORIGIN - metrics.ascent(),
        (ALIGN_Y_CENTER, None) => ((metrics.em_ratio + below) * 0.5) - metrics.ascent(),
        (ALIGN_Y_CENTER, Some(h)) => (((metrics.em_ratio + below) * 0.5) - metrics.ascent()) - (h * 0.5) + ORIGIN,
        (ALIGN_Y_BOTTOM_BASELINE, None) => below,
        (ALIGN_Y_BOTTOM_BASELINE, Some(h)) => ORIGIN + below - h,
        (ALIGN_Y_BOTTOM, None) => below + metrics.descent(),
        (ALIGN_Y_BOTTOM, Some(h)) => ORIGIN + below - h + metrics.descent(),
        _ => 0.0,
    }
}

/// The part of `vfont_to_curve` for text along a curve.
fn put_on_path(chars: &mut Chars<'_, '_>, path: &TextPath<'_>, layout: &mut Layout) {
    let text = chars.text;
    let cu = text.curve;
    let size = path.scale / layout.font_size;
    let xs = || layout.chars.iter().map(|p| p.offset[0]);
    let first = xs().next().unwrap_or(0.0);
    let (min, max) = xs().fold((first, first), |(min, max), x| (x.min(min), x.max(max)));
    let wide = max - min;
    let mut factor = 0.0;
    if wide != 0.0 {
        factor = (size * path.length) / wide;
        factor = if factor > 1.0 { 1.0 / factor } else { 1.0 };
    }
    let mut start = 0.0;
    if factor < 1.0 {
        match cu.spacemode {
            ALIGN_X_RIGHT => start = 1.0 - factor,
            ALIGN_X_MIDDLE => start = (1.0 - factor) / 2.0,
            ALIGN_X_FLUSH => factor = 1.0,
            _ => {}
        }
    }
    if wide != 0.0 {
        factor /= wide;
    }
    start += factor * cu.xof;
    for (i, p) in layout.chars.iter_mut().enumerate() {
        let char = chars.ensure(&text.info(i), smallcaps(text.code(i), p.is_smallcaps));
        // The place is at the letter's left end, the direction at its middle.
        let half = factor * 0.5 * chars.width(&char, p.is_smallcaps);
        let time = (start + factor * (p.offset[0] - min)).clamp(0.0, 1.0);
        let ([x, y, _], _) = (path.at)(time);
        let (_, [dir_x, dir_y, _]) = (path.at)(time + half);
        p.rotate = std::f32::consts::PI - dir_y.atan2(dir_x);
        let (sin, cos) = (p.rotate.sin(), p.rotate.cos());
        let up = p.offset[1];
        p.offset = [x * size + sin * up, y * size + cos * up];
    }
}

/// `vfont_char_build_impl`.
fn build_char(cu: &dna::Curve, char: &VChar, p: &CharPlace, size: f32) -> Vec<Vec<BezTriple>> {
    let (sin, cos) = (p.rotate.sin(), p.rotate.cos());
    let [off_x, off_y] = p.offset;
    let mut splines = char.splines.clone();
    for [x, y, _] in splines.iter_mut().flatten().flat_map(|b| &mut b.vec) {
        if cu.shear != 0.0 {
            *x += cu.shear * *y;
        }
        if p.rotate != 0.0 {
            (*x, *y) = (cos * *x + sin * *y, -sin * *x + cos * *y);
        }
        if p.is_smallcaps {
            (*x, *y) = (*x * cu.smallcaps_scale, *y * cu.smallcaps_scale);
        }
        (*x, *y) = ((*x + off_x) * size, (*y + off_y) * size);
    }
    splines
}

/// `build_underline`: a box under a letter, which meets the one before it (`prev`).
fn build_underline(
    [x_min, x_max]: Float2,
    [y_min, y_max]: Float2,
    up: f32,
    rotate: f32,
    size: f32,
    prev: Option<&mut [BPoint; 4]>,
) -> [BPoint; 4] {
    let (sin, cos) = (rotate.sin(), rotate.cos());
    let corners = [[x_min, y_max + up], [x_max, y_max + up], [x_max, y_min + up], [x_min, y_min + up]];
    let mut points = corners.map(|[x, y]| {
        let mut at = [x, y];
        if rotate != 0.0 {
            let (dx, dy) = (x - x_min, y - y_min);
            at = [(cos * dx + sin * dy) + x_min, (-sin * dx + cos * dy) + y_min];
        }
        let [x, y] = at.map(|v| v * size);
        BPoint { vec: [x, y, 0.0, 1.0], radius: 1.0, ..bytemuck::Zeroable::zeroed() }
    });
    if let Some([_, p1, p2, _]) = prev {
        let [c0, _, _, c3] = &mut points;
        // `mid_v2v2`. (The first half is added in double precision.)
        for (a, b) in [(p1, c0), (p2, c3)] {
            for (a, b) in a.vec.iter_mut().zip(&mut b.vec).take(2) {
                let mid = ((f64::from(*a) * 0.5) + f64::from(*b * 0.5)) as f32;
                (*a, *b) = (mid, mid);
            }
        }
    }
    points
}

/// The splines of the letters in their places.
fn build(chars: &mut Chars<'_, '_>, layout: &Layout) -> Vec<TextSpline> {
    let text = chars.text;
    let cu = text.curve;
    let spacing = Spacing::of(cu);
    let mut out: Vec<TextSpline> = Vec::new();
    // The last letter that has one, and where that is.
    let mut last_underline: Option<(usize, usize)> = None;
    for (i, p) in layout.chars.iter().enumerate().take(text.len()) {
        if cu.overflow == OVERFLOW_TRUNCATE && !text.is_edited && p.is_overflow {
            break;
        }
        let info = text.info(i);
        let code = smallcaps(text.code(i), p.is_smallcaps);
        if code == NEWLINE {
            continue;
        }
        let char = chars.ensure(&info, code);
        let letters = build_char(cu, &char, p, layout.font_size).into_iter();
        out.extend(letters.map(|spline| TextSpline {
            charidx: i as i32,
            material: info.mat_nr.max(0),
            shape: TextShape::Letter(spline),
        }));
        if info.flag & CHINFO_UNDERLINE == 0 {
            continue;
        }
        let width = chars.width(&char, p.is_smallcaps);
        let next = text.code(i + 1);
        let goes_on = i + 1 < text.len()
            && next != NEWLINE
            && (next != SPACE || text.info(i + 1).flag & CHINFO_UNDERLINE != 0)
            && !layout.chars.get(i + 1).is_some_and(|n| n.is_wrap);
        let overlap = if goes_on { spacing.with(width) } else { 0.0 };
        let long = (width * (1.0 + (info.kern / 40.0))) + overlap;
        let [x, y] = p.offset;
        // Only neighbours in one line meet.
        let before = last_underline
            .filter(|&(letter, _)| letter + 1 == i && layout.chars.get(letter).is_some_and(|b| b.line == p.line));
        let prev = before.and_then(|(_, at)| out.get_mut(at)).and_then(|s| match &mut s.shape {
            TextShape::Underline(points) => Some(points),
            TextShape::Letter(_) => None,
        });
        let rows = [y, y - cu.ulheight];
        let points = build_underline([x, x + long], rows, cu.ulpos - 0.05, p.rotate, layout.font_size, prev);
        last_underline = Some((i, out.len()));
        out.push(TextSpline {
            charidx: i as i32 + 1000,
            material: info.mat_nr.max(0),
            shape: TextShape::Underline(points),
        });
    }
    out
}

impl Fitting {
    /// The last part of `vfont_to_curve`: whether the text fits, and how large it is to be in the next round.
    fn update(&mut self, text: &Text<'_>, layout: &Layout) {
        let cu = text.curve;
        let [w, h] = layout.box_size;
        if self.status == Status::ScaleOnce {
            self.status = Status::Done;
            return;
        }
        if cu.overflow != OVERFLOW_SCALE || (h == 0.0 && w == 0.0) {
            return;
        }
        let too_high = layout.last_line.is_some_and(|last| layout.lines > last);
        let text_height = layout.lines as f32 * cu.linedist;
        if text.boxes.len() == 1 && (w == 0.0 || h == 0.0) {
            // A box that is open one way: it fits, or is made to at once.
            let scale = if w == 0.0 {
                too_high.then(|| h / text_height)
            } else {
                (layout.longest_line > w).then(|| w / layout.longest_line)
            };
            if let Some(scale) = scale {
                (self.scale, self.status, self.word_wrap) = (scale, Status::ScaleOnce, false);
            }
        } else if self.status == Status::Init {
            let closed = text.boxes.iter().take(layout.current_box + 1).all(|b| b.w != 0.0 && b.h != 0.0);
            if closed && too_high {
                (self.max, self.min, self.status) = (1.0, h / text_height, Status::Bisect);
            }
        } else {
            *(if too_high { &mut self.max } else { &mut self.min }) = self.scale;
            self.scale = (self.max + self.min) * 0.5;
            let was_last = self.iteration == 0;
            self.iteration -= 1;
            if was_last || (self.max - self.min) < (cu.fsize * SCALE_THRESHOLD) {
                if too_high {
                    (self.scale, self.status) = (self.min, Status::ScaleOnce);
                } else {
                    self.status = Status::Done;
                }
            }
        }
    }
}

/// A text as splines.
#[derive(Clone, Default)]
pub struct TextCurves {
    pub splines: Vec<TextSpline>,
    /// Where each letter is, and the end of the text, in letter sizes.
    pub chars: Vec<CharPlace>,
    pub font_size: f32,
}

/// `BKE_vfont_to_curve_ex`.
#[must_use]
pub fn text_to_curves(text: &Text<'_>) -> TextCurves {
    let mut chars = Chars::new(text);
    let mut fitting = Fitting {
        iteration: text.boxes.len() as i32 * SCALE_ITERATIONS,
        scale: 1.0,
        min: 0.0,
        max: 0.0,
        word_wrap: true,
        status: Status::Init,
    };
    loop {
        let mut layout = layout(&mut chars, &fitting);
        if let Some(path) = &text.path {
            put_on_path(&mut chars, path, &mut layout);
        }
        fitting.update(text, &layout);
        if !matches!(fitting.status, Status::ScaleOnce | Status::Bisect) {
            let splines = build(&mut chars, &layout);
            return TextCurves { splines, chars: layout.chars, font_size: layout.font_size };
        }
    }
}
