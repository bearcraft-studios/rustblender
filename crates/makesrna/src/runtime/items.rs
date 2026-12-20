// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from these files of source/blender/makesrna/intern (v5.3.1) by tools/convert_items.py;
// run it again rather than change this:
// rna_action.cc
// rna_animation.cc
// rna_armature.cc
// rna_boid.cc
// rna_cachefile.cc
// rna_color.cc
// rna_constraint.cc
// rna_curve.cc
// rna_dynamicpaint.cc
// rna_fcurve.cc
// rna_grease_pencil.cc
// rna_image.cc
// rna_key.cc
// rna_mask.cc
// rna_modifier.cc
// rna_object.cc
// rna_particle.cc
// rna_scene.cc
// rna_space.cc
// rna_tracking.cc
// rna_workspace.cc

//! Menus that are one of some tables, and ranges told by the data's own members.

use crate::consts::{self, *};
use crate::define;
use rna::{EnumPropertyItem, Func, Registry, item, item_opt};
use std::borrow::Cow;
use std::mem::offset_of;

pub(super) static rna_constraint_owner_space_object_items: &[EnumPropertyItem] = &[
    item(CONSTRAINT_SPACE_WORLD, "WORLD", 0, "World Space", "The constraint is applied relative to the world coordinate system"),
    item(CONSTRAINT_SPACE_CUSTOM, "CUSTOM", 0, "Custom Space", "The constraint is applied in local space of a custom object/bone/vertex group"),
    item(CONSTRAINT_SPACE_LOCAL, "LOCAL", 0, "Local Space", "The constraint is applied relative to the local coordinate system of the object"),
];

pub(super) static rna_constraint_target_space_object_items: &[EnumPropertyItem] = &[
    item(CONSTRAINT_SPACE_WORLD, "WORLD", 0, "World Space", "The transformation of the target is evaluated relative to the world coordinate system"),
    item(CONSTRAINT_SPACE_CUSTOM, "CUSTOM", 0, "Custom Space", "The transformation of the target is evaluated relative to a custom object/bone/vertex group"),
    item(CONSTRAINT_SPACE_LOCAL, "LOCAL", 0, "Local Space", "The transformation of the target is evaluated relative to its local coordinate system"),
];

pub(super) static rna_object_force_curve_shape_items: &[EnumPropertyItem] = &[
    item(PFIELD_SHAPE_POINT, "POINT", 0, "Point", "Field originates from the object center"),
    item(PFIELD_SHAPE_LINE, "LINE", 0, "Line", "Field originates from the local Z axis of the object"),
    item(PFIELD_SHAPE_PLANE, "PLANE", 0, "Plane", "Field originates from the local XY plane of the object"),
    item(PFIELD_SHAPE_SURFACE, "SURFACE", 0, "Curve", "Field originates from the curve itself"),
];

pub(super) static rna_object_force_curve_vortex_shape_items: &[EnumPropertyItem] = &[
    item(PFIELD_SHAPE_POINT, "POINT", 0, "Point", ""),
    item(PFIELD_SHAPE_PLANE, "PLANE", 0, "Plane", ""),
    item(PFIELD_SHAPE_SURFACE, "SURFACE", 0, "Curve", ""),
];

pub(super) static rna_object_force_empty_shape_items: &[EnumPropertyItem] = &[
    item(PFIELD_SHAPE_POINT, "POINT", 0, "Point", "Field originates from the object center"),
    item(PFIELD_SHAPE_LINE, "LINE", 0, "Line", "Field originates from the local Z axis of the object"),
    item(PFIELD_SHAPE_PLANE, "PLANE", 0, "Plane", "Field originates from the local XY plane of the object"),
];

pub(super) static rna_object_force_empty_vortex_shape_items: &[EnumPropertyItem] = &[
    item(PFIELD_SHAPE_POINT, "POINT", 0, "Point", ""),
    item(PFIELD_SHAPE_PLANE, "PLANE", 0, "Plane", ""),
];

pub(super) static rna_object_force_vortex_shape_items: &[EnumPropertyItem] = &[
    item(PFIELD_SHAPE_POINT, "POINT", 0, "Point", ""),
    item(PFIELD_SHAPE_PLANE, "PLANE", 0, "Plane", ""),
    item(PFIELD_SHAPE_SURFACE, "SURFACE", 0, "Surface", ""),
    item(PFIELD_SHAPE_POINTS, "POINTS", 0, "Every Point", ""),
];

