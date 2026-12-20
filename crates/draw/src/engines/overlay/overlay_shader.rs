// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_shader.cc and shaders/infos (v5.3.1).

//! The overlay engine's shaders. Each is described by a function; the names are the original's.

use super::overlay_private::DATA_SLOT;
use super::overlay_shader_shared::OVERLAY_GLOBALS_SLOT;
use crate::intern::draw_command::{EXPAND_DATA_SLOT, EXPAND_INDEX_SLOT, EXPAND_NOR_SLOT, EXPAND_POS_SLOT};
use crate::intern::draw_curves::{CurveShape, curves_vertex};
use crate::intern::draw_shader_shared::{
    DRW_OBJ_INFOS_SLOT, DRW_OBJ_MAT_SLOT, DRW_RESOURCE_ID_SLOT, DRW_VIEW_UBO_SLOT,
};
use gpu::Frequency::{Batch, Pass};
use gpu::{PushType, ShaderCreateInfo, TextureType};

const EXTRA: &str = "overlay_extra.wgsl";
const SCREEN: &str = "overlay_screen.wgsl";
const MESH: &str = "overlay_mesh.wgsl";
const EDIT_MESH: &str = "overlay_edit_mesh.wgsl";
const EDIT_OBJECT: &str = "overlay_edit_object.wgsl";
const PAINT: &str = "overlay_paint.wgsl";
const OUTLINE: &str = "overlay_outline.wgsl";
const WIREFRAME: &str = "overlay_wireframe.wgsl";

/// The uniform slot of the grid's data.
pub const GRID_SLOT: u32 = 3;
/// The texture slot where wires find the depth of what they lie on.
pub const WIRE_DEPTH_SLOT: u32 = 0;

fn globals(info: ShaderCreateInfo) -> ShaderCreateInfo {
    info.uniform(OVERLAY_GLOBALS_SLOT, "uniform_buf", "UniformData").define("USE_GLOBALS")
}

fn view(info: ShaderCreateInfo) -> ShaderCreateInfo {
    info.uniform(DRW_VIEW_UBO_SLOT, "view_buf", "array<ViewMatrices, 64>")
}

fn models(info: ShaderCreateInfo) -> ShaderCreateInfo {
    info.storage(DRW_OBJ_MAT_SLOT, "matrix_buf", "array<ObjectMatrices>", Pass).storage(
        DRW_RESOURCE_ID_SLOT,
        "resource_id_buf",
        "array<u32>",
        Pass,
    )
}

#[must_use]
pub fn grid() -> ShaderCreateInfo {
    const FILE: &str = "overlay_grid.wgsl";
    let info = ShaderCreateInfo::new("overlay_grid")
        .vertex(FILE, "vert_main")
        .fragment(FILE, "frag_main", 2)
        .uniform(GRID_SLOT, "grid_buf", "OVERLAY_GridData")
        .push_constant("grid_flag", PushType::I32, 0)
        .push_constant("grid_iter", PushType::I32, 0);
    view(globals(info))
}

fn screen(name: &'static str, entry: &'static str, define: &'static str) -> ShaderCreateInfo {
    ShaderCreateInfo::new(name).vertex(SCREEN, "fullscreen_vertex").fragment(SCREEN, entry, 1).define(define)
}

#[must_use]
pub fn background_fill() -> ShaderCreateInfo {
    let info = screen("overlay_background", "background_frag", "BACKGROUND")
        .texture(0, "color_buffer", TextureType::Float2D, Pass)
        .texture(1, "depth_buffer", TextureType::Depth2D, Pass)
        .push_constant("color_override", PushType::Vec4, 0)
        .push_constant("bg_type", PushType::I32, 0);
    globals(info)
}

#[must_use]
pub fn anti_aliasing() -> ShaderCreateInfo {
    let info = screen("overlay_antialiasing_pipeline", "antialiasing_frag", "ANTIALIASING")
        .texture(0, "depth_tx", TextureType::Depth2D, Pass)
        .texture(1, "color_tx", TextureType::Float2D, Pass)
        .texture(2, "line_tx", TextureType::Float2D, Pass)
        .push_constant("do_smooth_lines", PushType::I32, 0)
        .push_constant("do_background_fetch", PushType::I32, 0);
    globals(info)
}

