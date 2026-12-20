// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_mesh_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_mesh(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    static normals_array_dim: &[i32] = &[1, 3];
    func = brna.def_function(srna, "transform", Some("rna_Mesh_transform"));
    brna.def_function_ui_description(func, "Transform mesh vertices by a matrix (Warning: inverts normals if matrix is negative)");
    parm = brna.def_float_matrix(func, "matrix", 4, 4, NO_FLOATS, 0.0, 0.0, "", "Matrix", 0.0, 0.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "shape_keys", false, "", "Transform Shape Keys");
    func = brna.def_function(srna, "flip_normals", Some("rna_Mesh_flip_normals"));
    brna.def_function_ui_description(func, "Invert winding of all polygons (clears tessellation, does not handle custom normals)");
    func = brna.def_function(srna, "set_sharp_from_angle", Some("rna_Mesh_sharp_from_angle_set"));
    brna.def_function_ui_description(func, "Reset and fill the \"sharp_edge\" attribute based on the angle of faces neighboring manifold edges");
    brna.def_float(func, "angle", M_PI as f32, 0.0, M_PI as f32, "Angle", "Angle between faces beyond which edges are marked sharp", 0.0, M_PI as f32);
    func = brna.def_function(srna, "split_faces", Some("ED_mesh_split_faces"));
    brna.def_function_ui_description(func, "Split faces based on the edge angle");
    func = brna.def_function(srna, "calc_tangents", Some("rna_Mesh_calc_tangents"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Compute tangents and bitangent signs, to be used together with the custom normals to get a complete tangent space for normal mapping (custom normals are also computed if not yet present)");
    brna.def_string(func, "uvmap", None, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX, "", "Name of the UV map to use for tangent space computation");
    func = brna.def_function(srna, "free_tangents", Some("rna_Mesh_free_tangents"));
    brna.def_function_ui_description(func, "Free tangents");
    func = brna.def_function(srna, "calc_loop_triangles", Some("rna_Mesh_calc_corner_tri"));
    brna.def_function_ui_description(func, "Calculate loop triangle tessellation (supports editmode too)");
    func = brna.def_function(srna, "calc_smooth_groups", Some("rna_Mesh_calc_smooth_groups"));
    brna.def_function_ui_description(func, "Calculate smooth groups from sharp edges");
    brna.def_boolean(func, "use_bitflags", false, "", "Produce bitflags groups instead of simple numeric values");
    brna.def_boolean(func, "use_boundary_vertices_for_bitflags", false, "", "Also consider different smoothgroups sharing only vertices (but without any common edge) as neighbors, preventing them from sharing the same bitflag value. Only effective when ``use_bitflags`` is set. WARNING: Will overflow (run out of available bits) easily with some types of topology, e.g. large fans of sharp edges");
    parm = brna.def_int_array(func, "poly_groups", 1, NO_INTS, 0, 0, "", "Smooth Groups", 0, 0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    parm = brna.def_int(func, "groups", 0, 0, INT_MAX, "groups", "Total number of groups", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_OUTPUT);
    func = brna.def_function(srna, "normals_split_custom_set", Some("rna_Mesh_normals_split_custom_set"));
    brna.def_function_ui_description(func, "Define custom normals of this mesh (use zero-vectors to keep auto ones)");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_float_array(func, "normals", 1, NO_FLOATS, -1.0, 1.0, "", "Normals", 0.0, 0.0);
    brna.def_property_multi_array(parm, 2, normals_array_dim);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "normals_split_custom_set_from_vertices", Some("rna_Mesh_normals_split_custom_set_from_vertices"));
    brna.def_function_ui_description(func, "Define custom normals of this mesh, from vertices' normals (use zero-vectors to keep auto ones)");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_float_array(func, "normals", 1, NO_FLOATS, -1.0, 1.0, "", "Normals", 0.0, 0.0);
    brna.def_property_multi_array(parm, 2, normals_array_dim);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "update", Some("rna_Mesh_update"));
    brna.def_boolean(func, "calc_edges", false, "Calculate Edges", "Force recalculation of edges");
    brna.def_boolean(func, "calc_edges_loose", false, "Calculate Loose Edges", "Calculate the loose state of each edge");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function(srna, "update_gpu_tag", Some("rna_Mesh_update_gpu_tag"));
    func = brna.def_function(srna, "unit_test_compare", Some("rna_Mesh_unit_test_compare"));
    brna.def_pointer(func, "mesh", "Mesh", "", "Mesh to compare to");
    brna.def_float_factor(func, "threshold", 7.1525574e-6, 0.0, f32::MAX, "Threshold", "Comparison tolerance threshold", 0.0, f32::MAX);
    parm = brna.def_string(func, "result", Some("nothing"), 64, "Return value", "String description of result of comparison");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "clear_geometry", Some("rna_Mesh_clear_geometry"));
    brna.def_function_ui_description(func, "Remove all geometry from the mesh. Note that this does not free shape keys or materials.");
    func = brna.def_function(srna, "validate", Some("rna_Mesh_validate"));
    brna.def_function_ui_description(func, "Validate geometry, return True when the mesh has had invalid geometry corrected/removed");
    brna.def_boolean(func, "verbose", false, "Verbose", "Output information about the errors found");
    brna.def_boolean(func, "clean_customdata", true, "Clean Custom Data", "Deprecated, has no effect");
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "validate_material_indices", Some("rna_Mesh_validate_material_indices"));
    brna.def_function_ui_description(func, "Validate material indices of polygons, return True when the mesh has had invalid indices corrected (to default 0)");
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "count_selected_items", Some("rna_Mesh_count_selected_items "));
    brna.def_function_ui_description(func, "Return the number of selected items (vert, edge, face)");
    parm = brna.def_int_vector(func, "result", 3, NO_INTS, 0, INT_MAX, "Result", "", 0, INT_MAX);
    brna.def_function_output(func, parm);
}
