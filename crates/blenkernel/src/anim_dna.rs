// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The animated properties of IDs in a file, for the animation system.
//!
//! **Seam, until RNA:** paths lead here to the properties that are animated most (the transforms of
//! objects and bones, bendy bones, the influence and a few settings of constraints, visibility,
//! colour, shape key values, the time of paths, custom properties), with the defaults,
//! ranges and kinds the original's RNA gives them (`rna_object.cc`, `rna_pose.cc`, `rna_key.cc`,
//! v5.3.1). Any other path leads nowhere, as a wrong one would. RNA replaces this file by the same
//! trait ([`AnimatedData`]) over every property there is.
//!
//! The values are read from the file once, kept as numbers and changed here; the file stays as it
//! is. [`AnimScene`] holds the IDs of a file with their animation and its objects with their poses,
//! evaluates them at a time, and is where drivers find their targets.

use crate::action::{Actions, AnimatedId, is_before_slots};
use crate::anim_data::AnimData;
use crate::anim_enums::*;
use crate::anim_graph::{self, Driven, Op};
use crate::anim_sys::{
    AnimCache, AnimatedData, MixMode, PropId, PropInfo, PropKind, PropSubType, evaluate_animdata, evaluate_drivers,
};
use crate::armature::PoseChannel;
use crate::constraint::{Constraint, constraints_read, world_to_local};
use crate::fcurve_driver::{BoneTransform, DriverContext, DriverSource, ObjectTransform, PropertyValue};
use crate::id_read::IdReader;
use crate::object_eval::{EvalObject, EvalObjects};
use crate::rig_props::{ConstraintField, Field, Place, bone_value, constraint_prop, quoted_name};
use blenlib::Float3;
use blenloader::{BlendFile, BlockRef};
use bytemuck::Zeroable;
use dna::{IDProperty, Ptr, bPose, bPoseChannel, str_of};
use rustc_hash::FxHashMap;

/// What a number that leads to no property says.
const NO_PROP: PropInfo =
    PropInfo { kind: PropKind::Float, subtype: PropSubType::Other, array_length: 0, mix_mode: MixMode::Add };

/// A property with its value.
#[derive(Debug, Clone)]
struct Prop {
    info: PropInfo,
    default: Vec<f32>,
    range: [f32; 2],
    values: Vec<f32>,
}

impl Prop {
    fn new(kind: PropKind, mix_mode: MixMode, default: f32, values: Vec<f32>) -> Prop {
        let array_length = if values.len() == 1 { 0 } else { values.len() };
        Prop {
            info: PropInfo { kind, subtype: PropSubType::Other, array_length, mix_mode },
            default: vec![default; values.len()],
            range: [f32::MIN, f32::MAX],
            values,
        }
    }

    fn floats(values: impl Into<Vec<f32>>) -> Prop {
        Prop::new(PropKind::Float, MixMode::Add, 0.0, values.into())
    }

    /// A scale: from 1, and multiplied.
    fn scale(values: Float3) -> Prop {
        Prop::new(PropKind::Float, MixMode::Multiply, 1.0, values.to_vec()).xyz()
    }

    fn rotation(mix_mode: MixMode, values: [f32; 4]) -> Prop {
        let mut p = Prop::new(PropKind::Float, mix_mode, 0.0, values.to_vec());
        p.default = vec![1.0, 0.0, 0.0, 0.0];
        if mix_mode == MixMode::Quaternion {
            p.info.subtype = PropSubType::Quaternion;
        }
        p
    }

    fn axis_angle(axis: Float3, angle: f32) -> Prop {
        let values = [angle, axis[0], axis[1], axis[2]];
        Prop { default: vec![0.0, 0.0, 1.0, 0.0], ..Prop::rotation(MixMode::AxisAngle, values) }
    }

    fn flag(on: bool) -> Prop {
        Prop::new(PropKind::Boolean, MixMode::Add, 0.0, vec![if on { 1.0 } else { 0.0 }])
    }

