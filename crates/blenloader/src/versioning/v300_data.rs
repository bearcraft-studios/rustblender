// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_300.cc (v5.3.1), with what it uses of
// source/blender/blenkernel/intern (armature.cc, curve.cc, idprop.cc, image.cc, lib_override.cc) and
// source/blender/sequencer/intern/strip_time.cc.

//! The steps of 3.x on custom properties, bones, curves, overrides and strips.

use super::anim::{all_fcurves, animated_ids, animdata, escape, set_string};
use super::attributes::{member, unique_name_with};
use super::common::{bones, modifiers, pose_channels};
use super::enums as e;
use super::nodes::{InOut, trees_of};
use super::strips::{each_strip, head};
use super::{idprop, idprop::items};
use crate::bmain::{ListAt, Main};
use blenlib::math_rotation::axis_angle_normalized_to_mat3;
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{IDProperty, Ptr};

type Mat3 = [[f32; 3]; 3];

/// `mul_m3_m3m3`.
fn mul(a: &Mat3, b: &Mat3) -> Mat3 {
    b.map(|b| {
        let at = |j: usize| a.iter().zip(b).map(|(row, f)| row.get(j).copied().unwrap_or(0.0) * f).sum::<f32>();
        [at(0), at(1), at(2)]
    })
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `vec_roll_to_mat3_normalized`.
fn vec_roll_to_mat3(nor: [f32; 3], roll: f32) -> Mat3 {
    const SAFE: f32 = 6.1e-3;
    const CRITICAL: f32 = 2.5e-4;
    let [x, y, z] = nor;
    let alt = x * x + z * z;
    let mut theta = 1.0 + y;
    let b = if theta > SAFE || alt > CRITICAL * CRITICAL {
        if theta <= SAFE {
            theta = alt * 0.5 + alt * alt * 0.125;
        }
        let xz = -x * z / theta;
        [[1.0 - x * x / theta, -x, xz], [x, y, z], [xz, -z, 1.0 - z * z / theta]]
    } else {
        [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]
    };
    mul(&axis_angle_normalized_to_mat3(nor, roll.sin(), roll.cos()).0, &b)
}

/// `legacy_vec_roll_to_mat3_normalized`: as before 3.0.
fn legacy_vec_roll_to_mat3(nor: [f32; 3], roll: f32) -> Mat3 {
    const SAFE: f32 = 1.0e-5;
    const CRITICAL: f32 = 1.0e-9;
    let [x, y, z] = nor;
    let theta = 1.0 + y;
    let alt = x * x + z * z;
    let b = if theta > SAFE {
        let xz = -x * z / theta;
        [[1.0 - x * x / theta, -x, xz], [x, y, z], [xz, -z, 1.0 - z * z / theta]]
    } else if theta > CRITICAL && alt > CRITICAL * CRITICAL {
        let first = (x + z) * (x - z) / -alt;
        let xz = 2.0 * x * z / alt;
        [[first, -x, xz], [x, y, z], [xz, -z, -first]]
    } else {
        [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]
    };
    mul(&axis_angle_normalized_to_mat3(nor, roll.sin(), roll.cos()).0, &b)
}

/// `correct_bone_roll_value`: the roll that gives a bone pointing down the axes it had.
fn correct_roll(head: [f32; 3], tail: [f32; 3], x_axis: [f32; 3], roll: f32) -> f32 {
    let v = [tail[0] - head[0], tail[1] - head[1], tail[2] - head[2]];
    let (v, _) = blenlib::normalize_v3(v);
    if 1.0 + v[1] >= 2.0e-5 || (v[0] == 0.0 && v[2] == 0.0) {
        return roll;
    }
    if dot(vec_roll_to_mat3(v, roll)[0], x_axis) >= 0.999 {
        return roll;
    }
    // `mat3_to_vec_roll`: the turn around Y from the matrix without roll.
    let m = legacy_vec_roll_to_mat3(v, roll);
    let plain = vec_roll_to_mat3(m[1], 0.0);
    (-dot(plain[2], m[0])).atan2(dot(plain[0], m[0]))
}

/// `do_version_bones_roll` (3.0.36).
pub(super) fn bone_rolls(main: &mut Main<'_>) {
    for ar in main.ids(*b"AR") {
        for b in bones(main, ar) {
            main.modify::<dna::Bone>(b, 0, |b| {
                b.roll = correct_roll(b.head, b.tail, b.bone_mat[0], b.roll);
                let [x, y, z, _] = b.arm_mat[0];
                b.arm_roll = correct_roll(b.arm_head, b.arm_tail, [x, y, z], b.arm_roll);
            });
        }
    }
}

/// `calcknots`.
fn knots(points: i32, order: i32, flag: i32) -> Vec<f32> {
    let cyclic = flag & e::CU_NURB_CYCLIC != 0;
    let bezier = flag & e::CU_NURB_BEZIER != 0;
    let end = flag & e::CU_NURB_ENDPOINT != 0;
    let inner = if bezier { order - 1 } else { 1 };
    let first = match (end, bezier) {
        (true, _) => order - i32::from(cyclic),
        (false, true) => inner.min(2),
        (false, false) => 1,
    };
    let tail = match (cyclic, end) {
        (true, _) => 2 * order - 1,
        (false, true) => order,
        (false, false) => 0,
    };
    let count = points + order + if cyclic { order - 1 } else { 0 };
    let mut out: Vec<f32> = Vec::new();
    let mut repeat = first;
    let mut current = 0.0;
    if end && cyclic {
        out.push(current);
        current += 1.0;
    }
    for _ in 0..(count - out.len() as i32 - tail) {
        out.push(current);
        repeat -= 1;
        if repeat == 0 {
            current += 1.0;
            repeat = inner;
        }
    }
    let start = out.first().copied().unwrap_or(0.0);
    for i in 0..usize::try_from(tail).unwrap_or(0) {
        out.push(current + (out.get(i).copied().unwrap_or(0.0) - start));
    }
    // One more, as `makeknots` allocates.
    out.push(0.0);
    out
}

/// `nurb_check_valid`.
fn is_valid(kind: i16, points: i32, order: i32, flag: i32) -> bool {
    if points <= 1 {
        return false;
    }
    if i32::from(kind) != e::CU_NURBS {
        return true;
    }
    if points < order {
        return false;
    }
    if flag & e::CU_NURB_BEZIER == 0 {
        return true;
    }
    if flag & e::CU_NURB_CYCLIC != 0 {
        return order < 2 || points % (order - 1) == 0;
    }
    flag & e::CU_NURB_ENDPOINT != 0 || points > order
}

/// `BKE_nurb_knot_calc_u` and `_v`: the knots of one direction of a spline, made again.
fn knot_calc(main: &mut Main<'_>, owner: usize, nurb: usize, v: bool) {
    let Some(n) = main.get::<dna::Nurb>(nurb, 0).filter(|n| i32::from(n.r#type) == e::CU_NURBS) else { return };
    let (points, order, flag, old) = if v {
        (n.pntsv, i32::from(n.orderv), i32::from(n.flagv), n.knotsv)
    } else {
        (n.pntsu, i32::from(n.orderu), i32::from(n.flagu), n.knotsu)
    };
    if let Some(b) = main.resolve(owner, old) {
        main.remove(b);
    }
    let valid = is_valid(n.r#type, points, order, flag);
    let ptr = if valid {
        let bytes = knots(points, order, flag).into_iter().flat_map(f32::to_le_bytes).collect();
        main.add_raw(owner, bytes)
    } else {
        Ptr::NULL
    };
    main.modify::<dna::Nurb>(nurb, 0, |n| {
        let (knots, flag) = if v { (&mut n.knotsv, &mut n.flagv) } else { (&mut n.knotsu, &mut n.flagu) };
        *knots = ptr;
        if valid {
            *flag &= !(e::CU_NURB_CUSTOM as i16);
        }
    });
}

/// Every spline of the old curves.
fn splines(main: &Main<'_>) -> Vec<(usize, usize, dna::Nurb)> {
    let mut out = Vec::new();
    for cu in main.ids(*b"CU") {
        let Some(c) = main.get::<dna::Curve>(cu, 0) else { continue };
        for n in main.list(cu, c.nurb.first_) {
            out.extend(main.get::<dna::Nurb>(n, 0).map(|v| (cu, n, v)));
        }
    }
    out
}

/// 3.1.6: cyclic splines had no other flags.
pub(super) fn cyclic_knots(main: &mut Main<'_>) {
    let cyclic = e::CU_NURB_CYCLIC as i16;
    for (cu, n, nurb) in splines(main) {
        if nurb.flagu & cyclic != 0 {
            main.modify::<dna::Nurb>(n, 0, |n| n.flagu = cyclic);
            knot_calc(main, cu, n, false);
        }
        if nurb.flagv & cyclic != 0 {
            main.modify::<dna::Nurb>(n, 0, |n| n.flagv = cyclic);
            knot_calc(main, cu, n, true);
        }
    }
}

/// 3.2.6: flags for Bezier knots and end points work together, and with cyclic splines.
pub(super) fn bezier_knots(main: &mut Main<'_>) {
    let [cyclic, bezier, end] = [e::CU_NURB_CYCLIC, e::CU_NURB_BEZIER, e::CU_NURB_ENDPOINT].map(|f| f as i16);
    for (cu, n, nurb) in splines(main) {
        for (v, order, old) in [(false, nurb.orderu, nurb.flagu), (true, nurb.orderv, nurb.flagv)] {
            let mut flag = old;
            let mut changed = true;
            if flag & bezier != 0 && flag & end != 0 {
                flag &= !(bezier | end);
            } else if flag & cyclic != 0 {
                flag = cyclic | (flag & bezier);
            } else {
                changed = false;
            }
            // 3.2 took Bezier knots of order 3 for ones with end points.
            if order == 3 && flag & bezier != 0 {
                flag |= end;
                changed = true;
            }
            if changed {
                main.modify::<dna::Nurb>(n, 0, |n| if v { n.flagv = flag } else { n.flagu = flag });
                knot_calc(main, cu, n, v);
            }
        }
    }
}

/// The library overrides of this file's IDs that are no part of another ID: the ID and its
/// `IDOverrideLibrary`.
fn overrides(main: &Main<'_>) -> Vec<(usize, usize)> {
    main.all_ids()
        .into_iter()
        .filter_map(|id| {
            let h = head::<dna::ID>(main, id).filter(|_| super::anim::is_local(main, id))?;
            let o = main.resolve(id, h.override_library)?;
            main.get::<dna::IDOverrideLibrary>(o, 0).filter(|o| !o.reference.is_null())?;
            Some((id, o))
        })
        .collect()
}

fn properties_at(block: usize) -> ListAt {
    ListAt { block, offset: offset_of!(dna::IDOverrideLibrary, properties) }
}

/// `BKE_lib_override_library_property_find`.
fn find_property(main: &Main<'_>, library: usize, path: &str) -> Option<usize> {
    main.list_at(properties_at(library)).into_iter().find(|&p| {
        let at = main.get::<dna::IDOverrideLibraryProperty>(p, 0).map(|p| p.rna_path);
        at.and_then(|ptr| main.string(library, ptr)).as_deref() == Some(path)
    })
}

/// The operations of a property that insert items: each with its number in `find_property`'s list.
fn insertions(main: &Main<'_>, property: usize) -> Vec<(usize, dna::IDOverrideLibraryPropertyOperation)> {
    let at = ListAt { block: property, offset: offset_of!(dna::IDOverrideLibraryProperty, operations) };
    main.list_at(at)
        .into_iter()
        .filter_map(|b| main.get::<dna::IDOverrideLibraryPropertyOperation>(b, 0).map(|o| (b, o)))
        .filter(|(_, o)| i32::from(o.operation) == e::LIBOVERRIDE_OP_INSERT_AFTER)
        .collect()
}

/// `version_liboverride_rnacollections_insertion_object` for one property: an insertion named the
/// item it goes after, and now names the inserted one too.
fn name_inserted(main: &mut Main<'_>, library: usize, path: &str, names: &[String]) {
    let Some(property) = find_property(main, library, path) else { return };
    for (b, op) in insertions(main, property) {
        // `BLI_listbase_string_or_index_find`.
        let anchor = main.string(library, op.subitem_local_name).filter(|n| !n.is_empty());
        let by_index = || usize::try_from(op.subitem_local_index).ok().filter(|&k| k < names.len());
        let anchor = match anchor {
            Some(n) => names.iter().position(|m| *m == n).or_else(by_index),
            None => by_index(),
        };
        let Some(source) = names.get(anchor.map_or(0, |k| k + 1)) else {
            main.remlink(ListAt { block: property, offset: offset_of!(dna::IDOverrideLibraryProperty, operations) }, b);
            main.remove(b);
            continue;
        };
        let name = main.add_str(library, source);
        main.modify::<dna::IDOverrideLibraryPropertyOperation>(b, 0, |o| {
            o.subitem_reference_name = o.subitem_local_name;
            o.subitem_local_name = name;
            o.subitem_reference_index = o.subitem_local_index;
            o.subitem_local_index += 1;
        });
    }
}

/// 3.0.42 and 3.1.3: insertions of NLA tracks, modifiers and constraints in library overrides.
pub(super) fn override_insertions(main: &mut Main<'_>) {
    for (id, library) in overrides(main) {
        if let Some(p) = find_property(main, library, "animation_data.nla_tracks") {
            for (b, _) in insertions(main, p) {
                main.modify::<dna::IDOverrideLibraryPropertyOperation>(b, 0, |o| {
                    o.subitem_reference_name = o.subitem_local_name;
                    o.subitem_local_name = Ptr::NULL;
                    o.subitem_reference_index = o.subitem_local_index;
                    o.subitem_local_index += 1;
                });
            }
        }
        let Some(o) = main.get::<dna::Object>(id, 0) else { continue };
        let names: Vec<String> = modifiers(main, id)
            .into_iter()
            .filter_map(|b| head::<dna::ModifierData>(main, b))
            .map(|m| dna::str_of(&m.name).into_owned())
            .collect();
        name_inserted(main, library, "modifiers", &names);
        let old: Vec<String> = main
            .list(id, o.greasepencil_modifiers.first_)
            .into_iter()
            .filter_map(|b| head::<dna::GpencilModifierData>(main, b))
            .map(|m| dna::str_of(&m.name).into_owned())
            .collect();
        name_inserted(main, library, "grease_pencil_modifiers", &old);
        let constraints = |main: &Main<'_>, first: Ptr| -> Vec<String> {
            let list = main.list(id, first).into_iter().filter_map(|b| main.get::<dna::bConstraint>(b, 0));
            list.map(|c| dna::str_of(&c.name).into_owned()).collect()
        };
        let own = constraints(main, o.constraints.first_);
        name_inserted(main, library, "constraints", &own);
        for p in pose_channels(main, id) {
            let Some(pchan) = main.get::<dna::bPoseChannel>(p, 0) else { continue };
            let path = format!("pose.bones[\"{}\"].constraints", escape(&dna::str_of(&pchan.name)));
            let own = constraints(main, pchan.constraints.first_);
            name_inserted(main, library, &path, &own);
        }
    }
}

/// 3.2.7: overrides of anything but objects that nothing edited are the system's.
pub(super) fn system_overrides(main: &mut Main<'_>) {
    for (id, library) in overrides(main) {
        if main.get::<dna::Object>(id, 0).is_some() {
            continue;
        }
        // `BKE_lib_override_library_is_user_edited`.
        let edited = main.list_at(properties_at(library)).into_iter().any(|p| {
            let at = ListAt { block: p, offset: offset_of!(dna::IDOverrideLibraryProperty, operations) };
            main.list_at(at).into_iter().any(|b| {
                main.get::<dna::IDOverrideLibraryPropertyOperation>(b, 0).is_some_and(|o| {
                    i32::from(o.flag) & e::LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE == 0
                        && i32::from(o.operation) != e::LIBOVERRIDE_OP_NOOP
                })
            })
        });
        if !edited {
            main.modify::<dna::IDOverrideLibrary>(library, 0, |o| o.flag |= e::LIBOVERRIDE_FLAG_SYSTEM_DEFINED as u32);
        }
    }
}

/// `version_liboverride_nla_frame_start_end` (3.6.11): overrides of the frames of NLA strips name
/// the properties that set them as they are.
pub(super) fn override_nla_frames(main: &mut Main<'_>) {
    fn walk(main: &mut Main<'_>, id: usize, library: usize, parent: &str, first: Ptr, depth: usize) {
        for s in main.list(id, first) {
            let Some(strip) = main.get::<dna::NlaStrip>(s, 0) else { continue };
            let path = format!("{parent}.strips[\"{}\"]", escape(&dna::str_of(&strip.name)));
            for frame in ["frame_start", "frame_end"] {
                let p = find_property(main, library, &format!("{path}.{frame}"));
                let text = p.and_then(|p| main.get::<dna::IDOverrideLibraryProperty>(p, 0));
                if let Some(b) = text.and_then(|p| main.resolve(library, p.rna_path)) {
                    set_string(main, b, &format!("{path}.{frame}_raw"));
                }
            }
            for frame in ["frame_start_ui", "frame_end_ui"] {
                if let Some(p) = find_property(main, library, &format!("{path}.{frame}")) {
                    main.remlink(properties_at(library), p);
                    main.remove_deep(p, &[]);
                }
            }
            if depth < 64 {
                walk(main, id, library, &path, strip.strips.first_, depth + 1);
            }
        }
    }
    for (id, library) in overrides(main) {
        let Some(adt) = animdata(main, (id, id)).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { continue };
        for (k, t) in main.list(id, adt.nla_tracks.first_).into_iter().enumerate() {
            if let Some(track) = main.get::<dna::NlaTrack>(t, 0) {
                let path = format!("animation_data.nla_tracks[{k}]");
                walk(main, id, library, &path, track.strips.first_, 0);
            }
        }
    }
}

/// `version_fix_image_format_copy` (3.3.4): image formats shared the curves of their scene.
pub(super) fn image_format_curves(main: &mut Main<'_>) {
    // The formats that copied the scene's: the ID, the block, where in it.
    let mut formats = Vec::new();
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_OUTPUT_FILE) {
            for s in tree.sockets(main, node, InOut::In) {
                let storage = main.get::<dna::bNodeSocket>(s, 0).and_then(|s| main.resolve(tree.owner, s.storage));
                if let Some(b) = storage.filter(|&b| main.get::<dna::NodeImageMultiFileSocket>(b, 0).is_some()) {
                    formats.push((tree.owner, b, offset_of!(dna::NodeImageMultiFileSocket, format), true));
                }
            }
            if let Some(b) = tree.storage_block(main, node)
                && main.get::<dna::NodeCompositorFileOutput>(b, 0).is_some()
            {
                formats.push((tree.owner, b, offset_of!(dna::NodeCompositorFileOutput, format), true));
            }
        }
    }
    for sc in main.ids(*b"SC") {
        formats.push((sc, sc, offset_of!(dna::Scene, r) + offset_of!(dna::RenderData, im_format), false));
    }
    for (owner, block, at, copies) in formats {
        let Some(mut f) = member::<dna::ImageFormatData>(main, block, at) else { continue };
        let Some(curves) = main.resolve(owner, f.view_settings.curve_mapping) else { continue };
        let mapping = f.view_settings.curve_mapping;
        let shared = main.get::<dna::Scene>(owner, 0).is_some_and(|s| {
            [s.view_settings.curve_mapping, s.r.im_format.view_settings.curve_mapping].contains(&mapping)
        });
        if main.get::<dna::CurveMapping>(curves, 0).is_none_or(|c| c.cm[0].curve.is_null()) {
            if !shared {
                main.remove_deep(curves, &[]);
            }
            f.view_settings.curve_mapping = Ptr::NULL;
            f.view_settings.flag &= !e::COLORMANAGE_VIEW_USE_CURVES;
        } else if copies && shared {
            f.view_settings.curve_mapping = super::common::copy_curve_mapping(main, owner, mapping);
        } else {
            continue;
        }
        main.set_bytes(block, at, bytemuck::bytes_of(&f));
    }
}

/// `Strip::right_handle` of strips in files before 3.3 (no retiming, no speed of their own).
fn right_handle(s: &dna::Strip) -> i32 {
    if !s.input1.is_null() || !s.input2.is_null() {
        return s.enddisp;
    }
    (s.start + s.len as f32 - s.endofs) as i32
}

/// `Strip::left_handle`.
fn left_handle(s: &dna::Strip) -> i32 {
    if !s.input1.is_null() || !s.input2.is_null() {
        return s.startdisp;
    }
    (s.start + s.startofs) as i32
}

/// The path of a strip's property in its scene.
fn strip_path(list: &str, s: &dna::Strip, property: &str) -> String {
    let name = dna::str_of(&s.name).get(2..).unwrap_or_default().to_owned();
    format!("sequence_editor.{list}[\"{}\"].{property}", escape(&name))
}

/// The F-curves of a scene's action and its drivers.
fn scene_curves(main: &Main<'_>, sc: usize) -> Vec<(usize, usize)> {
    let Some(adt) = animdata(main, (sc, sc)).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { return Vec::new() };
    let mut out = Vec::new();
    if let Some(ac) = main.resolve(sc, adt.action) {
        out.extend(all_fcurves(main, ac).into_iter().map(|f| (ac, f)));
    }
    out.extend(main.list(sc, adt.drivers.first_).into_iter().map(|f| (sc, f)));
    out
}

/// The first F-curve of a scene on one of `paths`, with the block of its path.
fn find_curve(main: &Main<'_>, sc: usize, paths: &[String]) -> Option<(usize, usize, usize)> {
    scene_curves(main, sc).into_iter().find_map(|(owner, f)| {
        let curve = main.get::<dna::FCurve>(f, 0).filter(|f| f.array_index == 0)?;
        let path = main.resolve(owner, curve.rna_path_ptr)?;
        let text = dna::str_of(main.data(path));
        paths.iter().any(|p| *p == text).then_some((owner, f, path))
    })
}

/// `do_versions_sequencer_speed_effect_recursive` (3.0.13): speed effects say how they speed a strip
/// up.
pub(super) fn speed_effects(main: &mut Main<'_>) {
    const INTEGRATE: u32 = 1 << 0;
    const COMPRESS_IPO_Y: u32 = 1 << 2;
    each_strip(main, |main, sc, _, strip| {
        if strip.r#type as i32 != e::STRIP_TYPE_SPEED {
            return;
        }
        let Some(b) = main.resolve(sc, strip.effectdata) else { return };
        let Some(mut v) = main.get::<dna::SpeedControlVars>(b, 0) else { return };
        let mut global = v.globalSpeed_legacy;
        let mut property = None;
        if strip.flag & e::SEQ_USE_EFFECT_DEFAULT_FADE as u32 != 0 {
            if global == 1.0 {
                v.speed_control_type = e::SEQ_SPEED_STRETCH as u32;
            } else {
                v.speed_control_type = e::SEQ_SPEED_MULTIPLY as u32;
                if let Some(input) = main.resolve(sc, strip.input1).and_then(|i| main.get::<dna::Strip>(i, 0)) {
                    let shown = (right_handle(&input) as f32 - input.start).max(1.0);
                    v.speed_fader = global * (input.len as f32 / shown);
                }
            }
        } else if v.flags & INTEGRATE != 0 {
            v.speed_control_type = e::SEQ_SPEED_MULTIPLY as u32;
            v.speed_fader = strip.speed_fader_legacy * global;
        } else if v.flags & COMPRESS_IPO_Y != 0 {
            global *= 100.0;
            v.speed_control_type = e::SEQ_SPEED_LENGTH as u32;
            v.speed_fader_length = strip.speed_fader_legacy * global;
            property = Some("speed_length");
        } else {
            v.speed_control_type = e::SEQ_SPEED_FRAME_NUMBER as u32;
            v.speed_fader_frame_number = (strip.speed_fader_legacy * global).trunc();
            property = Some("speed_frame_number");
        }
        v.flags &= !(INTEGRATE | COMPRESS_IPO_Y);
        main.modify::<dna::SpeedControlVars>(b, 0, |s| *s = v);
        if property.is_none() && global == 1.0 {
            return;
        }
        let paths = ["sequences_all", "strips_all"].map(|l| strip_path(l, &strip, "speed_factor"));
        let Some((owner, f, path)) = find_curve(main, sc, &paths) else { return };
        if global != 1.0
            && let Some(keys) = main.get::<dna::FCurve>(f, 0).and_then(|c| main.resolve(owner, c.bezt))
        {
            for k in 0..main.get_all::<dna::BezTriple>(keys).len() {
                main.modify::<dna::BezTriple>(keys, k, |t| t.vec.iter_mut().for_each(|p| p[1] *= global));
            }
        }
        if let Some(p) = property {
            let new = dna::str_of(main.data(path)).replace("speed_factor", p);
            set_string(main, path, &new);
        }
    });
}

