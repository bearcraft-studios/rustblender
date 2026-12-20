// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Values with their units: as text, and units in typed text as factors.
//!
//! Ported from blenkernel/intern/unit.cc (v5.3.1), and from blenlib the digits of a number.

use super::units_table as table;
use dna::UnitSettings;

/// Not translated into for common use.
pub(super) const SUPPRESS: u8 = 1;
/// Shown from a tenth of it on: 0.1 mm instead of 100 um.
pub(super) const TENTH: u8 = 2;
pub(super) const CASE_SENSITIVE: u8 = 4;
/// Stands right behind the number.
pub(super) const NO_SPACE: u8 = 8;

/// `bUnitDef`; texts it doesn't have are empty.
#[derive(Debug)]
pub struct Unit {
    pub name: &'static str,
    pub plural: &'static str,
    /// What is shown.
    pub short: &'static str,
    /// `short` in letters every keyboard has.
    pub alt: &'static str,
    pub display: &'static str,
    pub identifier: &'static str,
    pub scalar: f64,
    pub bias: f64,
    pub flag: u8,
}

/// `bUnitCollection`.
#[derive(Debug)]
pub struct Collection {
    /// The unit meant when none is given.
    pub base: usize,
    pub units: &'static [Unit],
}

/// `B_UNIT_*`, the upper part of a property's subtype.
pub mod kind {
    pub const NONE: i32 = 0;
    pub const LENGTH: i32 = 1;
    pub const AREA: i32 = 2;
    pub const VOLUME: i32 = 3;
    pub const MASS: i32 = 4;
    pub const ROTATION: i32 = 5;
    pub const TIME: i32 = 6;
    pub const TIME_ABSOLUTE: i32 = 7;
    pub const VELOCITY: i32 = 8;
    pub const ACCELERATION: i32 = 9;
    pub const CAMERA: i32 = 10;
    pub const POWER: i32 = 11;
    pub const TEMPERATURE: i32 = 12;
    pub const WAVELENGTH: i32 = 13;
    pub const COLOR_TEMPERATURE: i32 = 14;
    pub const FREQUENCY: i32 = 15;
}

/// `USER_UNIT_*`.
pub mod system {
    pub const NONE: i32 = 0;
    pub const METRIC: i32 = 1;
    pub const IMPERIAL: i32 = 2;
}

const ADAPTIVE: i32 = 0xFF;
const OPT_SPLIT: i16 = 1;
const ROT_RADIANS: i32 = 2;
const EPS: f64 = 0.001;

/// `unit_get_system`.
#[must_use]
pub fn collection(system: i32, kind: i32) -> Option<&'static Collection> {
    static NATURAL_ROT: Collection = table::NATURAL_ROT;
    static NATURAL_TIME: Collection = table::NATURAL_TIME;
    static METRIC: [Collection; 8] = [
        table::METRIC_LEN,
        table::METRIC_AREA,
        table::METRIC_VOL,
        table::METRIC_MASS,
        table::METRIC_VEL,
        table::METRIC_ACL,
        table::METRIC_TEMP,
        table::DUMMY,
    ];
    static IMPERIAL: [Collection; 8] = [
        table::IMPERIAL_LEN,
        table::IMPERIAL_AREA,
        table::IMPERIAL_VOL,
        table::IMPERIAL_MASS,
        table::IMPERIAL_VEL,
        table::IMPERIAL_ACL,
        table::IMPERIAL_TEMP,
        table::DUMMY,
    ];
    static OTHER: [Collection; 5] =
        [table::CAMERA_LEN, table::POWER, table::WAVELENGTH_LEN, table::COLOR_TEMP, table::FREQUENCY];
    match kind {
        kind::ROTATION => return Some(&NATURAL_ROT),
        kind::TIME | kind::TIME_ABSOLUTE => return Some(&NATURAL_TIME),
        _ => {}
    }
    let of = match system {
        system::METRIC => &METRIC,
        system::IMPERIAL => &IMPERIAL,
        _ => return None,
    };
    let (all, i): (&'static [Collection], usize) = match kind {
        kind::LENGTH => (of, 0),
        kind::AREA => (of, 1),
        kind::VOLUME => (of, 2),
        kind::MASS => (of, 3),
        kind::VELOCITY => (of, 4),
        kind::ACCELERATION => (of, 5),
        kind::TEMPERATURE => (of, 6),
        kind::CAMERA => (&OTHER, 0),
        kind::POWER => (&OTHER, 1),
        kind::WAVELENGTH => (&OTHER, 2),
        kind::COLOR_TEMPERATURE => (&OTHER, 3),
        kind::FREQUENCY => (&OTHER, 4),
        _ => return None,
    };
    all.get(i)
}

