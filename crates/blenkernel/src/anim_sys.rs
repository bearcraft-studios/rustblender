// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/anim_sys.cc and
// source/blender/animrig/intern/evaluation.cc (v5.3.1). The NLA's part is in anim_sys_nla.rs.

//! The animation system: an ID's Action, NLA and drivers evaluated at a time, and the values
//! written to its properties.
//!
//! **Design, where it is not the original's:** the original looks up every F-Curve's property by
//! its path on every frame. Here a path is looked up once and the F-Curve bound to its property
//! ([`AnimCache`]) until the caller says that the Action or the data changed. The values are the
//! same either way.
//!
//! Properties are reached through [`AnimatedData`], which the graph (`depsgraph`) implements for all that RNA
//! has.

use crate::action::{
    Action, ActionLayer, Actions, Channelbag, MIX_MODE_ADD, MIX_MODE_MULTIPLY, MIX_MODE_OFFSET, MIX_MODE_REPLACE,
    MIX_MODE_SUBTRACT, SlotHandle,
};
use crate::anim_data::AnimData;
use crate::anim_enums::*;
use crate::anim_sys_nla::{NlaChannels, evaluate_nla};
use crate::fcurve::{FCurve, calculate_fcurve, evaluate_fcurve, fcurve_is_empty};
use crate::fcurve_driver::DriverContext;
use blenlib::threading::isolate_task;
use dna::Ptr;
use rayon::prelude::*;
use rustc_hash::FxHashMap;

/// A property that a path led to: a number the data it belongs to gives out.
pub type PropId = u32;

/// `PropertyType`, of what can be animated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Boolean,
    Int,
    Float,
    Enum,
}

/// How the NLA combines values of a property (`nlaevalchan_detect_mix_mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixMode {
    /// By adding the difference to the default.
    Add,
    /// By multiplying with the factor to the default: scales (`PROP_PROPORTIONAL`).
    Multiply,
    Quaternion,
    AxisAngle,
}

/// `PropertySubType`, the ones that give a new F-Curve its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropSubType {
    /// Translations, XYZ, Euler angles, colours, coordinates.
    Xyz,
    Quaternion,
    Other,
}

/// What the animation system has to know of a property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropInfo {
    pub kind: PropKind,
    pub subtype: PropSubType,
    /// 0 for a property that isn't an array.
    pub array_length: usize,
    pub mix_mode: MixMode,
}

/// The animated properties of an ID.
pub trait AnimatedData {
    /// `RNA_path_resolve_property`, for properties that can be animated (`RNA_property_animateable`).
    fn resolve(&mut self, rna_path: &str) -> Option<PropId>;

    fn info(&self, prop: PropId) -> PropInfo;

    /// The default of an element, as a number.
    fn default_value(&self, prop: PropId, index: usize) -> f32;

    /// An element (0 for a property that isn't an array), as a number.
    fn read(&self, prop: PropId, index: usize) -> f32;

    /// Sets an element to a value of the property's kind, after limiting it to the property's range.
    fn write(&mut self, prop: PropId, index: usize, value: f32);

    /// `visualkey_get_values`: the values that give what is seen, after parents and constraints, for
    /// keys that keep it. Nothing where that is the property itself.
    fn visual_values(&self, _prop: PropId) -> Option<Vec<f32>> {
        None
    }
}

/// `BKE_animsys_write_to_rna_path`: a value as the property's kind has it, when it is another one.
pub fn write_to_prop(data: &mut (impl AnimatedData + ?Sized), prop: PropId, index: usize, value: f32) {
    if data.read(prop, index) == value {
        return;
    }
    let value = match data.info(prop).kind {
        PropKind::Boolean => {
            if value > 1.0 - f32::EPSILON {
                1.0
            } else {
                0.0
            }
        }
        PropKind::Int | PropKind::Enum => (value as i32) as f32,
        PropKind::Float => value,
    };
    data.write(prop, index, value);
}

/// `BKE_animsys_rna_path_resolve`: the property a path and an array index are for, and its element.
pub fn resolve_path(
    data: &mut (impl AnimatedData + ?Sized),
    rna_path: &str,
    array_index: i32,
) -> Option<(PropId, usize)> {
    let prop = data.resolve(rna_path)?;
    let length = data.info(prop).array_length;
    if length == 0 {
        // The index of a property that isn't an array doesn't matter.
        return Some((prop, 0));
    }
    let index = usize::try_from(array_index).ok().filter(|&i| i < length)?;
    Some((prop, index))
}