/// `strip_speed_factor_set` and `version_fix_seq_meta_range` (3.3.5): the pitch of sounds is their
/// speed, and meta strips end where their strips do.
pub(super) fn strip_speeds(main: &mut Main<'_>) {
    each_strip(main, |main, sc, s, strip| {
        let mut speed = 1.0;
        if strip.r#type as i32 == e::STRIP_TYPE_SOUND {
            let paths = [strip_path("sequences_all", &strip, "pitch")];
            if let Some((_, _, path)) = find_curve(main, sc, &paths) {
                set_string(main, path, &strip_path("sequences_all", &strip, "speed_factor"));
            }
            speed = if strip.pitch_legacy <= 0.0 { 1.0 } else { strip.pitch_legacy };
        }
        main.modify::<dna::Strip>(s, 0, |s| {
            if s.r#type as i32 == e::STRIP_TYPE_SOUND {
                s.pitch_legacy = speed;
            }
            s.speed_factor = speed;
        });
    });
    // `time_update_meta_strip_range`.
    each_strip(main, |main, sc, s, _| {
        let Some(strip) = main.get::<dna::Strip>(s, 0).filter(|s| s.r#type as i32 == e::STRIP_TYPE_META) else {
            return;
        };
        let inner: Vec<dna::Strip> =
            main.list(sc, strip.seqbase.first_).into_iter().filter_map(|b| main.get::<dna::Strip>(b, 0)).collect();
        let (Some(min), Some(max)) = (inner.iter().map(left_handle).min(), inner.iter().map(right_handle).max()) else {
            return;
        };
        let (start, end) = (left_handle(&strip), right_handle(&strip));
        main.modify::<dna::Strip>(s, 0, |m| {
            m.start = (min + m.anim_startofs) as f32;
            m.len = ((max - m.anim_endofs) as f32 - m.start) as i32;
            m.startofs = start as f32 - m.start;
            m.startdisp = start;
            m.endofs = m.start + m.len as f32 - end as f32;
            m.enddisp = end;
        });
    });
}

