// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/animrig/intern/fcurve.cc (v5.3.1), and `get_keyframe_settings`.

//! Keys in F-Curves: inserted, replaced, removed, baked.

use blenkernel::anim_enums::*;
use blenkernel::curve::{bezt_is_autoh, bezt_issel_any};
use blenkernel::fcurve::{
    CycleType, FCurve, bezier_array_merge, evaluate_fcurve, fcurve_active_keyframe_set, fcurve_bezt_binarysearch_index,
    fcurve_bezt_subdivide_handles, fcurve_delete_key, fcurve_delete_keys, fcurve_get_cycle_type, fcurve_handles_recalc,
};
use blenkernel::fmodifier::FModifierData;
use blenlib::math_base::compare_ff_relative;
use dna::BezTriple;

/// `PropertyType`, of the properties that can be animated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyType {
    Boolean,
    Int,
    Float,
    Enum,
}

/// `PropertySubType`, the ones that give a new F-Curve its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertySubType {
    /// Translations, XYZ, Euler angles, colours, coordinates.
    Xyz,
    Quaternion,
    Other,
}

/// `FCurveDescriptor`: what an F-Curve is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FCurveDescriptor<'a> {
    pub rna_path: &'a str,
    pub array_index: i32,
    pub prop_type: Option<PropertyType>,
    pub prop_subtype: Option<PropertySubType>,
    /// The group a new one goes into.
    pub channel_group: Option<&'a str>,
}

/// The preferences new keys and F-Curves are made with. The default is that of the original's
/// factory settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyingPreferences {
    /// `UserDef::ipo_new`.
    pub ipo_new: i8,
    /// `UserDef::keyhandles_new`.
    pub keyhandles_new: u8,
    /// `UserDef::auto_smoothing_new`.
    pub auto_smoothing_new: i8,
    /// `KEYING_FLAG_XYZ2RGB`: new F-Curves get the colours of the axes.
    pub xyz_to_rgb: bool,
}

impl Default for KeyingPreferences {
    fn default() -> Self {
        KeyingPreferences {
            ipo_new: BEZT_IPO_BEZ,
            keyhandles_new: HD_AUTO_ANIM,
            auto_smoothing_new: FCURVE_SMOOTH_CONT_ACCEL,
            xyz_to_rgb: true,
        }
    }
}

/// `KeyframeSettings`: what a new key is like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyframeSettings {
    pub keyframe_type: i8,
    pub handle: u8,
    pub interpolation: i8,
}

impl KeyframeSettings {
    /// `get_keyframe_settings`: from the preferences, or the same for everyone without them.
    #[must_use]
    pub fn new(preferences: Option<&KeyingPreferences>) -> KeyframeSettings {
        KeyframeSettings {
            keyframe_type: BEZT_KEYTYPE_KEYFRAME,
            handle: preferences.map_or(HD_AUTO_ANIM, |p| p.keyhandles_new),
            interpolation: preferences.map_or(BEZT_IPO_BEZ, |p| p.ipo_new),
        }
    }
}

/// `SingleKeyingResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleKeyingResult {
    Success,
    UnknownFailure,
    CannotCreateFCurve,
    FCurveNotKeyframeable,
    NoKeyNeeded,
    UnableToInsertToNlaStack,
    IdNotEditable,
    IdNotAnimatable,
    CannotResolvePath,
    NoValidLayer,
    NoValidStrip,
    NoValidSlot,
}

/// `fcurve_flags_for_property_type`.
#[must_use]
pub fn fcurve_flags_for_property_type(prop_type: PropertyType) -> i16 {
    match prop_type {
        PropertyType::Float => 0,
        // Whole numbers only.
        PropertyType::Int => FCURVE_INT_VALUES,
        // Nothing in between, as there isn't anything.
        PropertyType::Boolean | PropertyType::Enum => FCURVE_DISCRETE_VALUES | FCURVE_INT_VALUES,
    }
}

/// `create_fcurve_for_channel`.
#[must_use]
pub fn create_fcurve_for_channel(descriptor: &FCurveDescriptor<'_>, preferences: &KeyingPreferences) -> FCurve {
    FCurve {
        rna_path: descriptor.rna_path.to_owned(),
        array_index: descriptor.array_index,
        flag: FCURVE_VISIBLE | FCURVE_SELECTED | descriptor.prop_type.map_or(0, fcurve_flags_for_property_type),
        auto_smoothing: preferences.auto_smoothing_new,
        color_mode: match descriptor.prop_subtype.filter(|_| preferences.xyz_to_rgb) {
            Some(PropertySubType::Xyz) => FCURVE_COLOR_AUTO_RGB,
            Some(PropertySubType::Quaternion) => FCURVE_COLOR_AUTO_YRGB,
            _ => FCURVE_COLOR_AUTO_RAINBOW,
        },
        ..FCurve::new()
    }
}

