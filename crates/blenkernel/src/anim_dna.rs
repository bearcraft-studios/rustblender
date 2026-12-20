// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The animated properties of IDs in a file, for the animation system.
//!
//! **Seam, until RNA:** paths lead here to the properties that are animated most (the transforms of
//! objects and bones, visibility, colour, shape key values, custom properties), with the defaults,
//! ranges and kinds the original's RNA gives them (`rna_object.cc`, `rna_pose.cc`, `rna_key.cc`,
//! v5.3.1). Any other path leads nowhere, as a wrong one would. RNA replaces this file by the same
//! trait ([`AnimatedData`]) over every property there is.
//!
//! The values are read from the file once, kept as numbers and changed here; the file stays as it
//! is. [`AnimScene`] holds the IDs of a file with their animation, evaluates them at a time, and is
//! where drivers find their targets. It doesn't order drivers by what they need (that is the
//! dependency graph's work): drivers see animated values, not those of other drivers.

use crate::action::{Actions, AnimatedId, is_before_slots};
use crate::anim_data::AnimData;
use crate::anim_enums::*;
use crate::anim_sys::{
    AnimCache, AnimatedData, MixMode, PropId, PropInfo, PropKind, PropSubType, evaluate_animdata, evaluate_drivers,
};
use crate::fcurve_driver::{BoneTransform, DriverContext, DriverSource, ObjectTransform, PropertyValue};
use crate::id_read::IdReader;
use crate::object::Object;
use blenlib::{Float3, Float4x4};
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

/// The name in `["name"]` at the start of a path, and the rest of it.
fn quoted_name(path: &str) -> Option<(String, &str)> {
    let rest = path.strip_prefix("[\"")?;
    let mut name = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return rest.get(i + 1..)?.strip_prefix(']').map(|rest| (name, rest)),
            '\\' => name.push(match chars.next()?.1 {
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                'a' => '\x07',
                'b' => '\x08',
                'f' => '\x0C',
                c => c,
            }),
            c => name.push(c),
        }
    }
    None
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
        DnaId { reader, block, code: [a, b], object, bones, props: Vec::new(), by_path: FxHashMap::default() }
    }

    /// The value of a property now: animated, else as it is in the file.
    pub fn value(&mut self, path: &str) -> Option<&[f32]> {
        let id = self.resolve(path)?;
        self.props.get(id as usize).map(|p| p.values.as_slice())
    }

    /// The value of a property that was animated; nothing for one that nothing led to.
    fn animated(&self, path: &str) -> Option<&[f32]> {
        let id = self.by_path.get(path).copied().flatten()?;
        self.props.get(id as usize).map(|p| p.values.as_slice())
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
            _ => None,
        }
    }

    fn find_object(&self, path: &str) -> Option<Prop> {
        let ob = self.object.as_ref()?;
        if let Some(rest) = path.strip_prefix("pose.bones") {
            let (name, rest) = quoted_name(rest)?;
            return self.find_bone(self.bones.get(&name)?, rest);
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
            _ => return None,
        })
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

/// The IDs of a file that the animation system works on: those with animation, and all objects.
pub struct AnimScene<'a> {
    pub actions: Actions,
    pub ids: FxHashMap<Ptr, AnimatedIdData<'a>>,
    /// The objects as they are in the file, for their transforms.
    objects: FxHashMap<Ptr, Object>,
    /// The address of each object by its block.
    object_at: FxHashMap<u32, Ptr>,
}

impl<'a> AnimScene<'a> {
    #[must_use]
    pub fn read(file: &'a BlendFile) -> AnimScene<'a> {
        let mut actions = Actions::read(file);
        let mut ids = FxHashMap::default();
        let (mut objects, mut object_at) = (FxHashMap::default(), FxHashMap::default());
        for (i, b) in file.blocks().iter().enumerate().filter(|(_, b)| b.is_id()) {
            let Some(block) = u32::try_from(i).ok().and_then(|i| file.block(i)) else { continue };
            let is_object = b.code_str() == "OB";
            let adt = AnimData::read(block);
            if adt.is_none() && !is_object {
                continue;
            }
            let id = AnimatedId::new(&format!("{}{}", b.code_str(), block.id_name()));
            let mut adt = adt.unwrap_or_default();
            if is_before_slots(file) {
                adt.assign_legacy_slots(&mut actions, &id);
            }
            if is_object && let Some(ob) = Object::read(block) {
                object_at.insert(block.index, Ptr(b.old));
                objects.insert(Ptr(b.old), ob);
            }
            ids.insert(Ptr(b.old), AnimatedIdData { id, adt, data: DnaId::new(block), cache: AnimCache::new() });
        }
        AnimScene { actions, ids, objects, object_at }
    }

    /// An ID by its name with its type in front (`OBCube`).
    pub fn id_mut(&mut self, name: &str) -> Option<&mut AnimatedIdData<'a>> {
        self.ids.values_mut().find(|i| i.id.name == name)
    }