    fn xyz(mut self) -> Prop {
        self.info.subtype = PropSubType::Xyz;
        self
    }

    fn with_range(self, min: f32, max: f32) -> Prop {
        Prop { range: [min, max], ..self }
    }
}

/// A property of a constraint.
fn constraint(constraints: &[Constraint], path: &str) -> Option<Prop> {
    let (field, value) = constraint_prop(path, constraints)?;
    Some(match field {
        ConstraintField::Mute | ConstraintField::Enabled => Prop::flag(value != 0.0),
        ConstraintField::Influence | ConstraintField::HeadTail => Prop::floats([value]).with_range(0.0, 1.0),
        _ => Prop::floats([value]),
    })
}

/// The animated properties of one ID of a file.
pub struct DnaId<'a> {
    reader: IdReader<'a>,
    block: BlockRef<'a>,
    /// The two letters of its type.
    code: [u8; 2],
    object: Option<Box<dna::Object>>,
    bones: FxHashMap<String, Box<bPoseChannel>>,
    props: Vec<Prop>,
    by_path: FxHashMap<String, Option<PropId>>,
    /// Where the evaluated objects have each property, as far as they have it.
    places: Vec<Option<Place>>,
}

impl<'a> DnaId<'a> {
    #[must_use]
    pub fn new(block: BlockRef<'a>) -> DnaId<'a> {
        let reader = IdReader::new(block);
        let [a, b, ..] = block.bhead().code;
        let object = if [a, b] == *b"OB" { block.typed_first::<dna::Object>().map(Box::new) } else { None };
        let mut bones = FxHashMap::default();
        if let Some(pose) = object.as_ref().and_then(|ob| reader.one::<bPose>(ob.pose)) {
            for (_, pchan) in reader.list::<bPoseChannel>(pose.chanbase) {
                bones.insert(str_of(&pchan.name).into_owned(), Box::new(pchan));
            }
        }
        DnaId {
            reader,
            block,
            code: [a, b],
            object,
            bones,
            props: Vec::new(),
            by_path: FxHashMap::default(),
            places: Vec::new(),
        }
    }

    /// The value of a property now: animated, else as it is in the file.
    pub fn value(&mut self, path: &str) -> Option<&[f32]> {
        let id = self.resolve(path)?;
        self.props.get(id as usize).map(|p| p.values.as_slice())
    }

    /// Finds the places of the properties that are new since the last time.
    fn bind(&mut self, place: impl Fn(&str) -> Option<Place>) {
        let known = self.places.len();
        if known == self.props.len() {
            return;
        }
        self.places.resize(self.props.len(), None);
        for (path, id) in &self.by_path {
            if let Some(i) = id.map(|i| i as usize).filter(|i| *i >= known)
                && let Some(to) = self.places.get_mut(i)
            {
                *to = place(path);
            }
        }
    }

    /// The properties that evaluated objects have, with their values.
    fn placed(&self) -> impl Iterator<Item = (Place, &[f32])> {
        self.places.iter().zip(&self.props).filter_map(|(place, p)| Some(((*place)?, p.values.as_slice())))
    }

    /// Reads a property from the file.
    fn find(&self, path: &str) -> Option<Prop> {
        if let Some((name, "")) = quoted_name(path) {
            let id = self.block.first()?.sub("id")?;
            return self.custom(Ptr(id.ptr("properties")?), &name);
        }
        match &self.code {
            b"OB" => self.find_object(path),
            b"KE" => self.find_key(path),
            b"CU" => self.find_curve(path),
            _ => None,
        }
    }

    fn find_object(&self, path: &str) -> Option<Prop> {
        let ob = self.object.as_ref()?;
        if let Some(rest) = path.strip_prefix("pose.bones") {
            let (name, rest) = quoted_name(rest)?;
            return self.find_bone(self.bones.get(&name)?, rest);
        }
        if path.starts_with("constraints") {
            return constraint(&constraints_read(&self.reader, ob.constraints), path);
        }
        let hidden = |bit: i16| Prop::flag(ob.visibility_flag & i32::from(bit) != 0);
        Some(match path {
            "location" => Prop::floats(ob.loc).xyz(),
            "rotation_euler" => Prop::floats(ob.rot).xyz(),
            "rotation_quaternion" => Prop::rotation(MixMode::Quaternion, ob.quat),
            "rotation_axis_angle" => Prop::axis_angle(ob.rotAxis, ob.rotAngle),
            "scale" => Prop::scale(ob.scale),
            "delta_location" => Prop::floats(ob.dloc).xyz(),
            "delta_rotation_euler" => Prop::floats(ob.drot).xyz(),
            "delta_rotation_quaternion" => Prop::rotation(MixMode::Quaternion, ob.dquat),
            "delta_scale" => Prop::scale(ob.dscale),
            "color" => Prop::new(PropKind::Float, MixMode::Add, 1.0, ob.color.to_vec()).xyz().with_range(0.0, f32::MAX),
            "hide_viewport" => hidden(1 << 0),
            "hide_select" => hidden(1 << 1),
            "hide_render" => hidden(1 << 2),
            "pass_index" => {
                Prop::new(PropKind::Int, MixMode::Add, 0.0, vec![f32::from(ob.index)]).with_range(0.0, 32767.0)
            }
            _ => return None,
        })
    }

    fn find_bone(&self, pchan: &bPoseChannel, rest: &str) -> Option<Prop> {
        if let Some((name, "")) = quoted_name(rest) {
            return self.custom(pchan.prop, &name);
        }
        Some(match rest {
            ".location" => Prop::floats(pchan.loc).xyz(),
            ".rotation_euler" => Prop::floats(pchan.eul).xyz(),
            ".rotation_quaternion" => Prop::rotation(MixMode::Quaternion, pchan.quat),
            ".rotation_axis_angle" => Prop::axis_angle(pchan.rotAxis, pchan.rotAngle),
            ".scale" => Prop::scale(pchan.scale),
            _ => {
                let path = rest.strip_prefix('.')?;
                if path.starts_with("constraints") {
                    return constraint(&constraints_read(&self.reader, pchan.constraints), path);
                }
                let field = Field::of_bone(path, &[])?;
                let values = bone_value(&PoseChannel::new(*pchan), field)?;
                match field {
                    Field::ScaleIn | Field::ScaleOut => {
                        Prop::scale([values.first(), values.get(1), values.get(2)].map(|v| v.copied().unwrap_or(1.0)))
                    }
                    _ => Prop::floats(values),
                }
            }
        })
    }

    fn find_curve(&self, path: &str) -> Option<Prop> {
        let cu = self.block.typed_first::<dna::Curve>()?;
        match path {
            "eval_time" => Some(Prop::floats([cu.ctime])),
            "path_duration" => {
                Some(Prop::new(PropKind::Int, MixMode::Add, 0.0, vec![cu.pathlen as f32]).with_range(1.0, 1_048_574.0))
            }
            _ => None,
        }
    }

    fn find_key(&self, path: &str) -> Option<Prop> {
        let key = self.block.typed_first::<dna::Key>()?;
        if path == "eval_time" {
            return Some(Prop::floats([key.ctime]));
        }
        let (name, rest) = quoted_name(path.strip_prefix("key_blocks")?)?;
        let blocks = self.reader.list::<dna::KeyBlock>(key.block);
        let (_, kb) = blocks.iter().find(|(_, kb)| str_of(&kb.name) == name)?;
        match rest {
            ".value" => Some(Prop::floats([kb.curval]).with_range(kb.slidermin, kb.slidermax)),
            ".mute" => Some(Prop::flag(kb.flag & 1 != 0)),
            _ => None,
        }
    }

    /// A custom property in a group of them (`IDP_GetPropertyFromGroup`).
    fn custom(&self, group: Ptr, name: &str) -> Option<Prop> {
        let r = &self.reader;
        let group = r.one::<IDProperty>(group)?;
        let (_, p) = r.list::<IDProperty>(group.data.group).into_iter().find(|(_, p)| str_of(&p.name) == name)?;
        let double =
            |p: &IDProperty| f64::from_bits(u64::from(p.data.val as u32) | u64::from(p.data.val2 as u32) << 32) as f32;
        // `eIDPropertyType`.
        const INT: i8 = 1;
        const FLOAT: i8 = 2;
        const ARRAY: i8 = 5;
        const DOUBLE: i8 = 8;
        const BOOLEAN: i8 = 10;
        let number = match (p.r#type, p.subtype) {
            (ARRAY, t) | (t, _) => t,
        };
        let values: Vec<f32> = match (p.r#type, number) {
            (INT, _) => vec![p.data.val as f32],
            (FLOAT, _) => vec![f32::from_bits(p.data.val as u32)],
            (DOUBLE, _) => vec![double(&p)],
            (BOOLEAN, _) => vec![f32::from(p.data.val as i8)],
            (ARRAY, INT) => r.array::<i32>(p.data.pointer, p.len).into_iter().map(|v| v as f32).collect(),
            (ARRAY, FLOAT) => r.array::<f32>(p.data.pointer, p.len),
            (ARRAY, DOUBLE) => r.array::<f64>(p.data.pointer, p.len).into_iter().map(|v| v as f32).collect(),
            (ARRAY, BOOLEAN) => r.array::<i8>(p.data.pointer, p.len).into_iter().map(f32::from).collect(),
            _ => return None,
        };
        let kind = match number {
            INT => PropKind::Int,
            BOOLEAN => PropKind::Boolean,
            _ => PropKind::Float,
        };
        let mut prop = Prop::new(kind, MixMode::Add, 0.0, values);
        if p.r#type == ARRAY {
            prop.info.array_length = prop.values.len();
        }
        // Defaults and range are with the settings for its button.
        match number {
            INT => {
                let ui = r.one::<dna::IDPropertyUIDataInt>(p.ui_data).unwrap_or(Zeroable::zeroed());
                prop.set_default(
                    ui.default_value as f32,
                    r.array::<i32>(ui.default_array, ui.default_array_len),
                    |v| v as f32,
                );
                if ui.min < ui.max {
                    prop.range = [ui.min as f32, ui.max as f32];
                }
            }
            BOOLEAN => {
                let ui = r.one::<dna::IDPropertyUIDataBool>(p.ui_data).unwrap_or(Zeroable::zeroed());
                let array = r.array::<i8>(ui.default_array, ui.default_array_len);
                prop.set_default(f32::from(ui.default_value), array, f32::from);
            }
            _ => {
                let ui = r.one::<dna::IDPropertyUIDataFloat>(p.ui_data).unwrap_or(Zeroable::zeroed());
                prop.set_default(
                    ui.default_value as f32,
                    r.array::<f64>(ui.default_array, ui.default_array_len),
                    |v| v as f32,
                );
                if ui.min < ui.max {
                    prop.range = [ui.min as f32, ui.max as f32];
                }
            }
        }
        Some(prop)
    }
}