pub(super) static rna_particle_part_fluid_type_items: &[EnumPropertyItem] = &[
    item(PART_FLUID, "FLUID", 0, "Fluid", ""),
    item(PART_FLUID_FLIP, "FLIP", 0, "Liquid", ""),
    item(PART_FLUID_SPRAY, "SPRAY", 0, "Spray", ""),
    item(PART_FLUID_BUBBLE, "BUBBLE", 0, "Bubble", ""),
    item(PART_FLUID_FOAM, "FOAM", 0, "Foam", ""),
    item(PART_FLUID_TRACER, "TRACER", 0, "Tracer", ""),
    item(PART_FLUID_SPRAYFOAM, "SPRAYFOAM", 0, "Spray-Foam", ""),
    item(PART_FLUID_SPRAYBUBBLE, "SPRAYBUBBLE", 0, "Spray-Bubble", ""),
    item(PART_FLUID_FOAMBUBBLE, "FOAMBUBBLE", 0, "Foam-Bubble", ""),
    item(PART_FLUID_SPRAYFOAMBUBBLE, "SPRAYFOAMBUBBLE", 0, "Spray-Foam-Bubble", ""),
];

pub(super) static rna_particle_part_from_items: &[EnumPropertyItem] = &[
    item(PART_FROM_VERT, "VERT", 0, "Vertices", ""),
    item(PART_FROM_FACE, "FACE", 0, "Faces", ""),
    item(PART_FROM_VOLUME, "VOLUME", 0, "Volume", ""),
];

pub(super) static rna_particle_part_hair_dist_items: &[EnumPropertyItem] = &[
    item(PART_DISTR_JIT, "JIT", 0, "Jittered", ""),
    item(PART_DISTR_RAND, "RAND", 0, "Random", ""),
];

pub(super) static rna_particle_part_hair_draw_as_items: &[EnumPropertyItem] = &[
    item(PART_DRAW_NOT, "NONE", 0, "None", ""),
    item(PART_DRAW_REND, "RENDER", 0, "Rendered", ""),
    item(PART_DRAW_PATH, "PATH", 0, "Path", ""),
];

pub(super) static rna_particle_part_hair_ren_as_items: &[EnumPropertyItem] = &[
    item(PART_DRAW_NOT, "NONE", 0, "None", ""),
    item(PART_DRAW_PATH, "PATH", 0, "Path", ""),
    item(PART_DRAW_OB, "OBJECT", 0, "Object", ""),
    item(PART_DRAW_GR, "COLLECTION", 0, "Collection", ""),
];

pub(super) static rna_scene_image_type_items: &[EnumPropertyItem] = &[
    item(R_IMF_IMTYPE_AVIF, "AVIF", 0, "AVIF (.avif)", "Output image in AVIF format"),
    item(R_IMF_IMTYPE_JPEG90, "JPEG", 0, "JPEG (.jpg)", "Output image in JPEG format"),
    item(R_IMF_IMTYPE_OPENEXR, "OPEN_EXR", 0, "OpenEXR (.exr)", "Output image in OpenEXR format"),
    item(R_IMF_IMTYPE_PNG, "PNG", 0, "PNG (.png)", "Output image in PNG format"),
    item(R_IMF_IMTYPE_WEBP, "WEBP", 0, "WebP (.webp)", "Output image in WebP format"),
    item_opt(0, "", 0, None, None),
    item(R_IMF_IMTYPE_BMP, "BMP", 0, "Bitmap (.bmp)", "Output image in bitmap format"),
    item(R_IMF_IMTYPE_CINEON, "CINEON", 0, "Cineon (.cin)", "Output image in Cineon format"),
    item(R_IMF_IMTYPE_DPX, "DPX", 0, "DPX (.dpx)", "Output image in DPX format"),
    item(R_IMF_IMTYPE_IRIS, "IRIS", 0, "Iris (.rgb)", "Output image in SGI IRIS format"),
    item(R_IMF_IMTYPE_JP2, "JPEG2000", 0, "JPEG 2000 (.jp2)", "Output image in JPEG 2000 format"),
    item(R_IMF_IMTYPE_RADHDR, "HDR", 0, "Radiance HDR (.hdr)", "Output image in Radiance HDR format"),
    item(R_IMF_IMTYPE_TARGA, "TARGA", 0, "Targa (.tga)", "Output image in Targa format"),
    item(R_IMF_IMTYPE_RAWTGA, "TARGA_RAW", 0, "Targa Raw (.tga)", "Output image in uncompressed Targa format"),
    item(R_IMF_IMTYPE_TIFF, "TIFF", 0, "TIFF (.tif)", "Output image in TIFF format"),
];

