// SPDX-FileCopyrightText: 2013-2014 Mikko Mononen
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Zlib

//! SVG pictures as shapes of Bezier curves.
//!
//! An altered version of NanoSVG's parser (extern/nanosvg/nanosvg.h in Blender v5.3.1, with its
//! changes), in Rust and with roxmltree reading the XML. The original is based on the SVG example
//! of Anti-Grain Geometry 2.4, Copyright (C) 2002-2004 Maxim Shemanarev (McSeem); its arcs on canvg.
//! It understands what that one does, and leaves out the same: clips, masks, text, uses, groups'
//! opacity.

use std::f32::consts::PI;

const KAPPA90: f32 = 0.552_284_8;

/// A matrix of six, as in SVG's `matrix(a b c d e f)`.
pub(crate) type Xform = [f32; 6];

const IDENTITY: Xform = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// First `t`, then `s`.
fn multiply(t: &Xform, s: &Xform) -> Xform {
    [
        t[0] * s[0] + t[1] * s[2],
        t[0] * s[1] + t[1] * s[3],
        t[2] * s[0] + t[3] * s[2],
        t[2] * s[1] + t[3] * s[3],
        t[4] * s[0] + t[5] * s[2] + s[4],
        t[4] * s[1] + t[5] * s[3] + s[5],
    ]
}

fn inverse(t: &Xform) -> Xform {
    let f = t.map(f64::from);
    let det = f[0] * f[3] - f[2] * f[1];
    if det > -1e-6 && det < 1e-6 {
        return IDENTITY;
    }
    let inv = 1.0 / det;
    [f[3], -f[1], -f[2], f[0], f[2] * f[5] - f[3] * f[4], f[1] * f[4] - f[0] * f[5]].map(|v| (v * inv) as f32)
}

fn point(t: &Xform, x: f32, y: f32) -> [f32; 2] {
    [x * t[0] + y * t[2] + t[4], x * t[1] + y * t[3] + t[5]]
}