impl Prop {
    fn set_default<T: Copy>(&mut self, single: f32, array: Vec<T>, number: impl Fn(T) -> f32) {
        self.default.fill(single);
        for (d, v) in self.default.iter_mut().zip(array) {
            *d = number(v);
        }
    }
}

impl AnimatedData for DnaId<'_> {
    fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
        if let Some(id) = self.by_path.get(rna_path) {
            return *id;
        }
        let id = self.find(rna_path).and_then(|p| {
            self.props.push(p);
            PropId::try_from(self.props.len() - 1).ok()
        });
        self.by_path.insert(rna_path.to_owned(), id);
        id
    }

    fn info(&self, prop: PropId) -> PropInfo {
        self.props.get(prop as usize).map_or(NO_PROP, |p| p.info)
    }

    fn default_value(&self, prop: PropId, index: usize) -> f32 {
        self.props.get(prop as usize).and_then(|p| p.default.get(index)).copied().unwrap_or(0.0)
    }

    fn read(&self, prop: PropId, index: usize) -> f32 {
        self.props.get(prop as usize).and_then(|p| p.values.get(index)).copied().unwrap_or(0.0)
    }

    fn write(&mut self, prop: PropId, index: usize, value: f32) {
        if let Some(p) = self.props.get_mut(prop as usize) {
            let [min, max] = p.range;
            if let Some(v) = p.values.get_mut(index) {
                // `RNA_property_float_clamp`.
                *v = if value < min {
                    min
                } else if value > max {
                    max
                } else {
                    value
                };
            }
        }
    }
}