/// An F-Curve of a channelbag, by its index, with the element it is for.
#[derive(Debug, Clone, Copy)]
struct BoundCurve {
    fcurve: u32,
    prop: PropId,
    index: u32,
}

/// What is remembered between frames for one ID: which property each F-Curve is for. To be
/// [cleared](AnimCache::clear) when curves, mute flags, tracks or the properties themselves change.
#[derive(Default)]
pub struct AnimCache {
    /// By Action, strip data and slot.
    curves: FxHashMap<(Ptr, usize, SlotHandle), Vec<BoundCurve>>,
    nla: NlaChannels,
}

impl AnimCache {
    #[must_use]
    pub fn new() -> AnimCache {
        AnimCache::default()
    }

    pub fn clear(&mut self) {
        *self = AnimCache::default();
    }
}

/// The curves calculated on one thread at once, as the original has it.
const CURVES_GRAIN: usize = 512;

/// The values of many curves at one time, on all threads when there are enough. The graph holds the lock of
/// the ID they belong to meanwhile, so nothing else may run on this thread.
pub(crate) fn evaluate_curves<T: Sync>(list: &[T], value: impl Fn(&T) -> f32 + Sync + Send) -> Vec<f32> {
    if list.len() < 2 * CURVES_GRAIN {
        return list.iter().map(value).collect();
    }
    isolate_task(|| list.par_iter().with_min_len(CURVES_GRAIN).map(value).collect())
}

/// `is_fcurve_evaluatable` of evaluation.cc: the mute switch of the group isn't looked at there.
fn is_fcurve_evaluatable(f: &FCurve) -> bool {
    !f.rna_path.is_empty() && f.flag & FCURVE_MUTED == 0 && !fcurve_is_empty(f)
}

/// `AnimatedProperty`: the result for one element.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Evaluated {
    prop: PropId,
    index: u32,
    value: f32,
}

/// The F-Curves of a channelbag that give a value, with the properties they are for.
fn bind(data: &mut (impl AnimatedData + ?Sized), bag: &Channelbag) -> Vec<BoundCurve> {
    let bind = |(i, f): (usize, &FCurve)| {
        if !is_fcurve_evaluatable(f) {
            return None;
        }
        let (prop, index) = resolve_path(data, &f.rna_path, f.array_index)?;
        Some(BoundCurve { fcurve: i as u32, prop, index: index as u32 })
    };
    bag.fcurves.iter().enumerate().filter_map(bind).collect()
}

/// `evaluate_layer`: the values of a layer, from the strip that is on this frame. On the last frame
/// of one strip the next strip goes first.
fn evaluate_layer(
    data: &mut (impl AnimatedData + ?Sized),
    cache: &mut AnimCache,
    action: &Action,
    layer: &ActionLayer,
    slot: SlotHandle,
    eval_time: f32,
) -> Vec<Evaluated> {
    let mut last_weak = Vec::new();
    for strip in layer.strips.iter().filter(|s| s.contains_frame(eval_time)) {
        let Some(bag) = action.strip_data(strip).and_then(|d| d.channelbag_for_slot(slot)) else { continue };
        let curves = cache.curves.entry((action.id, strip.data_index, slot)).or_insert_with(|| bind(data, bag));
        // `evaluate_keyframe_data`.
        let time = eval_time - strip.frame_offset;
        let values =
            evaluate_curves(curves, |c| bag.fcurves.get(c.fcurve as usize).map_or(0.0, |f| evaluate_fcurve(f, time)));
        if values.is_empty() {
            continue;
        }
        let result =
            curves.iter().zip(values).map(|(c, value)| Evaluated { prop: c.prop, index: c.index, value }).collect();
        if !strip.is_last_frame(eval_time) {
            return result;
        }
        last_weak = result;
    }
    last_weak
}

/// `blend_layer_results`: puts a layer on top of those below.
fn blend_layer_results(result: &mut Vec<Evaluated>, layer: Vec<Evaluated>, influence: f32, mix_mode: i8) {
    let mut at: FxHashMap<(PropId, u32), usize> =
        result.iter().enumerate().map(|(i, e)| ((e.prop, e.index), i)).collect();
    for e in layer {
        let Some(last) = at.get(&(e.prop, e.index)).and_then(|&i| result.get_mut(i)) else {
            at.insert((e.prop, e.index), result.len());
            result.push(Evaluated { value: e.value * influence, ..e });
            continue;
        };
        match mix_mode {
            MIX_MODE_REPLACE => last.value = e.value * influence,
            MIX_MODE_OFFSET => last.value = last.value * (1.0 - influence) + e.value * influence,
            MIX_MODE_ADD => last.value += e.value * influence,
            MIX_MODE_SUBTRACT => last.value -= e.value * influence,
            MIX_MODE_MULTIPLY => last.value *= e.value * influence,
            _ => {}
        }
    }
}

