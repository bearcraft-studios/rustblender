// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/fmodifier.cc (v5.3.1) and, for reading them,
// `BKE_fmodifiers_blend_read_data` of fcurve.cc.

//! F-Curve modifiers: what changes the time a curve is read at, or the value read.
//!
//! They belong to an F-Curve or to an NLA strip (and then work on the strip's time).

use crate::anim_enums::*;
use crate::fcurve::{FCurve, evaluate_fcurve_unmodified, fcurve_handles_recalc};
use crate::id_read::IdReader;
use crate::until_blenlib::is_eqt;
use blenlib::math_base::interpf;
use blenlib::noise::perlin_fbm;
use blenlib::noise_c::turbulence;
use blenlib::string_utils::uniquename;
use dna::{
    FCM_EnvelopeData, FMod_Cycles, FMod_FunctionGenerator, FMod_Limits, FMod_Noise, FMod_Smooth, FMod_Stepped,
    ListBase, str_of,
};
use std::f64::consts::{FRAC_PI_2, PI};

/// `FMod_Generator`: a polynomial of the time, its coefficients from the constant up (or factor
/// and constant of each bracket).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FModGenerator {
    pub coefficients: Vec<f32>,
    pub poly_order: i32,
    pub mode: i32,
    pub flag: i32,
}

/// `FMod_Envelope`: a band the curve is fitted into, by points over time.
#[derive(Clone, Default)]
pub struct FModEnvelope {
    pub data: Vec<FCM_EnvelopeData>,
    pub midval: f32,
    pub min: f32,
    pub max: f32,
}

/// A modifier's type and settings.
#[derive(Clone)]
pub enum FModifierData {
    /// A type this version does not know, or one without data.
    Unknown(i16),
    Generator(FModGenerator),
    FnGenerator(FMod_FunctionGenerator),
    Envelope(FModEnvelope),
    Cycles(FMod_Cycles),
    Noise(FMod_Noise),
    Limits(FMod_Limits),
    Stepped(FMod_Stepped),
    Smooth(FMod_Smooth),
}

impl std::fmt::Debug for FModifierData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (type {})", self.type_name(), self.kind())
    }
}

/// `FModifier`.
#[derive(Debug, Clone)]
pub struct FModifier {
    pub name: String,
    pub flag: i16,
    pub ui_expand_flag: i16,
    pub influence: f32,
    /// The range it works in, when restricted, and how long it takes to blend in and out.
    pub sfra: f32,
    pub efra: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub data: FModifierData,
}

/// `eFMI_Action_Types`: what a type of modifier does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActType {
    /// For modifiers that modify times.
    Extrapolation,
    /// For modifiers that change the results a little.
    ReplaceValues,
    /// For modifiers that make values of their own.
    GenerateCurve,
}

impl FModifierData {
    /// `eFModifier_Types`.
    #[must_use]
    pub fn kind(&self) -> i16 {
        match self {
            FModifierData::Unknown(t) => *t,
            FModifierData::Generator(_) => FMODIFIER_TYPE_GENERATOR,
            FModifierData::FnGenerator(_) => FMODIFIER_TYPE_FN_GENERATOR,
            FModifierData::Envelope(_) => FMODIFIER_TYPE_ENVELOPE,
            FModifierData::Cycles(_) => FMODIFIER_TYPE_CYCLES,
            FModifierData::Noise(_) => FMODIFIER_TYPE_NOISE,
            FModifierData::Limits(_) => FMODIFIER_TYPE_LIMITS,
            FModifierData::Stepped(_) => FMODIFIER_TYPE_STEPPED,
            FModifierData::Smooth(_) => FMODIFIER_TYPE_SMOOTH,
        }
    }