fn average_scale(t: &Xform) -> f32 {
    ((t[0] * t[0] + t[2] * t[2]).sqrt() + (t[1] * t[1] + t[3] * t[3]).sqrt()) * 0.5
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Join {
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Cap {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Debug)]
pub(crate) struct Gradient {
    pub radial: bool,
    /// From the picture's pixels to the gradient's.
    pub xform: Xform,
    /// Colour (red lowest, alpha highest byte) and place.
    pub stops: Vec<(u32, f32)>,
}

#[derive(Clone, Debug)]
pub(crate) enum Paint {
    None,
    Color(u32),
    Gradient(Gradient),
}

#[derive(Clone, Debug)]
pub(crate) struct Path {
    /// A start point and three more for each curve.
    pub points: Vec<[f32; 2]>,
    pub closed: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Stroke {
    pub width: f32,
    pub dashes: Vec<f32>,
    pub dash_offset: f32,
    pub join: Join,
    pub cap: Cap,
    pub miter_limit: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Shape {
    pub visible: bool,
    pub opacity: f32,
    pub even_odd: bool,
    pub fill: Paint,
    pub stroke: Paint,
    pub style: Stroke,
    pub paths: Vec<Path>,
}

/// A picture that can be drawn at any size.
#[derive(Clone, Debug, Default)]
pub struct Svg {
    pub width: f32,
    pub height: f32,
    pub(crate) shapes: Vec<Shape>,
}

#[derive(Clone, Copy, Debug)]
enum Unit {
    Pixels,
    Points,
    Picas,
    Millimetres,
    Centimetres,
    Inches,
    Percent,
    Em,
    Ex,
}

#[derive(Clone, Copy, Debug)]
struct Coordinate {
    value: f32,
    unit: Unit,
}

const fn percent(value: f32) -> Coordinate {
    Coordinate { value, unit: Unit::Percent }
}

#[derive(Clone, Debug)]
enum PaintRef {
    None,
    Color(u32),
    Url(String),
}

#[derive(Clone, Debug)]
struct Attributes {
    xform: Xform,
    fill: PaintRef,
    stroke: PaintRef,
    opacity: f32,
    fill_opacity: f32,
    stroke_opacity: f32,
    stroke_width: f32,
    dash_offset: f32,
    dashes: Vec<f32>,
    join: Join,
    cap: Cap,
    miter_limit: f32,
    even_odd: bool,
    font_size: f32,
    stop_color: u32,
    stop_opacity: f32,
    stop_offset: f32,
    visible: bool,
}

#[derive(Clone, Debug)]
struct GradientData {
    id: String,
    reference: String,
    radial: bool,
    user_space: bool,
    /// x1 y1 x2 y2, or cx cy r.
    at: [Coordinate; 4],
    xform: Xform,
    stops: Vec<(u32, f32)>,
}

/// A shape before its gradients are found.
struct Pending {
    shape: Shape,
    fill_url: Option<String>,
    stroke_url: Option<String>,
    xform: Xform,
}

struct Parser {
    attributes: Vec<Attributes>,
    points: Vec<[f32; 2]>,
    paths: Vec<Path>,
    shapes: Vec<Pending>,
    gradients: Vec<GradientData>,
    size: [f32; 2],
    view: [f32; 4],
    align: [Align; 2],
    align_type: AlignType,
    dpi: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Min,
    Mid,
    Max,
}

#[derive(Clone, Copy, PartialEq)]
enum AlignType {
    None,
    Meet,
    Slice,
}

/// The number at the start of `s`, and what follows (`nsvg__parseNumber`, `nsvg__atof`).
fn parse_number(s: &str) -> (f32, &str) {
    let b = s.as_bytes();
    let digits = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let mut i = usize::from(matches!(b.first(), Some(b'-' | b'+')));
    i = digits(i);
    if b.get(i) == Some(&b'.') {
        i = digits(i + 1);
    }
    if matches!(b.get(i), Some(b'e' | b'E')) && !matches!(b.get(i + 1), Some(b'm' | b'x')) {
        i += 1;
        if matches!(b.get(i), Some(b'-' | b'+')) {
            i += 1;
        }
        i = digits(i);
    }
    let (number, rest) = s.split_at(i);
    (atof(number) as f32, rest)
}

/// `nsvg__atof`: the whole and the fractional digits as integers, which rounds differently from a
/// correct reading in the last place.
fn atof(s: &str) -> f64 {
    let b = s.as_bytes();
    let sign_at = |i: usize| match b.get(i) {
        Some(b'-') => (-1.0, i + 1),
        Some(b'+') => (1.0, i + 1),
        _ => (1.0, i),
    };
    let integer = |from: usize| {
        let (mut i, mut v) = (from, 0i64);
        while let Some(d) = b.get(i).filter(|c| c.is_ascii_digit()) {
            v = v.saturating_mul(10).saturating_add(i64::from(d - b'0'));
            i += 1;
        }
        (v, i)
    };
    let (sign, start) = sign_at(0);
    let (whole, mut i) = integer(start);
    let mut found = i > start;
    let mut value = whole as f64;
    if b.get(i) == Some(&b'.') {
        let (fraction, end) = integer(i + 1);
        if end > i + 1 {
            value += fraction as f64 / 10f64.powf((end - i - 1) as f64);
            found = true;
        }
        i = end;
    }
    if !found {
        return 0.0;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let (sign, start) = sign_at(i + 1);
        let (exponent, end) = integer(start);
        if end > start {
            value *= 10f64.powf(sign * exponent as f64);
        }
    }
    value * sign
}

fn parse_coordinate(s: &str) -> Coordinate {
    let (value, rest) = parse_number(s);
    let unit = match rest.as_bytes() {
        [b'p', b't', ..] => Unit::Points,
        [b'p', b'c', ..] => Unit::Picas,
        [b'm', b'm', ..] => Unit::Millimetres,
        [b'c', b'm', ..] => Unit::Centimetres,
        [b'i', b'n', ..] => Unit::Inches,
        [b'%', ..] => Unit::Percent,
        [b'e', b'm', ..] => Unit::Em,
        [b'e', b'x', ..] => Unit::Ex,
        _ => Unit::Pixels,
    };
    Coordinate { value, unit }
}

fn opacity(s: &str) -> f32 {
    (atof(s) as f32).clamp(0.0, 1.0)
}

const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16
}

const GRAY: u32 = rgb(128, 128, 128);

fn parse_color(s: &str) -> u32 {
    let s = s.trim_start_matches(' ');
    if let Some(hex) = s.strip_prefix('#') {
        let digits: Vec<u32> = hex.chars().map_while(|c| c.to_digit(16)).collect();
        return match *digits.as_slice() {
            [a, b, c, d, e, f, ..] => rgb(a * 16 + b, c * 16 + d, e * 16 + f),
            // `sscanf` takes one digit where a second is missing.
            [a, b, c, d, e] => rgb(a * 16 + b, c * 16 + d, e),
            [a, b, c, ..] => rgb(a * 17, b * 17, c * 17),
            _ => GRAY,
        };
    }
    if let Some(inner) = s.strip_prefix("rgb(") {
        let parts: Vec<&str> = inner.split(')').next().unwrap_or_default().split(',').map(str::trim).collect();
        let part = |s: &str| match s.strip_suffix('%') {
            Some(v) => (atof(v) as f32 * 2.55).round().clamp(0.0, 255.0) as u32,
            None => (atof(s) as i64).clamp(0, 255) as u32,
        };
        return match *parts.as_slice() {
            [r, g, b] => rgb(part(r), part(g), part(b)),
            _ => GRAY,
        };
    }
    crate::svg_colors::COLORS.iter().find(|c| c.0 == s).map_or(GRAY, |c| c.1)
}

fn url(s: &str) -> String {
    s.trim_start_matches("url(").trim_start_matches('#').chars().take_while(|c| *c != ')').take(63).collect()
}

/// The numbers in the brackets after a transform's name, and where the brackets end.
fn transform_args(s: &str, most: usize) -> Option<(Vec<f32>, usize)> {
    let open = s.find('(')?;
    let close = open + s.get(open..)?.find(')')?;
    let mut args = Vec::new();
    let mut rest = s.get(open..close)?;
    while let Some(c) = rest.chars().next() {
        if matches!(c, '-' | '+' | '.' | '0'..='9') {
            if args.len() >= most {
                return None;
            }
            let (v, after) = parse_number(rest);
            args.push(v);
            rest = after;
        } else {
            rest = rest.get(c.len_utf8()..).unwrap_or_default();
        }
    }
    Some((args, close))
}

fn parse_transform(mut s: &str) -> Xform {
    let mut xform = IDENTITY;
    while let Some(first) = s.chars().next() {
        let names = [("matrix", 6), ("translate", 2), ("scale", 2), ("rotate", 3), ("skewX", 1), ("skewY", 1)];
        let found = names.into_iter().find(|n| s.starts_with(n.0));
        let Some((name, (args, end))) = found.and_then(|(n, most)| Some((n, transform_args(s, most)?))) else {
            s = s.get(first.len_utf8()..).unwrap_or_default();
            continue;
        };
        let arg = |i: usize| args.get(i).copied().unwrap_or_default();
        let t = match name {
            "matrix" => <Xform>::try_from(args.as_slice()).unwrap_or(IDENTITY),
            "translate" => [1.0, 0.0, 0.0, 1.0, arg(0), arg(1)],
            "scale" => [arg(0), 0.0, 0.0, if args.len() == 1 { arg(0) } else { arg(1) }, 0.0, 0.0],
            "skewX" => [1.0, 0.0, (arg(0) / 180.0 * PI).tan(), 1.0, 0.0, 0.0],
            "skewY" => [1.0, (arg(0) / 180.0 * PI).tan(), 0.0, 1.0, 0.0, 0.0],
            _ => {
                let a = arg(0) / 180.0 * PI;
                let turn = [a.cos(), a.sin(), -a.sin(), a.cos(), 0.0, 0.0];
                if args.len() > 1 {
                    let m = multiply(&[1.0, 0.0, 0.0, 1.0, -arg(1), -arg(2)], &turn);
                    multiply(&m, &[1.0, 0.0, 0.0, 1.0, arg(1), arg(2)])
                } else {
                    turn
                }
            }
        };
        xform = multiply(&t, &xform);
        s = s.get(end..).unwrap_or_default();
    }
    xform
}

/// An item of a path: a command's letter or a number.
#[derive(Clone, Copy, PartialEq)]
enum Item {
    Command(u8),
    Number(f32),
}

struct PathItems<'a> {
    rest: &'a str,
}

impl PathItems<'_> {
    fn next(&mut self, flag: bool) -> Option<Item> {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\n', '\x0B', '\x0C', '\r', ',']);
        let first = self.rest.chars().next()?;
        let number = matches!(first, '-' | '+' | '.' | '0'..='9');
        if !number || flag {
            // The flags of an arc need no space behind them.
            self.rest = self.rest.get(first.len_utf8()..).unwrap_or_default();
            return Some(match first.to_digit(10) {
                Some(d) => Item::Number(d as f32),
                None => Item::Command(u8::try_from(first).unwrap_or(b'?')),
            });
        }
        let digits = self.rest.trim_start_matches(['-', '+']);
        let coordinate = digits.starts_with(|c: char| c == '.' || c.is_ascii_digit());
        let (v, after) = parse_number(self.rest);
        self.rest = after;
        Some(if coordinate { Item::Number(v) } else { Item::Command(b'?') })
    }
}