/// 3.1.6: the variables of a driver have names of their own.
pub(super) fn driver_variable_names(main: &mut Main<'_>) {
    for id in animated_ids(main) {
        let Some(adt) = animdata(main, id).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { continue };
        for f in main.list(id.0, adt.drivers.first_) {
            let driver = main.get::<dna::FCurve>(f, 0).and_then(|f| main.resolve(id.0, f.driver));
            let Some(driver) = driver.and_then(|b| main.get::<dna::ChannelDriver>(b, 0)) else { continue };
            let vars = main.list(id.0, driver.variables.first_);
            let name = |main: &Main<'_>, v: usize| {
                main.get::<dna::DriverVar>(v, 0).map(|v| dna::str_of(&v.name).into_owned()).unwrap_or_default()
            };
            for &v in &vars {
                let others: Vec<String> = vars.iter().filter(|&&o| o != v).map(|&o| name(main, o)).collect();
                let own = name(main, v);
                let new = unique_name_with('_', &own, |n| others.iter().any(|o| o == n));
                if new != own {
                    main.modify::<dna::DriverVar>(v, 0, |v| dna::set_str(&mut v.name, &new));
                }
            }
        }
    }
}

/// `BKE_image_ensure_tile_token` (3.1.6): the path of a tiled image has a token for the tile.
pub(super) fn tiled_image_paths(main: &mut Main<'_>) {
    for im in main.ids(*b"IM") {
        main.modify::<dna::Image>(im, 0, |i| {
            if i32::from(i.source) != e::IMA_SRC_TILED {
                return;
            }
            let path = dna::str_of(&i.filepath).into_owned();
            let at = path.rfind(['/', '\\']).map_or(0, |k| k + 1);
            let (folder, name) = path.split_at(at);
            if let Some(new) = tile_token(name) {
                dna::set_str(&mut i.filepath, &format!("{folder}{new}"));
            }
        });
    }
}