/// `evaluate_and_apply_action`: the values of an Action for a slot, written to the data.
pub fn evaluate_and_apply_action(
    data: &mut (impl AnimatedData + ?Sized),
    cache: &mut AnimCache,
    action: &Action,
    slot: SlotHandle,
    eval_time: f32,
) {
    let mut result: Vec<Evaluated> = Vec::new();
    let mut any = false;
    // A layer without influence doesn't change anything.
    for layer in action.layers.iter().filter(|l| l.influence > 0.0) {
        let values = evaluate_layer(data, cache, action, layer, slot, eval_time);
        if values.is_empty() {
            continue;
        }
        if any {
            blend_layer_results(&mut result, values, layer.influence, layer.layer_mix_mode);
        } else {
            // The bottom layer is taken as it is.
            result = values;
            any = true;
        }
    }
    for e in result {
        write_to_prop(data, e.prop, e.index as usize, e.value);
    }
}

/// `animsys_evaluate_drivers`. A driver that could not be written, whose targets are missing or whose
/// expression has no result is marked invalid, and not tried again until it is changed.
pub fn evaluate_drivers(data: &mut (impl AnimatedData + ?Sized), drivers: &mut [FCurve], context: &DriverContext<'_>) {
    for fcu in drivers.iter_mut().filter(|f| f.flag & (FCURVE_MUTED | FCURVE_DISABLED) == 0) {
        if !fcu.driver.as_ref().is_some_and(|d| d.flag & DRIVER_FLAG_INVALID == 0) {
            continue;
        }
        if let Some((prop, index)) = resolve_path(data, &fcu.rna_path, fcu.array_index) {
            context.failed.set(false);
            let value = calculate_fcurve(fcu, context);
            write_to_prop(data, prop, index, value);
        } else {
            context.failed.set(true);
        }
        if context.failed.get()
            && let Some(d) = &mut fcu.driver
        {
            d.flag |= DRIVER_FLAG_INVALID;
        }
    }
}

