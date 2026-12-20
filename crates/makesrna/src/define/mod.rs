// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from PROCESS_ITEMS of source/blender/makesrna/intern/makesrna.cc (v5.3.1).

//! The definitions, a module per file of the original.
//!
//! The modules are written by `tools/convert.py` from the original's C++, with what it can't
//! convert ported by hand in `tools/by_hand`.

// As the original writes it: variables declared first and used again, its own names.
#![allow(unused_mut, unused_assignments, unused_variables, unused_imports, dead_code)]
#![allow(non_upper_case_globals, non_snake_case)]
#![allow(clippy::all, clippy::pedantic)]

pub mod node_define;
#[rustfmt::skip]
pub mod node_rna;
#[rustfmt::skip]
pub mod node_ui_text;
pub mod prelude;

#[rustfmt::skip]
pub mod rna_ID;
#[rustfmt::skip]
pub mod rna_action;
#[rustfmt::skip]
pub mod rna_action_api;
#[rustfmt::skip]
pub mod rna_animation;
#[rustfmt::skip]
pub mod rna_animation_api;
#[rustfmt::skip]
pub mod rna_animviz;
#[rustfmt::skip]
pub mod rna_annotations;
#[rustfmt::skip]
pub mod rna_armature;
#[rustfmt::skip]
pub mod rna_armature_api;
#[rustfmt::skip]
pub mod rna_asset;
#[rustfmt::skip]
pub mod rna_attribute;
#[rustfmt::skip]
pub mod rna_blender_project;
#[rustfmt::skip]
pub mod rna_blendfile_import;
#[rustfmt::skip]
pub mod rna_boid;
#[rustfmt::skip]
pub mod rna_brush;
#[rustfmt::skip]
pub mod rna_cachefile;
#[rustfmt::skip]
pub mod rna_camera;
#[rustfmt::skip]
pub mod rna_camera_api;
#[rustfmt::skip]
pub mod rna_cloth;
#[rustfmt::skip]
pub mod rna_collection;
#[rustfmt::skip]
pub mod rna_color;
#[rustfmt::skip]
pub mod rna_constraint;
#[rustfmt::skip]
pub mod rna_context;
#[rustfmt::skip]
pub mod rna_curve;
#[rustfmt::skip]
pub mod rna_curve_api;
#[rustfmt::skip]
pub mod rna_curveprofile;
#[rustfmt::skip]
pub mod rna_curves;
#[rustfmt::skip]
pub mod rna_curves_api;
#[rustfmt::skip]
pub mod rna_depsgraph;
#[rustfmt::skip]
pub mod rna_dynamicpaint;
#[rustfmt::skip]
pub mod rna_fcurve;
#[rustfmt::skip]
pub mod rna_fcurve_api;
#[rustfmt::skip]
pub mod rna_fluid;
#[rustfmt::skip]
pub mod rna_grease_pencil;
#[rustfmt::skip]
pub mod rna_grease_pencil_api;
#[rustfmt::skip]
pub mod rna_image;
#[rustfmt::skip]
pub mod rna_image_api;
#[rustfmt::skip]
pub mod rna_key;
#[rustfmt::skip]
pub mod rna_lattice;
#[rustfmt::skip]
pub mod rna_lattice_api;
#[rustfmt::skip]
pub mod rna_layer;
#[rustfmt::skip]
pub mod rna_light;
#[rustfmt::skip]
pub mod rna_lightprobe;
#[rustfmt::skip]
pub mod rna_linestyle;
#[rustfmt::skip]
pub mod rna_main;
#[rustfmt::skip]
pub mod rna_main_api;
#[rustfmt::skip]
pub mod rna_mask;
#[rustfmt::skip]
pub mod rna_material;
#[rustfmt::skip]
pub mod rna_material_api;
#[rustfmt::skip]
pub mod rna_mesh;
#[rustfmt::skip]
pub mod rna_mesh_api;
#[rustfmt::skip]
pub mod rna_meta;
#[rustfmt::skip]
pub mod rna_meta_api;
#[rustfmt::skip]
pub mod rna_modifier;
#[rustfmt::skip]
pub mod rna_movieclip;
#[rustfmt::skip]
pub mod rna_nla;
#[rustfmt::skip]
pub mod rna_node_socket;
#[rustfmt::skip]
pub mod rna_node_tree_interface;
#[rustfmt::skip]
pub mod rna_nodetree;
#[rustfmt::skip]
pub mod rna_object;
#[rustfmt::skip]
pub mod rna_object_api;
#[rustfmt::skip]
pub mod rna_object_force;
#[rustfmt::skip]
pub mod rna_packedfile;
#[rustfmt::skip]
pub mod rna_palette;
#[rustfmt::skip]
pub mod rna_particle;
#[rustfmt::skip]
pub mod rna_pointcloud;
#[rustfmt::skip]
pub mod rna_pose;
#[rustfmt::skip]
pub mod rna_pose_api;
#[rustfmt::skip]
pub mod rna_render;
#[rustfmt::skip]
pub mod rna_rigidbody;
#[rustfmt::skip]
pub mod rna_rna;
#[rustfmt::skip]
pub mod rna_scene;
#[rustfmt::skip]
pub mod rna_scene_api;
#[rustfmt::skip]
pub mod rna_screen;
#[rustfmt::skip]
pub mod rna_sculpt_paint;
#[rustfmt::skip]
pub mod rna_sequencer;
#[rustfmt::skip]
pub mod rna_sequencer_api;
#[rustfmt::skip]
pub mod rna_shader_fx;
#[rustfmt::skip]
pub mod rna_sound;
#[rustfmt::skip]
pub mod rna_sound_api;
#[rustfmt::skip]
pub mod rna_space;
#[rustfmt::skip]
pub mod rna_space_api;
#[rustfmt::skip]
pub mod rna_speaker;
#[rustfmt::skip]
pub mod rna_test;
#[rustfmt::skip]
pub mod rna_text;
#[rustfmt::skip]
pub mod rna_text_api;
#[rustfmt::skip]
pub mod rna_texture;
#[rustfmt::skip]
pub mod rna_texture_api;
#[rustfmt::skip]
pub mod rna_timeline;
#[rustfmt::skip]
pub mod rna_tracking;
#[rustfmt::skip]
pub mod rna_ui;
#[rustfmt::skip]
pub mod rna_ui_api;
#[rustfmt::skip]
pub mod rna_usd;
#[rustfmt::skip]
pub mod rna_userdef;
#[rustfmt::skip]
pub mod rna_vfont;
#[rustfmt::skip]
pub mod rna_vfont_api;
#[rustfmt::skip]
pub mod rna_volume;
#[rustfmt::skip]
pub mod rna_wm;
#[rustfmt::skip]
pub mod rna_wm_api;
#[rustfmt::skip]
pub mod rna_wm_gizmo;
#[rustfmt::skip]
pub mod rna_wm_gizmo_api;
#[rustfmt::skip]
pub mod rna_wm_undo;
#[rustfmt::skip]
pub mod rna_workspace;
#[rustfmt::skip]
pub mod rna_workspace_api;
#[rustfmt::skip]
pub mod rna_world;
#[rustfmt::skip]
pub mod rna_xr;