/// `BKE_image_ensure_tile_token_filename_only`: the name with its tile number as a token, when it has
/// one and no token.
fn tile_token(name: &str) -> Option<String> {
    if name.contains("<UDIM>") || name.contains("<UVTILE>") {
        return None;
    }
    let bytes = name.as_bytes();
    let separator = |k: usize| bytes.get(k).is_some_and(|c| b"._-".contains(c));
    let digits = |k: usize, most: usize| bytes.iter().skip(k).take(most).take_while(|c| c.is_ascii_digit()).count();
    // `(.*[._-])([12]\d{3})([._-].*)`, the last one.
    for k in (1..bytes.len()).rev() {
        if separator(k - 1) && matches!(bytes.get(k), Some(b'1' | b'2')) && digits(k, 4) == 4 && separator(k + 4) {
            return Some(format!("{}<UDIM>{}", name.get(..k)?, name.get(k + 4..)?));
        }
    }
    // `(.*)(u\d{1,2}_v\d{1,3})(\D.*)`, the last one.
    for k in (0..bytes.len()).rev() {
        let u = digits(k + 1, 2);
        let v = k + 1 + u;
        if bytes.get(k) == Some(&b'u') && u > 0 && bytes.get(v..v + 2) == Some(b"_v") {
            let n = digits(v + 2, 3);
            let end = v + 2 + n;
            if n > 0 && bytes.get(end).is_some_and(|c| !c.is_ascii_digit()) {
                return Some(format!("{}<UVTILE>{}", name.get(..k)?, name.get(end..)?));
            }
        }
    }
    None
}

