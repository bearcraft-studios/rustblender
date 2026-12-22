// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by crates/makesrna/tools/convert_update.py;
// run it again rather than change this:
// rna_annotations.cc
// rna_armature.cc
// rna_blender_project.cc
// rna_cachefile.cc
// rna_cloth.cc
// rna_collection.cc
// rna_color.cc
// rna_dynamicpaint.cc
// rna_fcurve.cc
// rna_fluid.cc
// rna_lattice.cc
// rna_light.cc
// rna_lightprobe.cc
// rna_linestyle.cc
// rna_mask.cc
// rna_material.cc
// rna_meta.cc
// rna_modifier.cc
// rna_movieclip.cc
// rna_object.cc
// rna_object_force.cc
// rna_particle.cc
// rna_pose.cc
// rna_scene.cc
// rna_sculpt_paint.cc
// rna_sequencer.cc
// rna_shader_fx.cc
// rna_space.cc
// rna_texture.cc
// rna_timeline.cc
// rna_tracking.cc
// rna_userdef.cc
// rna_volume.cc
// rna_workspace.cc
// rna_world.cc

//! What changing a property asks for, where that is only to evaluate its ID again and to tell the
//! interface.

use crate::consts;
use rna::{Func, PointerRna, Registry, Res, Rna, RnaError};

fn tag(r: &mut Rna, p: &PointerRna, flags: i32) -> Res<()> {
    r.id_tag_update(p.owner_id.ok_or(RnaError::NoData)?, flags);
    Ok(())
}

