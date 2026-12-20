// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/fcurve_driver.cc (v5.3.1).

//! Drivers: values calculated from other values (properties, rotations, distances, transforms of
//! objects and bones) by averaging, adding, or an expression.
//!
//! What the targets are is asked of a [`DriverSource`]: the evaluated scene once there is a
//! dependency graph, the data of a file until then.
//!
//! **Seam:** expressions beyond [`blenlib::expr_pylike_eval`] need Python; they give 0 and are told
//! apart by [`ChannelDriver::needs_python`].

use crate::anim_enums::*;
use crate::id_read::IdReader;
use blenlib::expr_pylike_eval::{EvalError, Expression};
use blenlib::math_base::{safe_acosf, safe_asinf};
use blenlib::math_rotation::{
    Quat, compatible_eul, conjugate_qt, mat4_to_eulo, mat4_to_quat, mul_qt, quat_split_swing_and_twist,
};
use blenlib::math_vector::len_v3v3;
use blenlib::string_utils::uniquename;
use blenlib::{Float3, Float4x4, len_v3};
use dna::{Ptr, str_of};
use std::cell::Cell;
use std::f32::consts::PI;
use std::sync::OnceLock;

/// `DriverTarget`.
#[derive(Debug, Clone, Default)]
pub struct DriverTarget {
    /// The ID it reads from.
    pub id: Ptr,
    pub rna_path: String,
    /// A bone, for objects that have them.
    pub pchan_name: String,
    /// `eDriverTarget_TransformChannels`.
    pub trans_chan: i16,
    /// `eDriverTarget_RotationMode`.
    pub rotation_mode: i8,
    pub flag: i16,
    pub options: i16,
    pub idtype: i32,
    pub context_property: i32,
    pub fallback_value: f32,
}

/// `DriverVar`.
#[derive(Debug, Clone, Default)]
pub struct DriverVar {
    pub name: String,
    /// The targets its type uses. (The original keeps room for eight.)
    pub targets: Vec<DriverTarget>,
    /// `eDriverVar_Types`.
    pub kind: i8,
    pub flag: i16,
}

/// `ChannelDriver`.
#[derive(Debug, Clone, Default)]
pub struct ChannelDriver {
    pub variables: Vec<DriverVar>,
    pub expression: String,
    /// The value a driver of a type unknown to this version keeps.
    pub curval: f32,
    pub influence: f32,
    /// `eDriver_Types`.
    pub kind: i32,
    pub flag: i32,
    /// The parsed expression, made when it is first needed.
    expr_simple: OnceLock<Expression>,
}

/// What became of looking up a property for a driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropertyValue {
    /// Booleans, integers and enums as numbers; strings and other types as 0.
    Value(f32),
    /// The ID or the path isn't there.
    NotFound,
    /// The index is missing or outside the array.
    OutOfBounds,
}

/// What a driver reads of an object.
#[derive(Debug, Clone, Copy)]
pub struct ObjectTransform {
    /// `object_to_world`.
    pub world: Float4x4,
    pub loc: Float3,
    pub rot: Float3,
    pub rotmode: i16,
    /// `BKE_object_to_mat4`: from its own location, rotation and scale.
    pub local: Float4x4,
    /// The world matrix in local space (`BKE_constraint_mat_convertspace`).
    pub local_with_constraints: Float4x4,
}

/// What a driver reads of a bone in a pose.
#[derive(Debug, Clone, Copy)]
pub struct BoneTransform {
    pub pose_mat: Float4x4,
    pub pose_head: Float3,
    pub loc: Float3,
    pub eul: Float3,
    pub rotmode: i16,
    /// `BKE_pchan_to_mat4`.
    pub local: Float4x4,
    /// The pose matrix in local space (`BKE_constraint_mat_convertspace`).
    pub local_with_constraints: Float4x4,
}

/// Where drivers get their targets from.
pub trait DriverSource {
    /// `RNA_path_resolve_property_full` from an ID, and the value there.
    fn property(&self, id: Ptr, rna_path: &str) -> PropertyValue;