/// A number in a property of any numeric type (`IDP_coerce_to_double_or_zero`).
fn number(main: &Main<'_>, p: Option<usize>) -> Option<f64> {
    let p = main.get::<IDProperty>(p?, 0)?;
    Some(match i32::from(p.r#type) {
        e::IDP_INT | e::IDP_BOOLEAN => f64::from(p.data.val),
        e::IDP_FLOAT => f64::from(f32::from_bits(p.data.val as u32)),
        e::IDP_DOUBLE => double(&p),
        _ => 0.0,
    })
}

/// The number of a property of doubles (`IDP_double_get`), kept in two ints.
fn double(p: &IDProperty) -> f64 {
    f64::from_bits(u64::from(p.data.val as u32) | (u64::from(p.data.val2 as u32) << 32))
}

/// `do_versions_idproperty_ui_data` (3.0.30): limits, descriptions and defaults of custom properties
/// were in a property beside them, "_RNA_UI"; now each has its own.
pub(super) fn custom_property_settings(main: &mut Main<'_>) {
    let mut groups = Vec::new();
    for id in main.all_ids() {
        if let Some(h) = head::<dna::ID>(main, id) {
            groups.push((id, h.properties));
        }
        for b in bones(main, id) {
            groups.extend(main.get::<dna::Bone>(b, 0).map(|b| (id, b.prop)));
        }
        if main.get::<dna::Object>(id, 0).is_some() {
            for md in modifiers(main, id) {
                groups.extend(main.get::<dna::NodesModifierData>(md, 0).map(|m| (id, m.settings_legacy.properties)));
            }
            for p in pose_channels(main, id) {
                groups.extend(main.get::<dna::bPoseChannel>(p, 0).map(|p| (id, p.prop)));
            }
        }
        if let Some(t) = main.get::<dna::bNodeTree>(id, 0) {
            for n in main.list(id, t.nodes.first_) {
                groups.extend(main.get::<dna::bNode>(n, 0).map(|n| (id, n.prop)));
            }
        }
    }
    for tree in super::nodes::all_trees(main) {
        if tree.owner == tree.block {
            let sockets = super::nodes::interface_sockets(main, tree);
            groups.extend(sockets.into_iter().map(|(_, s)| (tree.owner, s.properties)));
        }
    }
    each_strip(main, |_, sc, _, strip| groups.push((sc, strip.prop)));
    for (owner, ptr) in groups {
        if let Some(g) = main.resolve(owner, ptr) {
            move_settings(main, g);
        }
    }
}

