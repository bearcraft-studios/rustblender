// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_mesh.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_mesh_delimit_mode_items: &[EnumPropertyItem] = &[
    item(BMO_DELIM_NORMAL, "NORMAL", 0, "Normal", "Delimit by face directions"),
    item(BMO_DELIM_MATERIAL, "MATERIAL", 0, "Material", "Delimit by face material"),
    item(BMO_DELIM_SEAM, "SEAM", 0, "Seam", "Delimit by edge seams"),
    item(BMO_DELIM_SHARP, "SHARP", 0, "Sharp", "Delimit by sharp edges"),
    item(BMO_DELIM_UV, "UV", 0, "UVs", "Delimit by UV coordinates"),
];

pub static rna_enum_mesh_walk_delimit_edge_loop_items: &[EnumPropertyItem] = &[
    item(BMW_DELIMIT_EDGE_MARK_SEAM, "SEAM", 0, "Seam", "Delimit edge loop selection at seams"),
    item(BMW_DELIMIT_EDGE_MARK_SHARP, "SHARP", 0, "Sharp", "Delimit edge loop selection at sharp edges"),
    item(BMW_DELIMIT_EDGE_LOOP_NGONS, "NGONS", 0, "N-gons", "Stop boundary selection at n-gons"),
    item(BMW_DELIMIT_EDGE_LOOP_INNER_CORNERS, "INNER_CORNERS", 0, "Inner Corners", "Stop boundary selection at vertices with more than three edges"),
    item(BMW_DELIMIT_EDGE_LOOP_OUTER_CORNERS, "OUTER_CORNERS", 0, "Outer Corners", "Stop boundary selection at vertices with two edges when they share a face that is not an n-gon"),
];

pub static rna_enum_mesh_walk_delimit_edge_ring_items: &[EnumPropertyItem] = &[
    item(BMW_DELIMIT_EDGE_MARK_SEAM, "SEAM", 0, "Seam", "Delimit edge ring selection at seams"),
    item(BMW_DELIMIT_EDGE_MARK_SHARP, "SHARP", 0, "Sharp", "Delimit edge ring selection at sharp edges"),
    item(BMW_DELIMIT_FACE_MARK_MATERIAL, "MATERIAL", 0, "Material", "Delimit edge ring selection at material boundaries"),
    item(BMW_DELIMIT_EDGE_RING_NGONS, "NGONS", 0, "N-gons", "Allow edge ring selection to step over n-gons with an even number of sides"),
];

pub static rna_enum_mesh_walk_delimit_face_loop_items: &[EnumPropertyItem] = &[
    item(BMW_DELIMIT_EDGE_MARK_SEAM, "SEAM", 0, "Seam", "Delimit face loop selection at seams"),
    item(BMW_DELIMIT_EDGE_MARK_SHARP, "SHARP", 0, "Sharp", "Delimit face loop selection at sharp edges"),
    item(BMW_DELIMIT_FACE_MARK_MATERIAL, "MATERIAL", 0, "Material", "Delimit face loop selection at material boundaries"),
];

pub(crate) static rna_enum_mesh_remesh_mode_items: &[EnumPropertyItem] = &[
    item(REMESH_VOXEL, "VOXEL", 0, "Voxel", "Use the voxel remesher"),
    item(REMESH_QUAD, "QUAD", 0, "Quad", "Use the quad remesher"),
];