    /// The same from the active scene or view layer (`eDriverTarget_ContextProperty`).
    fn context_property(&self, which: i32, rna_path: &str) -> PropertyValue;

    /// An object; `None` for other types of ID.
    fn object(&self, id: Ptr) -> Option<ObjectTransform>;

    /// A bone in an object's pose.
    fn bone(&self, id: Ptr, name: &str) -> Option<BoneTransform>;
}

/// A source without anything in it.
pub struct NoSource;

impl DriverSource for NoSource {
    fn property(&self, _: Ptr, _: &str) -> PropertyValue {
        PropertyValue::NotFound
    }

    fn context_property(&self, _: i32, _: &str) -> PropertyValue {
        PropertyValue::NotFound
    }

    fn object(&self, _: Ptr) -> Option<ObjectTransform> {
        None
    }

    fn bone(&self, _: Ptr, _: &str) -> Option<BoneTransform> {
        None
    }
}

/// `AnimationEvalContext`: the time, and where targets are looked up.
pub struct DriverContext<'a> {
    pub eval_time: f32,
    pub source: &'a dyn DriverSource,
    /// Set when a target wasn't there or an expression had no result: the driver is invalid then
    /// (`DRIVER_FLAG_INVALID`), and not evaluated again until it is changed.
    pub failed: Cell<bool>,
}

impl<'a> DriverContext<'a> {
    #[must_use]
    pub fn new(eval_time: f32, source: &'a dyn DriverSource) -> Self {
        DriverContext { eval_time, source, failed: Cell::new(false) }
    }
}

impl DriverContext<'static> {
    /// A time alone, for curves without drivers.
    #[must_use]
    pub fn at(eval_time: f32) -> Self {
        DriverContext::new(eval_time, &NoSource)
    }
}

/// `get_dvar_typeinfo`: how many targets a type of variable has and the flags they start with.
fn dvar_typeinfo(kind: i8) -> Option<(usize, i16)> {
    let object = DTAR_FLAG_STRUCT_REF | DTAR_FLAG_ID_OB_ONLY;
    match kind {
        DVAR_TYPE_SINGLE_PROP | DVAR_TYPE_CONTEXT_PROP => Some((1, 0)),
        DVAR_TYPE_ROT_DIFF | DVAR_TYPE_LOC_DIFF => Some((2, object)),
        DVAR_TYPE_TRANSFORM_CHAN => Some((1, object)),
        _ => None,
    }
}

impl DriverVar {
    /// `driver_change_variable_type`.
    pub fn change_type(&mut self, kind: i8) {
        let Some((num_targets, flag)) = dvar_typeinfo(kind) else { return };
        self.kind = kind;
        self.targets.resize_with(num_targets, DriverTarget::default);
        for dtar in &mut self.targets {
            dtar.flag = flag;
            // Object ID types only, or the type not yet initialized.
            if flag & DTAR_FLAG_ID_OB_ONLY != 0 || dtar.idtype == 0 {
                dtar.idtype = i32::from(i16::from_le_bytes(*b"OB"));
            }
        }
    }

    /// `driver_variable_name_validate`: the flags that say what is wrong with its name.
    pub fn validate_name(&mut self) {
        const SPECIAL: &[u8] = b"~`!@#$%^&*+=-/\\?:;<>{}[]| .\t\n\r";
        self.flag &= !DVAR_ALL_INVALID_FLAGS;
        let name = self.name.as_bytes();
        match name.first() {
            None => self.flag |= DVAR_FLAG_INVALID_EMPTY,
            // Must start with a letter (those of other languages are fine too). Underscores would
            // make it harder to rule out security risks.
            Some(b'0'..=b'9') => self.flag |= DVAR_FLAG_INVALID_START_NUM,
            Some(b'_') => self.flag |= DVAR_FLAG_INVALID_START_CHAR,
            _ => {}
        }
        if name.contains(&b' ') {
            self.flag |= DVAR_FLAG_INVALID_HAS_SPACE;
        }
        if name.contains(&b'.') {
            self.flag |= DVAR_FLAG_INVALID_HAS_DOT;
        }
        for c in SPECIAL {
            match name.iter().position(|b| b == c) {
                Some(0) => self.flag |= DVAR_FLAG_INVALID_START_CHAR,
                Some(_) => self.flag |= DVAR_FLAG_INVALID_HAS_SPECIAL,
                None => {}
            }
        }
        if PYTHON_KEYWORDS.contains(&self.name.as_str()) {
            self.flag |= DVAR_FLAG_INVALID_PY_KEYWORD;
        }
        if self.flag & DVAR_ALL_INVALID_FLAGS != 0 {
            self.flag |= DVAR_FLAG_INVALID_NAME;
        }
    }
}