/// `version_idproperty_ui_data`.
fn move_settings(main: &mut Main<'_>, group: usize) {
    let Some(container) = idprop::find_type(main, group, "_RNA_UI", e::IDP_GROUP) else { return };
    for p in items(main, group) {
        let Some(prop) = main.get::<IDProperty>(p, 0) else { continue };
        let name = dna::str_of(&prop.name).into_owned();
        let Some(old) = idprop::find_type(main, container, &name, e::IDP_GROUP) else { continue };
        let find = |main: &Main<'_>, name: &str| idprop::find(main, old, name);
        let text = |main: &Main<'_>, name: &str| find(main, name).and_then(|p| idprop::string(main, p));
        let owner = main.owner(p);
        let mut base = dna::IDPropertyUIData::zeroed();
        base.rna_subtype = text(main, "subtype").map_or(0, |s| subtype(&s));
        if let Some(s) = text(main, "description") {
            base.description = main.add_str(owner, &s);
        }
        let kind = match i32::from(prop.r#type) {
            e::IDP_ARRAY => i32::from(prop.subtype),
            t => t,
        };
        let get = |main: &Main<'_>, name: &str| number(main, find(main, name));
        let new = match kind {
            e::IDP_STRING => {
                let default_value = text(main, "default").map_or(Ptr::NULL, |s| main.add_str(owner, &s));
                main.add_data(owner, &[dna::IDPropertyUIDataString { base, default_value }])
            }
            e::IDP_ID => {
                let mut u = dna::IDPropertyUIDataID::zeroed();
                u.base = base;
                main.add_data(owner, &[u])
            }
            e::IDP_INT => {
                let mut u = dna::IDPropertyUIDataInt::zeroed();
                u.base = base;
                (u.min, u.max, u.soft_min, u.soft_max, u.step) = (i32::MIN, i32::MAX, i32::MIN, i32::MAX, 1);
                let int = |main: &Main<'_>, name: &str| get(main, name).map(|v| v as i32);
                if let Some(v) = int(main, "min") {
                    (u.min, u.soft_min) = (v, v);
                }
                if let Some(v) = int(main, "max") {
                    (u.max, u.soft_max) = (v, v);
                }
                // The smaller and the larger one, and the step from the limit: as the original has it.
                if let Some(v) = int(main, "soft_min") {
                    u.soft_min = v.min(u.min);
                }
                if let Some(v) = int(main, "soft_max") {
                    u.soft_max = v.max(u.max);
                }
                if find(main, "step").is_some() {
                    u.step = int(main, "soft_max").unwrap_or(0);
                }
                let default = find(main, "default");
                if let Some(d) = default.and_then(|d| main.get::<IDProperty>(d, 0)) {
                    if i32::from(d.r#type) == e::IDP_INT {
                        u.default_value = d.data.val;
                    } else if i32::from(d.r#type) == e::IDP_ARRAY && i32::from(d.subtype) == e::IDP_INT {
                        u.default_array = copy_array(main, owner, &d, 4, <[u8]>::to_vec);
                        u.default_array_len = d.len;
                    }
                }
                main.add_data(owner, &[u])
            }
            e::IDP_FLOAT | e::IDP_DOUBLE => {
                let mut u = dna::IDPropertyUIDataFloat::zeroed();
                u.base = base;
                let most = f64::from(f32::MAX);
                (u.min, u.max, u.soft_min, u.soft_max) = (-most, most, -most, most);
                (u.step, u.precision) = (1.0, 3);
                if let Some(v) = get(main, "min") {
                    (u.min, u.soft_min) = (v, v);
                }
                if let Some(v) = get(main, "max") {
                    (u.max, u.soft_max) = (v, v);
                }
                if let Some(v) = get(main, "soft_min") {
                    u.soft_min = v.max(u.min);
                }
                if let Some(v) = get(main, "soft_max") {
                    u.soft_max = v.min(u.max);
                }
                if let Some(v) = get(main, "step") {
                    u.step = v as f32;
                }
                if let Some(v) = get(main, "precision") {
                    u.precision = v as i32;
                }
                let default = find(main, "default");
                if let Some(d) = default.and_then(|d| main.get::<IDProperty>(d, 0)) {
                    match (i32::from(d.r#type), i32::from(d.subtype)) {
                        (e::IDP_ARRAY, e::IDP_FLOAT) => {
                            let widen = |b: &[u8]| {
                                let floats = b.as_chunks::<4>().0.iter().map(|v| f64::from(f32::from_le_bytes(*v)));
                                floats.flat_map(f64::to_le_bytes).collect()
                            };
                            u.default_array = copy_array(main, owner, &d, 4, widen);
                            u.default_array_len = d.len;
                        }
                        (e::IDP_ARRAY, kind) => {
                            if kind == e::IDP_DOUBLE {
                                u.default_array = copy_array(main, owner, &d, 8, <[u8]>::to_vec);
                            }
                            u.default_array_len = d.len;
                        }
                        (e::IDP_FLOAT | e::IDP_DOUBLE, _) => u.default_value = number(main, default).unwrap_or(0.0),
                        _ => {}
                    }
                }
                main.add_data(owner, &[u])
            }
            _ => continue,
        };
        main.modify::<IDProperty>(p, 0, |p| p.ui_data = new);
        idprop::free_from_group(main, container, old);
    }
    idprop::free_from_group(main, group, container);
}

/// The values of an array property, changed and in a new array.
fn copy_array(
    main: &mut Main<'_>,
    owner: usize,
    p: &IDProperty,
    size: usize,
    change: impl Fn(&[u8]) -> Vec<u8>,
) -> Ptr {
    let len = usize::try_from(p.len).unwrap_or(0) * size;
    let bytes = main.resolve(owner, p.data.pointer).and_then(|b| main.data(b).get(..len)).map(change);
    bytes.map_or(Ptr::NULL, |b| main.add_raw(owner, b))
}

/// `rna_enum_property_subtype_items`: the number of a property subtype (with the bits of its unit).
fn subtype(name: &str) -> i32 {
    let (kind, unit) = match name {
        "FILE_PATH" => (1, 0),
        "DIR_PATH" => (2, 0),
        "FILE_NAME" => (3, 0),
        "BYTE_STRING" => (4, 0),
        "PASSWORD" => (6, 0),
        "PIXEL" => (12, 0),
        "UNSIGNED" => (13, 0),
        "PERCENTAGE" => (14, 0),
        "FACTOR" => (15, 0),
        "ANGLE" => (16, 5),
        "TIME" => (17, 6),
        "TIME_ABSOLUTE" => (17, 7),
        "DISTANCE" => (18, 1),
        "DISTANCE_CAMERA" => (19, 10),
        "COLOR" => (20, 0),
        "TRANSLATION" => (21, 1),
        "DIRECTION" => (22, 0),
        "VELOCITY" => (23, 8),
        "ACCELERATION" => (24, 9),
        "MATRIX" => (25, 0),
        "EULER" => (26, 5),
        "QUATERNION" => (27, 0),
        "AXISANGLE" => (28, 0),
        "XYZ" => (29, 0),
        "XYZ_LENGTH" => (29, 1),
        "COLOR_GAMMA" => (30, 0),
        "COORDINATES" => (31, 0),
        "LAYER" => (40, 0),
        "LAYER_MEMBER" => (41, 0),
        "POWER" => (42, 11),
        "TEMPERATURE" => (43, 12),
        "WAVELENGTH" => (44, 13),
        "COLOR_TEMPERATURE" => (45, 14),
        "FREQUENCY" => (46, 15),
        "PIXEL_DIAMETER" => (47, 0),
        "DISTANCE_DIAMETER" => (48, 1),
        "MASS" => (49, 4),
        _ => (0, 0),
    };
    kind | (unit << 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The knots Blender makes for a curve of 4 points and order 4 with end points, and for a plain
    /// and a cyclic one of order 3.
    #[test]
    fn knots_as_the_original_makes_them() {
        assert_eq!(knots(4, 4, e::CU_NURB_ENDPOINT), [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0]);
        assert_eq!(knots(4, 3, 0), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 0.0]);
        assert_eq!(knots(4, 3, e::CU_NURB_CYCLIC), [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 0.0]);
    }

    #[test]
    fn tile_numbers_become_tokens() {
        assert_eq!(tile_token("wood.1001.png").as_deref(), Some("wood.<UDIM>.png"));
        assert_eq!(tile_token("v_2001_wood_1012.png").as_deref(), Some("v_2001_wood_<UDIM>.png"));
        assert_eq!(tile_token("wood_u1_v12.png").as_deref(), Some("wood_<UVTILE>.png"));
        assert_eq!(tile_token("wood.<UDIM>.png"), None);
        assert_eq!(tile_token("wood.png"), None);
        assert_eq!(tile_token("wood3001.png"), None);
    }

    /// A roll read back from the matrix it makes.
    #[test]
    fn rolls_of_bones_that_point_down() {
        let tail = [1.0e-4, -1.0, 2.0e-4];
        let (v, _) = blenlib::normalize_v3(tail);
        for roll in [0.0, 0.5, -2.0] {
            let axes = legacy_vec_roll_to_mat3(v, roll);
            let new = correct_roll([0.0; 3], tail, axes[0], roll);
            let x = vec_roll_to_mat3(v, new)[0];
            assert!(dot(x, axes[0]) > 0.999, "{roll}: {x:?} {:?}", axes[0]);
        }
        assert_eq!(correct_roll([0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 0.25), 0.25);
    }
}