fn rna_def_mvert_group(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VertexGroupElement", None);
    brna.def_struct_sdna(srna, "MDeformWeight");
    brna.def_struct_path_func(srna, Some("rna_VertexGroupElement_path"));
    brna.def_struct_ui_text(srna, "Vertex Group Element", "Weight value of a vertex in a vertex group");
    brna.def_struct_ui_icon(srna, ICON_GROUP_VERTEX);
    prop = brna.def_property(srna, "group", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("def_nr"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Group Index", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Weight", "Vertex Weight");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_edit_weight"));
}

fn rna_def_mvert(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshVertex", None);
    brna.def_struct_ui_text(srna, "Mesh Vertex", "Vertex in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshVertex_path"));
    brna.def_struct_ui_icon(srna, ICON_VERTEXSEL);
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_MeshVertex_co_get"), Some("rna_MeshVertex_co_set"), None);
    brna.def_property_ui_text(prop, "Position", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_positions_tag"));
    prop = brna.def_property(srna, "normal", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshVertex_normal_get"), None, None);
    brna.def_property_ui_text(prop, "Normal", "Vertex Normal");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshVertex_select_get"), Some("rna_MeshVertex_select_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Select", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide", "");
    brna.def_property_boolean_funcs(prop, Some("rna_MeshVertex_hide_get"), Some("rna_MeshVertex_hide_set"));
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "groups", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_MeshVertex_groups_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "VertexGroupElement");
    brna.def_property_ui_text(prop, "Groups", "Weights for the vertex groups this vertex is member of");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshVertex_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this vertex");
    prop = brna.def_property(srna, "undeformed_co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Undeformed Location", "For meshes with modifiers applied, the coordinate of the vertex with no deforming modifiers applied, as used for generated texture coordinates");
    brna.def_property_float_funcs(prop, Some("rna_MeshVertex_undeformed_co_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_medge(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshEdge", None);
    brna.def_struct_sdna(srna, "vec2i");
    brna.def_struct_ui_text(srna, "Mesh Edge", "Edge in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshEdge_path"));
    brna.def_struct_ui_icon(srna, ICON_EDGESEL);
    prop = brna.def_property(srna, "vertices", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Vertices", "Vertex indices");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshEdge_select_get"), Some("rna_MeshEdge_select_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Select", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide", "");
    brna.def_property_boolean_funcs(prop, Some("rna_MeshEdge_hide_get"), Some("rna_MeshEdge_hide_set"));
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "use_seam", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshEdge_use_seam_get"), Some("rna_MeshEdge_use_seam_set"));
    brna.def_property_ui_text(prop, "Seam", "Seam edge for UV unwrapping");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "use_edge_sharp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshEdge_use_edge_sharp_get"), Some("rna_MeshEdge_use_edge_sharp_set"));
    brna.def_property_ui_text(prop, "Sharp", "Sharp edge for shading");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "is_loose", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshEdge_is_loose_get"), None);
    brna.def_property_ui_text(prop, "Loose", "Edge is not connected to any faces");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshEdge_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this edge");
}

fn rna_def_mlooptri(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static splitnor_dim: &[i32] = &[3, 3];
    srna = brna.def_struct("MeshLoopTriangle", None);
    brna.def_struct_sdna(srna, "vec3i");
    brna.def_struct_ui_text(srna, "Mesh Loop Triangle", "Tessellated triangle in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshLoopTriangle_path"));
    brna.def_struct_ui_icon(srna, ICON_FACESEL);
    prop = brna.def_property(srna, "vertices", PROP_INT, PROP_UNSIGNED);
    brna.def_property_array(prop, 3);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoopTriangle_verts_get"), None, None);
    brna.def_property_ui_text(prop, "Vertices", "Indices of triangle vertices");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "loops", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Loops", "Indices of mesh loops that make up the triangle");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "polygon_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoopTriangle_polygon_index_get"), None, None);
    brna.def_property_ui_text(prop, "Polygon", "Index of mesh face that the triangle is a part of");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "normal", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoopTriangle_normal_get"), None, None);
    brna.def_property_ui_text(prop, "Triangle Normal", "Local space unit length normal vector for this triangle");
    prop = brna.def_property(srna, "split_normals", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_multi_array(prop, 2, splitnor_dim);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoopTriangle_split_normals_get"), None, None);
    brna.def_property_ui_text(prop, "Custom Normals", "Local space unit length custom normal vectors of the face corners of this triangle");
    prop = brna.def_property(srna, "area", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoopTriangle_area_get"), None, None);
    brna.def_property_ui_text(prop, "Triangle Area", "Area of this triangle");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoopTriangle_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this loop triangle");
    prop = brna.def_property(srna, "material_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoopTriangle_material_index_get"), None, None);
    brna.def_property_ui_text(prop, "Material Index", "Material slot index of this triangle");
    prop = brna.def_property(srna, "use_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshLoopTriangle_use_smooth_get"), None);
    brna.def_property_ui_text(prop, "Smooth", "");
}

