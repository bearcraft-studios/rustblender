// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the tables of source/blender/makesrna/RNA_enum_types.hh and the arrays of
// source/blender/makesrna/intern/rna_define.cc (v5.3.1).

//! What every definition file uses.

pub use super::{
    rna_ID::*, rna_action::*, rna_action_api::*, rna_animation::*, rna_animation_api::*, rna_animviz::*,
    rna_annotations::*, rna_armature::*, rna_armature_api::*, rna_asset::*, rna_attribute::*, rna_blender_project::*,
    rna_blendfile_import::*, rna_boid::*, rna_brush::*, rna_cachefile::*, rna_camera::*, rna_camera_api::*,
    rna_cloth::*, rna_collection::*, rna_color::*, rna_constraint::*, rna_context::*, rna_curve::*, rna_curve_api::*,
    rna_curveprofile::*, rna_curves::*, rna_curves_api::*, rna_depsgraph::*, rna_dynamicpaint::*, rna_fcurve::*,
    rna_fcurve_api::*, rna_fluid::*, rna_grease_pencil::*, rna_grease_pencil_api::*, rna_image::*, rna_image_api::*,
    rna_key::*, rna_lattice::*, rna_lattice_api::*, rna_layer::*, rna_light::*, rna_lightprobe::*, rna_linestyle::*,
    rna_main::*, rna_main_api::*, rna_mask::*, rna_material::*, rna_material_api::*, rna_mesh::*, rna_mesh_api::*,
    rna_meta::*, rna_meta_api::*, rna_modifier::*, rna_movieclip::*, rna_nla::*, rna_node_socket::*,
    rna_node_tree_interface::*, rna_nodetree::*, rna_object::*, rna_object_api::*, rna_object_force::*,
    rna_packedfile::*, rna_palette::*, rna_particle::*, rna_pointcloud::*, rna_pose::*, rna_pose_api::*, rna_render::*,
    rna_rigidbody::*, rna_rna::*, rna_scene::*, rna_scene_api::*, rna_screen::*, rna_sculpt_paint::*, rna_sequencer::*,
    rna_sequencer_api::*, rna_shader_fx::*, rna_sound::*, rna_sound_api::*, rna_space::*, rna_space_api::*,
    rna_speaker::*, rna_test::*, rna_text::*, rna_text_api::*, rna_texture::*, rna_texture_api::*, rna_timeline::*,
    rna_tracking::*, rna_ui::*, rna_ui_api::*, rna_usd::*, rna_userdef::*, rna_vfont::*, rna_vfont_api::*,
    rna_volume::*, rna_wm::*, rna_wm_api::*, rna_wm_gizmo::*, rna_wm_gizmo_api::*, rna_wm_undo::*, rna_workspace::*,
    rna_workspace_api::*, rna_world::*, rna_xr::*,
};
pub use crate::consts::*;
pub use rna::*;

/// `FLT_MAX` where a double is asked for.
pub const FLT_MAX: f64 = f32::MAX as f64;
pub static NO_FLOATS: &[f32] = &[];
pub static NO_INTS: &[i32] = &[];
pub static NO_BOOLS: &[bool] = &[];
pub static rna_default_quaternion: &[f32] = &[1.0, 0.0, 0.0, 0.0];
pub static rna_default_axis_angle: &[f32] = &[0.0, 0.0, 1.0, 0.0];
pub static rna_default_scale_3d: &[f32] = &[1.0, 1.0, 1.0];
pub static rna_matrix_dimsize_3x3: &[i32] = &[3, 3];
pub static rna_matrix_dimsize_4x4: &[i32] = &[4, 4];
pub static rna_matrix_dimsize_4x2: &[i32] = &[4, 2];

/// A kind of ID as an item to filter by.
pub struct IDFilterEnumPropertyItem {
    pub flag: i64,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}

/// A kind of node socket: the type of the sockets and of their declaration in a group.
#[allow(non_camel_case_types)]
pub struct bNodeSocketStaticTypeInfo {
    pub socket_identifier: &'static str,
    pub interface_identifier: &'static str,
    pub type_: i32,
    pub subtype: PropertySubType,
}

/// An effect strip: its texts, what defines its own properties, and how many strips it takes.
pub struct EffectInfo {
    pub struct_name: &'static str,
    pub ui_name: &'static str,
    pub ui_desc: &'static str,
    pub func: Option<fn(&mut BlenderRna, StructId)>,
    pub inputs: i32,
}

/// A list of `bpy.data`.
pub struct MainCollectionDef {
    pub identifier: &'static str,
    pub type_: &'static str,
    pub iter_begin: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub func: Option<fn(&mut BlenderRna, PropId)>,
}

/// A name made up while defining, kept as long as the definitions are: for good.
pub fn static_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}