/// `fcurve_delete_keyframe_at_time`. `group_protected`: its group is locked.
pub fn fcurve_delete_keyframe_at_time(fcu: &mut FCurve, time: f32, group_protected: bool) -> bool {
    if fcu.flag & FCURVE_PROTECTED != 0 || group_protected {
        return false;
    }
    let (index, found) = fcurve_bezt_binarysearch_index(&fcu.bezt, time);
    if !found {
        return false;
    }
    fcurve_delete_key(fcu, index);
    fcurve_handles_recalc(fcu);
    true
}

/// `replace_bezt_keyframe_ypos`: moves a key to the height of another, handles and all, and selects
/// it as that one.
fn replace_bezt_keyframe_ypos(dst: &mut BezTriple, bezt: &BezTriple) {
    let dy = bezt.vec[1][1] - dst.vec[1][1];
    for v in &mut dst.vec {
        v[1] += dy;
    }
    (dst.f1, dst.f2, dst.f3) = (bezt.f1, bezt.f2, bezt.f3);
    // The interpolation, the easing and the handle types stay as the user set them.
}

/// `insert_bezt_fcurve`: puts a key in its place, or in the place of the one that is there
/// already; its index. Nothing when there is none to replace (`INSERTKEY_REPLACE`) or the curve
/// has samples.
pub fn insert_bezt_fcurve(fcu: &mut FCurve, bezt: &BezTriple, flag: i16) -> Option<usize> {
    if fcu.bezt.is_empty() {
        if flag & INSERTKEY_REPLACE != 0 || !fcu.fpt.is_empty() {
            return None;
        }
        fcu.bezt.push(*bezt);
        return Some(0);
    }
    let (i, replace) = fcurve_bezt_binarysearch_index(&fcu.bezt, bezt.vec[1][0]);
    if replace {
        let perfect = fcurve_get_cycle_type(fcu) == CycleType::Perfect;
        let last = fcu.bezt.len() - 1;
        if let Some(key) = fcu.bezt.get_mut(i) {
            if flag & INSERTKEY_OVERWRITE_FULL != 0 {
                *key = *bezt;
            } else {
                replace_bezt_keyframe_ypos(key, bezt);
            }
        }
        // When replacing an end of a perfect cycle, replace the other one too.
        if flag & INSERTKEY_CYCLE_AWARE != 0 && (i == 0 || i == last) && perfect {
            let other = if i == 0 { fcu.bezt.last_mut() } else { fcu.bezt.first_mut() };
            if let Some(other) = other {
                replace_bezt_keyframe_ypos(other, bezt);
            }
        }
        Some(i)
    } else if flag & INSERTKEY_REPLACE == 0 {
        fcu.bezt.insert(i, *bezt);
        Some(i)
    } else {
        None
    }
}

/// `subdivide_nonauto_handles`: when the new key `at` is on a Bézier piece that has handles made by
/// hand, gives it handles that keep the shape of the curve.
fn subdivide_nonauto_handles(fcu: &mut FCurve, at: usize) {
    let smooth = fcu.auto_smoothing == FCURVE_SMOOTH_CONT_ACCEL;
    let Some([prev, bezt, next]) = at.checked_sub(1).and_then(|i| fcu.bezt.get_mut(i..i + 3)) else { return };
    if prev.ipo != BEZT_IPO_BEZ || bezt.ipo != BEZT_IPO_BEZ {
        return;
    }
    // Don't change Vector handles, or completely auto regions.
    let bezt_auto = bezt_is_autoh(bezt) || (bezt.h1 == HD_VECT && bezt.h2 == HD_VECT);
    let prev_auto = bezt_is_autoh(prev) || prev.h2 == HD_VECT;
    let next_auto = bezt_is_autoh(next) || next.h1 == HD_VECT;
    if bezt_auto && prev_auto && next_auto {
        return;
    }
    // Subdivide the curve.
    if fcurve_bezt_subdivide_handles(bezt, prev, next).is_none() {
        return;
    }
    // Decide when to keep using Auto handles.
    if !bezt_is_autoh(bezt) {
        return;
    }
    // Subdivision always gives straight handles; with the automatic ones of one third of the
    // length, smoothing finds the same.
    if (prev_auto || next_auto) && smooth {
        let hx = bezt.vec[1][0] - bezt.vec[0][0];
        let dx = bezt.vec[1][0] - prev.vec[1][0];
        if (hx - dx / 3.0).abs() < 0.001 {
            return;
        }
    }
    // Turn off auto mode.
    (bezt.h1, bezt.h2) = (HD_ALIGN, HD_ALIGN);
}