/// An ID with its animation.
pub struct AnimatedIdData<'a> {
    pub id: AnimatedId,
    pub adt: AnimData,
    pub data: DnaId<'a>,
    cache: AnimCache,
}

/// The IDs of a file that the animation system works on: those with animation, and all objects, with
/// what is evaluated of them.
pub struct AnimScene<'a> {
    pub actions: Actions,
    pub ids: FxHashMap<Ptr, AnimatedIdData<'a>>,
    /// The objects, their poses and paths.
    pub objects: EvalObjects<'a>,
    /// The order things are evaluated in, once it was needed.
    order: Option<Vec<Op>>,
}

impl<'a> AnimScene<'a> {
    #[must_use]
    pub fn read(file: &'a BlendFile) -> AnimScene<'a> {
        let mut actions = Actions::read(file);
        let mut ids = FxHashMap::default();
        for (i, b) in file.blocks().iter().enumerate().filter(|(_, b)| b.is_id()) {
            let Some(block) = u32::try_from(i).ok().and_then(|i| file.block(i)) else { continue };
            let adt = AnimData::read(block);
            if adt.is_none() && b.code_str() != "OB" {
                continue;
            }
            let id = AnimatedId::new(&format!("{}{}", b.code_str(), block.id_name()));
            let mut adt = adt.unwrap_or_default();
            if is_before_slots(file) {
                adt.assign_legacy_slots(&mut actions, &id);
            }
            ids.insert(Ptr(b.old), AnimatedIdData { id, adt, data: DnaId::new(block), cache: AnimCache::new() });
        }
        AnimScene { actions, ids, objects: EvalObjects::read(file), order: None }
    }

    /// An ID by its name with its type in front (`OBCube`).
    pub fn id_mut(&mut self, name: &str) -> Option<&mut AnimatedIdData<'a>> {
        self.ids.values_mut().find(|i| i.id.name == name)
    }