    /// The settings a new modifier of a type starts with (`FModifierTypeInfo::new_data`).
    #[must_use]
    pub fn new(kind: i16) -> Option<FModifierData> {
        Some(match kind {
            // Linear 0-1: gradient 1, no offset.
            FMODIFIER_TYPE_GENERATOR => FModifierData::Generator(FModGenerator {
                coefficients: vec![0.0, 1.0],
                poly_order: 1,
                ..FModGenerator::default()
            }),
            // Amplitude and phase multiplier at 1 so that something is generated.
            FMODIFIER_TYPE_FN_GENERATOR => FModifierData::FnGenerator(FMod_FunctionGenerator {
                amplitude: 1.0,
                phase_multiplier: 1.0,
                ..bytemuck::Zeroable::zeroed()
            }),
            FMODIFIER_TYPE_ENVELOPE => {
                FModifierData::Envelope(FModEnvelope { min: -1.0, max: 1.0, ..FModEnvelope::default() })
            }
            FMODIFIER_TYPE_CYCLES => FModifierData::Cycles(FMod_Cycles {
                before_mode: FCM_EXTRAPOLATE_CYCLIC,
                after_mode: FCM_EXTRAPOLATE_CYCLIC,
                ..bytemuck::Zeroable::zeroed()
            }),
            FMODIFIER_TYPE_NOISE => FModifierData::Noise(FMod_Noise {
                size: 1.0,
                strength: 1.0,
                phase: 1.0,
                lacunarity: 2.0,
                roughness: 0.5,
                ..bytemuck::Zeroable::zeroed()
            }),
            FMODIFIER_TYPE_LIMITS => FModifierData::Limits(bytemuck::Zeroable::zeroed()),
            FMODIFIER_TYPE_STEPPED => {
                FModifierData::Stepped(FMod_Stepped { step_size: 2.0, ..bytemuck::Zeroable::zeroed() })
            }
            FMODIFIER_TYPE_SMOOTH => FModifierData::Smooth(FMod_Smooth { sigma: 0.33, filter_width: 6 }),
            _ => return None,
        })
    }

    /// `FModifierTypeInfo::acttype`.
    #[must_use]
    pub fn acttype(&self) -> Option<ActType> {
        match self {
            FModifierData::Unknown(_) => None,
            FModifierData::Cycles(_) => Some(ActType::Extrapolation),
            FModifierData::Envelope(_) | FModifierData::Noise(_) | FModifierData::Smooth(_) => {
                Some(ActType::ReplaceValues)
            }
            FModifierData::Generator(_)
            | FModifierData::FnGenerator(_)
            | FModifierData::Limits(_)
            | FModifierData::Stepped(_) => Some(ActType::GenerateCurve),
        }
    }

    /// The name a new one gets.
    #[must_use]
    pub fn type_name(&self) -> &'static str {
        match self {
            FModifierData::Unknown(_) => "",
            FModifierData::Generator(_) => "Generator",
            FModifierData::FnGenerator(_) => "Built-In Function",
            FModifierData::Envelope(_) => "Envelope",
            FModifierData::Cycles(_) => "Cycles",
            FModifierData::Noise(_) => "Noise",
            FModifierData::Limits(_) => "Limits",
            FModifierData::Stepped(_) => "Stepped",
            FModifierData::Smooth(_) => "Smooth",
        }
    }

    /// `FMI_REQUIRES_ORIGINAL_DATA`: only works as the first of the stack.
    fn requires_original_data(&self) -> bool {
        matches!(self, FModifierData::Cycles(_) | FModifierData::Smooth(_))
    }

    /// `FModifierTypeInfo::evaluate_modifier_time`: the time to read the curve at.
    fn evaluate_time(&self, fcu: Option<&FCurve>, evaltime: f32, cycyofs: &mut f32) -> Option<f32> {
        match self {
            FModifierData::Cycles(d) => Some(cycles_time(d, fcu, evaltime, cycyofs)),
            FModifierData::Limits(d) => Some(limits_time(d, evaltime)),
            FModifierData::Stepped(d) => Some(stepped_time(d, evaltime)),
            _ => None,
        }
    }

    /// `FModifierTypeInfo::evaluate_modifier`: the new value.
    fn evaluate_value(&self, fcu: &FCurve, cvalue: f32, evaltime: f32, cycyofs: f32) -> Option<f32> {
        match self {
            FModifierData::Generator(d) => Some(generator_evaluate(d, cvalue, evaltime)),
            FModifierData::FnGenerator(d) => Some(fn_generator_evaluate(d, cvalue, evaltime)),
            FModifierData::Envelope(d) => Some(envelope_evaluate(d, cvalue, evaltime)),
            FModifierData::Cycles(_) => Some(cvalue + cycyofs),
            FModifierData::Noise(d) => Some(noise_evaluate(d, cvalue, evaltime)),
            FModifierData::Limits(d) => Some(limits_evaluate(d, cvalue)),
            FModifierData::Smooth(d) => Some(smooth_evaluate(d, fcu, cvalue, evaltime)),
            FModifierData::Stepped(_) | FModifierData::Unknown(_) => None,
        }
    }
}

