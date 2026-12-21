// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_scene.cc, rna_material.cc, rna_world.cc,
// rna_light.cc, rna_linestyle.cc, rna_color.cc and rna_wm.cc, and what they use of
// source/blender/blenkernel/intern/scene.cc and compositor.cc (v5.3.1).

//! Scenes, what they show (materials, worlds, lights), and windows.

use super::{chars, pointed, pointed_id, rna_screen::links};
use crate::consts::{self, R_IMF_IMTYPE_FFMPEG};
use blenlib::math_rotation::{axis_angle_to_mat3, eulo_to_mat3, normalize_qt, quat_to_mat3};
use dna::{
    CurveMap, CurveMapping, FreestyleLineStyle, LightgroupMembership, Material, RenderData, Scene,
    SceneCompositorEffect, SceneRenderView, TexPaintSlot, TransformOrientationSlot, View3DCursor, World, wmWindow,
};
use rna::{CollectionPropertyIterator, Data, DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::{offset_of, size_of};

/// `bke::compositor::get_active_effect`.
fn active_effect(r: &Rna, scene: DataPtr) -> Res<Option<DataPtr>> {
    for effect in links(r, scene.offset(offset_of!(Scene, compositor_effects)))? {
        let flags = r.main()?.dna::<SceneCompositorEffect>(effect)?.flags;
        if i32::from(flags) & consts::SceneCompositorEffectFlags::IsActive != 0 {
            return Ok(Some(effect));
        }
    }
    Ok(None)
}

/// `BKE_lightgroup_membership_get`, of the pointer at `at`.
pub(super) fn lightgroup(r: &Rna, at: DataPtr) -> Res<Vec<u8>> {
    let main = r.main()?;
    main.follow(at)?.map_or(Ok(Vec::new()), |group| Ok(chars(&main.dna::<LightgroupMembership>(group)?.name)))
}

/// `rna_RenderSettings_stereoViews_skip`.
fn not_stereo(r: &Rna, _: &CollectionPropertyIterator, view: DataPtr) -> bool {
    let view = r.main().and_then(|main| main.dna::<SceneRenderView>(view));
    view.map_or(true, |v| !matches!(chars(&v.name).as_slice(), b"left" | b"right"))
}

/// `rna_CurveMapping_curves_length`.
fn curves_length(r: &Rna, p: &PointerRna) -> Res<i32> {
    let curves = &r.dna::<CurveMapping>(p)?.cm;
    Ok(curves.iter().take_while(|c| !c.curve.is_null()).count() as i32)
}

fn cursor_matrix(r: &Rna, p: &PointerRna, v: &mut [f32]) -> Res<()> {
    let cursor: &View3DCursor = r.dna(p)?;
    let mode = i32::from(cursor.rotation_mode);
    let rotation = match mode {
        1.. => eulo_to_mat3(cursor.rotation_euler, mode),
        consts::ROT_MODE_AXISANGLE => axis_angle_to_mat3(cursor.rotation_axis, cursor.rotation_angle),
        _ => quat_to_mat3(normalize_qt(cursor.rotation_quaternion)),
    };
    super::set_matrix(v, rotation.to_4x4().0, cursor.location);
    Ok(())
}

/// `BKE_freestyle_lineset_get_active` and its number.
fn active_lineset(r: &Rna, p: &PointerRna) -> Res<Option<(usize, DataPtr)>> {
    for (i, at) in links(r, p.dna()?.offset(offset_of!(dna::FreestyleConfig, linesets)))?.into_iter().enumerate() {
        if r.main()?.dna::<dna::FreestyleLineSet>(at)?.flags & consts::FREESTYLE_LINESET_CURRENT != 0 {
            return Ok(Some((i, at)));
        }
    }
    Ok(None)
}

/// `rna_Scene_frame_current_set`: without negative frames when the user's settings rule them out.
fn scene_frame_current_set(r: &mut Rna, p: &PointerRna, value: i32) -> Res<()> {
    // Without settings those Blender starts with, that allow them.
    let user = r.context.and_then(|c| c.preferences);
    let flag = user.map_or(Ok(0), |u| r.main()?.dna::<dna::UserDef>(u).map(|u| u.flag))?;
    let clamped = if flag & consts::USER_NONEGFRAMES != 0 { value.max(0) } else { value };
    r.dna_mut::<Scene>(p)?.r.cfra = clamped;
    Ok(())
}

/// `rna_Scene_frame_update_context`.
fn scene_frame_update_context(r: &mut Rna, p: &PointerRna, _: rna::PropRef) -> Res<()> {
    let scene = p.owner_id.ok_or(RnaError::NoData)?;
    r.id_tag_update(scene, consts::ID_RECALC_FRAME_CHANGE);
    r.add_notifier(consts::NC_SCENE | consts::ND_FRAME, Some(scene));
    // It comes first in Blender, but adds nothing the two above need.
    if let Some(at) = r.context.and_then(|c| c.workspace) {
        let workspace = r.main()?.dna::<dna::WorkSpace>(at)?;
        if workspace.flags & consts::WORKSPACE_SYNC_SCENE_TIME != 0 && !workspace.sequencer_scene.is_null() {
            return Err(RnaError::NotPorted("sync_active_scene_and_time_with_scene_strip".into()));
        }
    }
    Ok(())
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_FreestyleSettings_active_lineset_get",
        Func::PointerGet(|r, p| {
            let data = active_lineset(r, p)?.map_or(Data::Null, |(_, at)| Data::Dna(at));
            r.pointer_create_with_parent(p, super::of_name(r, "FreestyleLineSet")?, data)
        }),
    ),
    (
        "rna_FreestyleSettings_active_lineset_index_get",
        Func::IntGet(|r, p| Ok(active_lineset(r, p)?.map_or(0, |(i, _)| i as i32))),
    ),
    (
        // `BKE_imtype_requires_linear_float`.
        "rna_ImageFormatSettings_has_linear_colorspace_get",
        Func::BoolGet(|r, p| {
            use consts::*;
            let linear = [
                R_IMF_IMTYPE_CINEON,
                R_IMF_IMTYPE_DPX,
                R_IMF_IMTYPE_RADHDR,
                R_IMF_IMTYPE_OPENEXR,
                R_IMF_IMTYPE_MULTILAYER,
            ];
            Ok(linear.contains(&i32::from(r.dna::<dna::ImageFormatData>(p)?.imtype)))
        }),
    ),
    (
        "rna_ImageFormatSettings_file_format_itemf",
        Func::EnumItems(|r, p, _| {
            use super::items as tables;
            let items = match i32::from(r.dna::<dna::ImageFormatData>(p)?.media_type) {
                consts::MEDIA_TYPE_IMAGE => tables::image_type_items,
                consts::MEDIA_TYPE_MULTI_LAYER_IMAGE => tables::multi_layer_image_type_items,
                consts::MEDIA_TYPE_VIDEO => tables::video_image_type_items,
                _ => crate::define::rna_scene::rna_enum_image_type_all_items,
            };
            Ok(std::borrow::Cow::Borrowed(items))
        }),
    ),
    ("rna_Scene_use_nodes_get", Func::BoolGet(|_, _| Ok(true))),
    ("rna_Material_use_nodes_get", Func::BoolGet(|_, _| Ok(true))),
    ("rna_World_use_nodes_get", Func::BoolGet(|_, _| Ok(true))),
    ("rna_Light_use_nodes_get", Func::BoolGet(|_, _| Ok(true))),
    ("rna_Scene_transform_orientation_slots_length", Func::CollectionLength(|_, _| Ok(4))),
    ("rna_Scene_frame_current_set", Func::IntSet(scene_frame_current_set)),
    ("rna_Scene_frame_update_context", Func::Update(scene_frame_update_context)),
    (
        // `BKE_scene_frame_to_ctime`.
        "rna_Scene_frame_current_final_get",
        Func::FloatGet(|r, p| {
            let scene: &Scene = r.dna(p)?;
            Ok((scene.r.cfra as f32 + scene.r.subframe) * scene.r.framelen)
        }),
    ),
    (
        "rna_Scene_compositing_node_group_get",
        Func::PointerGet(|r, p| match active_effect(r, p.dna()?)? {
            Some(effect) => pointed(r, p, effect.offset(offset_of!(SceneCompositorEffect, node_group)), "NodeTree"),
            None => Ok(PointerRna::default()),
        }),
    ),
    (
        "rna_SceneCompositorEffects_active_get",
        Func::PointerGet(|r, p| {
            let effect = active_effect(r, p.dna()?)?;
            r.pointer_create_with_parent(
                p,
                super::of_name(r, "SceneCompositorEffect")?,
                effect.map_or(Data::Null, Data::Dna),
            )
        }),
    ),
    (
        "rna_RenderSettings_stereoViews_begin",
        Func::CollectionBegin(|r, iter, p| {
            r.iterator_listbase_begin(iter, Some(p.dna()?.offset(offset_of!(RenderData, views))), Some(not_stereo))
        }),
    ),
    (
        "rna_RenderSettings_is_movie_format_get",
        Func::BoolGet(|r, p| Ok(i32::from(r.dna::<RenderData>(p)?.im_format.imtype) == R_IMF_IMTYPE_FFMPEG)),
    ),
    (
        "rna_View3DCursor_rotation_axis_angle_get",
        Func::FloatArrayGet(|r, p, v| {
            let cursor: &View3DCursor = r.dna(p)?;
            let [x, y, z] = cursor.rotation_axis;
            for (to, from) in v.iter_mut().zip([cursor.rotation_angle, x, y, z]) {
                *to = from;
            }
            Ok(())
        }),
    ),
    ("rna_View3DCursor_matrix_get", Func::FloatArrayGet(cursor_matrix)),
    (
        "rna_Material_blend_method_get",
        Func::EnumGet(|r, p| {
            let forward = i32::from(r.id::<Material>(p)?.surface_render_method) == consts::MA_SURFACE_METHOD_FORWARD;
            Ok(if forward { consts::MA_BM_BLEND } else { consts::MA_BM_HASHED })
        }),
    ),
    (
        "rna_Material_texpaint_begin",
        Func::CollectionBegin(|r, iter, p| {
            let slots = r.main()?.follow(p.dna()?.offset(offset_of!(Material, texpaintslot)))?;
            let length = i32::from(r.dna::<Material>(p)?.tot_slots);
            r.iterator_array_begin(iter, slots, length, size_of::<TexPaintSlot>() as u32, None)
        }),
    ),
    (
        "rna_LineStyle_mtex_begin",
        Func::CollectionBegin(|r, iter, p| {
            let owner = p.owner_id.ok_or(RnaError::NoData)?;
            let at = owner.offset(offset_of!(FreestyleLineStyle, mtex));
            r.iterator_array_begin(iter, Some(at), consts::MAX_MTEX, 8, None)
        }),
    ),
    (
        "rna_World_lightgroup_get",
        Func::StringGet(|r, p| {
            lightgroup(r, p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(World, lightgroup)))
        }),
    ),
    ("rna_CurveMapping_curves_length", Func::CollectionLength(curves_length)),
    (
        "rna_CurveMapping_curves_begin",
        Func::CollectionBegin(|r, iter, p| {
            let at = p.dna()?.offset(offset_of!(CurveMapping, cm));
            r.iterator_array_begin(iter, Some(at), curves_length(r, p)?, size_of::<CurveMap>() as u32, None)
        }),
    ),
    (
        "rna_Scene_transform_orientation_slots_begin",
        Func::CollectionBegin(|r, iter, p| {
            let slots = p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Scene, orientation_slots));
            r.iterator_array_begin(iter, Some(slots), 4, size_of::<TransformOrientationSlot>() as u32, None)
        }),
    ),
    (
        // The active workspace and layout are the ones the file was saved with; the window's own
        // `screen` is written with it.
        "rna_Window_screen_get",
        Func::PointerGet(|r, p| pointed_id(r, p.dna()?.offset(offset_of!(wmWindow, screen)))),
    ),
    (
        "rna_Window_workspace_get",
        Func::PointerGet(|r, p| {
            let hook = r.main()?.follow(p.dna()?.offset(offset_of!(wmWindow, workspace_hook)))?;
            pointed_id(r, hook.ok_or(RnaError::NoData)?.offset(offset_of!(dna::WorkSpaceInstanceHook, active)))
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