fn args_of(command: u8) -> Option<usize> {
    Some(match command.to_ascii_lowercase() {
        b'v' | b'h' => 1,
        b'm' | b'l' | b't' => 2,
        b'q' | b's' => 4,
        b'c' => 6,
        b'a' => 7,
        b'z' => 0,
        _ => return None,
    })
}

impl Parser {
    fn new(dpi: f32) -> Self {
        let first = Attributes {
            xform: IDENTITY,
            fill: PaintRef::Color(0),
            stroke: PaintRef::None,
            opacity: 1.0,
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            stroke_width: 1.0,
            dash_offset: 0.0,
            dashes: Vec::new(),
            join: Join::Miter,
            cap: Cap::Butt,
            miter_limit: 4.0,
            even_odd: false,
            font_size: 0.0,
            stop_color: 0,
            stop_opacity: 1.0,
            stop_offset: 0.0,
            visible: true,
        };
        Parser {
            attributes: vec![first],
            points: Vec::new(),
            paths: Vec::new(),
            shapes: Vec::new(),
            gradients: Vec::new(),
            size: [0.0; 2],
            view: [0.0; 4],
            align: [Align::Mid; 2],
            align_type: AlignType::Meet,
            dpi,
        }
    }

    fn pixels(&self, c: Coordinate, origin: f32, length: f32) -> f32 {
        let font = self.attributes.last().map_or(0.0, |a| a.font_size);
        match c.unit {
            Unit::Pixels => c.value,
            Unit::Points => c.value / 72.0 * self.dpi,
            Unit::Picas => c.value / 6.0 * self.dpi,
            Unit::Millimetres => c.value / 25.4 * self.dpi,
            Unit::Centimetres => c.value / 2.54 * self.dpi,
            Unit::Inches => c.value * self.dpi,
            Unit::Em => c.value * font,
            Unit::Ex => c.value * font * 0.52,
            Unit::Percent => origin + c.value / 100.0 * length,
        }
    }

    fn coordinate(&self, s: &str, origin: f32, length: f32) -> f32 {
        self.pixels(parse_coordinate(s), origin, length)
    }

    fn view_length(&self) -> f32 {
        let [_, _, w, h] = self.view;
        (w * w + h * h).sqrt() / 2f32.sqrt()
    }

    /// Takes an attribute every element may have; false when it isn't one (`nsvg__parseAttr`).
    fn attribute(&mut self, name: &str, value: &str) -> bool {
        if name == "style" {
            for declaration in value.split(';') {
                if let Some((name, value)) = declaration.split_once(':') {
                    self.attribute(name.trim(), value.trim());
                }
            }
            return true;
        }
        let paint = |value: &str| match value {
            "none" => PaintRef::None,
            v if v.starts_with("url(") => PaintRef::Url(url(v)),
            v => PaintRef::Color(parse_color(v)),
        };
        let length = self.view_length();
        let measure = self.coordinate(value, 0.0, length);
        let offset = self.coordinate(value, 0.0, 1.0);
        let dashes = if name == "stroke-dasharray" { self.dash_array(value, length) } else { Vec::new() };
        let Some(a) = self.attributes.last_mut() else { return false };
        match name {
            "display" => a.visible &= value != "none",
            "fill" => a.fill = paint(value),
            "opacity" => a.opacity = opacity(value),
            "fill-opacity" => a.fill_opacity = opacity(value),
            "stroke" => a.stroke = paint(value),
            "stroke-width" => a.stroke_width = measure,
            "stroke-dasharray" => a.dashes = dashes,
            "stroke-dashoffset" => a.dash_offset = measure,
            "stroke-opacity" => a.stroke_opacity = opacity(value),
            "stroke-linecap" => {
                a.cap = match value {
                    "round" => Cap::Round,
                    "square" => Cap::Square,
                    _ => Cap::Butt,
                }
            }
            "stroke-linejoin" => {
                a.join = match value {
                    "round" => Join::Round,
                    "bevel" => Join::Bevel,
                    _ => Join::Miter,
                }
            }
            "stroke-miterlimit" => a.miter_limit = (atof(value) as f32).max(0.0),
            "fill-rule" => a.even_odd = value == "evenodd",
            "font-size" => a.font_size = measure,
            "transform" => a.xform = multiply(&parse_transform(value), &a.xform),
            "stop-color" => a.stop_color = parse_color(value),
            "stop-opacity" => a.stop_opacity = opacity(value),
            "offset" => a.stop_offset = offset,
            "id" => {}
            _ => return false,
        }
        true
    }