// Generator.

impl FModGenerator {
    /// `fcm_generator_verify`: the coefficients fit the order.
    pub fn verify(&mut self) {
        let order = usize::try_from(self.poly_order).unwrap_or(0);
        match self.mode {
            FCM_GENERATOR_POLYNOMIAL => self.coefficients.resize(order + 1, 0.0),
            FCM_GENERATOR_POLYNOMIAL_FACTORISED => self.coefficients.resize(order * 2, 0.0),
            _ => {}
        }
    }
}

fn generator_evaluate(data: &FModGenerator, cvalue: f32, evaltime: f32) -> f32 {
    let value = match data.mode {
        FCM_GENERATOR_POLYNOMIAL => {
            let (mut value, mut power) = (0.0f32, 1.0f32);
            for c in &data.coefficients {
                value += c * power;
                power *= evaltime;
            }
            value
        }
        FCM_GENERATOR_POLYNOMIAL_FACTORISED => data
            .coefficients
            .as_chunks::<2>()
            .0
            .iter()
            .take(usize::try_from(data.poly_order).unwrap_or(0))
            .fold(1.0, |value, [a, b]| value * (a * evaltime + b)),
        _ => return cvalue,
    };
    if data.poly_order == 0 {
        cvalue
    } else if data.flag & FCM_GENERATOR_ADDITIVE != 0 {
        cvalue + value
    } else {
        value
    }
}

// Built-in function generator.

/// `sinc`: the normalized sine.
fn sinc(x: f64) -> f64 {
    if x.abs() < 0.0001 { 1.0 } else { (PI * x).sin() / (PI * x) }
}

/// `amplitude * fn(phase_multiplier * x + phase_offset) + value_offset`.
fn fn_generator_evaluate(data: &FMod_FunctionGenerator, cvalue: f32, evaltime: f32) -> f32 {
    let additive = data.flag & FCM_GENERATOR_ADDITIVE != 0;
    let arg = f64::from(data.phase_multiplier * evaltime + data.phase_offset);
    let result = match data.r#type {
        FCM_GENERATOR_FN_SIN => Some(arg.sin()),
        FCM_GENERATOR_FN_COS => Some(arg.cos()),
        FCM_GENERATOR_FN_SINC => Some(sinc(arg)),
        // Not on one of the discontinuities (90 degrees, 270 degrees...).
        FCM_GENERATOR_FN_TAN => (((arg - FRAC_PI_2) % PI).abs() >= f64::from(f32::EPSILON)).then(|| arg.tan()),
        FCM_GENERATOR_FN_LN => (arg > 1.0).then(|| arg.ln()),
        FCM_GENERATOR_FN_SQRT => (arg > 0.0).then(|| arg.sqrt()),
        _ => return cvalue,
    };
    match result {
        Some(r) => {
            let value = data.amplitude * (r as f32) + data.value_offset;
            if additive { cvalue + value } else { value }
        }
        // No value possible here.
        None if additive => cvalue,
        None => 0.0,
    }
}

// Envelope.