    /// An evaluated object by its name.
    #[must_use]
    pub fn object_named(&self, name: &str) -> Option<&EvalObject<'a>> {
        self.objects.map.values().find(|o| o.name == name)
    }

    /// Evaluates all Actions and NLA tracks at a time. What objects, bones and constraints have of it
    /// is put there.
    pub fn evaluate_animation(&mut self, eval_time: f32) {
        for (ptr, i) in &mut self.ids {
            evaluate_animdata(&mut i.data, &i.adt, &self.actions, &mut i.cache, eval_time);
            if i.data.props.is_empty() {
                continue;
            }
            bind(&mut i.data, *ptr, &self.objects);
            if let Some(ob) = self.objects.get_mut(*ptr) {
                i.data.placed().for_each(|(place, v)| ob.set_animated(place, v));
            } else if let Some(key) = self.objects.keys.get_mut(ptr) {
                i.data.placed().for_each(|(place, v)| key.set_animated(place, v));
            } else if i.data.places.iter().any(Option::is_some) {
                for ob in self.objects.map.values_mut().filter(|o| o.data == *ptr) {
                    i.data.placed().for_each(|(place, v)| ob.set_animated(place, v));
                }
            }
        }
    }

    /// Evaluates everything at a time: the animation, then transforms, poses and drivers, each after
    /// what it depends on.
    pub fn evaluate(&mut self, eval_time: f32) {
        self.evaluate_animation(eval_time);
        let order = self.order.take().unwrap_or_else(|| {
            let mut driven: Vec<(&str, Driven<'_>)> = self
                .ids
                .iter()
                .filter(|(_, i)| !i.adt.drivers.is_empty())
                .map(|(id, i)| (i.id.name.as_str(), Driven { id: *id, drivers: &i.adt.drivers }))
                .collect();
            driven.sort_by(|a, b| a.0.cmp(b.0).then(a.1.id.0.cmp(&b.1.id.0)));
            let driven: Vec<Driven<'_>> = driven.into_iter().map(|(_, d)| d).collect();
            anim_graph::build(&self.objects, &driven)
        });
        for op in &order {
            match *op {
                Op::Driver(id, i) => {
                    self.evaluate_driver(id, i, eval_time);
                }
                op => op.run(&mut self.objects, &self.actions),
            }
        }
        self.order = Some(order);
    }

    /// To be called when constraints, parents, bones or drivers are added or removed.
    pub fn relations_changed(&mut self) {
        self.order = None;
    }

    /// One driver of an ID.
    fn evaluate_driver(&mut self, ptr: Ptr, index: usize, eval_time: f32) -> Option<()> {
        // The ID itself is read from while its driver is evaluated, and written after.
        let i = self.ids.get_mut(&ptr)?;
        let mut drivers = std::mem::take(&mut i.adt.drivers);
        if let Some(fcu) = drivers.get(index) {
            i.data.resolve(&fcu.rna_path);
        }
        let mut results = Results::default();
        if let (Some(i), Some(fcu)) = (self.ids.get(&ptr), drivers.get_mut(index..index + 1)) {
            results.data = Some(&i.data);
            evaluate_drivers(&mut results, fcu, &DriverContext::new(eval_time, self));
        }
        let values = results.values;
        let i = self.ids.get_mut(&ptr)?;
        i.adt.drivers = drivers;
        if values.is_empty() {
            return None;
        }
        bind(&mut i.data, ptr, &self.objects);
        for (prop, index, value) in values {
            i.data.write(prop, index, value);
            let place = i.data.places.get(prop as usize).copied().flatten();
            let (Some(place), Some(p)) = (place, i.data.props.get(prop as usize)) else { continue };
            if let Some(ob) = self.objects.get_mut(ptr) {
                ob.set_animated(place, &p.values);
            } else if let Some(key) = self.objects.keys.get_mut(&ptr) {
                key.set_animated(place, &p.values);
            } else {
                for ob in self.objects.map.values_mut().filter(|o| o.data == ptr) {
                    ob.set_animated(place, &p.values);
                }
            }
        }
        Some(())
    }
}