#[must_use]
pub fn xray_fade() -> ShaderCreateInfo {
    let info = screen("overlay_xray_fade_pipeline", "xray_fade_frag", "XRAY_FADE")
        .texture(0, "depth_tx", TextureType::Depth2D, Pass)
        .texture(1, "depth_in_front_tx", TextureType::Depth2D, Pass)
        .texture(2, "xray_depth_tx", TextureType::Depth2D, Pass)
        .texture(3, "xray_depth_in_front_tx", TextureType::Depth2D, Pass)
        .push_constant("opacity", PushType::F32, 0);
    globals(info)
}

/// Puts the overlays over the view's picture, as `GPU_viewport` does.
#[must_use]
pub fn viewport_merge() -> ShaderCreateInfo {
    ShaderCreateInfo::new("viewport_merge")
        .vertex("overlay_viewport_merge.wgsl", "fullscreen_vertex")
        .fragment("overlay_viewport_merge.wgsl", "merge_frag", 1)
        .texture(0, "image_texture", TextureType::Float2D, Pass)
        .texture(1, "overlay_texture", TextureType::Float2D, Pass)
        .push_constant("overlay", PushType::I32, 0)
        .push_constant("to_linear", PushType::I32, 0)
}

fn extra(
    name: &'static str,
    define: &'static str,
    vertex: &'static str,
    outputs: u32,
    data: &'static str,
) -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new(name)
        .vertex(EXTRA, vertex)
        .fragment(EXTRA, "frag_main", outputs)
        .define(define)
        .storage(DATA_SLOT, "data_buf", data, Pass);
    view(globals(info))
}

/// Shapes of lines.
#[must_use]
pub fn extra_shape() -> ShaderCreateInfo {
    extra("overlay_extra", "EXTRA_SHAPE", "vert_lines", 2, "array<ExtraInstanceData>").storage(
        EXPAND_POS_SLOT,
        "shape_verts",
        "array<vec4<f32>>",
        Pass,
    )
}

/// Shapes of triangles.
#[must_use]
pub fn extra_shape_tris() -> ShaderCreateInfo {
    extra("overlay_extra_tris", "EXTRA_SHAPE", "vert_tris", 2, "array<ExtraInstanceData>").storage(
        EXPAND_POS_SLOT,
        "shape_verts",
        "array<vec4<f32>>",
        Pass,
    )
}

#[must_use]
pub fn light_spot_cone() -> ShaderCreateInfo {
    extra("overlay_extra_spot_cone", "EXTRA_SHAPE", "vert_tris", 2, "array<ExtraInstanceData>")
        .define("IS_SPOT_CONE")
        .storage(EXPAND_POS_SLOT, "shape_verts", "array<vec4<f32>>", Pass)
}

#[must_use]
pub fn extra_ground_line() -> ShaderCreateInfo {
    extra("overlay_extra_groundline", "EXTRA_GROUND_LINE", "vert_lines", 2, "array<vec4<f32>>").storage(
        EXPAND_POS_SLOT,
        "shape_verts",
        "array<vec4<f32>>",
        Pass,
    )
}

#[must_use]
pub fn extra_wire() -> ShaderCreateInfo {
    extra("overlay_extra_wire", "EXTRA_WIRE", "vert_lines", 2, "array<VertexData>").push_constant(
        "colorid",
        PushType::I32,
        0,
    )
}

#[must_use]
pub fn extra_point() -> ShaderCreateInfo {
    extra("overlay_extra_point", "EXTRA_POINT", "vert_points", 1, "array<VertexData>").push_constant(
        "colorid",
        PushType::I32,
        0,
    )
}

#[must_use]
pub fn extra_loose_points() -> ShaderCreateInfo {
    extra("overlay_extra_loose_point", "EXTRA_LOOSE_POINT", "vert_points", 2, "array<VertexData>").push_constant(
        "colorid",
        PushType::I32,
        0,
    )
}

/// The sample points of light probe volumes.
#[must_use]
pub fn extra_grid() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_extra_grid")
        .vertex(EXTRA, "vert_points")
        .fragment(EXTRA, "frag_main", 1)
        .define("EXTRA_GRID")
        .texture(0, "depth_buffer", TextureType::Depth2D, Pass)
        .push_constant("grid_model_matrix", PushType::Mat4, 0);
    view(globals(info))
}