fn envelope_evaluate(env: &FModEnvelope, cvalue: f32, evaltime: f32) -> f32 {
    let (Some(first), Some(last)) = (env.data.first(), env.data.last()) else { return cvalue };
    // The band at this time, relative to the middle.
    let (min, max) = if first.time >= evaltime {
        (first.min, first.max)
    } else if last.time <= evaltime {
        (last.min, last.max)
    } else {
        let mut band = (0.0, 0.0);
        for w in env.data.windows(2) {
            if let [prev, next] = w
                && prev.time <= evaltime
                && next.time >= evaltime
            {
                let diff = next.time - prev.time;
                let afac = (evaltime - prev.time) / diff;
                let bfac = (next.time - evaltime) / diff;
                band = (bfac * prev.min + afac * next.min, bfac * prev.max + afac * next.max);
                break;
            }
        }
        band
    };
    // Map the reference range to the band.
    let fac = (cvalue - (env.midval + env.min)) / (env.max - env.min);
    min + fac * (max - min)
}

/// `BKE_fcm_envelope_find_index`: where a point at `frame` goes, and whether one is there already.
#[must_use]
pub fn fcm_envelope_find_index(array: &[FCM_EnvelopeData], frame: f32) -> (usize, bool) {
    find_by_time(array, frame, 0.0001, |p| p.time)
}

/// The binary search the keys of F-Curves and the points of envelopes share: the index to insert
/// at, and whether an element within `threshold` is there already. The ends are tried first.
pub(crate) fn find_by_time<T>(array: &[T], frame: f32, threshold: f32, time: impl Fn(&T) -> f32) -> (usize, bool) {
    let (Some(first), Some(last)) = (array.first(), array.last()) else { return (0, false) };
    let t = time(first);
    if is_eqt(frame, t, threshold) {
        return (0, true);
    }
    if frame < t {
        return (0, false);
    }
    let t = time(last);
    if is_eqt(frame, t, threshold) {
        return (array.len() - 1, true);
    }
    if frame > t {
        return (array.len(), false);
    }
    // `start..end` is what is left to look at: one more than the elements, as in the original, so
    // that the same elements are tried in the same order (it matters when several are in reach).
    let (mut start, mut end) = (0, array.len() + 1);
    while start < end {
        let mid = start + (end - 1 - start) / 2;
        let Some(t) = array.get(mid).map(&time) else { break };
        if is_eqt(frame, t, threshold) {
            return (mid, true);
        }
        if frame > t {
            start = mid + 1;
        } else {
            end = mid;
        }
    }
    (start, false)
}

// Cycles.

/// `fcm_cycles_time`: moves the time into the range of the keys. `cycyofs` is what to add to the
/// value afterwards, for cycles that go on from where the last one ended.
fn cycles_time(data: &FMod_Cycles, fcu: Option<&FCurve>, mut evaltime: f32, cycyofs: &mut f32) -> f32 {
    *cycyofs = 0.0;
    let Some(fcu) = fcu else { return evaltime };
    let (firstkey, lastkey) = match (fcu.bezt.as_slice(), fcu.fpt.as_slice()) {
        ([first, ..], _) => {
            let last = fcu.bezt.last().unwrap_or(first);
            ([first.vec[1][0], first.vec[1][1]], [last.vec[1][0], last.vec[1][1]])
        }
        ([], [first, ..]) => (first.vec, fcu.fpt.last().unwrap_or(first).vec),
        ([], []) => return evaltime,
    };

    // Does it do anything? Not in the range of the keys.
    let (after, mode, cycles, ofs) = if evaltime < firstkey[0] {
        (false, data.before_mode, data.before_cycles, firstkey[0])
    } else if evaltime > lastkey[0] {
        (true, data.after_mode, data.after_cycles, lastkey[0])
    } else {
        return evaltime;
    };
    if mode == FCM_EXTRAPOLATE_NONE {
        return evaltime;
    }

    // Period and height of a cycle.
    let cycdx = lastkey[0] - firstkey[0];
    let cycdy = lastkey[1] - firstkey[1];
    if cycdx == 0.0 {
        return evaltime;
    }

    // The number of the cycle. Needs to be a double to combat precision issues like #119360. With
    // floats it can happen that the cycle jumps to the next full number, while `cyct` is behind.
    let side = if after { 1.0 } else { -1.0 };
    let cycle = side * (f64::from(evaltime) - f64::from(ofs)) / f64::from(cycdx);
    // The time inside the cycle.
    let cyct = (evaltime - ofs) % cycdx;

    // Cyclic is off for this time? (0 cycles means infinitely many.)
    if cycles != 0 && cycle > f64::from(cycles) {
        return evaltime;
    }

    let offset = if mode == FCM_EXTRAPOLATE_CYCLIC_OFFSET {
        let n = (evaltime - ofs) / cycdx;
        (if after { n.ceil() } else { n.floor() }) * cycdy
    } else {
        0.0
    };

    let mirror = mode == FCM_EXTRAPOLATE_MIRROR;
    if cyct == 0.0 {
        // Special case for cycle start/end.
        let flip = mirror && (cycle as i32) % 2 != 0;
        evaltime = if after != flip { lastkey[0] } else { firstkey[0] };
    } else if mirror && ((cycle + 1.0) as i32) % 2 != 0 {
        // A mirrored odd cycle is played in reverse. For 'before' extrapolation, we need to flip in
        // a different way, otherwise values past the end of the curve get referenced (the rest of
        // the division is negative, with a different phase).
        evaltime = if after { lastkey[0] - cyct } else { firstkey[0] - cyct };
    } else {
        evaltime = firstkey[0] + cyct;
    }
    if evaltime < firstkey[0] {
        evaltime += cycdx;
    }

    *cycyofs = offset;
    evaltime
}