#[rustfmt::skip]
#[allow(clippy::unnecessary_wraps)]
pub(super) static FUNCS: &[(&str, Func)] = &[
    ("rna_Armature_dependency_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, 0)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_Armature_redraw_data", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); r.add_notifier(consts::NC_SPACE | consts::ND_SPACE_OUTLINER, None); Ok(()) })),
    ("rna_Armature_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; Ok(()) })),
    ("rna_Armature_update_data", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_BlenderProject_ui_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); Ok(()) })),
    ("rna_Bone_update_renamed", Func::Update(|r, p, _| { r.add_notifier(consts::NC_GEOM | consts::ND_DATA | consts::NA_RENAME, p.owner_id); r.add_notifier(consts::NC_ANIMATION | consts::ND_ANIMCHAN, p.owner_id); Ok(()) })),
    ("rna_CacheFileLayer_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); Ok(()) })),
    ("rna_CollectionLightLinking_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_HIERARCHY)?; r.relations_tag_update(); Ok(()) })),
    ("rna_Collection_color_tag_update", Func::Update(|r, _, _| { let scene = r.context.and_then(|c| c.scene); r.add_notifier(consts::NC_SCENE | consts::ND_LAYER_CONTENT, scene); Ok(()) })),
    ("rna_CollisionSettings_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_TRANSFORM | consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_Color_mapping_update", Func::Update(|_, _, _| { Ok(()) })),
    ("rna_CurveMapping_extend_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_NODE | consts::NA_EDITED, None); r.add_notifier(consts::NC_SCENE | consts::ND_SEQUENCER, None); Ok(()) })),
    ("rna_DynamicPaint_redoModifier", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; Ok(()) })),
    ("rna_DynamicPaint_reset_dependency", Func::Update(|r, _, _| { r.relations_tag_update(); Ok(()) })),
    ("rna_EffectorWeight_dependency_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_GEOMETRY | consts::ID_RECALC_PSYS_RESET)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); Ok(()) })),
    ("rna_FCurve_update_data_relations", Func::Update(|r, _, _| { r.relations_tag_update(); Ok(()) })),
    ("rna_Fluid_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_ImaPaint_viewport_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); Ok(()) })),
    ("rna_Lattice_update_data", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_LightLinking_collection_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SHADING)?; r.relations_tag_update(); r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_LightProbe_recalc", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; Ok(()) })),
    ("rna_Light_draw_update", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_LAMP | consts::ND_LIGHTING_DRAW, p.owner_id); Ok(()) })),
    ("rna_Light_update", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_LAMP | consts::ND_LIGHTING, p.owner_id); Ok(()) })),
    ("rna_LineStyle_update", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_LINESTYLE, p.owner_id); Ok(()) })),
    ("rna_Mask_update_data", Func::Update(|r, p, _| { r.add_notifier(consts::NC_MASK | consts::ND_DATA, p.owner_id); tag(r, p, 0)?; Ok(()) })),
    ("rna_MaterialLineArt_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING_DRAW, p.owner_id); Ok(()) })),
    ("rna_MaterialSlot_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_TRANSFORM)?; r.add_notifier(consts::NC_OBJECT | consts::ND_OB_SHADING, p.owner_id); r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING_LINKS, None); r.relations_tag_update(); Ok(()) })),
    ("rna_Material_draw_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SHADING)?; r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING_DRAW, p.owner_id); Ok(()) })),
    ("rna_Material_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SHADING)?; r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING, p.owner_id); Ok(()) })),
    ("rna_Material_update_previews", Func::Update(|r, p, _| { r.add_notifier(consts::NC_MATERIAL | consts::ND_SHADING_PREVIEW, p.owner_id); Ok(()) })),
    ("rna_MetaBall_redraw_data", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_Modifier_dependency_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); r.relations_tag_update(); Ok(()) })),
    ("rna_Modifier_name_update", Func::Update(|r, _, _| { r.relations_tag_update(); Ok(()) })),
    ("rna_Modifier_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_MovieClip_reload_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SOURCE)?; Ok(()) })),
    ("rna_NodesModifier_bake_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); r.add_notifier(consts::NC_NODE | consts::NA_EDITED, p.owner_id); Ok(()) })),
    ("rna_Object_duplicator_visibility_flag_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; Ok(()) })),
    ("rna_Object_internal_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_TRANSFORM)?; Ok(()) })),
    ("rna_Object_internal_update_draw", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SHADING)?; r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, p.owner_id); Ok(()) })),
    ("rna_Particle_cloth_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_Physics_relations_update", Func::Update(|r, _, _| { r.relations_tag_update(); Ok(()) })),
    ("rna_PoseBone_visibility_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_BONE_SELECT, p.owner_id); Ok(()) })),
    ("rna_PoseChannel_name_update", Func::Update(|r, p, _| { r.add_notifier(consts::NC_GEOM | consts::ND_DATA | consts::NA_RENAME, p.owner_id); r.add_notifier(consts::NC_ANIMATION | consts::ND_ANIMCHAN, p.owner_id); Ok(()) })),
    ("rna_Pose_dependency_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_POSE, p.owner_id); Ok(()) })),
    ("rna_Pose_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_POSE, p.owner_id); Ok(()) })),
    ("rna_Scene_compositor_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_COMPOSITOR)?; r.add_notifier(consts::NC_SCENE | consts::ND_COMPO_RESULT, p.owner_id); Ok(()) })),
    ("rna_Scene_frame_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_FRAME_CHANGE)?; r.add_notifier(consts::NC_SCENE | consts::ND_FRAME, p.owner_id); Ok(()) })),
    ("rna_Scene_freestyle_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; Ok(()) })),
    ("rna_Scene_listener_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_AUDIO_LISTENER)?; Ok(()) })),
    ("rna_Scene_render_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; Ok(()) })),
    ("rna_Scene_use_audio_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_AUDIO_MUTE)?; Ok(()) })),
    ("rna_Scene_volume_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_AUDIO_VOLUME | consts::ID_RECALC_SEQUENCER_STRIPS)?; Ok(()) })),
    ("rna_Scene_world_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.add_notifier(consts::NC_WORLD | consts::ND_WORLD, p.owner_id); r.relations_tag_update(); Ok(()) })),
    ("rna_ShaderFx_dependency_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_SHADERFX, p.owner_id); r.relations_tag_update(); Ok(()) })),
    ("rna_ShaderFx_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_SHADERFX, p.owner_id); Ok(()) })),
    ("rna_SpaceView3D_shading_use_compositor_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_SPACE | consts::ND_SPACE_NODE, None); Ok(()) })),
    ("rna_Strip_audio_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SEQUENCER_STRIPS | consts::ID_RECALC_AUDIO)?; Ok(()) })),
    ("rna_Strip_sound_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SEQUENCER_STRIPS | consts::ID_RECALC_AUDIO)?; r.relations_tag_update(); Ok(()) })),
    ("rna_Texture_nodes_update", Func::Update(|r, p, _| { tag(r, p, 0)?; tag(r, p, consts::ID_RECALC_EDITORS)?; r.add_notifier(consts::NC_TEXTURE | consts::ND_NODES, p.owner_id); Ok(()) })),
    ("rna_TimelineMarker_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_SCENE | consts::ND_MARKERS, None); r.add_notifier(consts::NC_ANIMATION | consts::ND_MARKERS, None); Ok(()) })),
    ("rna_ViewLayer_override_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_SYNC_TO_EVAL)?; r.relations_tag_update(); Ok(()) })),
    ("rna_Volume_update_display", Func::Update(|r, p, _| { r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id); Ok(()) })),
    ("rna_World_draw_update", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_WORLD | consts::ND_WORLD_DRAW, p.owner_id); r.add_notifier(consts::NC_OBJECT | consts::ND_DRAW, None); Ok(()) })),
    ("rna_World_update", Func::Update(|r, p, _| { tag(r, p, 0)?; r.add_notifier(consts::NC_WORLD | consts::ND_WORLD, p.owner_id); Ok(()) })),
    ("rna_annotation_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_GPENCIL | consts::NA_EDITED, None); Ok(()) })),
    ("rna_cloth_dependency_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_cloth_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_object_lineart_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_softbody_dependency_update", Func::Update(|r, p, _| { r.relations_tag_update(); tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_softbody_update", Func::Update(|r, p, _| { tag(r, p, consts::ID_RECALC_GEOMETRY)?; r.add_notifier(consts::NC_OBJECT | consts::ND_MODIFIER, p.owner_id); Ok(()) })),
    ("rna_trackingObject_flushUpdate", Func::Update(|r, p, _| { r.add_notifier(consts::NC_OBJECT | consts::ND_TRANSFORM, None); tag(r, p, 0)?; Ok(()) })),
    ("rna_userdef_ui_update", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); Ok(()) })),
    ("rna_window_update_all", Func::Update(|r, _, _| { r.add_notifier(consts::NC_WINDOW, None); Ok(()) })),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