use rna::BlenderRna;

/// A file's define function.
pub type Define = fn(&mut BlenderRna);

/// The files in the order the original runs them.
#[rustfmt::skip]
pub static PROCESS_ITEMS: &[(&str, Define)] = &[
    ("rna_rna", rna_rna::def_rna),
    ("rna_ID", rna_ID::def_ID),
    ("rna_texture", rna_texture::def_texture),
    ("rna_userdef", rna_userdef::def_userdef),
    ("rna_action", rna_action::def_action),
    ("rna_animation", rna_animation::def_animation),
    ("rna_animviz", rna_animviz::def_animviz),
    ("rna_armature", rna_armature::def_armature),
    ("rna_attribute", rna_attribute::def_attribute),
    ("rna_asset", rna_asset::def_asset),
    ("rna_blender_project", rna_blender_project::def_blender_project),
    ("rna_boid", rna_boid::def_boid),
    ("rna_brush", rna_brush::def_brush),
    ("rna_cachefile", rna_cachefile::def_cachefile),
    ("rna_camera", rna_camera::def_camera),
    ("rna_cloth", rna_cloth::def_cloth),
    ("rna_collection", rna_collection::def_collections),
    ("rna_color", rna_color::def_color),
    ("rna_constraint", rna_constraint::def_constraint),
    ("rna_context", rna_context::def_context),
    ("rna_curve", rna_curve::def_curve),
    ("rna_dynamicpaint", rna_dynamicpaint::def_dynamic_paint),
    ("rna_fcurve", rna_fcurve::def_fcurve),
    ("rna_annotations", rna_annotations::def_annotations),
    ("rna_grease_pencil", rna_grease_pencil::def_grease_pencil),
    ("rna_curves", rna_curves::def_curves),
    ("rna_image", rna_image::def_image),
    ("rna_key", rna_key::def_key),
    ("rna_light", rna_light::def_light),
    ("rna_lattice", rna_lattice::def_lattice),
    ("rna_layer", rna_layer::def_view_layer),
    ("rna_linestyle", rna_linestyle::def_linestyle),
    ("rna_blendfile_import", rna_blendfile_import::def_blendfile_import),
    ("rna_main", rna_main::def_main),
    ("rna_fluid", rna_fluid::def_fluid),
    ("rna_material", rna_material::def_material),
    ("rna_mesh", rna_mesh::def_mesh),
    ("rna_meta", rna_meta::def_meta),
    ("rna_modifier", rna_modifier::def_modifier),
    ("rna_shader_fx", rna_shader_fx::def_shader_fx),
    ("rna_nla", rna_nla::def_nla),
    ("rna_nodetree", rna_nodetree::def_nodetree),
    ("rna_node_socket", rna_node_socket::def_node_socket_subtypes),
    ("rna_node_tree_interface", rna_node_tree_interface::def_node_tree_interface),
    ("rna_object", rna_object::def_object),
    ("rna_object_force", rna_object_force::def_object_force),
    ("rna_depsgraph", rna_depsgraph::def_depsgraph),
    ("rna_packedfile", rna_packedfile::def_packedfile),
    ("rna_palette", rna_palette::def_palette),
    ("rna_particle", rna_particle::def_particle),
    ("rna_pointcloud", rna_pointcloud::def_pointcloud),
    ("rna_pose", rna_pose::def_pose),
    ("rna_curveprofile", rna_curveprofile::def_profile),
    ("rna_lightprobe", rna_lightprobe::def_lightprobe),
    ("rna_render", rna_render::def_render),
    ("rna_rigidbody", rna_rigidbody::def_rigidbody),
    ("rna_scene", rna_scene::def_scene),
    ("rna_screen", rna_screen::def_screen),
    ("rna_sculpt_paint", rna_sculpt_paint::def_sculpt_paint),
    ("rna_sequencer", rna_sequencer::def_sequencer),
    ("rna_space", rna_space::def_space),
    ("rna_speaker", rna_speaker::def_speaker),
    ("rna_test", rna_test::def_test),
    ("rna_text", rna_text::def_text),
    ("rna_timeline", rna_timeline::def_timeline_marker),
    ("rna_sound", rna_sound::def_sound),
    ("rna_ui", rna_ui::def_ui),
    ("rna_usd", rna_usd::def_usd),
    ("rna_vfont", rna_vfont::def_vfont),
    ("rna_volume", rna_volume::def_volume),
    ("rna_wm", rna_wm::def_wm),
    ("rna_wm_gizmo", rna_wm_gizmo::def_wm_gizmo),
    ("rna_wm_undo", rna_wm_undo::def_undo),
    ("rna_workspace", rna_workspace::def_workspace),
    ("rna_world", rna_world::def_world),
    ("rna_movieclip", rna_movieclip::def_movieclip),
    ("rna_tracking", rna_tracking::def_tracking),
    ("rna_mask", rna_mask::def_mask),
    ("rna_xr", rna_xr::def_xr),
];