    /// Evaluates all animation at a time, then all drivers.
    pub fn evaluate(&mut self, eval_time: f32) {
        for i in self.ids.values_mut() {
            evaluate_animdata(&mut i.data, &i.adt, &self.actions, &mut i.cache, eval_time);
        }
        let driven: Vec<Ptr> = self.ids.iter().filter(|(_, i)| !i.adt.drivers.is_empty()).map(|(p, _)| *p).collect();
        for ptr in driven {
            // The ID itself is read from while its drivers are evaluated, and written after.
            let Some(mut drivers) = self.ids.get_mut(&ptr).map(|i| std::mem::take(&mut i.adt.drivers)) else {
                continue;
            };
            let mut results = Results::default();
            if let Some(i) = self.ids.get_mut(&ptr) {
                for f in &drivers {
                    i.data.resolve(&f.rna_path);
                }
            }
            if let Some(i) = self.ids.get(&ptr) {
                results.data = Some(&i.data);
                evaluate_drivers(&mut results, &mut drivers, &DriverContext::new(eval_time, self));
            }
            let values = results.values;
            if let Some(i) = self.ids.get_mut(&ptr) {
                for (prop, index, value) in values {
                    i.data.write(prop, index, value);
                }
                i.adt.drivers = drivers;
            }
        }
    }

    /// An object with its animated values.
    fn object_now(&self, ptr: Ptr) -> Option<Object> {
        let mut ob = self.objects.get(&ptr)?.clone();
        let data = &self.ids.get(&ptr)?.data;
        let set = |path: &str, to: &mut [f32]| {
            if let Some(v) = data.animated(path).filter(|v| v.len() == to.len()) {
                to.copy_from_slice(v);
            }
        };
        set("location", &mut ob.loc);
        set("rotation_euler", &mut ob.rot);
        set("rotation_quaternion", &mut ob.quat);
        set("scale", &mut ob.scale);
        set("delta_location", &mut ob.dloc);
        set("delta_rotation_euler", &mut ob.drot);
        set("delta_rotation_quaternion", &mut ob.dquat);
        set("delta_scale", &mut ob.dscale);
        if let Some(&[angle, x, y, z]) = data.animated("rotation_axis_angle") {
            (ob.rot_angle, ob.rot_axis) = (angle, [x, y, z]);
        }
        Some(ob)
    }

    /// An object's matrix in the world, and that of its parent with the inverse it was given
    /// (plain object parents only, see `object.rs`; constraints aren't there yet).
    fn world(&self, ptr: Ptr, depth: usize) -> Option<(Object, Float4x4, Option<Float4x4>)> {
        let ob = self.object_now(ptr)?;
        let local = ob.to_mat4();
        let parent = ob.parent.and_then(|b| self.object_at.get(&b)).filter(|_| depth < 256);
        match parent.and_then(|&p| self.world(p, depth + 1)) {
            Some((_, parent, _)) => {
                let space = parent.mul(&ob.parentinv);
                let world = space.mul(&local);
                Some((ob, world, Some(space)))
            }
            None => Some((ob, local, None)),
        }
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
        let (ob, world, parent) = self.world(id, 0)?;
        let local = ob.to_mat4();
        // `BKE_constraint_mat_convertspace` from world to local space.
        let space = parent.unwrap_or_else(|| local.normalized_axes().with_location([0.0; 3]));
        Some(ObjectTransform {
            world,
            loc: ob.loc,
            rot: ob.rot,
            rotmode: i16::try_from(ob.rotmode).unwrap_or(ROT_MODE_EUL),
            local,
            local_with_constraints: space.inverted_safe().mul(&world),
        })
    }

    fn bone(&self, _: Ptr, _: &str) -> Option<BoneTransform> {
        // Seam: poses are evaluated once armatures are ported.
        None
    }
}