impl Collection {
    /// `unit_default`, by its place.
    fn default(&self) -> &'static Unit {
        self.units.get(self.base).unwrap_or(&DUMMY)
    }

    /// `unit_best_fit`: the place of the biggest unit that fits into the value.
    fn best_fit(&self, value: f64, start: usize) -> usize {
        let fits = |u: &Unit| {
            let share = if u.flag & TENTH != 0 { 0.1 } else { 1.0 };
            u.flag & SUPPRESS == 0 && value.abs() >= u.scalar * (share - EPS)
        };
        let found = self.units.iter().skip(start).position(fits);
        found.map_or(self.base, |i| i + start)
    }
}

static DUMMY: Unit =
    Unit { name: "", plural: "", short: "", alt: "", display: "", identifier: "", scalar: 1.0, bias: 0.0, flag: 0 };

/// `PreferredUnits`.
#[derive(Clone, Copy, Debug)]
pub struct Preferred {
    pub system: i32,
    pub rotation: i32,
    pub length: i32,
    pub mass: i32,
    pub time: i32,
    pub temperature: i32,
}

impl Preferred {
    /// `preferred_units_from_UnitSettings`.
    #[must_use]
    pub fn new(s: &UnitSettings) -> Preferred {
        let of = |v: i8| i32::from(v as u8);
        Preferred {
            system: of(s.system),
            rotation: of(s.system_rotation),
            length: of(s.length_unit),
            mass: of(s.mass_unit),
            time: of(s.time_unit),
            temperature: of(s.temperature_unit),
        }
    }

    /// The unit by the size of the value, as `BKE_unit_value_as_string_adaptive` has it.
    #[must_use]
    pub fn adaptive(system: i32) -> Preferred {
        Preferred { system, rotation: 0, length: ADAPTIVE, mass: ADAPTIVE, time: ADAPTIVE, temperature: ADAPTIVE }
    }

    fn chosen(&self, kind: i32) -> Option<i32> {
        match kind {
            kind::LENGTH | kind::AREA | kind::VOLUME => Some(self.length),
            kind::MASS => Some(self.mass),
            kind::TIME => Some(self.time),
            kind::TEMPERATURE => Some(self.temperature),
            _ => None,
        }
    }

    /// `is_unit_adaptive`.
    #[must_use]
    pub fn is_adaptive(&self, kind: i32) -> bool {
        self.chosen(kind) == Some(ADAPTIVE)
    }

    /// `get_preferred_display_unit_index_if_used`.
    #[must_use]
    pub fn index(&self, kind: i32) -> Option<usize> {
        let units = collection(self.system, kind)?.units;
        if self.is_adaptive(kind) {
            return None;
        }
        if kind == kind::ROTATION {
            return match self.rotation {
                0 => Some(0),
                ROT_RADIANS => Some(3),
                _ => None,
            };
        }
        self.chosen(kind).map(|i| (i.max(0) as usize).min(units.len().saturating_sub(1)))
    }

    /// `get_preferred_display_unit_if_used`.
    #[must_use]
    pub fn unit(&self, kind: i32) -> Option<&'static Unit> {
        collection(self.system, kind)?.units.get(self.index(kind)?)
    }
}

/// `integer_digits_d`.
#[must_use]
pub fn integer_digits(v: f64) -> i32 {
    if v == 0.0 { 0 } else { v.abs().log10().floor() as i32 + 1 }
}