/// `BKE_animsys_evaluate_animdata`, the animation (`ADT_RECALC_ANIM`): the NLA when there is any,
/// with the Action on top, else the Action alone; then the overrides. Drivers come after it, when
/// what they read is done ([`evaluate_drivers`]).
pub fn evaluate_animdata(
    data: &mut (impl AnimatedData + ?Sized),
    adt: &AnimData,
    actions: &Actions,
    cache: &mut AnimCache,
    eval_time: f32,
) {
    let use_nla = !adt.nla.tracks.is_empty() && adt.flag & ADT_NLA_EVAL_OFF == 0;
    let done = use_nla && evaluate_nla(data, adt, actions, &mut cache.nla, eval_time);
    if !done && let Some(action) = actions.get(adt.action) {
        evaluate_and_apply_action(data, cache, action, adt.slot_handle, eval_time);
    }
    // `animsys_evaluate_overrides`.
    for o in &adt.overrides {
        if let Some((prop, index)) = resolve_path(data, &o.rna_path, o.array_index) {
            write_to_prop(data, prop, index, o.value);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::action::ActionStrip;

    /// Properties made up for tests: `name` with a length, a default and a way to mix.
    #[derive(Default)]
    pub struct Made {
        pub props: Vec<(String, PropInfo, f32, Vec<f32>)>,
        pub lookups: usize,
    }

    impl Made {
        pub fn with(mut self, name: &str, length: usize, mix_mode: MixMode, default: f32) -> Made {
            let info = PropInfo { kind: PropKind::Float, subtype: PropSubType::Other, array_length: length, mix_mode };
            self.props.push((name.to_owned(), info, default, vec![default; length.max(1)]));
            self
        }

        pub fn get(&self, name: &str) -> &[f32] {
            &self.props.iter().find(|p| p.0 == name).unwrap().3
        }
    }

    impl AnimatedData for Made {
        fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
            self.lookups += 1;
            self.props.iter().position(|p| p.0 == rna_path).map(|i| i as PropId)
        }

        fn info(&self, prop: PropId) -> PropInfo {
            self.props[prop as usize].1
        }

        fn default_value(&self, prop: PropId, _: usize) -> f32 {
            self.props[prop as usize].2
        }

        fn read(&self, prop: PropId, index: usize) -> f32 {
            self.props[prop as usize].3[index]
        }

        fn write(&mut self, prop: PropId, index: usize, value: f32) {
            self.props[prop as usize].3[index] = value;
        }
    }

    /// A curve through two points, in a straight line that goes on.
    pub fn line(path: &str, index: i32, from: [f32; 2], to: [f32; 2]) -> FCurve {
        let mut f = FCurve {
            rna_path: path.to_owned(),
            array_index: index,
            extend: FCURVE_EXTRAPOLATE_LINEAR,
            ..FCurve::new()
        };
        for p in [from, to] {
            let mut b: dna::BezTriple = bytemuck::Zeroable::zeroed();
            b.vec[1] = [p[0], p[1], 0.0];
            b.ipo = BEZT_IPO_LIN;
            f.bezt.push(b);
        }
        f
    }

    // After source/blender/animrig/intern/evaluation_test.cc.

    #[test]
    fn an_action_is_written_and_bound_once() {
        let mut action = Action::new("A");
        let slot = action.slot_add();
        action.layer_keystrip_ensure();
        let bag = action.first_strip_data_mut().unwrap().channelbag_for_slot_ensure(slot);
        for f in [
            line("loc", 1, [1.0, 10.0], [11.0, 20.0]),
            line("single", 5, [1.0, 0.0], [2.0, 1.0]),
            line("loc", 7, [1.0, 0.0], [2.0, 1.0]),
            line("nowhere", 0, [1.0, 0.0], [2.0, 1.0]),
        ] {
            action.strip_keyframe_data[0].channelbags[bag].fcurve_append(f);
        }
        let mut data = Made::default().with("loc", 3, MixMode::Add, 0.0).with("single", 0, MixMode::Add, 0.5);
        let mut cache = AnimCache::new();
        evaluate_and_apply_action(&mut data, &mut cache, &action, slot, 6.0);
        assert_eq!((data.get("loc"), data.get("single")), (&[0.0, 15.0, 0.0][..], &[5.0][..]));
        let lookups = data.lookups;
        evaluate_and_apply_action(&mut data, &mut cache, &action, slot, 7.0);
        assert_eq!(data.get("loc")[1], 16.0);
        assert_eq!(data.lookups, lookups, "paths are looked up once");
        // Another slot has nothing here.
        evaluate_and_apply_action(&mut data, &mut cache, &action, slot + 1, 1.0);
        assert_eq!(data.get("loc")[1], 16.0);
    }

    #[test]
    fn strips_meet_on_a_frame() {
        let mut action = Action::new("A");
        let slot = action.slot_add();
        action.layer_add(None);
        for value in [1.0, 2.0] {
            action.strip_add(0);
            let data = action.strip_keyframe_data.last_mut().unwrap();
            let bag = data.channelbag_for_slot_ensure(slot);
            data.channelbags[bag].fcurve_append(line("p", 0, [0.0, value], [1.0, value]));
        }
        let set = |s: &mut ActionStrip, start: f32, end: f32| (s.frame_start, s.frame_end) = (start, end);
        set(&mut action.layers[0].strips[0], 1.0, 10.0);
        set(&mut action.layers[0].strips[1], 10.0, 20.0);
        let at = |action: &Action, time: f32| {
            let mut data = Made::default().with("p", 0, MixMode::Add, 0.0);
            evaluate_and_apply_action(&mut data, &mut AnimCache::new(), action, slot, time);
            data.get("p")[0]
        };
        assert_eq!(at(&action, 5.0), 1.0);
        assert_eq!(at(&action, 10.0), 2.0, "the strip that starts goes first");
        assert_eq!(at(&action, 15.0), 2.0);
        assert_eq!(at(&action, 25.0), 0.0, "no strip");
        set(&mut action.layers[0].strips[1], 11.0, 20.0);
        assert_eq!(at(&action, 10.0), 1.0, "the last frame still counts");
    }

    #[test]
    fn layers_on_top_of_each_other() {
        let e = |index: u32, value: f32| Evaluated { prop: 0, index, value };
        let blend = |mode: i8, influence: f32| {
            let mut r = vec![e(0, 4.0)];
            blend_layer_results(&mut r, vec![e(0, 2.0), e(1, 3.0)], influence, mode);
            (r[0].value, r[1].value)
        };
        assert_eq!(blend(MIX_MODE_REPLACE, 1.0), (2.0, 3.0));
        assert_eq!(blend(MIX_MODE_OFFSET, 0.5), (3.0, 1.5));
        assert_eq!(blend(MIX_MODE_ADD, 0.5), (5.0, 1.5));
        assert_eq!(blend(MIX_MODE_SUBTRACT, 0.5), (3.0, 1.5));
        assert_eq!(blend(MIX_MODE_MULTIPLY, 0.5), (4.0, 1.5));
    }
}