pub(super) static rna_scene_multi_layer_image_type_items: &[EnumPropertyItem] = &[
    item(R_IMF_IMTYPE_MULTILAYER, "OPEN_EXR_MULTILAYER", 0, "OpenEXR MultiLayer (.exr)", "Output image in multilayer OpenEXR format"),
];

pub(super) static rna_scene_video_image_type_items: &[EnumPropertyItem] = &[
    item(R_IMF_IMTYPE_FFMPEG, "FFMPEG", ICON_FILE_MOVIE, "FFmpeg Video", ""),
];

pub(super) static rna_sculpt_paint_particle_edit_cache_brush_items: &[EnumPropertyItem] = &[
    item(PE_BRUSH_COMB, "COMB", 0, "Comb", "Comb paths"),
    item(PE_BRUSH_SMOOTH, "SMOOTH", 0, "Smooth", "Smooth paths"),
    item(PE_BRUSH_LENGTH, "LENGTH", 0, "Length", "Make paths longer or shorter"),
];

pub(super) static rna_sculpt_paint_rna_enum_particle_edit_disconnected_hair_brush_items: &[EnumPropertyItem] = &[
    item(PE_BRUSH_COMB, "COMB", 0, "Comb", "Comb hairs"),
    item(PE_BRUSH_SMOOTH, "SMOOTH", 0, "Smooth", "Smooth hairs"),
    item(PE_BRUSH_LENGTH, "LENGTH", 0, "Length", "Make hairs longer or shorter"),
    item(PE_BRUSH_CUT, "CUT", 0, "Cut", "Cut hairs"),
    item(PE_BRUSH_WEIGHT, "WEIGHT", 0, "Weight", "Weight hair particles"),
];

pub(super) static rna_space_multiview_camera_items: &[EnumPropertyItem] = &[
    item(STEREO_MONO_ID, "MONO", ICON_RESTRICT_RENDER_OFF, "Views", ""),
    item(STEREO_3D_ID, "S3D", ICON_CAMERA_STEREO, "3D", ""),
];

pub(super) use define::rna_space::buttons_context_items;
pub(super) use self::rna_object_force_curve_shape_items as curve_shape_items;
pub(super) use self::rna_object_force_curve_vortex_shape_items as curve_vortex_shape_items;
pub(super) use define::rna_object_force::effector_shape_items;
pub(super) use self::rna_object_force_empty_shape_items as empty_shape_items;
pub(super) use self::rna_object_force_empty_vortex_shape_items as empty_vortex_shape_items;
pub(super) use self::rna_scene_image_type_items as image_type_items;
pub(super) use self::rna_scene_multi_layer_image_type_items as multi_layer_image_type_items;
pub(super) use self::rna_space_multiview_camera_items as multiview_camera_items;
pub(super) use self::rna_constraint_owner_space_object_items as owner_space_object_items;
pub(super) use define::rna_constraint::owner_space_pchan_items;
pub(super) use self::rna_sculpt_paint_particle_edit_cache_brush_items as particle_edit_cache_brush_items;
pub(super) use define::rna_brush::prop_direction_items;
pub(super) use self::rna_sculpt_paint_rna_enum_particle_edit_disconnected_hair_brush_items as rna_enum_particle_edit_disconnected_hair_brush_items;
pub(super) use define::rna_sculpt_paint::rna_enum_particle_edit_hair_brush_items;
pub(super) use define::rna_brush::sculpt_stroke_method_items;
pub(super) use define::rna_space::stereo3d_camera_items;
pub(super) use self::rna_constraint_target_space_object_items as target_space_object_items;
pub(super) use define::rna_constraint::target_space_pchan_items;
pub(super) use self::rna_scene_video_image_type_items as video_image_type_items;
pub(super) use self::rna_object_force_vortex_shape_items as vortex_shape_items;