/// `unit_as_string`.
fn one(value: f64, mut prec: i32, varies: bool, unit: &Unit, suffix: bool) -> String {
    let v = value / unit.scalar - unit.bias;
    if varies {
        prec = prec.saturating_sub(integer_digits(v));
    }
    let prec = prec.clamp(0, 6) as usize;
    let mut s = format!("{v:.prec$}");
    if prec > 0 && varies {
        let digits = s.trim_end_matches('0');
        s.truncate(digits.strip_suffix('.').unwrap_or(digits).len().max(1));
    }
    if suffix {
        if unit.flag & NO_SPACE == 0 {
            s.push(' ');
        }
        s.push_str(unit.short);
    }
    s
}

/// `unit_as_string_split_pair`: in two units, none when the second isn't smaller.
fn pair(value: f64, prec: i32, varies: bool, of: &Collection, main: Option<usize>) -> Option<String> {
    let a = main.unwrap_or_else(|| of.best_fit(value, 0));
    let unit_a = of.units.get(a)?;
    let value_a = (value / unit_a.scalar).trunc() * unit_a.scalar;
    let value_b = value - value_a;
    let b = of.best_fit(value_b, a);
    let unit_b = of.units.get(b)?;
    if b <= a {
        return None;
    }
    let first = one(value_a, prec, true, unit_a, true);
    let mut prec = prec;
    if varies {
        prec -= integer_digits(value_a / unit_b.scalar) - integer_digits(value_b / unit_b.scalar);
        prec = prec.max(0);
    }
    Some(format!("{first} {}", one(value_b, prec, varies, unit_b, true)))
}

/// `unit_as_string_main`. A negative precision means a fixed number of places.
#[must_use]
pub fn text_in(value: f64, prec: i32, kind: i32, split: bool, suffix: bool, units: &Preferred) -> String {
    static NONE: Collection = table::DUMMY;
    let found = collection(units.system, kind);
    let main = found.and_then(|_| units.index(kind));
    let of = found.unwrap_or(&NONE);
    let (prec, varies) = (prec.abs(), prec >= 0);
    let splits = matches!(kind, kind::LENGTH | kind::MASS | kind::TIME | kind::CAMERA | kind::WAVELENGTH);
    if split
        && splits
        && let Some(s) = pair(value, prec, varies, of, main)
    {
        return s;
    }
    let unit = match main {
        Some(i) => of.units.get(i),
        None if value == 0.0 => Some(of.default()),
        None => of.units.get(of.best_fit(value, 0)),
    };
    one(value, prec, varies, unit.unwrap_or(&DUMMY), suffix)
}

/// `BKE_unit_value_as_string`.
#[must_use]
pub fn text(value: f64, prec: i32, kind: i32, settings: &UnitSettings, suffix: bool) -> String {
    text_in(value, prec, kind, settings.flag & OPT_SPLIT != 0, suffix, &Preferred::new(settings))
}

/// `BKE_unit_value_scale`: a value of the scene in real units.
#[must_use]
pub fn scaled(settings: &UnitSettings, kind: i32, value: f64) -> f64 {
    if i32::from(settings.system) == system::NONE {
        return value;
    }
    let scale = f64::from(settings.scale_length);
    match kind {
        kind::LENGTH | kind::VELOCITY | kind::ACCELERATION => value * scale,
        kind::AREA | kind::POWER => value * scale.powi(2),
        kind::VOLUME | kind::MASS => value * scale.powi(3),
        _ => value,
    }
}

/// `BKE_unit_closest_scalar`.
#[must_use]
pub fn closest_scalar(value: f64, system: i32, kind: i32) -> Option<f64> {
    let of = collection(system, kind)?;
    of.units.get(of.best_fit(value, 0)).map(|u| u.scalar)
}

/// `BKE_unit_base_scalar`.
#[must_use]
pub fn base_scalar(system: i32, kind: i32) -> f64 {
    collection(system, kind).map_or(1.0, |c| c.default().scalar)
}