/// Finds what of the evaluated objects the properties of an ID belong to.
fn bind(data: &mut DnaId<'_>, ptr: Ptr, objects: &EvalObjects<'_>) {
    if let Some(ob) = objects.get(ptr) {
        data.bind(|path| Place::in_object(path, ob));
    } else if let Some(key) = objects.keys.get(&ptr) {
        data.bind(|path| key.place(path));
    } else if data.code == *b"CU" {
        data.bind(Place::in_curve);
    } else {
        data.bind(|_| None);
    }
}

/// Where the results of an ID's drivers go before they are written.
#[derive(Default)]
struct Results<'r> {
    data: Option<&'r DnaId<'r>>,
    values: Vec<(PropId, usize, f32)>,
}

impl AnimatedData for Results<'_> {
    fn resolve(&mut self, rna_path: &str) -> Option<PropId> {
        self.data?.by_path.get(rna_path).copied().flatten()
    }

    fn info(&self, prop: PropId) -> PropInfo {
        self.data.map_or(NO_PROP, |d| d.info(prop))
    }

    fn default_value(&self, prop: PropId, index: usize) -> f32 {
        self.data.map_or(0.0, |d| d.default_value(prop, index))
    }

    fn read(&self, prop: PropId, index: usize) -> f32 {
        self.data.map_or(0.0, |d| d.read(prop, index))
    }

    fn write(&mut self, prop: PropId, index: usize, value: f32) {
        self.values.push((prop, index, value));
    }
}