// Noise.

fn noise_evaluate(data: &FMod_Noise, cvalue: f32, evaltime: f32) -> f32 {
    let noise = if data.legacy_noise != 0 {
        // Deprecated, see #123875. 0.1 is passed as the 'z' value, otherwise evaluation fails for
        // size = phase = 1 with a whole frame.
        turbulence(data.size, [evaltime - data.offset, data.phase, 0.1], i32::from(data.depth))
    } else {
        let scale = if data.size == 0.0 { 0.0 } else { (1.0 / f64::from(data.size)) as f32 };
        // An offset so the 0 positions are unlikely to be on full frames. The user can counter
        // that, which is why the value is chosen to be quite obscure.
        let offset = 0.618_034_f32;
        perlin_fbm(
            [(evaltime - data.offset) * scale + offset, data.phase],
            f32::from(data.depth),
            data.roughness,
            data.lacunarity,
            true,
        )
    };
    match data.modification {
        FCM_NOISE_MODIF_ADD => cvalue + noise * data.strength,
        FCM_NOISE_MODIF_SUBTRACT => cvalue - noise * data.strength,
        FCM_NOISE_MODIF_MULTIPLY => cvalue * noise * data.strength,
        _ => cvalue + (noise - 0.5) * data.strength,
    }
}

// Limits.

fn limits_time(data: &FMod_Limits, evaltime: f32) -> f32 {
    if data.flag & FCM_LIMIT_XMIN != 0 && evaltime < data.rect.xmin {
        return data.rect.xmin;
    }
    if data.flag & FCM_LIMIT_XMAX != 0 && evaltime > data.rect.xmax {
        return data.rect.xmax;
    }
    evaltime
}

fn limits_evaluate(data: &FMod_Limits, mut cvalue: f32) -> f32 {
    if data.flag & FCM_LIMIT_YMIN != 0 && cvalue < data.rect.ymin {
        cvalue = data.rect.ymin;
    }
    if data.flag & FCM_LIMIT_YMAX != 0 && cvalue > data.rect.ymax {
        cvalue = data.rect.ymax;
    }
    cvalue
}

// Stepped.

fn stepped_time(data: &FMod_Stepped, evaltime: f32) -> f32 {
    if (data.flag & FCM_STEPPED_NO_BEFORE != 0 && evaltime < data.start_frame)
        || (data.flag & FCM_STEPPED_NO_AFTER != 0 && evaltime > data.end_frame)
    {
        return evaltime;
    }
    // Snap to the start of the closest block of `step_size` frames before, not counting the offset.
    let snapblock = ((evaltime - data.offset) / data.step_size) as i32;
    (snapblock as f32 * data.step_size) + data.offset
}