/// `keyword.kwlist` of Python 3.13 (`BPY_string_is_keyword`).
const PYTHON_KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

impl ChannelDriver {
    /// `driver_add_new_variable`: a new variable with a name of its own; its index.
    pub fn add_new_variable(&mut self) -> usize {
        let name = uniquename("var", '_', |n| self.variables.iter().any(|v| v.name == n));
        let mut dvar = DriverVar { name, ..DriverVar::default() };
        dvar.change_type(DVAR_TYPE_SINGLE_PROP);
        self.variables.push(dvar);
        self.invalidate_expression();
        self.variables.len() - 1
    }

    /// `BKE_driver_invalidate_expression`: after its text or the names of its variables changed.
    pub fn invalidate_expression(&mut self) {
        self.expr_simple = OnceLock::new();
        self.flag |= DRIVER_FLAG_RECOMPILE | DRIVER_FLAG_RENAMEVAR;
    }

    /// `driver_compile_simple_expr`.
    fn simple_expression(&self) -> &Expression {
        self.expr_simple.get_or_init(|| {
            let mut names = Vec::with_capacity(self.variables.len() + 1);
            names.push("frame");
            names.extend(self.variables.iter().map(|v| v.name.as_str()));
            Expression::parse(&self.expression, &names)
        })
    }

    /// `BKE_driver_has_simple_expression`.
    #[must_use]
    pub fn has_simple_expression(&self) -> bool {
        self.kind == DRIVER_TYPE_PYTHON && self.simple_expression().is_valid()
    }

    /// An expression only Python can run (a seam: it gives 0 until there is Python).
    #[must_use]
    pub fn needs_python(&self) -> bool {
        self.kind == DRIVER_TYPE_PYTHON && !self.expression.is_empty() && !self.simple_expression().is_valid()
    }

    /// `BKE_driver_expression_depends_on_time`.
    #[must_use]
    pub fn depends_on_time(&self) -> bool {
        if self.kind != DRIVER_TYPE_PYTHON {
            return false;
        }
        if self.has_simple_expression() {
            return self.simple_expression().is_using_param(0);
        }
        // Function calls are considered dependent on time, and so is the variable `frame`.
        self.expression.contains('(') || self.expression.contains("frame")
    }

    /// A driver of the file (part of `BKE_fcurve_blend_read_data`).
    #[must_use]
    pub fn read(r: &IdReader<'_>, ptr: Ptr) -> Option<ChannelDriver> {
        let d = r.one::<dna::ChannelDriver>(ptr)?;
        let target = |t: &dna::DriverTarget| DriverTarget {
            id: t.id,
            rna_path: r.string(t.rna_path),
            pchan_name: str_of(&t.pchan_name).into_owned(),
            trans_chan: t.transChan,
            rotation_mode: t.rotation_mode,
            flag: t.flag,
            options: t.options,
            idtype: t.idtype,
            context_property: t.context_property,
            fallback_value: t.fallback_value,
        };
        let variables = r
            .list::<dna::DriverVar>(d.variables)
            .iter()
            .map(|(_, v)| DriverVar {
                name: str_of(&v.name).into_owned(),
                targets: v.targets.iter().take(usize::try_from(v.num_targets).unwrap_or(0)).map(target).collect(),
                kind: v.r#type,
                flag: v.flag,
            })
            .collect();
        Some(ChannelDriver {
            variables,
            expression: str_of(&d.expression).into_owned(),
            curval: d.curval,
            influence: d.influence,
            kind: d.r#type,
            // A fresh chance: the surroundings may be different now (#32155).
            flag: d.flag & !(DRIVER_FLAG_INVALID | DRIVER_FLAG_PYTHON_BLOCKED),
            expr_simple: OnceLock::new(),
        })
    }
}