/// `BKE_unit_apply_preferred_unit`: a number typed without a unit.
#[must_use]
pub fn in_preferred(settings: &UnitSettings, kind: i32, value: f64) -> f64 {
    let units = Preferred::new(settings);
    match units.unit(kind) {
        Some(u) => value * u.scalar + u.bias,
        None => value * base_scalar(units.system, kind),
    }
}

/// `isalpha_or_utf8`.
fn is_letter(c: Option<&u8>) -> bool {
    c.is_some_and(|c| *c >= 128 || c.is_ascii_alphabetic())
}

/// `unit_find_str`: where a unit's name stands by itself.
fn find(text: &[u8], name: &str, case_sensitive: bool) -> Option<usize> {
    let name = name.as_bytes();
    if name.is_empty() {
        return None;
    }
    let same = |w: &[u8]| if case_sensitive { w == name } else { w.eq_ignore_ascii_case(name) };
    let mut from = 0;
    loop {
        let rest = text.get(from..)?;
        let at = from + rest.windows(name.len()).position(same)?;
        // The character before, whole: any byte of one that isn't ASCII is over 127.
        let before = if at == from { None } else { text.get(at - 1) };
        if !is_letter(before) && !is_letter(text.get(at + name.len())) {
            return Some(at);
        }
        from = at + 1;
        while is_letter(text.get(from)) {
            from += 1;
        }
    }
}

fn is_op(c: u8) -> bool {
    matches!(c, b'+' | b'-' | b'*' | b'/' | b'|' | b'&' | b'~' | b'<' | b'>' | b'^' | b'!' | b'=' | b'%')
}

/// `unit_distribute_negatives`: "-1m50cm" is "-(1m50cm)".
fn distribute_negatives(s: &mut Vec<u8>) {
    let mut at = 0;
    loop {
        // `find_next_negative`.
        let next = loop {
            let Some(i) = s.get(at..).and_then(|r| r.iter().position(|c| *c == b'-')).map(|i| i + at) else { return };
            if i != 0 && matches!(s.get(i - 1), Some(b'e' | b'E')) {
                at = i + 1;
                continue;
            }
            break if s.get(i + 1) == Some(&b' ') { i + 2 } else { i + 1 };
        };
        s.insert(next, b'(');
        let mut start = next + 1;
        while s.get(start).is_some_and(|c| matches!(c, b' ' | b'+' | b'-' | b'~')) {
            start += 1;
        }
        let end = next_op(s, start);
        s.insert(end, b')');
        at = end + 1;
    }
}

/// `find_next_op`.
fn next_op(s: &[u8], start: usize) -> usize {
    for i in start..s.len() {
        if !s.get(i).is_some_and(|c| is_op(*c)) {
            continue;
        }
        if start == 0 || i == start {
            return i;
        }
        let (before, after) = (s.get(i - 1), s.get(i + 1));
        let speed = s.get(i) == Some(&b'/')
            && matches!(before, Some(b't' | b'T' | b'm' | b'M'))
            && matches!(after, Some(b's' | b'S'));
        if speed || matches!(before, Some(b'e' | b'E')) {
            continue;
        }
        return if before == Some(&b' ') { i - 1 } else { i };
    }
    s.len()
}

/// C's `%.9g`.
fn short_number(v: f64) -> String {
    let s = format!("{v:.8e}");
    let Some((digits, power)) = s.split_once('e') else { return s };
    let power: i32 = power.parse().unwrap_or(0);
    let trim =
        |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s.into() };
    if (-4..9).contains(&power) {
        return trim(&format!("{v:.*}", (8 - power) as usize));
    }
    let sign = if power < 0 { '-' } else { '+' };
    format!("{}e{sign}{:02}", trim(digits), power.abs())
}