#[must_use]
pub fn image_plane() -> ShaderCreateInfo {
    const FILE: &str = "overlay_image.wgsl";
    let info = ShaderCreateInfo::new("overlay_image")
        .vertex(FILE, "vert_main")
        .fragment(FILE, "frag_main", 1)
        .sampler(0, "img_tx", TextureType::Float2D, Pass)
        .push_constant("model_matrix", PushType::Mat4, 0)
        .push_constant("image_winmat", PushType::Mat4, 0)
        .push_constant("ucolor", PushType::Vec4, 0)
        .push_constant("depth_set", PushType::I32, 0)
        .push_constant("img_premultiplied", PushType::I32, 0)
        .push_constant("img_alpha_blend", PushType::I32, 0)
        .push_constant("is_camera_background", PushType::I32, 0);
    view(globals(info))
}

/// The front and back of faces in two colours.
#[must_use]
pub fn facing() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_facing")
        .vertex(MESH, "vert_surface")
        .fragment(MESH, "facing_frag", 1)
        .define("FACING")
        .vertex_in(0, "pos", "vec3<f32>");
    models(view(globals(info)))
}

/// Only depth.
#[must_use]
pub fn depth_mesh() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_depth_mesh")
        .vertex(MESH, "vert_surface")
        .fragment(MESH, "depth_frag", 0)
        .define("DEPTH")
        .vertex_in(0, "pos", "vec3<f32>");
    models(view(globals(info)))
}

/// A colour over what surfaces cover, to make them fade.
#[must_use]
pub fn uniform_color() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_uniform_color")
        .vertex(MESH, "vert_surface")
        .fragment(MESH, "uniform_color_frag", 1)
        .define("UNIFORM_COLOR")
        .vertex_in(0, "pos", "vec3<f32>")
        .push_constant("ucolor", PushType::Vec4, 0);
    models(view(globals(info)))
}

/// What the shaders that write outlines' ids have in common.
fn outline_prepass(name: &'static str, vertex: &'static str) -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new(name)
        .vertex(OUTLINE, vertex)
        .fragment(OUTLINE, "prepass_frag", 1)
        .define("OUTLINE_PREPASS")
        .storage(DRW_OBJ_INFOS_SLOT, "infos_buf", "array<ObjectInfos>", Pass)
        .push_constant("is_transform", PushType::I32, 0);
    models(view(globals(info)))
}

/// `overlay_outline_prepass_mesh`: which object, and what kind of selection, each pixel shows.
#[must_use]
pub fn outline_prepass_mesh() -> ShaderCreateInfo {
    outline_prepass("overlay_outline_prepass_mesh", "vert_mesh").define("GEOMETRY_MESH").vertex_in(
        0,
        "pos",
        "vec3<f32>",
    )
}

/// The same for objects shown as lines, and for flat ones seen edge on.
#[must_use]
pub fn outline_prepass_wire() -> ShaderCreateInfo {
    outline_prepass("overlay_outline_prepass_wire", "vert_wire")
        .define("OUTLINE_WIRE")
        .storage(EXPAND_POS_SLOT, "wire_pos", "array<f32>", Batch)
        .storage(EXPAND_INDEX_SLOT, "wire_index", "array<u32>", Batch)
}

#[must_use]
pub fn outline_prepass_pointcloud() -> ShaderCreateInfo {
    outline_prepass("overlay_outline_prepass_pointcloud", "vert_pointcloud").define("GEOMETRY_POINTCLOUD").storage(
        EXPAND_POS_SLOT,
        "ptcloud_pos_rad",
        "array<vec4<f32>>",
        Batch,
    )
}

#[must_use]
pub fn outline_prepass_curves(shape: CurveShape) -> ShaderCreateInfo {
    let name = match shape {
        CurveShape::Strand => "overlay_outline_prepass_curves_strand",
        CurveShape::StrandQuads => "overlay_outline_prepass_curves_strand_quads",
        CurveShape::Strip => "overlay_outline_prepass_curves_strip",
        CurveShape::Cylinder => "overlay_outline_prepass_curves_cylinder",
    };
    curves_vertex(outline_prepass(name, "vert_curves"), shape)
}

/// Whether lines are the GPU's own, and whether they compare themselves with the depth under them.
#[must_use]
pub fn wireframe_mesh_name(native_lines: bool, custom_depth_bias: bool) -> &'static str {
    match (native_lines, custom_depth_bias) {
        (false, false) => "overlay_wireframe_no_bias",
        (false, true) => "overlay_wireframe",
        (true, false) => "overlay_wireframe_native_no_bias",
        (true, true) => "overlay_wireframe_native",
    }
}