/// `initialize_bezt`: a key at `position`.
#[must_use]
pub fn initialize_bezt([x, y]: [f32; 2], settings: &KeyframeSettings, fcu_flags: i16) -> BezTriple {
    // Set all three points for now: the handles are calculated later.
    BezTriple {
        vec: [[x - 1.0, y, 0.0], [x, y, 0.0], [x + 1.0, y, 0.0]],
        f1: BEZT_FLAG_SELECT,
        f2: BEZT_FLAG_SELECT,
        f3: BEZT_FLAG_SELECT,
        h1: settings.handle,
        h2: settings.handle,
        // Discrete values have none in between; whole numbers have no smooth curves.
        ipo: if fcu_flags & FCURVE_DISCRETE_VALUES != 0 {
            BEZT_IPO_CONST
        } else if settings.interpolation == BEZT_IPO_BEZ && fcu_flags & FCURVE_INT_VALUES != 0 {
            BEZT_IPO_LIN
        } else {
            settings.interpolation
        },
        // The type of key is stored in `hide` (`BEZKEYTYPE`).
        hide: settings.keyframe_type,
        // Defaults of the easings: a little overshoot, and a few swings.
        back: 1.70158,
        amplitude: 0.8,
        period: 4.1,
        ..bytemuck::Zeroable::zeroed()
    }
}

/// `new_key_needed`: whether a key would change the curve.
fn new_key_needed(fcu: &FCurve, frame: f32, value: f32) -> bool {
    if fcu.totvert() == 0 {
        return true;
    }
    let (index, replace) = fcurve_bezt_binarysearch_index(&fcu.bezt, frame);
    if replace {
        // If there is already a key, we only need to modify it if the proposed value is different.
        return fcu.bezt.get(index).is_some_and(|b| b.vec[1][1] != value);
    }
    !compare_ff_relative(evaluate_fcurve(fcu, frame), value, f32::EPSILON, 32)
}

/// `remap_cyclic_keyframe_location`: the place in the cycle of a key beyond it.
fn remap_cyclic_keyframe_location(fcu: &FCurve, cycle: CycleType, [mut x, mut y]: [f32; 2]) -> [f32; 2] {
    let (Some(first), Some(last), Some(_)) = (fcu.bezt.first(), fcu.bezt.last(), fcu.bezt.get(1)) else {
        return [x, y];
    };
    let (start, end) = (first.vec[1][0], last.vec[1][0]);
    if cycle == CycleType::None || start >= end {
        return [x, y];
    }
    if x < start || x > end {
        let period = end - start;
        let step = ((x - start) / period).floor();
        x -= step * period;
        if cycle == CycleType::Offset
            && let Some(FModifierData::Cycles(data)) = fcu.modifiers.first().map(|m| &m.data)
        {
            // Nothing to do when the side the key is on repeats without an offset.
            let mode = if step >= 0.0 { data.after_mode } else { data.before_mode };
            if mode == FCM_EXTRAPOLATE_CYCLIC_OFFSET {
                y -= step * (last.vec[1][1] - first.vec[1][1]);
            }
        }
    }
    [x, y]
}

/// `insert_vert_fcurve`: inserts a key with a value, the handles and the interpolation as they
/// should be. `flag`: `INSERTKEY_*`.
pub fn insert_vert_fcurve(
    fcu: &mut FCurve,
    position: [f32; 2],
    settings: &KeyframeSettings,
    mut flag: i16,
) -> SingleKeyingResult {
    let mut position = position;
    if flag & INSERTKEY_CYCLE_AWARE != 0 {
        let cycle = fcurve_get_cycle_type(fcu);
        position = remap_cyclic_keyframe_location(fcu, cycle, position);
        // Only a perfect cycle has the same key at both ends.
        if cycle != CycleType::Perfect {
            flag &= !INSERTKEY_CYCLE_AWARE;
        }
    }
    if flag & INSERTKEY_NEEDED != 0 && !new_key_needed(fcu, position[0], position[1]) {
        return SingleKeyingResult::NoKeyNeeded;
    }

    let bezt = initialize_bezt(position, settings, fcu.flag);
    let old_totvert = fcu.totvert();
    let inserted = insert_bezt_fcurve(fcu, &bezt, flag);
    fcurve_active_keyframe_set(fcu, inserted);
    let Some(a) = inserted else { return SingleKeyingResult::UnknownFailure };

    // Set the interpolation and the handles after the keys beside it.
    if fcu.bezt.len() > 2 && flag & INSERTKEY_REPLACE == 0 && fcu.bezt.len() > old_totvert {
        let beside = if a > 0 { a - 1 } else { a + 1 };
        if let Some(ipo) = fcu.bezt.get(beside).map(|b| b.ipo)
            && let Some(b) = fcu.bezt.get_mut(a)
        {
            b.ipo = ipo;
        }
        if a > 0 && a < fcu.bezt.len() - 1 && flag & INSERTKEY_OVERWRITE_FULL == 0 {
            subdivide_nonauto_handles(fcu, a);
        }
    }

    // Recalculating the handles is left out when there are many keys to come.
    if flag & INSERTKEY_FAST == 0 {
        fcurve_handles_recalc(fcu);
    }
    SingleKeyingResult::Success
}