fn rna_def_mloop(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshLoop", None);
    brna.def_struct_ui_text(srna, "Mesh Loop", "Loop in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshLoop_path"));
    brna.def_struct_ui_icon(srna, ICON_EDGESEL);
    prop = brna.def_property(srna, "vertex_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoop_vertex_index_get"), Some("rna_MeshLoop_vertex_index_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Vertex", "Vertex index");
    prop = brna.def_property(srna, "edge_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoop_edge_index_get"), Some("rna_MeshLoop_edge_index_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Edge", "Edge index");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshLoop_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this loop");
    prop = brna.def_property(srna, "normal", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoop_normal_get"), None, None);
    brna.def_property_ui_text(prop, "Normal", "The normal direction of the face corner, taking into account sharp faces, sharp edges, and custom normal data");
    prop = brna.def_property(srna, "tangent", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoop_tangent_get"), None, None);
    brna.def_property_ui_text(prop, "Tangent", "Local space unit length tangent vector of this vertex for this face (must be computed beforehand using calc_tangents)");
    prop = brna.def_property(srna, "bitangent_sign", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoop_bitangent_sign_get"), None, None);
    brna.def_property_ui_text(prop, "Bitangent Sign", "Sign of the bitangent vector of this vertex for this face (must be computed beforehand using calc_tangents, bitangent = bitangent_sign * cross(normal, tangent))");
    prop = brna.def_property(srna, "bitangent", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoop_bitangent_get"), None, None);
    brna.def_property_ui_text(prop, "Bitangent", "Bitangent vector of this vertex for this face (must be computed beforehand using calc_tangents, use it only if really needed, slower access than bitangent_sign)");
}

fn rna_def_mpolygon(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("MeshPolygon", None);
    brna.def_struct_sdna(srna, "MIntProperty");
    brna.def_struct_ui_text(srna, "Mesh Polygon", "Polygon in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshPolygon_path"));
    brna.def_struct_ui_icon(srna, ICON_FACESEL);
    prop = brna.def_property(srna, "vertices", PROP_INT, PROP_UNSIGNED);
    brna.def_property_array(prop, 3);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_MeshPoly_vertices_get_length"));
    brna.def_property_int_funcs(prop, Some("rna_MeshPoly_vertices_get"), Some("rna_MeshPoly_vertices_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Vertices", "Vertex indices");
    prop = brna.def_property(srna, "loop_start", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("i"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Loop Start", "Index of the first loop of this face");
    prop = brna.def_property(srna, "loop_total", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshPolygon_loop_total_get"), None, None);
    brna.def_property_ui_text(prop, "Loop Total", "Number of loops used by this face");
    prop = brna.def_property(srna, "material_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_MeshPolygon_material_index_get"), Some("rna_MeshPolygon_material_index_set"), None);
    brna.def_property_ui_text(prop, "Material Index", "Material slot index of this face");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshPolygon_select_get"), Some("rna_MeshPolygon_select_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Select", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide", "");
    brna.def_property_boolean_funcs(prop, Some("rna_MeshPolygon_hide_get"), Some("rna_MeshPolygon_hide_set"));
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_select"));
    prop = brna.def_property(srna, "use_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshPolygon_use_smooth_get"), Some("rna_MeshPolygon_use_smooth_set"));
    brna.def_property_ui_text(prop, "Smooth", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "normal", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshPolygon_normal_get"), None, None);
    brna.def_property_ui_text(prop, "Polygon Normal", "Local space unit length normal vector for this face");
    prop = brna.def_property(srna, "center", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshPolygon_center_get"), None, None);
    brna.def_property_ui_text(prop, "Polygon Center", "Center of this face");
    prop = brna.def_property(srna, "area", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MeshPolygon_area_get"), None, None);
    brna.def_property_ui_text(prop, "Polygon Area", "Read only area of this face");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MeshPolygon_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this face");
    func = brna.def_function(srna, "flip", Some("rna_MeshPolygon_flip"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Invert winding of this face (flip its normal)");
}

fn rna_def_mloopuv(brna: &mut BlenderRna) {
    let mut func: FuncId;
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    srna = brna.def_struct("MeshUVLoopLayer", None);
    brna.def_struct_path_func(srna, Some("rna_MeshUVLoopLayer_path"));
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshUVLoop");
    brna.def_property_ui_text(prop, "MeshUVLoop (Deprecated)", "Deprecated, use 'uv', 'vertex_select', 'edge_select' or 'pin' properties instead");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_MeshUVLoopLayer_data_lookup_int"), None, None);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, Some("rna_Attribute_name_get"), Some("rna_Attribute_name_length"), Some("rna_Attribute_name_set"));
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_ui_text(prop, "Name", "Name of UV map");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshUVLoopLayer_active_get"), Some("rna_MeshUVLoopLayer_active_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active", "Set the map as active for display and editing");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshUVLoopLayer_active_render_get"), Some("rna_MeshUVLoopLayer_active_render_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Render", "Set the UV map as active for rendering");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active_clone", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshUVLoopLayer_clone_get"), Some("rna_MeshUVLoopLayer_clone_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Clone", "Set the map as active for cloning");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "uv", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Float2AttributeValue");
    brna.def_property_ui_text(prop, "UV", "UV coordinates on face corners");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    prop = brna.def_property(srna, "pin", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoolAttributeValue");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "UV Pin", "UV pinned state in the UV editor");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_MeshUVLoopLayer_pin_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_MeshUVLoopLayer_pin_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    func = brna.def_function(srna, "pin_ensure", Some("rna_MeshUVLoopLayer_pin_ensure"));
    brna.def_function_flag(func, FUNC_SELF_AS_RNA);
    parm = brna.def_pointer(func, "layer", "BoolAttribute", "", "The boolean attribute");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    srna = brna.def_struct("MeshUVLoop", None);
    brna.def_struct_ui_text(srna, "Mesh UV Layer", "(Deprecated) Layer of UV coordinates in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshUVLoop_path"));
    prop = brna.def_property(srna, "uv", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_MeshUVLoop_uv_get"), Some("rna_MeshUVLoop_uv_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "pin_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshUVLoop_pin_uv_get"), Some("rna_MeshUVLoop_pin_uv_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "UV Pinned", "");
}

fn rna_def_mloopcol(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshLoopColorLayer", None);
    brna.def_struct_ui_text(srna, "Mesh Vertex Color Layer", "Layer of vertex colors in a Mesh data-block");
    brna.def_struct_path_func(srna, Some("rna_MeshLoopColorLayer_path"));
    brna.def_struct_ui_icon(srna, ICON_GROUP_VCOL);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, Some("rna_Attribute_name_get"), Some("rna_Attribute_name_length"), Some("rna_Attribute_name_set"));
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_ui_text(prop, "Name", "Name of Vertex color layer");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_mesh_color_active_get"), Some("rna_mesh_color_active_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active", "Sets the layer as active for display and editing");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_mesh_color_active_render_get"), Some("rna_mesh_color_active_render_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Render", "Sets the layer as active for rendering");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshLoopColor");
    brna.def_property_ui_text(prop, "Data", "");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), None, None, None);
    srna = brna.def_struct("MeshLoopColor", None);
    brna.def_struct_sdna(srna, "MLoopCol");
    brna.def_struct_ui_text(srna, "Mesh Vertex Color", "Vertex loop colors in a Mesh");
    brna.def_struct_path_func(srna, Some("rna_MeshColor_path"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_funcs(prop, Some("rna_MeshLoopColor_color_get"), Some("rna_MeshLoopColor_color_set"), None);
    brna.def_property_ui_text(prop, "Color", "Color in sRGB color space");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
}

pub fn rna_def_texmat_common(brna: &mut BlenderRna, srna: StructId, texspace_editable: &'static str) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "auto_texspace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("texspace_flag"), ME_TEXSPACE_FLAG_AUTO as i64);
    brna.def_property_ui_text(prop, "Auto Texture Space", "Adjust active object's texture space automatically when transforming object");
    prop = brna.def_property(srna, "texspace_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("texspace_location"));
    brna.def_property_ui_text(prop, "Texture Space Location", "Texture space location");
    brna.def_property_float_funcs(prop, Some("rna_Mesh_texspace_location_get"), None, None);
    brna.def_property_editable_func(prop, Some(texspace_editable));
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "texspace_size", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("texspace_size"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Texture Space Size", "Texture space size");
    brna.def_property_float_funcs(prop, Some("rna_Mesh_texspace_size_get"), None, None);
    brna.def_property_editable_func(prop, Some(texspace_editable));
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("mat"), Some("totcol"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_funcs(prop, None, None, Some("rna_Mesh_materials_override_apply"));
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
}

fn rna_def_mesh_vertices(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MeshVertices");
    srna = brna.def_struct("MeshVertices", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "Mesh Vertices", "Collection of mesh vertices");
    func = brna.def_function(srna, "add", Some("ED_mesh_verts_add"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "count", 0, 0, INT_MAX, "Count", "Number of vertices to add", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_mesh_edges(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MeshEdges");
    srna = brna.def_struct("MeshEdges", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "Mesh Edges", "Collection of mesh edges");
    func = brna.def_function(srna, "add", Some("ED_mesh_edges_add"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "count", 0, 0, INT_MAX, "Count", "Number of edges to add", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_mesh_looptris(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "MeshLoopTriangles");
    srna = brna.def_struct("MeshLoopTriangles", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "Mesh Loop Triangles", "Tessellation of mesh polygons into triangles");
}

fn rna_def_mesh_loops(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MeshLoops");
    srna = brna.def_struct("MeshLoops", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "Mesh Loops", "Collection of mesh loops");
    func = brna.def_function(srna, "add", Some("ED_mesh_loops_add"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "count", 0, 0, INT_MAX, "Count", "Number of loops to add", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_mesh_polygons(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MeshPolygons");
    srna = brna.def_struct("MeshPolygons", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "Mesh Polygons", "Collection of mesh polygons");
    prop = brna.def_property(srna, "active", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("act_face"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Polygon", "The active face for this mesh");
    func = brna.def_function(srna, "add", Some("ED_mesh_faces_add"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "count", 0, 0, INT_MAX, "Count", "Number of polygons to add", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_normal_layer_value(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("MeshNormalValue", None);
    brna.def_struct_sdna(srna, "vec3f");
    brna.def_struct_ui_text(srna, "Mesh Normal Vector", "Vector in a mesh normal array");
    let mut prop: PropId = brna.def_property(srna, "vector", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_ui_text(prop, "Vector", "3D vector");
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_loop_colors(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "LoopColors");
    srna = brna.def_struct("LoopColors", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "Loop Colors", "Collection of vertex colors");
    func = brna.def_function(srna, "new", Some("rna_Mesh_vertex_color_new"));
    brna.def_function_ui_description(func, "Add a vertex color layer to Mesh");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_string(func, "name", Some("Col"), 0, "", "Vertex color name");
    brna.def_boolean(func, "do_init", true, "", "Whether new layer's data should be initialized by copying current active one");
    parm = brna.def_pointer(func, "layer", "MeshLoopColorLayer", "", "The newly created layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Mesh_vertex_color_remove"));
    brna.def_function_ui_description(func, "Remove a vertex color layer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "layer", "MeshLoopColorLayer", "", "The layer to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_property_clear_flag(parm, PROP_THICK_WRAP);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshLoopColorLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Mesh_vertex_color_active_get"), Some("rna_Mesh_vertex_color_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Vertex Color Layer", "Active vertex color layer");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_edit_active_color"));
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_vertex_color_active_index_get"), Some("rna_Mesh_vertex_color_active_index_set"), Some("rna_Mesh_vertex_color_index_range"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Vertex Color Index", "Active vertex color index");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_edit_active_color"));
}

fn rna_def_uv_layers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "UVLoopLayers");
    srna = brna.def_struct("UVLoopLayers", None);
    brna.def_struct_sdna(srna, "Mesh");
    brna.def_struct_ui_text(srna, "UV Map Layers", "Collection of UV map layers");
    func = brna.def_function(srna, "new", Some("rna_Mesh_uv_layers_new"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a UV map layer to Mesh");
    brna.def_string(func, "name", Some("UVMap"), 0, "", "UV map name");
    brna.def_boolean(func, "do_init", true, "", "Whether new layer's data should be initialized by copying current active one, or if none is active, with a default UVmap");
    parm = brna.def_pointer(func, "layer", "MeshUVLoopLayer", "", "The newly created layer");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Mesh_uv_layers_remove"));
    brna.def_function_ui_description(func, "Remove a UV map layer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "layer", "MeshUVLoopLayer", "", "The layer to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshUVLoopLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Mesh_uv_layer_active_get"), Some("rna_Mesh_uv_layer_active_set"), None, None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active UV Map Layer", "Active UV Map layer");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_uv_layer_active_index_get"), Some("rna_Mesh_uv_layer_active_index_set"), Some("rna_Mesh_uv_layer_index_range"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active UV Map Index", "Active UV map index");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active_render", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshUVLoopLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Mesh_uv_layer_default_get"), Some("rna_Mesh_uv_layer_default_set"), None, None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Render UV Map Layer", "Active Render UV Map layer");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "active_render_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_uv_layer_default_index_get"), Some("rna_Mesh_uv_layer_default_index_set"), Some("rna_Mesh_uv_layer_index_range"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Render UV Map Index", "Active Render UV map index");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
}

fn rna_def_skin_vertices(brna: &mut BlenderRna, _: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshSkinVertexLayer", None);
    brna.def_struct_ui_text(srna, "Mesh Skin Vertex Layer", "Per-vertex skin data for use with the Skin modifier");
    brna.def_struct_path_func(srna, Some("rna_MeshSkinVertexLayer_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, Some("rna_Attribute_name_get"), Some("rna_Attribute_name_length"), Some("rna_Attribute_name_set"));
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_ui_text(prop, "Name", "Name of skin layer");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshSkinVertex");
    brna.def_property_ui_text(prop, "Data", "");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_MeshSkinVertexLayer_data_lookup_int"), None, None);
    srna = brna.def_struct("MeshSkinVertex", None);
    brna.def_struct_ui_text(srna, "Skin Vertex", "Per-vertex skin data for use with the Skin modifier");
    brna.def_struct_path_func(srna, Some("rna_MeshSkinVertex_path"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_MeshSkinVertex_radius_get"), Some("rna_MeshSkinVertex_radius_set"), None);
    brna.def_property_ui_range(prop, 0.001, 100.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Radius", "Radius of the skin");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "use_root", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshSkinVertex_use_root_get"), Some("rna_MeshSkinVertex_use_root_set"));
    brna.def_property_ui_text(prop, "Root", "Vertex is a root for rotation calculations and armature generation, setting this flag does not clear other roots in the same mesh island");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "use_loose", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshSkinVertex_use_loose_get"), Some("rna_MeshSkinVertex_use_loose_set"));
    brna.def_property_ui_text(prop, "Loose", "If vertex has multiple adjacent edges, it is hulled to them directly");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
}

fn rna_def_looptri_poly_value(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("ReadOnlyInteger", None);
    brna.def_struct_sdna(srna, "MIntProperty");
    brna.def_struct_ui_text(srna, "Read-only Integer", "");
    let mut prop: PropId = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Value", "");
    brna.def_property_int_sdna(prop, None, Some("i"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_mesh(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Mesh", Some("ID"));
    brna.def_struct_ui_text(srna, "Mesh", "Mesh data-block defining geometric surfaces");
    brna.def_struct_ui_icon(srna, ICON_MESH_DATA);
    prop = brna.def_property(srna, "vertices", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_vertices_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_vertices_length"), Some("rna_Mesh_vertices_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "MeshVertex");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Vertices", "Vertices of the mesh");
    rna_def_mesh_vertices(brna, prop);
    prop = brna.def_property(srna, "edges", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_edges_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_edges_length"), Some("rna_Mesh_edges_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "MeshEdge");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Edges", "Edges of the mesh");
    rna_def_mesh_edges(brna, prop);
    prop = brna.def_property(srna, "loops", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_loops_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_loops_length"), Some("rna_Mesh_loops_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "MeshLoop");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Loops", "Loops of the mesh (face corners)");
    rna_def_mesh_loops(brna, prop);
    prop = brna.def_property(srna, "polygons", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_polygons_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_polygons_length"), Some("rna_Mesh_polygons_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "MeshPolygon");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Polygons", "Polygons of the mesh");
    rna_def_mesh_polygons(brna, prop);
    rna_def_normal_layer_value(brna);
    static normal_domain_items: &[EnumPropertyItem] = &[
        item(bke::MeshNormalDomain::Point, "POINT", 0, "Point", ""),
        item(bke::MeshNormalDomain::Face, "FACE", 0, "Face", ""),
        item(bke::MeshNormalDomain::Corner, "CORNER", 0, "Corner", ""),
    ];
    prop = brna.def_property(srna, "normals_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, normal_domain_items);
    brna.def_property_ui_text(prop, "Normal Domain", "The attribute domain that gives enough information to represent the mesh's normals");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_funcs(prop, Some("rna_Mesh_normals_domain_get"), None, None);
    prop = brna.def_property(srna, "vertex_normals", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshNormalValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Vertex Normals", "The normal direction of each vertex, defined as the average of the surrounding face normals");
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_vertex_normals_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_vertex_normals_length"), Some("rna_Mesh_vertex_normals_lookup_int"), None, None);
    prop = brna.def_property(srna, "polygon_normals", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshNormalValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Polygon Normals", "The normal direction of each face, defined by the winding order and position of its vertices");
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_poly_normals_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_poly_normals_length"), Some("rna_Mesh_poly_normals_lookup_int"), None, None);
    prop = brna.def_property(srna, "corner_normals", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshNormalValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Corner Normals", "The \"split\" normal direction of each face corner, influenced by vertex normals, sharp faces, sharp edges, and custom normals. May be empty.");
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_corner_normals_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_corner_normals_length"), Some("rna_Mesh_corner_normals_lookup_int"), None, None);
    prop = brna.def_property(srna, "loop_triangles", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_loop_triangles_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_loop_triangles_length"), Some("rna_Mesh_loop_triangles_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "MeshLoopTriangle");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Loop Triangles", "Tessellation of mesh polygons into triangles");
    rna_def_mesh_looptris(brna, prop);
    rna_def_looptri_poly_value(brna);
    prop = brna.def_property(srna, "loop_triangle_polygons", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_loop_triangle_polygons_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Mesh_loop_triangles_length"), Some("rna_Mesh_loop_triangle_polygons_lookup_int"), None, None);
    brna.def_property_struct_type(prop, "ReadOnlyInteger");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Triangle Faces", "The face index for each loop triangle");
    prop = brna.def_property(srna, "texture_mesh", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("texcomesh"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Texture Mesh", "Use another mesh for texture indices (vertex indices must be aligned)");
    prop = brna.def_property(srna, "uv_layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_uv_layers_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_Mesh_uv_layers_iterator_get"), Some("rna_Mesh_uv_layers_length"), None, None, None);
    brna.def_property_struct_type(prop, "MeshUVLoopLayer");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "UV Loop Layers", "All UV loop layers");
    rna_def_uv_layers(brna, prop);
    prop = brna.def_property(srna, "uv_layer_clone", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshUVLoopLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Mesh_uv_layer_clone_get"), Some("rna_Mesh_uv_layer_clone_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Clone UV Loop Layer", "UV loop layer to be used as cloning source");
    prop = brna.def_property(srna, "uv_layer_clone_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_uv_layer_clone_index_get"), Some("rna_Mesh_uv_layer_clone_index_set"), Some("rna_Mesh_uv_layer_index_range"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Clone UV Loop Layer Index", "Clone UV loop layer index");
    prop = brna.def_property(srna, "uv_layer_stencil", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshUVLoopLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Mesh_uv_layer_stencil_get"), Some("rna_Mesh_uv_layer_stencil_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Mask UV Loop Layer", "UV loop layer to mask the painted area");
    prop = brna.def_property(srna, "uv_layer_stencil_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_uv_layer_stencil_index_get"), Some("rna_Mesh_uv_layer_stencil_index_set"), Some("rna_Mesh_uv_layer_index_range"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Mask UV Loop Layer Index", "Mask UV loop layer index");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_data_legacy_deg_tag_all"));
    prop = brna.def_property(srna, "vertex_colors", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_vertex_colors_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_Mesh_vertex_colors_iterator_get"), Some("rna_Mesh_vertex_colors_length"), None, None, None);
    brna.def_property_struct_type(prop, "MeshLoopColorLayer");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Vertex Colors", "Legacy vertex color layers. Deprecated, use color attributes instead.");
    rna_def_loop_colors(brna, prop);
    prop = brna.def_property(srna, "skin_vertices", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Mesh_skin_vertices_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_Mesh_skin_vertices_iterator_get"), Some("rna_Mesh_skin_vertices_length"), None, None, None);
    brna.def_property_struct_type(prop, "MeshSkinVertexLayer");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_ui_text(prop, "Skin Vertices", "All skin vertices");
    rna_def_skin_vertices(brna, prop);
    rna_def_attributes_common(brna, srna, AttributeOwnerType::Mesh);
    prop = brna.def_property(srna, "remesh_voxel_size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("remesh_voxel_size"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, FLT_MAX, 0.01, 4);
    brna.def_property_ui_text(prop, "Voxel Size", "Size of the voxel in object space used for volume evaluation. Lower values preserve finer details.");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    prop = brna.def_property(srna, "remesh_voxel_adaptivity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("remesh_voxel_adaptivity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 4);
    brna.def_property_ui_text(prop, "Adaptivity", "Reduces the final face count by simplifying geometry where detail is not needed, generating triangles. A value greater than 0 disables Fix Poles.");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    prop = brna.def_property(srna, "use_remesh_fix_poles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ME_REMESH_FIX_POLES as i64);
    brna.def_property_ui_text(prop, "Fix Poles", "Produces fewer poles and a better topology flow");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    prop = brna.def_property(srna, "use_remesh_preserve_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ME_REMESH_REPROJECT_VOLUME as i64);
    brna.def_property_ui_text(prop, "Preserve Volume", "Projects the mesh to preserve the volume and details of the original mesh");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    prop = brna.def_property(srna, "use_remesh_preserve_attributes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ME_REMESH_REPROJECT_ATTRIBUTES as i64);
    brna.def_property_ui_text(prop, "Preserve Attributes", "Transfer all attributes to the new mesh");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    prop = brna.def_property(srna, "remesh_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("remesh_mode"));
    brna.def_property_enum_items(prop, rna_enum_mesh_remesh_mode_items);
    brna.def_property_ui_text(prop, "Remesh Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    prop = brna.def_property(srna, "use_mirror_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry"), ME_SYMMETRY_X as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "X", "Enable symmetry in the X axis");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    prop = brna.def_property(srna, "use_mirror_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry"), ME_SYMMETRY_Y as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Y", "Enable symmetry in the Y axis");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    prop = brna.def_property(srna, "use_mirror_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry"), ME_SYMMETRY_Z as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Z", "Enable symmetry in the Z axis");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    prop = brna.def_property(srna, "use_mirror_vertex_groups", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("editflag"), ME_EDIT_MIRROR_VERTEX_GROUPS as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Mirror Vertex Groups", "Mirror the left/right vertex groups when painting. The symmetry axis is determined by the symmetry settings.");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_draw"));
    prop = brna.def_property(srna, "radial_symmetry", PROP_INT, PROP_XYZ);
    brna.def_property_int_sdna(prop, None, Some("radial_symmetry"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_default(prop, 1);
    brna.def_property_range(prop, 1.0, 64.0);
    brna.def_property_ui_range(prop, 1.0, 32.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Radial Symmetry Count", "Number of mirrored regions around a central axis");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "has_custom_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some(""), 0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Custom Normals", "True if there is custom normal data for this mesh");
    brna.def_property_boolean_funcs(prop, Some("rna_Mesh_has_custom_normals_get"), None);
    brna.define_verify_sdna(true);
    prop = brna.def_property(srna, "texco_mesh", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("texcomesh"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Texture Space Mesh", "Derive texture coordinates from another mesh");
    prop = brna.def_property(srna, "shape_keys", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("key"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Shape Keys", "");
    prop = brna.def_property(srna, "use_auto_texspace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("texspace_flag"), ME_TEXSPACE_FLAG_AUTO as i64);
    brna.def_property_ui_text(prop, "Auto Texture Space", "Adjust active object's texture space automatically when transforming object");
    brna.def_property_update(prop, 0, Some("rna_Mesh_update_geom_and_params"));
    prop = brna.def_property(srna, "use_mirror_topology", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("editflag"), ME_EDIT_MIRROR_TOPO as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Topology Mirror", "Use topology based mirroring (for when both sides of mesh have matching, unique topology)");
    prop = brna.def_property(srna, "use_paint_bone_selection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("editflag"), (ME_EDIT_PAINT_FACE_SEL as i64) | (ME_EDIT_PAINT_VERT_SEL as i64));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Bone Selection", "Bone selection during painting");
    brna.def_property_ui_icon(prop, ICON_BONE_DATA, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Mesh_update_bone_selection_mode"));
    prop = brna.def_property(srna, "use_paint_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("editflag"), ME_EDIT_PAINT_FACE_SEL as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Paint Mask", "Face selection masking for painting");
    brna.def_property_ui_icon(prop, ICON_FACESEL, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Mesh_update_facemask"));
    prop = brna.def_property(srna, "use_paint_mask_vertex", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("editflag"), ME_EDIT_PAINT_VERT_SEL as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Vertex Selection", "Vertex selection masking for painting");
    brna.def_property_ui_icon(prop, ICON_VERTEXSEL, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Mesh_update_vertmask"));
    prop = brna.def_property(srna, "total_vert_sel", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_tot_vert_get"), None, None);
    brna.def_property_ui_text(prop, "Selected Vertex Total", "Selected vertex count in editmode");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "total_edge_sel", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_tot_edge_get"), None, None);
    brna.def_property_ui_text(prop, "Selected Edge Total", "Selected edge count in editmode");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "total_face_sel", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Mesh_tot_face_get"), None, None);
    brna.def_property_ui_text(prop, "Selected Face Total", "Selected face count in editmode");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Mesh_is_editmode_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Editmode", "True when used in editmode");
    rna_def_animdata_common(brna, srna);
    rna_def_texmat_common(brna, srna, "rna_Mesh_texspace_editable");
    api_mesh(brna, srna);
}

pub fn def_mesh(brna: &mut BlenderRna) {
    rna_def_mesh(brna);
    rna_def_mvert(brna);
    rna_def_mvert_group(brna);
    rna_def_medge(brna);
    rna_def_mlooptri(brna);
    rna_def_mloop(brna);
    rna_def_mpolygon(brna);
    rna_def_mloopuv(brna);
    rna_def_mloopcol(brna);
}