impl DriverSource for AnimScene<'_> {
    fn property(&self, id: Ptr, rna_path: &str) -> PropertyValue {
        let Some(i) = self.ids.get(&id) else { return PropertyValue::NotFound };
        // `location[1]` or `["prop"][1]`: an index at the end.
        let lookup = |path: &str| -> Option<Prop> {
            match i.data.by_path.get(path).copied().flatten() {
                Some(p) => i.data.props.get(p as usize).cloned(),
                None => i.data.find(path),
            }
        };
        if let Some(p) = lookup(rna_path) {
            return match (p.info.array_length, p.values.first()) {
                (0, Some(v)) => PropertyValue::Value(*v),
                _ => PropertyValue::OutOfBounds,
            };
        }
        // `RNA_property_array_item_index`: `location.x`, `rotation_quaternion.w`, `color.r`.
        if let Some((path, letter)) = rna_path.rsplit_once('.')
            && let Some(p) = lookup(path).filter(|p| p.info.array_length > 0)
        {
            let letters = match p.info.mix_mode {
                MixMode::Quaternion | MixMode::AxisAngle => ["w", "x", "y", "z"],
                _ if path == "color" => ["r", "g", "b", "a"],
                _ => ["x", "y", "z", "w"],
            };
            let index = letters.iter().position(|l| *l == letter).filter(|_| p.info.subtype != PropSubType::Other);
            return match index.and_then(|i| p.values.get(i)) {
                Some(v) => PropertyValue::Value(*v),
                None => PropertyValue::NotFound,
            };
        }
        let with_index = rna_path.strip_suffix(']').and_then(|p| p.rsplit_once('['));
        let Some((path, index)) = with_index.and_then(|(p, i)| Some((p, i.parse::<usize>().ok()?))) else {
            return PropertyValue::NotFound;
        };
        match lookup(path) {
            Some(p) => p.values.get(index).map_or(PropertyValue::OutOfBounds, |v| PropertyValue::Value(*v)),
            None => PropertyValue::NotFound,
        }
    }

    fn context_property(&self, _: i32, _: &str) -> PropertyValue {
        // Seam: the properties of scenes and view layers come with RNA.
        PropertyValue::NotFound
    }

    fn object(&self, id: Ptr) -> Option<ObjectTransform> {
        let ob = self.objects.get(id)?;
        Some(ObjectTransform {
            world: ob.object_to_world,
            loc: ob.ob.loc,
            rot: ob.ob.rot,
            rotmode: i16::try_from(ob.ob.rotmode).unwrap_or(ROT_MODE_EUL),
            local: ob.ob.to_mat4(),
            local_with_constraints: world_to_local(&self.objects, ob, None),
        })
    }

    fn bone(&self, id: Ptr, name: &str) -> Option<BoneTransform> {
        let ob = self.objects.get(id)?;
        let (arm, pose) = ob.posed()?;
        let i = arm.find(name)?;
        let c = pose.at(i);
        Some(BoneTransform {
            pose_mat: c.pose_mat,
            pose_head: c.pose_head,
            loc: c.loc,
            eul: c.eul,
            rotmode: c.rotmode,
            local: c.to_mat4(arm.bone(i)),
            local_with_constraints: world_to_local(&self.objects, ob, Some(i)),
        })
    }
}