fn wireframe(info: ShaderCreateInfo) -> ShaderCreateInfo {
    let info = info
        .fragment(WIREFRAME, "frag_main", 2)
        .storage(DRW_OBJ_INFOS_SLOT, "infos_buf", "array<ObjectInfos>", Pass)
        .push_constant("ndc_offset_factor", PushType::F32, 0)
        .push_constant("wire_step_param", PushType::F32, 0)
        .push_constant("wire_opacity", PushType::F32, 0)
        .push_constant("use_coloring", PushType::I32, 0)
        .push_constant("is_transform", PushType::I32, 0)
        .push_constant("color_type", PushType::I32, 0);
    models(view(globals(info)))
}

/// Edges of meshes.
#[must_use]
pub fn wireframe_mesh(native_lines: bool, custom_depth_bias: bool) -> ShaderCreateInfo {
    let mut info = ShaderCreateInfo::new(wireframe_mesh_name(native_lines, custom_depth_bias))
        .vertex(WIREFRAME, "vert_lines")
        .storage(EXPAND_POS_SLOT, "wire_pos", "array<f32>", Batch)
        .storage(EXPAND_INDEX_SLOT, "wire_index", "array<u32>", Batch)
        .storage(EXPAND_NOR_SLOT, "wire_nor", "array<u32>", Batch);
    if native_lines {
        info = info.define("NATIVE_LINES");
    }
    if custom_depth_bias {
        info = info.define("CUSTOM_DEPTH_BIAS").texture(WIRE_DEPTH_SLOT, "depth_tx", TextureType::Depth2D, Pass);
    }
    wireframe(info)
}

/// The vertices of meshes without edges, and the points of point clouds.
#[must_use]
pub fn wireframe_points(with_radius: bool) -> ShaderCreateInfo {
    let (name, pos) = if with_radius {
        ("overlay_wireframe_points_with_radius", "array<vec4<f32>>")
    } else {
        ("overlay_wireframe_points", "array<f32>")
    };
    let mut info = ShaderCreateInfo::new(name).vertex(WIREFRAME, "vert_points").define("WIRE_POINTS").storage(
        EXPAND_POS_SLOT,
        "wire_pos",
        pos,
        Batch,
    );
    if with_radius {
        info = info.define("WITH_RADIUS");
    }
    wireframe(info)
}

/// The names of the armatures' shaders.
pub const ARMATURE_SHADERS: [&str; 13] = [
    "overlay_armature_dof_solid",
    "overlay_armature_dof_wire",
    "overlay_armature_envelope_solid",
    "overlay_armature_envelope_outline",
    "overlay_armature_shape_solid",
    "overlay_armature_shape_solid_mesh",
    "overlay_armature_shape_outline",
    "overlay_armature_shape_outline_mesh",
    "overlay_armature_shape_wire",
    "overlay_armature_shape_wire_mesh",
    "overlay_armature_sphere_solid",
    "overlay_armature_sphere_outline",
    "overlay_armature_stick",
];