// Smooth.

/// `fcm_smooth_frame`: the curve around a whole frame, weighted by a Gaussian.
fn smooth_frame(data: &FMod_Smooth, fcu: &FCurve, evaltime: i32, default_value: f32) -> f32 {
    let filter_width = data.filter_width;
    let two_sigma_sq = 2.0 * data.sigma * data.sigma;
    let start_frame = evaltime.saturating_sub(filter_width);
    let end_frame = evaltime.saturating_add(filter_width) as f32;

    let (mut total_weighted_value, mut total_weight) = (0.0f32, 0.0f32);
    let mut sample_time = start_frame as f32;
    while sample_time <= end_frame {
        // Sigma relative to the filter width.
        let distance = (sample_time - evaltime as f32) / filter_width as f32;
        let weight = (-(distance * distance) / two_sigma_sq).exp();
        total_weighted_value += evaluate_fcurve_unmodified(fcu, sample_time) * weight;
        total_weight += weight;
        sample_time += 1.0;
    }
    if total_weight <= 0.0 { default_value } else { total_weighted_value / total_weight }
}

fn smooth_evaluate(data: &FMod_Smooth, fcu: &FCurve, cvalue: f32, evaltime: f32) -> f32 {
    if (evaltime.round() - evaltime).abs() <= f32::EPSILON {
        return smooth_frame(data, fcu, evaltime as i32, cvalue);
    }
    // Between frames, the two beside are interpolated: the curve is sampled on whole frames only,
    // at least one to each side, against aliasing.
    let (prev_frame, next_frame) = (evaltime.floor(), evaltime.ceil());
    let prev = evaluate_fcurve_unmodified(fcu, prev_frame);
    let prev = smooth_frame(data, fcu, prev_frame as i32, prev);
    let next = smooth_frame(data, fcu, next_frame as i32, prev);
    interpf(next, prev, evaltime - prev_frame)
}

// The stack of modifiers.

impl FModifier {
    /// `eFModifier_Types`.
    #[must_use]
    pub fn kind(&self) -> i16 {
        self.data.kind()
    }

    fn has(&self, flag: i16) -> bool {
        self.flag & flag != 0
    }

    /// Whether it can do anything at this time.
    pub(crate) fn applies_at(&self, evaltime: f32) -> bool {
        !self.has(FMODIFIER_FLAG_RANGERESTRICT) || (self.sfra <= evaltime && self.efra >= evaltime)
    }

    fn is_off(&self) -> bool {
        self.has(FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED)
    }

    /// `eval_fmodifier_influence`.
    fn influence_at(&self, evaltime: f32) -> f32 {
        let influence = if self.has(FMODIFIER_FLAG_USEINFLUENCE) { self.influence } else { 1.0 };
        if self.has(FMODIFIER_FLAG_RANGERESTRICT) {
            if evaltime < self.sfra || evaltime > self.efra {
                return 0.0;
            }
            if self.blendin != 0.0 && evaltime >= self.sfra && evaltime <= self.sfra + self.blendin {
                let (a, b) = (self.sfra, self.sfra + self.blendin);
                return influence * (evaltime - a) / (b - a);
            }
            if self.blendout != 0.0 && evaltime <= self.efra && evaltime >= self.efra - self.blendout {
                let (a, b) = (self.efra, self.efra - self.blendout);
                return influence * (evaltime - a) / (b - a);
            }
        }
        influence
    }
}