/// `unit_scale_str`: one unit's name becomes its factor; where the text goes on.
fn scale_one(s: &mut Vec<u8>, from: usize, scale: f64, unit: &Unit, name: &str, case: bool) -> Option<usize> {
    let mut at = from + find(s.get(from..)?, name, case)?;
    if unit.bias != 0.0 {
        let stops = |c: &u8| is_op(*c) || matches!(c, b'(' | b' ' | b')');
        let start = s.get(from..at)?.iter().rposition(stops).map_or(from, |i| from + i + 1);
        s.insert(start, b'(');
        at += 1;
        let digit = |c: &u8| matches!(c, b'0'..=b'9' | b'e' | b'E' | b'.');
        let end = (start + 2..s.len()).find(|i| !s.get(*i).is_some_and(digit)).unwrap_or(s.len()).min(at);
        let bias = format!("+{})", short_number(unit.bias));
        s.splice(end..end, bias.bytes());
        at += bias.len();
    }
    let factor = format!("*{}#", short_number(unit.scalar / scale));
    let end = (at + name.len()).min(s.len());
    s.splice(at..end, factor.bytes());
    Some(at + factor.len())
}

/// `unit_replace`.
fn replace(s: &mut Vec<u8>, from: usize, scale: f64, unit: &Unit) -> Option<usize> {
    let case = unit.flag & CASE_SENSITIVE != 0;
    let mut at = from;
    for (name, case) in [(unit.short, case), (unit.plural, false), (unit.alt, case), (unit.name, false)] {
        at = scale_one(s, at, scale, unit, name, case).unwrap_or(at);
    }
    (at != from).then_some(at)
}

fn has(s: &[u8], unit: &Unit) -> bool {
    let case = unit.flag & CASE_SENSITIVE != 0;
    [(unit.short, case), (unit.plural, false), (unit.alt, case), (unit.name, false)]
        .iter()
        .any(|(name, case)| find(s, name, *case).is_some())
}

/// `BKE_unit_replace_string`: a typed text with factors for its units. `before` is the text that
/// was there, whose unit counts when the new one has none.
#[must_use]
pub fn with_factors(text: &str, before: &str, scale: f64, system: i32, kind: i32) -> String {
    let Some(of) = collection(system, kind) else { return text.to_owned() };
    let mut s = text.as_bytes().to_vec();
    distribute_negatives(&mut s);
    let in_text = |t: &[u8]| of.units.iter().find(|u| has(t, u));
    let default = in_text(&s).or_else(|| in_text(before.as_bytes())).unwrap_or_else(|| of.default());
    let scale = scale * default.scalar;
    s.insert(0, b'(');
    s.extend(format!(")*{}", short_number(default.scalar)).bytes());
    for unit in of.units {
        while replace(&mut s, 0, scale, unit).is_some() {}
    }
    for other in [system::NONE, system::METRIC, system::IMPERIAL] {
        let Some(units) = collection(other, kind).filter(|_| other != system) else { continue };
        for unit in units.units {
            let mut at = 0;
            while let Some(next) = replace(&mut s, at, scale, unit) {
                at = next;
            }
        }
    }
    // `1*1# 3*100# * 3` is `1*1+ 3*100  * 3`.
    for i in 0..s.len() {
        if s.get(i) == Some(&b'#') {
            let next = s.get(i + 1..).and_then(|r| r.iter().find(|c| !matches!(c, b' ' | b'\t')));
            let joined = next.is_some_and(|c| is_op(*c) || matches!(c, b',' | b')'));
            if let Some(c) = s.get_mut(i) {
                *c = if joined { b' ' } else { b'+' };
            }
        }
    }
    String::from_utf8_lossy(&s).into_owned()
}

/// `BKE_unit_name_to_alt`: units in letters every keyboard has.
#[must_use]
pub fn keyboard_names(text: &str, system: i32, kind: i32) -> String {
    let mut rest = text;
    let mut out = String::new();
    for unit in collection(system, kind).map_or(&[][..], |c| c.units).iter().filter(|u| !u.alt.is_empty()) {
        if let Some(i) = find(rest.as_bytes(), unit.short, unit.flag & CASE_SENSITIVE != 0)
            && let (Some(before), Some(after)) = (rest.get(..i), rest.get(i + unit.short.len()..))
        {
            out.push_str(before);
            out.push_str(unit.alt);
            rest = after;
        }
    }
    out + rest
}