static FUNCS: &[(&str, Func)] = &[
    ("rna_ActionConstraint_minmax_range", Func::FloatRange(|r, p, v| { let con: &dna::bConstraint = r.dna(p)?; let acon: &dna::bActionConstraint = r.main()?.dna(super::target(r, p.dna()?.offset(offset_of!(dna::bConstraint, data)))?)?; if [0, 1, 2].contains(&(i32::from(acon.r#type))) { v.min = -180.0; v.max = 180.0; } else { v.min = -1000.0; v.max = 1000.0; } Ok(()) })),
    ("rna_Action_active_pose_marker_index_range", Func::IntRange(|r, p, v| { let act: &dna::bAction = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::bAction, markers)))?) - 1).max(0); Ok(()) })),
    ("rna_BoidSettings_active_boid_state_index_range", Func::IntRange(|r, p, v| { let boids: &dna::BoidSettings = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::BoidSettings, states)))?) - 1).max(0); Ok(()) })),
    ("rna_BoidState_active_boid_rule_index_range", Func::IntRange(|r, p, v| { let state: &dna::BoidState = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::BoidState, rules)))?) - 1).max(0); Ok(()) })),
    ("rna_BoneCollections_active_index_range", Func::IntRange(|r, p, v| { let arm: &dna::bArmature = r.dna(p)?; v.min = 0; v.max = (arm.collection_array_num - 1).max(0); Ok(()) })),
    ("rna_CacheFile_active_layer_index_range", Func::IntRange(|r, p, v| { let cache_file: &dna::CacheFile = r.id(p)?; v.min = 0; v.max = ((super::count(r, p.owner_id.ok_or(rna::RnaError::NoData)?.offset(offset_of!(dna::CacheFile, layers)))?) - 1).max(0); Ok(()) })),
    ("rna_CurveMapping_clipmaxx_range", Func::FloatRange(|r, p, v| { let cumap: &dna::CurveMapping = r.dna(p)?; v.min = cumap.clipr.xmin; v.max = 100.0; Ok(()) })),
    ("rna_CurveMapping_clipmaxy_range", Func::FloatRange(|r, p, v| { let cumap: &dna::CurveMapping = r.dna(p)?; v.min = cumap.clipr.ymin; v.max = 100.0; Ok(()) })),
    ("rna_CurveMapping_clipminx_range", Func::FloatRange(|r, p, v| { let cumap: &dna::CurveMapping = r.dna(p)?; v.min = -100.0; v.max = cumap.clipr.xmax; Ok(()) })),
    ("rna_CurveMapping_clipminy_range", Func::FloatRange(|r, p, v| { let cumap: &dna::CurveMapping = r.dna(p)?; v.min = -100.0; v.max = cumap.clipr.ymax; Ok(()) })),
    ("rna_Curve_active_textbox_index_range", Func::IntRange(|r, p, v| { let cu: &dna::Curve = r.id(p)?; v.min = 0; v.max = (cu.totbox - 1).max(0); Ok(()) })),
    ("rna_Curve_material_index_range", Func::IntRange(|r, p, v| { let cu: &dna::Curve = r.id(p)?; v.min = 0; v.max = (i32::from(cu.totcol) - 1).max(0); Ok(()) })),
    ("rna_FModifierLimits_maxx_range", Func::FloatRange(|r, p, v| { let fcm: &dna::FModifier = r.dna(p)?; let data: &dna::FMod_Limits = r.main()?.dna(super::target(r, p.dna()?.offset(offset_of!(dna::FModifier, data)))?)?; v.min = consts::MINAFRAMEF as f32; v.softmin = if (data.flag & consts::FCM_LIMIT_XMIN) != 0 { data.rect.xmin } else { consts::MINAFRAMEF as f32 }; v.softmax = consts::MAXFRAMEF as f32; v.max = consts::MAXFRAMEF as f32; Ok(()) })),
    ("rna_FModifierLimits_maxy_range", Func::FloatRange(|r, p, v| { let fcm: &dna::FModifier = r.dna(p)?; let data: &dna::FMod_Limits = r.main()?.dna(super::target(r, p.dna()?.offset(offset_of!(dna::FModifier, data)))?)?; v.min = -(consts::FLT_MAX as f32); v.softmin = if (data.flag & consts::FCM_LIMIT_YMIN) != 0 { data.rect.ymin } else { -(consts::FLT_MAX as f32) }; v.softmax = consts::FLT_MAX as f32; v.max = consts::FLT_MAX as f32; Ok(()) })),
    ("rna_FModifierLimits_minx_range", Func::FloatRange(|_, _, v| { v.min = consts::MINAFRAMEF as f32; v.max = consts::MAXFRAMEF as f32; Ok(()) })),
    ("rna_FModifierLimits_miny_range", Func::FloatRange(|_, _, v| { v.min = -(consts::FLT_MAX as f32); v.max = consts::FLT_MAX as f32; Ok(()) })),
    ("rna_FModifierStepped_end_frame_range", Func::FloatRange(|r, p, v| { let fcm: &dna::FModifier = r.dna(p)?; let data: &dna::FMod_Stepped = r.main()?.dna(super::target(r, p.dna()?.offset(offset_of!(dna::FModifier, data)))?)?; v.min = if (data.flag & consts::FCM_STEPPED_NO_BEFORE) != 0 { data.start_frame } else { consts::MINAFRAMEF as f32 }; v.max = consts::MAXFRAMEF as f32; Ok(()) })),
    ("rna_FModifierStepped_start_frame_range", Func::FloatRange(|r, p, v| { let fcm: &dna::FModifier = r.dna(p)?; let data: &dna::FMod_Stepped = r.main()?.dna(super::target(r, p.dna()?.offset(offset_of!(dna::FModifier, data)))?)?; v.min = consts::MINAFRAMEF as f32; v.max = if (data.flag & consts::FCM_STEPPED_NO_AFTER) != 0 { data.end_frame } else { consts::MAXFRAMEF as f32 }; Ok(()) })),
    ("rna_FModifier_blending_range", Func::FloatRange(|r, p, v| { let fcm: &dna::FModifier = r.dna(p)?; v.min = 0.0; v.max = fcm.efra - fcm.sfra; Ok(()) })),
    ("rna_FModifier_end_frame_range", Func::FloatRange(|r, p, v| { let fcm: &dna::FModifier = r.dna(p)?; v.min = consts::MINAFRAMEF as f32; v.softmin = if (i32::from(fcm.flag) & consts::FMODIFIER_FLAG_RANGERESTRICT) != 0 { fcm.sfra } else { consts::MINAFRAMEF as f32 }; v.softmax = consts::MAXFRAMEF as f32; v.max = consts::MAXFRAMEF as f32; Ok(()) })),
    ("rna_FModifier_start_frame_range", Func::FloatRange(|_, _, v| { v.min = consts::MINAFRAMEF as f32; v.max = consts::MAXFRAMEF as f32; Ok(()) })),
    ("rna_FreestyleSettings_active_lineset_index_range", Func::IntRange(|r, p, v| { let config: &dna::FreestyleConfig = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::FreestyleConfig, linesets)))?) - 1).max(0); Ok(()) })),
    ("rna_GreasePencilOpacityModifier_opacity_factor_range", Func::FloatRange(|r, p, v| { let omd: &dna::GreasePencilOpacityModifierData = r.dna(p)?; v.min = 0.0; v.softmin = 0.0; v.softmax = if (omd.flag & consts::MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY) != 0 { 1.0 } else { 2.0 }; v.max = v.softmax; Ok(()) })),
    ("rna_ImageFormatSettings_views_format_itemf", Func::EnumItems(|r, p, _| { let imf: &dna::ImageFormatData = r.dna(p)?; if false { Ok(Cow::Borrowed(define::rna_scene::rna_enum_views_format_items)) } else { if i32::from(imf.imtype as u8) == consts::R_IMF_IMTYPE_OPENEXR { Ok(Cow::Borrowed(define::rna_scene::rna_enum_views_format_multiview_items)) } else { if i32::from(imf.imtype as u8) == consts::R_IMF_IMTYPE_MULTILAYER { Ok(Cow::Borrowed(define::rna_scene::rna_enum_views_format_multilayer_items)) } else { Ok(Cow::Borrowed(define::rna_scene::rna_enum_views_format_items)) } } } })),
    ("rna_KeyingSet_active_ksPath_index_range", Func::IntRange(|r, p, v| { let ks: &dna::KeyingSet = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::KeyingSet, paths)))?) - 1).max(0); Ok(()) })),
    ("rna_Mask_layer_active_index_range", Func::IntRange(|r, p, v| { let mask: &dna::Mask = r.id(p)?; v.min = 0; v.max = (mask.masklay_tot - 1).max(0); v.softmin = v.min; v.softmax = v.max; Ok(()) })),
    ("rna_MultiresModifier_level_range", Func::IntRange(|r, p, v| { let mmd: &dna::MultiresModifierData = r.dna(p)?; v.min = 0; v.max = i32::from(mmd.totlvl as u8).max(0); Ok(()) })),
    ("rna_Object_active_material_index_range", Func::IntRange(|r, p, v| { let ob: &dna::Object = r.id(p)?; v.min = 0; v.max = (ob.totcol - 1).max(0); Ok(()) })),
    ("rna_Object_active_particle_system_index_range", Func::IntRange(|r, p, v| { let ob: &dna::Object = r.id(p)?; v.min = 0; v.max = ((super::count(r, p.owner_id.ok_or(rna::RnaError::NoData)?.offset(offset_of!(dna::Object, particlesystem)))?) - 1).max(0); Ok(()) })),
    ("rna_PartSetting_pathstartend_range", Func::FloatRange(|r, p, v| { let settings: &dna::ParticleSettings = r.dna(p)?; if i32::from(settings.r#type) == consts::PART_HAIR { v.min = 0.0; v.max = if (settings.draw & consts::PART_ABS_PATH_TIME) != 0 { 100.0 } else { 1.0 }; } else { v.min = if (settings.draw & consts::PART_ABS_PATH_TIME) != 0 { settings.sta } else { 0.0 }; v.max = if (settings.draw & consts::PART_ABS_PATH_TIME) != 0 { consts::MAXFRAMEF as f32 } else { 1.0 }; } Ok(()) })),
    ("rna_ParticleDupliWeight_active_index_range", Func::IntRange(|r, p, v| { let part: &dna::ParticleSettings = r.id(p)?; v.min = 0; v.max = ((super::count(r, p.owner_id.ok_or(rna::RnaError::NoData)?.offset(offset_of!(dna::ParticleSettings, instance_weights)))?) - 1).max(0); Ok(()) })),
    ("rna_ParticleSystem_active_particle_target_index_range", Func::IntRange(|r, p, v| { let psys: &dna::ParticleSystem = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::ParticleSystem, targets)))?) - 1).max(0); Ok(()) })),
    ("rna_Particle_dist_itemf", Func::EnumItems(|r, p, _| { let part: &dna::ParticleSettings = r.id(p)?; if i32::from(part.r#type) == consts::PART_HAIR { Ok(Cow::Borrowed(rna_particle_part_hair_dist_items)) } else { Ok(Cow::Borrowed(define::rna_particle::part_dist_items)) } })),
    ("rna_Particle_draw_as_itemf", Func::EnumItems(|r, p, _| { let part: &dna::ParticleSettings = r.id(p)?; if i32::from(part.r#type) == consts::PART_HAIR { Ok(Cow::Borrowed(rna_particle_part_hair_draw_as_items)) } else { Ok(Cow::Borrowed(define::rna_particle::part_draw_as_items)) } })),
    ("rna_Particle_from_itemf", Func::EnumItems(|_, _, _| { Ok(Cow::Borrowed(rna_particle_part_from_items)) })),
    ("rna_Particle_ren_as_itemf", Func::EnumItems(|r, p, _| { let part: &dna::ParticleSettings = r.id(p)?; if i32::from(part.r#type) == consts::PART_HAIR { Ok(Cow::Borrowed(rna_particle_part_hair_ren_as_items)) } else { Ok(Cow::Borrowed(define::rna_particle::part_ren_as_items)) } })),
    ("rna_Particle_type_itemf", Func::EnumItems(|r, p, _| { let part: &dna::ParticleSettings = r.id(p)?; if [consts::PART_HAIR, consts::PART_EMITTER].contains(&(i32::from(part.r#type))) { Ok(Cow::Borrowed(define::rna_particle::part_type_items)) } else { Ok(Cow::Borrowed(rna_particle_part_fluid_type_items)) } })),
    ("rna_RenderSettings_active_view_index_range", Func::IntRange(|r, p, v| { let rd: &dna::RenderData = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::RenderData, views)))?) - 1).max(0); Ok(()) })),
    ("rna_ShapeKey_value_range", Func::FloatRange(|r, p, v| { let data: &dna::KeyBlock = r.dna(p)?; v.min = data.slidermin; v.max = data.slidermax; Ok(()) })),
    ("rna_SpaceImageEditor_pivot_itemf", Func::EnumItems(|r, p, _| { static pivot_items: &[EnumPropertyItem] = &[
    item(V3D_AROUND_CENTER_BOUNDS, "BOUNDING_BOX_CENTER", ICON_PIVOT_BOUNDBOX, "Bounding Box Center", ""),
    item(V3D_AROUND_CENTER_MEDIAN, "MEDIAN_POINT", ICON_PIVOT_MEDIAN, "Median Point", ""),
    item(V3D_AROUND_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "2D Cursor", ""),
    item(V3D_AROUND_LOCAL_ORIGINS, "INDIVIDUAL_ORIGINS", ICON_PIVOT_INDIVIDUAL, "Individual Origins", "Pivot around each selected island's own median point"),
];
 let sima: &dna::SpaceImage = r.dna(p)?; if i32::from(sima.mode as u8) == consts::SI_MODE_PAINT { Ok(Cow::Borrowed(define::rna_scene::rna_enum_transform_pivot_full_items)) } else { Ok(Cow::Borrowed(pivot_items)) } })),
    ("rna_Surface_active_point_range", Func::IntRange(|r, p, v| { let canvas: &dna::DynamicPaintCanvasSettings = r.dna(p)?; v.min = 0; v.max = (super::count(r, p.dna()?.offset(offset_of!(dna::DynamicPaintCanvasSettings, surfaces)))?) - 1; Ok(()) })),
    ("rna_ViewLayer_active_aov_index_range", Func::IntRange(|r, p, v| { let view_layer: &dna::ViewLayer = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::ViewLayer, aovs)))?) - 1).max(0); Ok(()) })),
    ("rna_ViewLayer_active_lightgroup_index_range", Func::IntRange(|r, p, v| { let view_layer: &dna::ViewLayer = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::ViewLayer, lightgroups)))?) - 1).max(0); Ok(()) })),
    ("rna_WorkSpace_tools_mode_itemf", Func::EnumItems(|r, p, _| { let tref: &dna::bToolRef = r.dna(p)?; if [consts::SPACE_VIEW3D].contains(&(i32::from(tref.space_type))) { Ok(Cow::Borrowed(define::rna_context::rna_enum_context_mode_items)) } else if [consts::SPACE_IMAGE].contains(&(i32::from(tref.space_type))) { Ok(Cow::Borrowed(define::rna_space::rna_enum_space_image_mode_all_items)) } else if [consts::SPACE_SEQ].contains(&(i32::from(tref.space_type))) { Ok(Cow::Borrowed(define::rna_space::rna_enum_space_sequencer_view_type_items)) } else { Ok(Cow::Borrowed(define::rna_rna::rna_enum_dummy_DEFAULT_items)) } })),
    ("rna_grease_pencil_active_mask_index_range", Func::IntRange(|r, p, v| { let layer: &dna::GreasePencilLayer = r.dna(p)?; v.min = 0; v.max = ((super::count(r, p.dna()?.offset(offset_of!(dna::GreasePencilLayer, masks)))?) - 1).max(0); Ok(()) })),
    ("rna_render_slots_active_index_range", Func::IntRange(|r, p, v| { let image: &dna::Image = r.id(p)?; v.min = 0; v.max = ((super::count(r, p.owner_id.ok_or(rna::RnaError::NoData)?.offset(offset_of!(dna::Image, renderslots)))?) - 1).max(0); Ok(()) })),
    ("rna_tracking_active_object_index_range", Func::IntRange(|r, p, v| { let clip: &dna::MovieClip = r.id(p)?; v.min = 0; v.max = (clip.tracking.tot_object - 1).max(0); Ok(()) })),
    ("rna_tracking_stabRotTracks_active_index_range", Func::IntRange(|r, p, v| { let clip: &dna::MovieClip = r.id(p)?; v.min = 0; v.max = (clip.tracking.stabilization.tot_rot_track - 1).max(0); Ok(()) })),
    ("rna_tracking_stabTracks_active_index_range", Func::IntRange(|r, p, v| { let clip: &dna::MovieClip = r.id(p)?; v.min = 0; v.max = (clip.tracking.stabilization.tot_track - 1).max(0); Ok(()) })),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