/// `sample_fcurve_segment`.
#[must_use]
pub fn sample_fcurve_segment(fcu: &FCurve, start_frame: f32, sample_rate: f32, sample_count: usize) -> Vec<f32> {
    (0..sample_count).map(|i| evaluate_fcurve(fcu, start_frame + (i as f32 / sample_rate))).collect()
}

/// `BakeCurveRemove`: which existing keys go when baking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BakeCurveRemove {
    None,
    InRange,
    OutRange,
    All,
}

/// `remove_fcurve_key_range`.
fn remove_fcurve_key_range(fcu: &mut FCurve, [start, end]: [i32; 2], mode: BakeCurveRemove) {
    if fcu.bezt.is_empty() {
        return;
    }
    let after = |fcu: &FCurve| {
        let (i, replace) = fcurve_bezt_binarysearch_index(&fcu.bezt, end as f32);
        if replace { i + 1 } else { i }
    };
    match mode {
        BakeCurveRemove::None => {}
        BakeCurveRemove::All => fcu.bezt.clear(),
        BakeCurveRemove::OutRange => {
            let before = fcurve_bezt_binarysearch_index(&fcu.bezt, start as f32).0;
            fcurve_delete_keys(fcu, 0..before);
            let after = after(fcu);
            fcurve_delete_keys(fcu, after..fcu.bezt.len());
        }
        BakeCurveRemove::InRange => {
            let range = fcurve_bezt_binarysearch_index(&fcu.bezt, start as f32).0..after(fcu);
            fcurve_delete_keys(fcu, range);
        }
    }
}

/// `bake_fcurve`: keys with the curve's values every `step` frames from the start to the end of
/// the range.
pub fn bake_fcurve(
    fcu: &mut FCurve,
    range: [i32; 2],
    step: f32,
    remove_existing: BakeCurveRemove,
    preferences: &KeyingPreferences,
) {
    let count = ((range[1] - range[0]) as f32 / step + 1.0) as i32;
    let samples = sample_fcurve_segment(fcu, range[0] as f32, 1.0 / step, usize::try_from(count).unwrap_or(0));
    remove_fcurve_key_range(fcu, range, remove_existing);
    let settings = KeyframeSettings::new(Some(preferences));
    let baked: Vec<BezTriple> = samples
        .iter()
        .enumerate()
        .map(|(i, &value)| initialize_bezt([range[0] as f32 + i as f32 * step, value], &settings, fcu.flag))
        .collect();
    fcu.bezt = bezier_array_merge(&baked, &fcu.bezt);
    fcurve_handles_recalc(fcu);
}

/// `bake_fcurve_segments`: a key on every frame between pairs of selected keys.
pub fn bake_fcurve_segments(fcu: &mut FCurve, preferences: &KeyingPreferences) {
    let settings =
        KeyframeSettings { keyframe_type: BEZT_KEYTYPE_BREAKDOWN, ..KeyframeSettings::new(Some(preferences)) };
    let mut start: Option<f32> = None;
    let mut i = 0;
    while let Some(b) = fcu.bezt.get(i) {
        if bezt_issel_any(b) {
            let frame = b.vec[1][0];
            if let Some(first) = start {
                // Go on to the last of several selected keys in a row.
                if fcu.bezt.get(i + 1).is_some_and(bezt_issel_any) {
                    i += 1;
                    continue;
                }
                let range = (frame - first).ceil() as i32;
                let sfra = first.floor() as i32;
                // The values are taken before any key is inserted, as keys change the curve.
                let values: Vec<[f32; 2]> =
                    (1..range).map(|n| (sfra + n) as f32).map(|f| [f, evaluate_fcurve(fcu, f)]).collect();
                for v in values {
                    insert_vert_fcurve(fcu, v, &settings, INSERTKEY_NOFLAGS);
                }
                // Past the keys that are new.
                i += usize::try_from(range - 1).unwrap_or(0);
                start = None;
            } else {
                start = Some(frame);
            }
        }
        i += 1;
    }
    fcurve_handles_recalc(fcu);
}

/// `fcurve_frame_has_keyframe`.
#[must_use]
pub fn fcurve_frame_has_keyframe(fcu: &FCurve, frame: f32) -> bool {
    fcu.flag & FCURVE_MUTED == 0 && fcurve_bezt_binarysearch_index(&fcu.bezt, frame).1
}