// The variables' values. `None` is a target that could not be read: it counts as 0, and makes the
// driver invalid.

/// `dtar_get_prop_val`.
fn target_property(context: &DriverContext<'_>, dvar: &DriverVar, dtar: &DriverTarget) -> Option<f32> {
    let value = if dvar.kind == DVAR_TYPE_CONTEXT_PROP {
        context.source.context_property(dtar.context_property, &dtar.rna_path)
    } else if dtar.id.is_null() {
        // Without an ID there is no fallback either.
        return None;
    } else {
        context.source.property(dtar.id, &dtar.rna_path)
    };
    match value {
        PropertyValue::Value(v) => Some(v),
        PropertyValue::NotFound | PropertyValue::OutOfBounds => {
            (dtar.options & DTAR_OPTION_USE_FALLBACK != 0).then_some(dtar.fallback_value)
        }
    }
}

/// The two objects of a difference, when both are there (`driver_check_valid_targets`), each with
/// its bone.
fn two_targets<'v>(
    context: &DriverContext<'_>,
    dvar: &'v DriverVar,
) -> Option<[(&'v DriverTarget, ObjectTransform, Option<BoneTransform>); 2]> {
    let [a, b] = dvar.targets.as_slice() else { return None };
    let target = |t: &'v DriverTarget| {
        let ob = context.source.object(t.id)?;
        Some((t, ob, context.source.bone(t.id, &t.pchan_name)))
    };
    Some([target(a)?, target(b)?])
}

/// `dvar_eval_rotDiff`: the angle between two objects or bones. Bones are taken in the space of
/// their armature.
fn eval_rot_diff(context: &DriverContext<'_>, dvar: &DriverVar) -> Option<f32> {
    let [a, b] = two_targets(context, dvar)?.map(|(_, ob, bone)| mat4_to_quat(&bone.map_or(ob.world, |b| b.pose_mat)));
    let quat = mul_qt(conjugate_qt(a), b);
    let angle = (2.0 * safe_acosf(quat[0])).abs();
    Some(if angle > PI { (2.0 * PI) - angle } else { angle })
}

/// `dvar_eval_locDiff`: the distance between two objects or bones.
fn eval_loc_diff(context: &DriverContext<'_>, dvar: &DriverVar) -> Option<f32> {
    let location = |(dtar, ob, bone): (&DriverTarget, ObjectTransform, Option<BoneTransform>)| -> Float3 {
        let local = dtar.flag & DTAR_FLAG_LOCALSPACE != 0;
        let consts = dtar.flag & DTAR_FLAG_LOCAL_CONSTS != 0;
        match bone {
            Some(b) if local && consts => b.local_with_constraints.location(),
            Some(b) if local => b.loc,
            Some(b) => ob.world.transform_point(b.pose_head),
            None if local && consts => ob.local_with_constraints.location(),
            None if local => ob.loc,
            None => ob.world.location(),
        }
    };
    let [a, b] = two_targets(context, dvar)?.map(location);
    Some(len_v3v3(a, b))
}

