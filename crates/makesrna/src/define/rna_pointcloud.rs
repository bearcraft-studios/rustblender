// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_pointcloud.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_pointcloud_type_items: &[EnumPropertyItem] = &[
    item(PointCloudType::Points, "POINTS", 0, "Points", "Simple point cloud represented by points with position and radius"),
    item(PointCloudType::GSplat, "GAUSSIAN_SPLAT", 0, "3D Gaussian Splat", "A point cloud that represents the original 3D Gaussian Splats technique"),
];

fn rna_def_point(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Point", None);
    brna.def_struct_ui_text(srna, "Point", "Point in a point cloud");
    brna.def_struct_path_func(srna, Some("rna_Point_path"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_Point_location_get"), Some("rna_Point_location_set"), None);
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_update(prop, 0, Some("rna_PointCloud_update_data"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_funcs(prop, Some("rna_Point_radius_get"), Some("rna_Point_radius_set"), None);
    brna.def_property_ui_text(prop, "Radius", "");
    brna.def_property_update(prop, 0, Some("rna_PointCloud_update_data"));
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_Point_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index of this point");
}

fn rna_def_pointcloud(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("PointCloud", Some("ID"));
    brna.def_struct_ui_text(srna, "Point Cloud", "Point cloud data-block");
    brna.def_struct_ui_icon(srna, ICON_POINTCLOUD_DATA);
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Point");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_PointCloud_points_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_PointCloud_points_length"), Some("rna_PointCloud_points_lookup_int"), None, None);
    brna.def_property_ui_text(prop, "Points", "");
    func = brna.def_function(srna, "resize", Some("rna_PointCloud_resize"));
    parm = brna.def_int(func, "size", 0, 0, INT_MAX, "Size", "New number of points", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("mat"), Some("totcol"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
    rna_def_attributes_common(brna, srna, AttributeOwnerType::PointCloud);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_pointcloud_type_items);
    brna.def_property_ui_text(prop, "Type", "Representation type of the pointcloud");
    brna.def_property_update(prop, 0, Some("rna_PointCloud_update_data"));
    rna_def_animdata_common(brna, srna);
}

pub fn def_pointcloud(brna: &mut BlenderRna) {
    rna_def_point(brna);
    rna_def_pointcloud(brna);
}