    fn dash_array(&self, value: &str, length: f32) -> Vec<f32> {
        if value.starts_with('n') {
            return Vec::new();
        }
        let items = value.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|s| !s.is_empty());
        let dashes: Vec<f32> = items.take(8).map(|s| self.coordinate(s, 0.0, length).abs()).collect();
        if dashes.iter().sum::<f32>() <= 1e-6 { Vec::new() } else { dashes }
    }

    fn line_to(&mut self, x: f32, y: f32) {
        if let Some(&[px, py]) = self.points.last() {
            let (dx, dy) = (x - px, y - py);
            self.points.extend([[px + dx / 3.0, py + dy / 3.0], [x - dx / 3.0, y - dy / 3.0], [x, y]]);
        }
    }

    fn curve_to(&mut self, a: [f32; 2], b: [f32; 2], to: [f32; 2]) {
        if !self.points.is_empty() {
            self.points.extend([a, b, to]);
        }
    }

    fn quad_to(&mut self, c: [f32; 2], from: [f32; 2], to: [f32; 2]) {
        let third = |p: [f32; 2]| [p[0] + 2.0 / 3.0 * (c[0] - p[0]), p[1] + 2.0 / 3.0 * (c[1] - p[1])];
        self.curve_to(third(from), third(to), to);
    }

    fn move_to(&mut self, x: f32, y: f32) {
        match self.points.last_mut() {
            Some(p) => *p = [x, y],
            None => self.points.push([x, y]),
        }
    }

    fn add_path(&mut self, closed: bool) {
        if self.points.len() < 4 {
            return;
        }
        if let (true, Some(&[x, y])) = (closed, self.points.first()) {
            self.line_to(x, y);
        }
        let Some(a) = self.attributes.last() else { return };
        if self.points.len() % 3 != 1 {
            return;
        }
        let points = self.points.iter().map(|p| point(&a.xform, p[0], p[1])).collect();
        // The original keeps its paths in a list that grows at the front.
        self.paths.insert(0, Path { points, closed });
    }

    fn add_shape(&mut self) {
        let Some(a) = self.attributes.last().filter(|_| !self.paths.is_empty()) else { return };
        let scale = average_scale(&a.xform);
        let paint = |p: &PaintRef, opacity: f32| match p {
            PaintRef::Color(c) => (Paint::Color(c | ((opacity * 255.0) as u32) << 24), None),
            PaintRef::None => (Paint::None, None),
            PaintRef::Url(u) => (Paint::None, Some(u.clone())),
        };
        let (fill, fill_url) = paint(&a.fill, a.fill_opacity);
        let (stroke, stroke_url) = paint(&a.stroke, a.stroke_opacity);
        let shape = Shape {
            visible: a.visible,
            opacity: a.opacity,
            even_odd: a.even_odd,
            fill,
            stroke,
            style: Stroke {
                width: a.stroke_width * scale,
                dashes: a.dashes.iter().map(|d| d * scale).collect(),
                dash_offset: a.dash_offset * scale,
                join: a.join,
                cap: a.cap,
                miter_limit: a.miter_limit,
            },
            paths: std::mem::take(&mut self.paths),
        };
        self.shapes.push(Pending { shape, fill_url, stroke_url, xform: a.xform });
    }

    /// `nsvg__parsePath`.
    fn path(&mut self, d: &str) {
        self.points.clear();
        let mut items = PathItems { rest: d };
        let (mut command, mut needed) = (0u8, 0usize);
        let mut args: Vec<f32> = Vec::new();
        // The current point and the last control point.
        let (mut at, mut control) = ([0f32; 2], [0f32; 2]);
        let mut started = false;
        loop {
            let flag = command.eq_ignore_ascii_case(&b'a') && matches!(args.len(), 3 | 4);
            match items.next(flag) {
                None => break,
                Some(Item::Number(v)) if command != 0 => {
                    if args.len() < 10 {
                        args.push(v);
                    }
                    if args.len() >= needed {
                        self.segment(command, &args, &mut at, &mut control);
                        if command.eq_ignore_ascii_case(&b'm') {
                            // More pairs after a move are lines.
                            command = if command == b'm' { b'l' } else { b'L' };
                            started = true;
                        }
                        args.clear();
                    }
                }
                // A number without a command is taken for one and dropped.
                Some(Item::Number(_)) => {}
                Some(Item::Command(c)) => {
                    command = c;
                    if matches!(c, b'M' | b'm') {
                        if !self.points.is_empty() {
                            self.add_path(false);
                        }
                        self.points.clear();
                        args.clear();
                    } else if !started {
                        command = 0;
                    }
                    if matches!(command, b'Z' | b'z') {
                        if let Some(&first) = self.points.first() {
                            (at, control) = (first, first);
                            self.add_path(true);
                        }
                        self.points.clear();
                        self.move_to(at[0], at[1]);
                        args.clear();
                    }
                    match args_of(command) {
                        Some(n) => needed = n,
                        None => (command, needed) = (0, 0),
                    }
                }
            }
        }
        if !self.points.is_empty() {
            self.add_path(false);
        }
    }

    fn segment(&mut self, command: u8, args: &[f32], at: &mut [f32; 2], control: &mut [f32; 2]) {
        let origin = if command.is_ascii_lowercase() { *at } else { [0.0; 2] };
        let get = |i: usize| args.get(i).copied().unwrap_or_default();
        let pair = |i: usize| [origin[0] + get(i), origin[1] + get(i + 1)];
        let from = *at;
        let mirrored = [2.0 * from[0] - control[0], 2.0 * from[1] - control[1]];
        match command.to_ascii_lowercase() {
            b'm' => {
                *at = pair(0);
                self.move_to(at[0], at[1]);
                *control = *at;
            }
            b'l' | b'h' | b'v' => {
                *at = match command.to_ascii_lowercase() {
                    b'l' => pair(0),
                    b'h' => [origin[0] + get(0), from[1]],
                    _ => [from[0], origin[1] + get(0)],
                };
                self.line_to(at[0], at[1]);
                *control = *at;
            }
            b'c' => {
                let (a, b, to) = (pair(0), pair(2), pair(4));
                self.curve_to(a, b, to);
                (*control, *at) = (b, to);
            }
            b's' => {
                let (b, to) = (pair(0), pair(2));
                self.curve_to(mirrored, b, to);
                (*control, *at) = (b, to);
            }
            b'q' => {
                let (c, to) = (pair(0), pair(2));
                self.quad_to(c, from, to);
                (*control, *at) = (c, to);
            }
            b't' => {
                let to = pair(0);
                self.quad_to(mirrored, from, to);
                (*control, *at) = (mirrored, to);
            }
            b'a' => {
                let to = pair(5);
                let radii = [get(0).abs(), get(1).abs()];
                self.arc_to(from, radii, get(2), get(3).abs() > 1e-6, get(4).abs() > 1e-6, to);
                (*control, *at) = (to, to);
            }
            _ => {}
        }
    }

    /// `nsvg__pathArcTo`.
    fn arc_to(&mut self, from: [f32; 2], radii: [f32; 2], turn: f32, large: bool, sweep: bool, to: [f32; 2]) {
        let ([x1, y1], [x2, y2], [mut rx, mut ry]) = (from, to, radii);
        let rotx = turn / 180.0 * PI;
        let (mut dx, mut dy) = (x1 - x2, y1 - y2);
        let mut d = (dx * dx + dy * dy).sqrt();
        if d < 1e-6 || rx < 1e-6 || ry < 1e-6 {
            return self.line_to(x2, y2);
        }
        let (sinrx, cosrx) = (rotx.sin(), rotx.cos());
        let sqr = |v: f32| v * v;
        // To the centre: https://www.w3.org/TR/SVG11/implnote.html#ArcImplementationNotes
        let x1p = cosrx * dx / 2.0 + sinrx * dy / 2.0;
        let y1p = -sinrx * dx / 2.0 + cosrx * dy / 2.0;
        d = sqr(x1p) / sqr(rx) + sqr(y1p) / sqr(ry);
        if d > 1.0 {
            d = d.sqrt();
            rx *= d;
            ry *= d;
        }
        let sa = (sqr(rx) * sqr(ry) - sqr(rx) * sqr(y1p) - sqr(ry) * sqr(x1p)).max(0.0);
        let sb = sqr(rx) * sqr(y1p) + sqr(ry) * sqr(x1p);
        let mut s = if sb > 0.0 { (sa / sb).sqrt() } else { 0.0 };
        if large == sweep {
            s = -s;
        }
        let (cxp, cyp) = (s * rx * y1p / ry, s * -ry * x1p / rx);
        let cx = (x1 + x2) / 2.0 + cosrx * cxp - sinrx * cyp;
        let cy = (y1 + y2) / 2.0 + sinrx * cxp + cosrx * cyp;
        let angle = |ux: f32, uy: f32, vx: f32, vy: f32| {
            let mag = |x: f32, y: f32| (x * x + y * y).sqrt();
            let r = ((ux * vx + uy * vy) / (mag(ux, uy) * mag(vx, vy))).clamp(-1.0, 1.0);
            (if ux * vy < uy * vx { -1.0 } else { 1.0 }) * r.acos()
        };
        let (ux, uy) = ((x1p - cxp) / rx, (y1p - cyp) / ry);
        let (vx, vy) = ((-x1p - cxp) / rx, (-y1p - cyp) / ry);
        let a1 = angle(1.0, 0.0, ux, uy);
        let mut da = angle(ux, uy, vx, vy);
        if !sweep && da > 0.0 {
            da -= 2.0 * PI;
        } else if sweep && da < 0.0 {
            da += 2.0 * PI;
        }
        let t = [cosrx, sinrx, -sinrx, cosrx, cx, cy];
        // Pieces of at most 90 degrees.
        let divisions = (da.abs() / (PI * 0.5) + 1.0) as i32;
        let mut hda = da / divisions as f32 / 2.0;
        hda = if hda < 1e-3 && hda > -1e-3 { hda * 0.5 } else { (1.0 - hda.cos()) / hda.sin() };
        let mut kappa = (4.0 / 3.0 * hda).abs();
        if da < 0.0 {
            kappa = -kappa;
        }
        let (mut p, mut tangent) = ([0f32; 2], [0f32; 2]);
        for i in 0..=divisions {
            let a = a1 + da * (i as f32 / divisions as f32);
            (dx, dy) = (a.cos(), a.sin());
            let [x, y] = point(&t, dx * rx, dy * ry);
            let (vx, vy) = (-dy * rx * kappa, dx * ry * kappa);
            let tan = [vx * t[0] + vy * t[2], vx * t[1] + vy * t[3]];
            if i > 0 {
                self.curve_to([p[0] + tangent[0], p[1] + tangent[1]], [x - tan[0], y - tan[1]], [x, y]);
            }
            (p, tangent) = ([x, y], tan);
        }
    }

    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32) {
        let (kx, ky) = (rx * KAPPA90, ry * KAPPA90);
        self.points.clear();
        self.move_to(cx + rx, cy);
        self.curve_to([cx + rx, cy + ky], [cx + kx, cy + ry], [cx, cy + ry]);
        self.curve_to([cx - kx, cy + ry], [cx - rx, cy + ky], [cx - rx, cy]);
        self.curve_to([cx - rx, cy - ky], [cx - kx, cy - ry], [cx, cy - ry]);
        self.curve_to([cx + kx, cy - ry], [cx + rx, cy - ky], [cx + rx, cy]);
        self.add_path(true);
        self.add_shape();
    }

    fn rect(&mut self, [x, y, w, h]: [f32; 4], mut rx: f32, mut ry: f32) {
        if rx < 0.0 && ry > 0.0 {
            rx = ry;
        }
        if ry < 0.0 && rx > 0.0 {
            ry = rx;
        }
        rx = rx.max(0.0).min(w / 2.0);
        ry = ry.max(0.0).min(h / 2.0);
        if w == 0.0 || h == 0.0 {
            return;
        }
        self.points.clear();
        if rx < 0.00001 || ry < 0.0001 {
            self.move_to(x, y);
            self.line_to(x + w, y);
            self.line_to(x + w, y + h);
            self.line_to(x, y + h);
        } else {
            let (kx, ky) = (rx * (1.0 - KAPPA90), ry * (1.0 - KAPPA90));
            self.move_to(x + rx, y);
            self.line_to(x + w - rx, y);
            self.curve_to([x + w - kx, y], [x + w, y + ky], [x + w, y + ry]);
            self.line_to(x + w, y + h - ry);
            self.curve_to([x + w, y + h - ky], [x + w - kx, y + h], [x + w - rx, y + h]);
            self.line_to(x + rx, y + h);
            self.curve_to([x + kx, y + h], [x, y + h - ky], [x, y + h - ry]);
            self.line_to(x, y + ry);
            self.curve_to([x, y + ky], [x + kx, y], [x + rx, y]);
        }
        self.add_path(true);
        self.add_shape();
    }

    /// The path and the basic shapes; `own` has the attributes only they know.
    fn shape_element(&mut self, tag: &str, own: &[(&str, &str)]) {
        let get = |name: &str| own.iter().rev().find(|a| a.0 == name).map(|a| a.1);
        let [x0, y0, w, h] = self.view;
        let length = self.view_length();
        let value =
            |p: &Self, name: &str, origin: f32, length: f32| get(name).map_or(0.0, |s| p.coordinate(s, origin, length));
        match tag {
            "path" => {
                if let Some(d) = get("d") {
                    self.path(d);
                }
                self.add_shape();
            }
            "rect" => {
                let at = [
                    value(self, "x", x0, w),
                    value(self, "y", y0, h),
                    value(self, "width", 0.0, w),
                    value(self, "height", 0.0, h),
                ];
                // -1 marks a radius that isn't set.
                let rx = if get("rx").is_some() { value(self, "rx", 0.0, w).abs() } else { -1.0 };
                let ry = if get("ry").is_some() { value(self, "ry", 0.0, h).abs() } else { -1.0 };
                self.rect(at, rx, ry);
            }
            "circle" | "ellipse" => {
                let (cx, cy) = (value(self, "cx", x0, w), value(self, "cy", y0, h));
                let r = value(self, "r", 0.0, length).abs();
                let (mut rx, mut ry) = (value(self, "rx", 0.0, w).abs(), value(self, "ry", 0.0, h).abs());
                if tag == "circle" {
                    (rx, ry) = (r, r);
                }
                if rx > 0.0 && ry > 0.0 {
                    self.ellipse(cx, cy, rx, ry);
                }
            }
            "line" => {
                self.points.clear();
                self.move_to(value(self, "x1", x0, w), value(self, "y1", y0, h));
                self.line_to(value(self, "x2", x0, w), value(self, "y2", y0, h));
                self.add_path(false);
                self.add_shape();
            }
            "polyline" | "polygon" => {
                self.points.clear();
                let mut items = PathItems { rest: get("points").unwrap_or_default() };
                let mut first = None;
                while let Some(item) = items.next(false) {
                    let v = if let Item::Number(v) = item { v } else { 0.0 };
                    match first.take() {
                        None => first = Some(v),
                        Some(x) if self.points.is_empty() => self.move_to(x, v),
                        Some(x) => self.line_to(x, v),
                    }
                }
                self.add_path(tag == "polygon");
                self.add_shape();
            }
            _ => {}
        }
    }

    fn svg_element(&mut self, own: &[(&str, &str)]) {
        for &(name, value) in own {
            match name {
                "width" => self.size[0] = self.coordinate(value, 0.0, 0.0),
                "height" => self.size[1] = self.coordinate(value, 0.0, 0.0),
                "viewBox" => {
                    let space = |c: char| c.is_ascii_whitespace() || matches!(c, '%' | ',');
                    for (v, s) in self.view.iter_mut().zip(value.split(space).filter(|s| !s.is_empty())) {
                        *v = parse_number(s).0;
                    }
                }
                "preserveAspectRatio" if value.contains("none") => self.align_type = AlignType::None,
                "preserveAspectRatio" => {
                    for (align, axis) in self.align.iter_mut().zip(["x", "y"]) {
                        let how = [("Min", Align::Min), ("Mid", Align::Mid), ("Max", Align::Max)];
                        if let Some(found) = how.iter().find(|h| value.contains(&format!("{axis}{}", h.0))) {
                            *align = found.1;
                        }
                    }
                    self.align_type = if value.contains("slice") { AlignType::Slice } else { AlignType::Meet };
                }
                _ => {}
            }
        }
    }

    fn gradient_element(&mut self, radial: bool, all: &[(&str, &str)]) {
        let half = percent(50.0);
        let mut g = GradientData {
            id: String::new(),
            reference: String::new(),
            radial,
            user_space: false,
            at: if radial {
                [half, half, half, percent(0.0)]
            } else {
                [percent(0.0), percent(0.0), percent(100.0), percent(0.0)]
            },
            xform: IDENTITY,
            stops: Vec::new(),
        };
        for &(name, value) in all {
            if name == "id" {
                g.id = value.to_owned();
            } else if !self.attribute(name, value) {
                let place = match (radial, name) {
                    (true, "cx") | (false, "x1") => 0,
                    (true, "cy") | (false, "y1") => 1,
                    (true, "r") | (false, "x2") => 2,
                    (false, "y2") => 3,
                    _ => 4,
                };
                if let Some(c) = g.at.get_mut(place) {
                    *c = parse_coordinate(value);
                }
                match name {
                    "gradientUnits" => g.user_space = value != "objectBoundingBox",
                    "gradientTransform" => g.xform = parse_transform(value),
                    "xlink:href" => g.reference = value.chars().skip(1).collect(),
                    _ => {}
                }
            }
        }
        // As with paths, the newest comes first.
        self.gradients.insert(0, g);
    }

    fn stop_element(&mut self, all: &[(&str, &str)]) {
        if let Some(a) = self.attributes.last_mut() {
            (a.stop_offset, a.stop_color, a.stop_opacity) = (0.0, 0, 1.0);
        }
        for (name, value) in all {
            self.attribute(name, value);
        }
        let (Some(a), Some(g)) = (self.attributes.last(), self.gradients.first_mut()) else { return };
        let i = g.stops.iter().position(|s| a.stop_offset < s.1).unwrap_or(g.stops.len());
        g.stops.insert(i, (a.stop_color | ((a.stop_opacity * 255.0) as u32) << 24, a.stop_offset));
    }

    fn element(&mut self, node: roxmltree::Node<'_, '_>, defs: bool, depth: u32) {
        if depth > 100 {
            return;
        }
        let svg = node.tag_name().namespace().is_none_or(|n| n == "http://www.w3.org/2000/svg");
        let tag = if svg { node.tag_name().name() } else { "" };
        let all: Vec<(&str, &str)> = node
            .attributes()
            .filter_map(|a| match a.namespace() {
                None => Some((a.name(), a.value())),
                Some("http://www.w3.org/1999/xlink") if a.name() == "href" => Some(("xlink:href", a.value())),
                Some(_) => None,
            })
            .collect();
        let (mut inner, mut group) = (defs, false);
        match tag {
            "linearGradient" => self.gradient_element(false, &all),
            "radialGradient" => self.gradient_element(true, &all),
            "stop" => self.stop_element(&all),
            // Nothing but gradients counts in there.
            _ if defs => {}
            "defs" => inner = true,
            "svg" => {
                let own: Vec<_> = all.iter().filter(|a| !self.attribute(a.0, a.1)).copied().collect();
                self.svg_element(&own);
            }
            "g" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" => {
                let copy = self.attributes.last().cloned();
                self.attributes.extend(copy);
                let own: Vec<_> = all.iter().filter(|a| !self.attribute(a.0, a.1)).copied().collect();
                group = tag == "g";
                if !group {
                    self.shape_element(tag, &own);
                    self.attributes.pop();
                }
            }
            _ => {}
        }
        for child in node.children().filter(roxmltree::Node::is_element) {
            self.element(child, inner, depth + 1);
        }
        if group {
            self.attributes.pop();
        }
    }

    /// The box of a shape in its own space, for gradients that go by it.
    fn local_bounds(p: &Pending) -> [f32; 4] {
        let inv = inverse(&p.xform);
        let local = p.shape.paths.iter().map(|path| path.points.iter().map(|q| point(&inv, q[0], q[1])).collect());
        bounds(local.collect::<Vec<Vec<[f32; 2]>>>().iter().map(Vec::as_slice))
    }

    fn gradient(&self, id: &str, p: &Pending) -> Paint {
        let find = |id: &str| self.gradients.iter().find(|g| g.id == id).filter(|_| !id.is_empty());
        let Some(data) = find(id) else { return Paint::None };
        let mut with_stops = Some(data);
        for _ in 0..32 {
            match with_stops {
                Some(g) if g.stops.is_empty() => with_stops = find(&g.reference),
                _ => break,
            }
        }
        let Some(stops) = with_stops.map(|g| g.stops.clone()).filter(|s| !s.is_empty()) else { return Paint::None };
        let [ox, oy, sw, sh] = if data.user_space {
            self.view
        } else {
            let b = Self::local_bounds(p);
            [b[0], b[1], b[2] - b[0], b[3] - b[1]]
        };
        let sl = (sw * sw + sh * sh).sqrt() / 2f32.sqrt();
        let [a, b, c, d] = data.at;
        let (x1, y1) = (self.pixels(a, ox, sw), self.pixels(b, oy, sh));
        let xform = if data.radial {
            let r = self.pixels(c, 0.0, sl);
            [r, 0.0, 0.0, r, x1, y1]
        } else {
            let (dx, dy) = (self.pixels(c, ox, sw) - x1, self.pixels(d, oy, sh) - y1);
            [dy, -dx, dx, dy, x1, y1]
        };
        let xform = multiply(&multiply(&xform, &data.xform), &p.xform);
        Paint::Gradient(Gradient { radial: data.radial, xform, stops })
    }

    /// Finds the gradients and brings all to the picture's size (`nsvg__scaleToViewbox`).
    fn finish(mut self) -> Svg {
        let mut shapes: Vec<Shape> = Vec::new();
        for p in &self.shapes {
            let mut shape = p.shape.clone();
            if let Some(u) = &p.fill_url {
                shape.fill = self.gradient(u, p);
            }
            if let Some(u) = &p.stroke_url {
                shape.stroke = self.gradient(u, p);
            }
            shapes.push(shape);
        }
        // Guess the size from the shapes where the file doesn't say.
        let b = bounds(shapes.iter().flat_map(|s| &s.paths).map(|p| p.points.as_slice()));
        for axis in 0..2 {
            let [low, high] = if axis == 0 { [b[0], b[2]] } else { [b[1], b[3]] };
            let (origin, view) = self.view.split_at_mut(2);
            let (Some(o), Some(v), Some(size)) = (origin.get_mut(axis), view.get_mut(axis), self.size.get_mut(axis))
            else {
                continue;
            };
            if *v == 0.0 {
                if *size > 0.0 {
                    *v = *size;
                } else {
                    (*o, *v) = (low, high - low);
                }
            }
            if *size == 0.0 {
                *size = *v;
            }
        }
        let [x0, y0, vw, vh] = self.view;
        let [w, h] = self.size;
        let (mut tx, mut ty) = (-x0, -y0);
        let mut sx = if vw > 0.0 { w / vw } else { 0.0 };
        let mut sy = if vh > 0.0 { h / vh } else { 0.0 };
        if self.align_type != AlignType::None {
            let s = if self.align_type == AlignType::Meet { sx.min(sy) } else { sx.max(sy) };
            (sx, sy) = (s, s);
            let align = |content: f32, container: f32, how: Align| match how {
                Align::Min => 0.0,
                Align::Max => container - content,
                Align::Mid => (container - content) * 0.5,
            };
            tx += align(vw * sx, w, self.align[0]) / sx;
            ty += align(vh * sy, h, self.align[1]) / sy;
        }
        let average = (sx + sy) / 2.0;
        for shape in &mut shapes {
            for p in shape.paths.iter_mut().flat_map(|p| &mut p.points) {
                *p = [(p[0] + tx) * sx, (p[1] + ty) * sy];
            }
            for paint in [&mut shape.fill, &mut shape.stroke] {
                if let Paint::Gradient(g) = paint {
                    let moved = multiply(&g.xform, &[1.0, 0.0, 0.0, 1.0, tx, ty]);
                    g.xform = inverse(&multiply(&moved, &[sx, 0.0, 0.0, sy, 0.0, 0.0]));
                }
            }
            shape.style.width *= average;
            shape.style.dash_offset *= average;
            shape.style.dashes.iter_mut().for_each(|d| *d *= average);
        }
        Svg { width: w, height: h, shapes }
    }
}