/// A shader of bones, by the original's name; `_mesh` for those that draw an object's mesh. Also
/// "overlay_armature_wire".
#[must_use]
pub fn armature(name: &'static str) -> ShaderCreateInfo {
    const FILE: &str = "overlay_armature.wgsl";
    const PLAIN: (&str, &str) = ("shape_verts", "array<vec4<f32>>");
    let kind = name.trim_start_matches("overlay_armature_");
    let is_mesh = kind.ends_with("_mesh");
    let kind = kind.trim_end_matches("_mesh");
    // What to draw, where, and from what shape.
    let (define, data, shape) = match kind {
        "dof_solid" | "dof_wire" => ("DEGREES_OF_FREEDOM", "array<ExtraInstanceData>", Some(PLAIN)),
        "envelope_solid" => ("ENVELOPE", "array<BoneEnvelopeData>", Some(PLAIN)),
        "envelope_outline" => {
            ("ENVELOPE", "array<BoneEnvelopeData>", Some(("outline_verts", "array<array<vec2<f32>, 4>>")))
        }
        "shape_solid" => ("SHAPE_SOLID", "array<mat4x4<f32>>", Some(PLAIN)),
        "shape_outline" => ("SHAPE_OUTLINE", "array<mat4x4<f32>>", Some(PLAIN)),
        "shape_wire" => ("SHAPE_WIRE", "array<mat4x4<f32>>", Some(PLAIN)),
        "sphere_solid" | "sphere_outline" => ("SPHERE", "array<mat4x4<f32>>", Some(PLAIN)),
        "stick" => ("STICK", "array<BoneStickData>", Some(PLAIN)),
        _ => ("WIRE_BONE", "array<VertexData>", None),
    };
    let is_lines =
        matches!(kind, "dof_wire" | "envelope_outline" | "shape_outline" | "shape_wire" | "sphere_outline" | "wire");
    let has_own_fragment = !matches!(kind, "envelope_outline" | "shape_outline" | "sphere_outline" | "wire");
    let mut info = ShaderCreateInfo::new(name)
        .vertex(FILE, if is_lines { "vert_lines" } else { "vert_tris" })
        .fragment(FILE, if has_own_fragment { "frag_main" } else { "wire_frag" }, 2)
        .define(define)
        .storage(DATA_SLOT, "data_buf", data, Pass)
        .push_constant("alpha", PushType::F32, 0);
    match kind {
        "envelope_outline" => info = info.define("ENVELOPE_OUTLINE"),
        "envelope_solid" => info = info.push_constant("is_distance", PushType::I32, 0),
        "sphere_outline" => info = info.define("SPHERE_OUTLINE"),
        "shape_wire" => {
            info = info.push_constant("do_smooth_wire", PushType::I32, 0).push_constant(
                "use_arrow_drawing",
                PushType::I32,
                0,
            );
        }
        "wire" => info = info.push_constant("colorid", PushType::I32, 0),
        _ => {}
    }
    if is_mesh {
        info = info
            .define("MESH_SHAPE")
            .storage(EXPAND_POS_SLOT, "shape_verts", "array<f32>", Pass)
            .storage(EXPAND_INDEX_SLOT, "shape_index", "array<u32>", Pass)
            .storage(EXPAND_NOR_SLOT, "shape_normals", "array<u32>", Pass);
    } else {
        if let Some((shape, ty)) = shape {
            info = info.storage(EXPAND_POS_SLOT, shape, ty, Pass);
        }
        if matches!(kind, "shape_solid" | "shape_outline") {
            info = info.define("SHADED_SHAPE");
        }
        if kind == "shape_outline" {
            info = info.storage(EXPAND_INDEX_SLOT, "shape_index", "array<u32>", Pass);
        }
    }
    view(globals(info))
}

/// `GPU_SHADER_3D_POLYLINE_FLAT_COLOR`
#[must_use]
pub fn polyline_flat_color() -> ShaderCreateInfo {
    const FILE: &str = "gpu_shader_polyline.wgsl";
    ShaderCreateInfo::new("gpu_shader_3D_polyline_flat_color")
        .vertex(FILE, "vert_main")
        .fragment(FILE, "frag_main", 1)
        .storage(EXPAND_POS_SLOT, "shape_verts", "array<VertexWithColor>", Pass)
        .push_constant("ModelViewProjectionMatrix", PushType::Mat4, 0)
        .push_constant("viewportSize", PushType::Vec2, 0)
        .push_constant("lineWidth", PushType::F32, 0)
}

/// What the shaders of the edit mode have in common.
fn edit_mesh(name: &'static str, define: &'static str) -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new(name)
        .define(define)
        .texture(WIRE_DEPTH_SLOT, "depth_tx", TextureType::Depth2D, Pass)
        .push_constant("ndc_offset_factor", PushType::F32, 0)
        .push_constant("ndc_offset", PushType::F32, 0)
        .push_constant("wire_shading", PushType::I32, 0)
        .push_constant("select_face", PushType::I32, 0)
        .push_constant("select_edge", PushType::I32, 0)
        .push_constant("alpha", PushType::F32, 0)
        .push_constant("retopology_offset", PushType::F32, 0)
        .push_constant("data_mask", PushType::U32, 0);
    models(view(globals(info)))
}

/// Reads vertices by number from the mesh's buffers.
fn pull_edit_vertices(info: ShaderCreateInfo) -> ShaderCreateInfo {
    info.define("PULL_VERTICES")
        .storage(EXPAND_POS_SLOT, "edit_pos_buf", "array<f32>", Batch)
        .storage(EXPAND_INDEX_SLOT, "edit_index", "array<u32>", Batch)
        .storage(EXPAND_NOR_SLOT, "edit_nor", "array<u32>", Batch)
        .storage(EXPAND_DATA_SLOT, "edit_data", "array<u32>", Batch)
}