/// `dvar_eval_transChan`: one channel of an object's or bone's transform.
fn eval_trans_chan(context: &DriverContext<'_>, dvar: &DriverVar) -> Option<f32> {
    let dtar = dvar.targets.first()?;
    let ob = context.source.object(dtar.id)?;
    let bone = context.source.bone(dtar.id, &dtar.pchan_name);
    if bone.is_none() && !dtar.pchan_name.is_empty() {
        return None;
    }
    let local = dtar.flag & DTAR_FLAG_LOCALSPACE != 0;
    let consts = dtar.flag & DTAR_FLAG_LOCAL_CONSTS != 0;
    let (mat, rotmode, old_eul) = match bone {
        Some(b) if local && consts => (b.local_with_constraints, b.rotmode, b.eul),
        Some(b) if local => (b.local, b.rotmode, b.eul),
        Some(b) => (ob.world.mul(&b.pose_mat), b.rotmode, b.eul),
        None if local && consts => (ob.local_with_constraints, ob.rotmode, ob.rot),
        None if local => (ob.local, ob.rotmode, ob.rot),
        None => (ob.world, ob.rotmode, ob.rot),
    };
    let column = |c: [f32; 4]| [c[0], c[1], c[2]];
    Some(match dtar.trans_chan {
        DTAR_TRANSCHAN_LOCX => mat.0[3][0],
        DTAR_TRANSCHAN_LOCY => mat.0[3][1],
        DTAR_TRANSCHAN_LOCZ => mat.0[3][2],
        // The cube root of the change in volume, equal to the geometric mean of the scale over all
        // three axes unless the matrix includes shear.
        DTAR_TRANSCHAN_SCALE_AVG => mat.volume_scale().cbrt(),
        DTAR_TRANSCHAN_SCALEX => len_v3(column(mat.0[0])),
        DTAR_TRANSCHAN_SCALEY => len_v3(column(mat.0[1])),
        DTAR_TRANSCHAN_SCALEZ => len_v3(column(mat.0[2])),
        rot @ (DTAR_TRANSCHAN_ROTX | DTAR_TRANSCHAN_ROTY | DTAR_TRANSCHAN_ROTZ | DTAR_TRANSCHAN_ROTW) => {
            let channel = match rot {
                DTAR_TRANSCHAN_ROTW => 0,
                DTAR_TRANSCHAN_ROTX => 1,
                DTAR_TRANSCHAN_ROTY => 2,
                _ => 3,
            };
            let order = if rotmode > 0 { i32::from(rotmode) } else { i32::from(ROT_MODE_EUL) };
            let mut quat = target_matrix_to_rot_channels(&mat, order, dtar.rotation_mode, Some(channel), false);
            // The rotation as angles can be written in several ways (#20870): the one closest to
            // the target's own.
            if rotmode > 0 && dtar.rotation_mode == DTAR_ROTMODE_AUTO {
                let eul = compatible_eul([quat[1], quat[2], quat[3]], old_eul);
                quat = [quat[0], eul[0], eul[1], eul[2]];
            }
            let [w, x, y, z] = quat;
            match channel {
                0 => w,
                1 => x,
                2 => y,
                _ => z,
            }
        }
        _ => return Some(0.0),
    })
}

/// `quaternion_to_angles`: a quaternion as angles that stand for the weighted amount of rotation,
/// all of it or one channel.
fn quaternion_to_angles(mut quat: Quat, channel: Option<usize>) -> Quat {
    for (i, v) in quat.iter_mut().enumerate().filter(|(i, _)| channel.is_none_or(|c| c == *i)) {
        *v = 2.0 * if i == 0 { safe_acosf(*v) } else { safe_asinf(*v) };
    }
    quat
}

/// `BKE_driver_target_matrix_to_rot_channels`: a matrix's rotation as W, X, Y, Z in a mode
/// (`eDriverTarget_RotationMode`). `channel`: the only one that is needed.
#[must_use]
pub fn target_matrix_to_rot_channels(
    mat: &Float4x4,
    auto_order: i32,
    rotation_mode: i8,
    channel: Option<usize>,
    angles: bool,
) -> Quat {
    let euler = |order: i32| {
        let e = mat4_to_eulo(order, mat);
        [0.0, e[0], e[1], e[2]]
    };
    match rotation_mode {
        DTAR_ROTMODE_AUTO => euler(auto_order),
        DTAR_ROTMODE_EULER_MIN..=DTAR_ROTMODE_EULER_MAX => euler(i32::from(rotation_mode)),
        DTAR_ROTMODE_QUATERNION => {
            let quat = mat4_to_quat(mat);
            // For the Transformation constraint's convenience, convert to pseudo-angles.
            if angles { quaternion_to_angles(quat, channel) } else { quat }
        }
        DTAR_ROTMODE_SWING_TWIST_X..=DTAR_ROTMODE_SWING_TWIST_Z => {
            let axis = match rotation_mode {
                DTAR_ROTMODE_SWING_TWIST_X => 0,
                DTAR_ROTMODE_SWING_TWIST_Y => 1,
                _ => 2,
            };
            let (twist, swing, _) = quat_split_swing_and_twist(mat4_to_quat(mat), axis);
            // If only the twist angle is needed, the swing isn't.
            let mut quat = if channel == Some(axis + 1) { [0.0; 4] } else { quaternion_to_angles(swing, channel) };
            if let Some(v) = quat.get_mut(axis + 1) {
                *v = twist;
            }
            quat
        }
        _ => [0.0; 4],
    }
}