/// `add_fmodifier`: adds a modifier of type `kind` with its default settings to a stack; the
/// result is its index. [`fcurve_add_modifier`] also updates the curve.
pub fn add_fmodifier(modifiers: &mut Vec<FModifier>, kind: i16) -> Option<usize> {
    let data = FModifierData::new(kind)?;
    let name = uniquename(data.type_name(), '.', |n| modifiers.iter().any(|m| m.name == n));
    modifiers.push(FModifier {
        name,
        // Active when it is the only one.
        flag: if modifiers.is_empty() { FMODIFIER_FLAG_ACTIVE } else { 0 },
        // The main panel expanded, not the panels in it (`UI_PANEL_DATA_EXPAND_ROOT`).
        ui_expand_flag: 1,
        influence: 1.0,
        sfra: 0.0,
        efra: 0.0,
        blendin: 0.0,
        blendout: 0.0,
        data,
    });
    fmodifier_ensure_flag(modifiers);
    Some(modifiers.len() - 1)
}

/// `add_fmodifier` on an F-Curve: cycles change its handles.
pub fn fcurve_add_modifier(fcu: &mut FCurve, kind: i16) -> Option<usize> {
    let index = add_fmodifier(&mut fcu.modifiers, kind)?;
    if kind == FMODIFIER_TYPE_CYCLES {
        fcurve_handles_recalc(fcu);
    }
    Some(index)
}

/// `remove_fmodifier` on an F-Curve.
pub fn fcurve_remove_modifier(fcu: &mut FCurve, index: usize) -> Option<FModifier> {
    if index >= fcu.modifiers.len() {
        return None;
    }
    let gone = fcu.modifiers.remove(index);
    if gone.kind() == FMODIFIER_TYPE_CYCLES {
        fcurve_handles_recalc(fcu);
    }
    fmodifier_ensure_flag(&mut fcu.modifiers);
    Some(gone)
}

/// `BKE_fmodifier_ensure_flag`: modifiers that need the curve as it is are disabled anywhere but
/// first.
pub fn fmodifier_ensure_flag(modifiers: &mut [FModifier]) {
    for (i, fcm) in modifiers.iter_mut().enumerate() {
        if fcm.data.requires_original_data() {
            if i > 0 {
                fcm.flag |= FMODIFIER_FLAG_DISABLED;
            } else {
                fcm.flag &= !FMODIFIER_FLAG_DISABLED;
            }
        }
    }
}

/// `find_active_fmodifier`.
#[must_use]
pub fn find_active_fmodifier(modifiers: &[FModifier]) -> Option<usize> {
    modifiers.iter().position(|m| m.has(FMODIFIER_FLAG_ACTIVE))
}

/// `set_active_fmodifier`.
pub fn set_active_fmodifier(modifiers: &mut [FModifier], active: Option<usize>) {
    for (i, m) in modifiers.iter_mut().enumerate() {
        if Some(i) == active {
            m.flag |= FMODIFIER_FLAG_ACTIVE;
        } else {
            m.flag &= !FMODIFIER_FLAG_ACTIVE;
        }
    }
}

/// `list_has_suitable_fmodifier`: is there one of this type (when given) that does this (when
/// given)?
#[must_use]
pub fn list_has_suitable_fmodifier(modifiers: &[FModifier], kind: Option<i16>, act: Option<ActType>) -> bool {
    modifiers.iter().any(|m| kind.is_none_or(|k| m.kind() == k) && act.is_none_or(|a| m.data.acttype() == Some(a)))
}

/// `FModifiersStackStorage`: what a modifier's work on the time leaves for its work on the value,
/// one number per modifier (only cycles have any). Stacks rarely have more than one modifier, and
/// the first one's is kept without allocating.
#[derive(Default)]
pub(crate) struct StackStorage {
    first: f32,
    rest: Vec<f32>,
}

impl StackStorage {
    fn get(&self, i: usize) -> f32 {
        match i.checked_sub(1) {
            None => self.first,
            Some(i) => self.rest.get(i).copied().unwrap_or(0.0),
        }
    }

    fn set(&mut self, i: usize, v: f32) {
        match i.checked_sub(1) {
            None => self.first = v,
            Some(_) if v == 0.0 => {}
            Some(i) => {
                if self.rest.len() <= i {
                    self.rest.resize(i + 1, 0.0);
                }
                if let Some(x) = self.rest.get_mut(i) {
                    *x = v;
                }
            }
        }
    }
}