#[must_use]
pub fn mesh_edit_depth() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_edit_mesh_depth")
        .vertex(MESH, "vert_surface")
        .fragment(MESH, "depth_frag", 0)
        .define("DEPTH")
        .define("RETOPOLOGY_OFFSET")
        .vertex_in(0, "pos", "vec3<f32>")
        .push_constant("retopology_offset", PushType::F32, 0);
    models(view(globals(info)))
}

#[must_use]
pub fn mesh_edit_face() -> ShaderCreateInfo {
    edit_mesh("overlay_edit_mesh_face", "FACE")
        .vertex(EDIT_MESH, "vert_faces")
        .fragment(EDIT_MESH, "frag_faces", 2)
        .vertex_in(0, "pos", "vec3<f32>")
        .vertex_in(1, "data", "u32")
}

#[must_use]
pub fn mesh_edit_edge() -> ShaderCreateInfo {
    pull_edit_vertices(edit_mesh("overlay_edit_mesh_edge", "EDGE"))
        .vertex(EDIT_MESH, "vert_edges")
        .fragment(EDIT_MESH, "frag_edges", 2)
        .push_constant("do_smooth_wire", PushType::I32, 0)
        .push_constant("use_vertex_selection", PushType::I32, 0)
}

#[must_use]
pub fn mesh_edit_vert() -> ShaderCreateInfo {
    pull_edit_vertices(edit_mesh("overlay_edit_mesh_vert", "EDIT_POINTS")).vertex(EDIT_MESH, "vert_points").fragment(
        EDIT_MESH,
        "frag_points",
        2,
    )
}

#[must_use]
pub fn mesh_edit_facedot() -> ShaderCreateInfo {
    edit_mesh("overlay_edit_mesh_facedot", "EDIT_POINTS")
        .vertex(EDIT_MESH, "vert_points")
        .fragment(EDIT_MESH, "frag_points", 2)
        .define("FACEDOT")
        .define("PULL_VERTICES")
        .storage(EXPAND_POS_SLOT, "edit_pos_buf", "array<f32>", Batch)
        .storage(EXPAND_NOR_SLOT, "edit_nor_flag", "array<vec4<f32>>", Batch)
}

/// Normals of faces, corners or vertices, by the original's name.
#[must_use]
pub fn mesh_normal(name: &'static str) -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new(name)
        .vertex(EDIT_MESH, "vert_normals")
        .fragment(EDIT_MESH, "frag_normals", 2)
        .define("EDIT_NORMALS")
        .define("PULL_VERTICES")
        .texture(WIRE_DEPTH_SLOT, "depth_tx", TextureType::Depth2D, Pass)
        .storage(EXPAND_POS_SLOT, "edit_pos_buf", "array<f32>", Batch)
        .push_constant("retopology_offset", PushType::F32, 0)
        .push_constant("alpha", PushType::F32, 0)
        .push_constant("is_constant_screen_size_normals", PushType::I32, 0)
        .push_constant("normal_size", PushType::F32, 0)
        .push_constant("normal_screen_size", PushType::F32, 0);
    let info = if name == "overlay_mesh_face_normal" {
        info.define("FACE_NORMAL").storage(EXPAND_NOR_SLOT, "edit_nor_flag", "array<vec4<f32>>", Batch)
    } else {
        info.define(if name == "overlay_mesh_vert_normal" { "VERT_NORMAL" } else { "LOOP_NORMAL" })
            .storage(EXPAND_INDEX_SLOT, "edit_index", "array<u32>", Batch)
            .storage(EXPAND_NOR_SLOT, "edit_nor", "array<u32>", Batch)
    };
    models(view(globals(info)))
}