/// `driver_get_variable_value`.
#[must_use]
pub fn driver_get_variable_value(context: &DriverContext<'_>, dvar: &DriverVar) -> f32 {
    match dvar.kind {
        DVAR_TYPE_SINGLE_PROP | DVAR_TYPE_CONTEXT_PROP => {
            dvar.targets.first().and_then(|t| target_property(context, dvar, t))
        }
        DVAR_TYPE_ROT_DIFF => eval_rot_diff(context, dvar),
        DVAR_TYPE_LOC_DIFF => eval_loc_diff(context, dvar),
        DVAR_TYPE_TRANSFORM_CHAN => eval_trans_chan(context, dvar),
        _ => Some(0.0),
    }
    .unwrap_or_else(|| {
        context.failed.set(true);
        0.0
    })
}

/// `evaluate_driver_python`, for the expressions that don't need Python.
fn evaluate_expression(driver: &ChannelDriver, context: &DriverContext<'_>) -> f32 {
    if driver.expression.is_empty() {
        return 0.0;
    }
    let expr = driver.simple_expression();
    let mut small = [0.0f64; 16];
    let mut big = Vec::new();
    let params = match small.get_mut(..=driver.variables.len()) {
        Some(p) => p,
        None => {
            big.resize(driver.variables.len() + 1, 0.0);
            big.as_mut_slice()
        }
    };
    if !expr.is_valid() {
        // Seam: `BPY_driver_exec`.
        return 0.0;
    }
    let mut values = params.iter_mut();
    if let Some(p) = values.next() {
        *p = f64::from(context.eval_time);
    }
    for (p, dvar) in values.zip(&driver.variables) {
        *p = f64::from(driver_get_variable_value(context, dvar));
    }
    match expr.eval(params) {
        Ok(v) if v.is_finite() => v as f32,
        // A division by zero or a math error makes the driver invalid, with the value 0.
        Err((EvalError::DivByZero | EvalError::Math, _)) => {
            context.failed.set(true);
            0.0
        }
        Ok(_) | Err(_) => 0.0,
    }
}

/// `evaluate_driver`.
#[must_use]
pub fn evaluate_driver(driver: &ChannelDriver, context: &DriverContext<'_>) -> f32 {
    if driver.flag & DRIVER_FLAG_INVALID != 0 {
        return 0.0;
    }
    let mut values = driver.variables.iter().map(|v| driver_get_variable_value(context, v));
    match driver.kind {
        DRIVER_TYPE_AVERAGE | DRIVER_TYPE_SUM => {
            // A single one is used as it is.
            if driver.variables.len() == 1 {
                return values.next().unwrap_or(0.0);
            }
            let value = values.fold(0.0f32, |a, b| a + b);
            match (driver.kind, driver.variables.len()) {
                (DRIVER_TYPE_AVERAGE, 0) => 0.0,
                (DRIVER_TYPE_AVERAGE, n) => value / n as f32,
                _ => value,
            }
        }
        DRIVER_TYPE_MIN | DRIVER_TYPE_MAX => {
            let Some(first) = values.next() else { return 0.0 };
            values.fold(first, |value, v| {
                let better = if driver.kind == DRIVER_TYPE_MAX { v < value } else { value < v };
                if better { value } else { v }
            })
        }
        DRIVER_TYPE_PYTHON => evaluate_expression(driver, context),
        // Other types just use the stored value.
        _ => driver.curval,
    }
}