/// `evaluate_time_fmodifiers`: the time to read the curve at.
///
/// From the end of the stack, the reverse of the order for values: each modifier makes jumps to
/// other points of the curve, which would otherwise need all before it to be evaluated again.
pub(crate) fn evaluate_time_fmodifiers(
    storage: &mut StackStorage,
    modifiers: &[FModifier],
    fcu: Option<&FCurve>,
    mut evaltime: f32,
) -> f32 {
    if fcu.is_some_and(|f| f.flag & FCURVE_MOD_OFF != 0) {
        return evaltime;
    }
    for (i, fcm) in modifiers.iter().enumerate().rev() {
        if fcm.is_off() || !fcm.applies_at(evaltime) {
            continue;
        }
        let mut cycyofs = 0.0;
        if let Some(nval) = fcm.data.evaluate_time(fcu, evaltime, &mut cycyofs) {
            storage.set(i, cycyofs);
            evaltime = interpf(nval, evaltime, fcm.influence_at(evaltime));
        }
    }
    evaltime
}

/// `evaluate_value_fmodifiers`: the value after all modifiers, in order.
pub(crate) fn evaluate_value_fmodifiers(
    storage: &StackStorage,
    modifiers: &[FModifier],
    fcu: &FCurve,
    mut cvalue: f32,
    evaltime: f32,
) -> f32 {
    if fcu.flag & FCURVE_MOD_OFF != 0 {
        return cvalue;
    }
    for (i, fcm) in modifiers.iter().enumerate() {
        if fcm.is_off() || !fcm.applies_at(evaltime) {
            continue;
        }
        if let Some(nval) = fcm.data.evaluate_value(fcu, cvalue, evaltime, storage.get(i)) {
            cvalue = interpf(nval, cvalue, fcm.influence_at(evaltime));
        }
    }
    cvalue
}

/// `BKE_fmodifiers_blend_read_data`: the modifiers in a list of the file.
#[must_use]
pub fn fmodifiers_read(r: &IdReader<'_>, list: ListBase) -> Vec<FModifier> {
    let read = |m: dna::FModifier| {
        let data = match m.r#type {
            FMODIFIER_TYPE_GENERATOR => r.one::<dna::FMod_Generator>(m.data).map(|g| {
                FModifierData::Generator(FModGenerator {
                    coefficients: r.array::<f32>(g.coefficients, g.arraysize.cast_signed()),
                    poly_order: g.poly_order,
                    mode: g.mode,
                    flag: g.flag,
                })
            }),
            FMODIFIER_TYPE_ENVELOPE => r.one::<dna::FMod_Envelope>(m.data).map(|e| {
                FModifierData::Envelope(FModEnvelope {
                    data: r.structs::<FCM_EnvelopeData>(e.data, e.totvert),
                    midval: e.midval,
                    min: e.min,
                    max: e.max,
                })
            }),
            FMODIFIER_TYPE_FN_GENERATOR => r.one(m.data).map(FModifierData::FnGenerator),
            FMODIFIER_TYPE_CYCLES => r.one(m.data).map(FModifierData::Cycles),
            FMODIFIER_TYPE_NOISE => r.one(m.data).map(FModifierData::Noise),
            FMODIFIER_TYPE_LIMITS => r.one(m.data).map(FModifierData::Limits),
            FMODIFIER_TYPE_STEPPED => r.one(m.data).map(FModifierData::Stepped),
            FMODIFIER_TYPE_SMOOTH => r.one(m.data).map(FModifierData::Smooth),
            _ => None,
        };
        FModifier {
            name: str_of(&m.name).into_owned(),
            flag: m.flag,
            ui_expand_flag: m.ui_expand_flag,
            influence: m.influence,
            sfra: m.sfra,
            efra: m.efra,
            blendin: m.blendin,
            blendout: m.blendout,
            data: data.unwrap_or(FModifierData::Unknown(m.r#type)),
        }
    };
    r.list::<dna::FModifier>(list).into_iter().map(|(_, m)| read(m)).collect()
}