/// Lattices, points of point clouds in edit mode and the roots of skins, by the original's name.
#[must_use]
pub fn edit_object(name: &'static str) -> ShaderCreateInfo {
    let lines = |define: &'static str| {
        let info = ShaderCreateInfo::new(name).vertex(EDIT_OBJECT, "vert_lines").fragment(EDIT_OBJECT, "frag_lines", 2);
        info.define("EDIT_LINES").define(define)
    };
    let points = |define: &'static str| {
        let info =
            ShaderCreateInfo::new(name).vertex(EDIT_OBJECT, "vert_points").fragment(EDIT_OBJECT, "frag_points", 2);
        info.define("EDIT_OBJECT_POINTS").define(define)
    };
    let data = |info: ShaderCreateInfo| {
        info.storage(DATA_SLOT, "data_buf", "array<VertexData>", Pass).push_constant("colorid", PushType::I32, 0)
    };
    let pulled =
        |info: ShaderCreateInfo| models(info.storage(EXPAND_POS_SLOT, "edit_pos_buf", "array<vec4<f32>>", Batch));
    let info = match name {
        "overlay_edit_lattice_wire" => data(lines("LATTICE_WIRE")).sampler(0, "weight_tx", TextureType::Float2D, Pass),
        "overlay_edit_lattice_point" => data(points("LATTICE_POINT")),
        "overlay_edit_pointcloud" => {
            pulled(points("POINTCLOUD")).storage(EXPAND_INDEX_SLOT, "edit_index", "array<u32>", Batch)
        }
        "overlay_edit_mesh_skin_root" => pulled(lines("SKIN_ROOT")),
        _ => data(lines("OBJECT_WIRE")),
    };
    view(globals(info))
}

/// Surfaces in the colours of weights.
#[must_use]
pub fn paint_weight() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_paint_weight")
        .vertex(PAINT, "vert_weight")
        .fragment(PAINT, "frag_weight", 2)
        .vertex_in(0, "pos", "vec3<f32>")
        .vertex_in(1, "nor", "u32")
        .vertex_in(2, "weight", "f32")
        .sampler(0, "weight_tx", TextureType::Float2D, Pass)
        .push_constant("light_dir", PushType::Vec4, 0)
        .push_constant("opacity", PushType::F32, 0)
        .push_constant("fake_shading", PushType::I32, 0)
        .push_constant("draw_contours", PushType::I32, 0);
    models(view(globals(info)))
}

#[must_use]
pub fn outline_detect() -> ShaderCreateInfo {
    let info = ShaderCreateInfo::new("overlay_outline_detect")
        .vertex(OUTLINE, "fullscreen_vertex")
        .fragment(OUTLINE, "detect_frag", 2)
        .define("OUTLINE_DETECT")
        .texture(0, "outline_id_tx", TextureType::Uint2D, Pass)
        .texture(1, "outline_depth_tx", TextureType::Depth2D, Pass)
        .texture(2, "scene_depth_tx", TextureType::Depth2D, Pass)
        .push_constant("alpha_occlu", PushType::F32, 0)
        .push_constant("do_thick_outlines", PushType::I32, 0)
        .push_constant("do_anti_aliasing", PushType::I32, 0)
        .push_constant("is_xray_wires", PushType::I32, 0);
    view(globals(info))
}

/// Every shader, for the test that checks them all.
#[must_use]
pub fn all() -> Vec<ShaderCreateInfo> {
    let mut all = vec![
        grid(),
        background_fill(),
        anti_aliasing(),
        xray_fade(),
        viewport_merge(),
        extra_shape(),
        extra_shape_tris(),
        light_spot_cone(),
        extra_ground_line(),
        extra_wire(),
        extra_point(),
        extra_loose_points(),
        extra_grid(),
        image_plane(),
        facing(),
        depth_mesh(),
        uniform_color(),
        outline_prepass_mesh(),
        outline_prepass_wire(),
        outline_prepass_pointcloud(),
        outline_detect(),
        wireframe_points(false),
        wireframe_points(true),
        polyline_flat_color(),
        mesh_edit_depth(),
        mesh_edit_face(),
        mesh_edit_edge(),
        mesh_edit_vert(),
        mesh_edit_facedot(),
        mesh_normal("overlay_mesh_face_normal"),
        mesh_normal("overlay_mesh_loop_normal"),
        mesh_normal("overlay_mesh_vert_normal"),
        paint_weight(),
        edit_object("overlay_edit_lattice_wire"),
        edit_object("overlay_edit_lattice_point"),
        edit_object("overlay_edit_pointcloud"),
        edit_object("overlay_edit_mesh_skin_root"),
        edit_object("overlay_extra_wire_object"),
    ];
    use CurveShape::{Cylinder, Strand, StrandQuads, Strip};
    all.extend([Strand, StrandQuads, Strip, Cylinder].map(outline_prepass_curves));
    all.extend(ARMATURE_SHADERS.map(armature));
    all.push(armature("overlay_armature_wire"));
    for native in [false, true] {
        all.extend([false, true].map(|bias| wireframe_mesh(native, bias)));
    }
    all
}