/// The box around curves, from their ends and where they turn (`nsvg__curveBounds`).
fn bounds<'a>(paths: impl Iterator<Item = &'a [[f32; 2]]>) -> [f32; 4] {
    const EPSILON: f64 = 1e-12;
    let mut out: Option<[f32; 4]> = None;
    let mut add = |p: [f32; 2]| {
        out = Some(match out {
            None => [p[0], p[1], p[0], p[1]],
            Some(o) => [o[0].min(p[0]), o[1].min(p[1]), o[2].max(p[0]), o[3].max(p[1])],
        });
    };
    for q in paths.flat_map(|p| p.windows(4).step_by(3)) {
        let &[v0, v1, v2, v3] = q else { continue };
        add(v0);
        add(v3);
        for axis in 0..2 {
            let get = |v: [f32; 2]| f64::from(if axis == 0 { v[0] } else { v[1] });
            let (p0, p1, p2, p3) = (get(v0), get(v1), get(v2), get(v3));
            let a = -3.0 * p0 + 9.0 * p1 - 9.0 * p2 + 3.0 * p3;
            let b = 6.0 * p0 - 12.0 * p1 + 6.0 * p2;
            let c = 3.0 * p1 - 3.0 * p0;
            let d = b * b - 4.0 * c * a;
            let roots = if a.abs() < EPSILON {
                [-c / b, -1.0]
            } else {
                [(-b + d.sqrt()) / (2.0 * a), (-b - d.sqrt()) / (2.0 * a)]
            };
            // What isn't a number is in no range.
            for t in roots.into_iter().filter(|t| *t > EPSILON && *t < 1.0 - EPSILON) {
                let i = 1.0 - t;
                let v = (i * i * i * p0 + 3.0 * i * i * t * p1 + 3.0 * i * t * t * p2 + t * t * t * p3) as f32;
                add(if axis == 0 { [v, v0[1]] } else { [v0[0], v] });
            }
        }
    }
    out.unwrap_or_default()
}

impl Svg {
    /// Reads a picture; sizes in real units are turned into pixels at 96 to the inch.
    pub fn parse(text: &str) -> Option<Svg> {
        let options = roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
        let doc = roxmltree::Document::parse_with_options(text, options).ok()?;
        let mut parser = Parser::new(96.0);
        parser.element(doc.root_element(), false, 0);
        Some(parser.finish())
    }
}
