// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_camera.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_camera_background_image(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static bgpic_source_items: &[EnumPropertyItem] = &[
        item(CAM_BGIMG_SOURCE_IMAGE, "IMAGE", 0, "Image", ""),
        item(CAM_BGIMG_SOURCE_MOVIE, "MOVIE_CLIP", 0, "Movie Clip", ""),
    ];
    static bgpic_camera_frame_items: &[EnumPropertyItem] = &[
        item(0, "STRETCH", 0, "Stretch", ""),
        item(CAM_BGIMG_FLAG_CAMERA_ASPECT, "FIT", 0, "Fit", ""),
        item(CAM_BGIMG_FLAG_CAMERA_ASPECT | CAM_BGIMG_FLAG_CAMERA_CROP, "CROP", 0, "Crop", ""),
    ];
    static bgpic_display_depth_items: &[EnumPropertyItem] = &[
        item(0, "BACK", 0, "Back", ""),
        item(CAM_BGIMG_FLAG_FOREGROUND, "FRONT", 0, "Front", ""),
    ];
    srna = brna.def_struct("CameraBackgroundImage", None);
    brna.def_struct_sdna(srna, "CameraBGImage");
    brna.def_struct_ui_text(srna, "Background Image", "Image and settings for display in the 3D View background");
    brna.def_struct_path_func(srna, Some("rna_Camera_background_image_path"));
    prop = brna.def_boolean(srna, "is_override_data", false, "Override Background Image", "In a local override camera, whether this background image comes from the linked reference camera, or is local to the override");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL as i64);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("source"));
    brna.def_property_enum_items(prop, bgpic_source_items);
    brna.def_property_ui_text(prop, "Background Source", "Data source used for background");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ima"));
    brna.def_property_ui_text(prop, "Image", "Image displayed and edited in this space");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("clip"));
    brna.def_property_ui_text(prop, "MovieClip", "Movie clip displayed and edited in this space");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ImageUser");
    brna.def_property_pointer_sdna(prop, None, Some("iuser"));
    brna.def_property_ui_text(prop, "Image User", "Parameters defining which layer, pass and frame of the image is displayed");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "clip_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "MovieClipUser");
    brna.def_property_pointer_sdna(prop, None, Some("cuser"));
    brna.def_property_ui_text(prop, "Clip User", "Parameters defining which frame of the movie clip is displayed");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Offset", "");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_ui_text(prop, "Scale", "Scale the background image");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 0.1, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_ui_text(prop, "Rotation", "Rotation for the background image (ortho view only)");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "use_flip_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_FLIP_X as i64);
    brna.def_property_ui_text(prop, "Flip Horizontally", "Flip the background image horizontally");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "use_flip_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_FLIP_Y as i64);
    brna.def_property_ui_text(prop, "Flip Vertically", "Flip the background image vertically");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("alpha"));
    brna.def_property_ui_text(prop, "Opacity", "Image opacity to blend the image against the background color");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Show Expanded", "Show the details in the user interface");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    prop = brna.def_property(srna, "use_camera_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_CAMERACLIP as i64);
    brna.def_property_ui_text(prop, "Camera Clip", "Use movie clip from active scene camera");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_background_image", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_DISABLED as i64);
    brna.def_property_ui_text(prop, "Show Background Image", "Show this image as background");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_on_foreground", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_BGIMG_FLAG_FOREGROUND as i64);
    brna.def_property_ui_text(prop, "Show On Foreground", "Show this image in front of objects in viewport");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "display_depth", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, bgpic_display_depth_items);
    brna.def_property_ui_text(prop, "Depth", "Display under or over everything");
    brna.def_property_translation_context(prop, Some("Camera"));
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "frame_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, bgpic_camera_frame_items);
    brna.def_property_enum_default(prop, CAM_BGIMG_FLAG_CAMERA_ASPECT);
    brna.def_property_ui_text(prop, "Frame Method", "How the image fits in the camera frame");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    brna.define_lib_overridable(false);
}

fn rna_def_camera_background_images(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "CameraBackgroundImages");
    srna = brna.def_struct("CameraBackgroundImages", None);
    brna.def_struct_sdna(srna, "Camera");
    brna.def_struct_ui_text(srna, "Background Images", "Collection of background images");
    func = brna.def_function(srna, "new", Some("rna_Camera_background_images_new"));
    brna.def_function_ui_description(func, "Add new background image");
    parm = brna.def_pointer(func, "image", "CameraBackgroundImage", "", "Image displayed as viewport background");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Camera_background_images_remove"));
    brna.def_function_ui_description(func, "Remove background image");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "image", "CameraBackgroundImage", "", "Image displayed as viewport background");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Camera_background_images_clear"));
    brna.def_function_ui_description(func, "Remove all background images");
}

fn rna_def_camera_stereo_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static convergence_mode_items: &[EnumPropertyItem] = &[
        item(CAM_S3D_OFFAXIS, "OFFAXIS", 0, "Off-Axis", "Off-axis frustums converging in a plane"),
        item(CAM_S3D_PARALLEL, "PARALLEL", 0, "Parallel", "Parallel cameras with no convergence"),
        item(CAM_S3D_TOE, "TOE", 0, "Toe-in", "Rotated cameras, looking at the same point at the convergence distance"),
    ];
    static pivot_items: &[EnumPropertyItem] = &[
        item(CAM_S3D_PIVOT_LEFT, "LEFT", 0, "Left", ""),
        item(CAM_S3D_PIVOT_RIGHT, "RIGHT", 0, "Right", ""),
        item(CAM_S3D_PIVOT_CENTER, "CENTER", 0, "Center", ""),
    ];
    srna = brna.def_struct("CameraStereoData", None);
    brna.def_struct_sdna(srna, "CameraStereoSettings");
    brna.def_struct_nested(srna, "Camera");
    brna.def_struct_ui_text(srna, "Stereo", "Stereoscopy settings for a Camera data-block");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "convergence_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, convergence_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "pivot", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, pivot_items);
    brna.def_property_ui_text(prop, "Pivot", "");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "interocular_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Interocular Distance", "Set the distance between the eyes - the stereo plane distance / 30 should be fine");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "convergence_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-05, FLT_MAX);
    brna.def_property_ui_range(prop, 1e-05, 15.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Convergence Plane Distance", "The converge point for the stereo cameras (often the distance between a projector and the projection screen)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_spherical_stereo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_S3D_SPHERICAL as i64);
    brna.def_property_ui_text(prop, "Spherical Stereo", "Render every pixel rotating the camera around the middle of the interocular distance");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_pole_merge", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_S3D_POLE_MERGE as i64);
    brna.def_property_ui_text(prop, "Use Pole Merge", "Fade interocular distance to 0 after the given cutoff angle");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "pole_merge_angle_from", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, M_PI_2);
    brna.def_property_ui_text(prop, "Pole Merge Start Angle", "Angle at which interocular distance starts to fade to 0");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "pole_merge_angle_to", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, M_PI_2);
    brna.def_property_ui_text(prop, "Pole Merge End Angle", "Angle at which interocular distance is 0");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    brna.define_lib_overridable(false);
}

fn rna_def_camera_dof_settings_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CameraDOFSettings", None);
    brna.def_struct_sdna(srna, "CameraDOFSettings");
    brna.def_struct_path_func(srna, Some("rna_CameraDOFSettings_path"));
    brna.def_struct_ui_text(srna, "Depth of Field", "Depth of Field settings");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_dof", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_DOF_ENABLED as i64);
    brna.def_property_ui_text(prop, "Depth of Field", "Use Depth of Field");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dof_update"));
    prop = brna.def_property(srna, "focus_object", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_pointer_sdna(prop, None, Some("focus_object"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Focus Object", "Use this object to define the depth of field focal point");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dependency_update"));
    prop = brna.def_property(srna, "focus_subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("focus_subtarget"));
    brna.def_property_ui_text(prop, "Focus Bone", "Use this armature bone to define the depth of field focal point");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dependency_update"));
    prop = brna.def_property(srna, "focus_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 5000.0, 1.0, 4);
    brna.def_property_ui_text(prop, "Focus Distance", "Distance to the focus point for depth of field");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dof_update"));
    prop = brna.def_property(srna, "aperture_fstop", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "F-Stop", "F-Stop ratio (lower numbers give more defocus, higher numbers give a sharper image)");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.1, 128.0, 10.0, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dof_update"));
    prop = brna.def_property(srna, "aperture_blades", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Blades", "Number of blades in aperture for polygonal bokeh (at least 3)");
    brna.def_property_range(prop, 0.0, 16.0);
    brna.def_property_int_funcs(prop, None, Some("rna_CameraDOFSettings_aperture_blades_set"), None);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dof_update"));
    prop = brna.def_property(srna, "aperture_rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_text(prop, "Rotation", "Rotation of blades in aperture");
    brna.def_property_range(prop, -3.141592653589793, M_PI);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dof_update"));
    prop = brna.def_property(srna, "aperture_ratio", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Ratio", "Distortion to simulate anamorphic lens bokeh");
    brna.def_property_range(prop, 0.01, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 2.0, 0.1, 3);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_dof_update"));
    brna.define_lib_overridable(false);
}

pub fn def_camera(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(CAM_PERSP, "PERSP", 0, "Perspective", ""),
        item(CAM_ORTHO, "ORTHO", 0, "Orthographic", ""),
        item(CAM_PANO, "PANO", 0, "Panoramic", ""),
        item(CAM_CUSTOM, "CUSTOM", 0, "Custom", ""),
    ];
    static prop_lens_unit_items: &[EnumPropertyItem] = &[
        item(0, "MILLIMETERS", 0, "Millimeters", "Specify focal length of the lens in millimeters"),
        item(CAM_ANGLETOGGLE, "FOV", 0, "Field of View", "Specify the lens as the field of view's angle"),
    ];
    static sensor_fit_items: &[EnumPropertyItem] = &[
        item(CAMERA_SENSOR_FIT_AUTO, "AUTO", 0, "Auto", "Fit to the sensor width or height depending on image resolution"),
        item(CAMERA_SENSOR_FIT_HOR, "HORIZONTAL", 0, "Horizontal", "Fit to the sensor width"),
        item(CAMERA_SENSOR_FIT_VERT, "VERTICAL", 0, "Vertical", "Fit to the sensor height"),
    ];
    static panorama_type_items: &[EnumPropertyItem] = &[
        item(CAM_PANORAMA_EQUIRECTANGULAR, "EQUIRECTANGULAR", 0, "Equirectangular", "Spherical camera for environment maps, also known as Lat Long panorama"),
        item(CAM_PANORAMA_EQUIANGULAR_CUBEMAP_FACE, "EQUIANGULAR_CUBEMAP_FACE", 0, "Equiangular Cubemap Face", "Single face of an equiangular cubemap"),
        item(CAM_PANORAMA_MIRRORBALL, "MIRRORBALL", 0, "Mirror Ball", "Mirror ball mapping for environment maps"),
        item(CAM_PANORAMA_FISHEYE_EQUIDISTANT, "FISHEYE_EQUIDISTANT", 0, "Fisheye Equidistant", "Ideal for fulldomes, ignore the sensor dimensions"),
        item(CAM_PANORAMA_FISHEYE_EQUISOLID, "FISHEYE_EQUISOLID", 0, "Fisheye Equisolid", "Similar to most fisheye modern lens, takes sensor dimensions into consideration"),
        item(CAM_PANORAMA_FISHEYE_LENS_POLYNOMIAL, "FISHEYE_LENS_POLYNOMIAL", 0, "Fisheye Lens Polynomial", "Defines the lens projection as polynomial to allow real world camera lenses to be mimicked"),
        item(CAM_PANORAMA_CENTRAL_CYLINDRICAL, "CENTRAL_CYLINDRICAL", 0, "Central Cylindrical", "Projection onto a virtual cylinder from its center, similar as a rotating panoramic camera"),
    ];
    static custom_mode_items: &[EnumPropertyItem] = &[
        item(CAM_CUSTOM_SHADER_INTERNAL, "INTERNAL", 0, "Internal", "Use internal text data-block"),
        item(CAM_CUSTOM_SHADER_EXTERNAL, "EXTERNAL", 0, "External", "Use external file"),
    ];
    srna = brna.def_struct("Camera", Some("ID"));
    brna.def_struct_ui_text(srna, "Camera", "Camera data-block for storing camera settings");
    brna.def_struct_ui_icon(srna, ICON_CAMERA_DATA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_ui_text(prop, "Type", "Camera types");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "sensor_fit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("sensor_fit"));
    brna.def_property_enum_items(prop, sensor_fit_items);
    brna.def_property_ui_text(prop, "Sensor Fit", "Method to fit image and field of view angle inside the sensor");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "passepartout_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("passepartalpha"));
    brna.def_property_ui_text(prop, "Passepartout Alpha", "Opacity (alpha) of the darkened overlay in Camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "angle_x", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0064053583548191895, 3.016749252194639);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Horizontal FOV", "Camera lens horizontal field of view");
    brna.def_property_float_funcs(prop, Some("rna_Camera_angle_x_get"), Some("rna_Camera_angle_x_set"), None);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "angle_y", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0064053583548191895, 3.016749252194639);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Vertical FOV", "Camera lens vertical field of view");
    brna.def_property_float_funcs(prop, Some("rna_Camera_angle_y_get"), Some("rna_Camera_angle_y_set"), None);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0064053583548191895, 3.016749252194639);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Field of View", "Camera lens field of view");
    brna.def_property_float_funcs(prop, Some("rna_Camera_angle_get"), Some("rna_Camera_angle_set"), None);
    brna.def_property_float_default(prop, 0.6911504);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "clip_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip Start", "Camera near clipping distance");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "clip_end", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip End", "Camera far clipping distance");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "lens", PROP_FLOAT, PROP_DISTANCE_CAMERA);
    brna.def_property_float_sdna(prop, None, Some("lens"));
    brna.def_property_range(prop, 1.0, FLT_MAX);
    brna.def_property_ui_range(prop, 1.0, 5000.0, 100.0, 4);
    brna.def_property_ui_text(prop, "Focal Length", "Perspective Camera focal length value in millimeters");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "sensor_width", PROP_FLOAT, PROP_DISTANCE_CAMERA);
    brna.def_property_float_sdna(prop, None, Some("sensor_x"));
    brna.def_property_range(prop, 1.0, FLT_MAX);
    brna.def_property_ui_range(prop, 1.0, 100.0, 100.0, 4);
    brna.def_property_ui_text(prop, "Sensor Width", "Horizontal size of the image sensor area in millimeters");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "sensor_height", PROP_FLOAT, PROP_DISTANCE_CAMERA);
    brna.def_property_float_sdna(prop, None, Some("sensor_y"));
    brna.def_property_range(prop, 1.0, FLT_MAX);
    brna.def_property_ui_range(prop, 1.0, 100.0, 100.0, 4);
    brna.def_property_ui_text(prop, "Sensor Height", "Vertical size of the image sensor area in millimeters");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "ortho_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ortho_scale"));
    brna.def_property_range(prop, 1.1754944e-38, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 10000.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Orthographic Scale", "Orthographic Camera scale (similar to zoom)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "display_size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("drawsize"));
    brna.def_property_range(prop, 0.01, 1000.0);
    brna.def_property_ui_range(prop, 0.01, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Display Size", "Apparent size of the Camera object in the 3D View");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "shift_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("shiftx"));
    brna.def_property_ui_range(prop, -2.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Shift X", "Camera horizontal shift");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "shift_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("shifty"));
    brna.def_property_ui_range(prop, -2.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Shift Y", "Camera vertical shift");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "stereo", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("stereo"));
    brna.def_property_struct_type(prop, "CameraStereoData");
    brna.def_property_ui_text(prop, "Stereo", "");
    prop = brna.def_property(srna, "show_limits", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOWLIMITS as i64);
    brna.def_property_ui_text(prop, "Show Limits", "Display the clipping range and focus point on the camera");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_mist", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOWMIST as i64);
    brna.def_property_ui_text(prop, "Show Mist", "Display a line from the Camera to indicate the mist area");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_passepartout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOWPASSEPARTOUT as i64);
    brna.def_property_ui_text(prop, "Show Passepartout", "Show a darkened overlay outside the image area in Camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_safe_areas", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOW_SAFE_MARGINS as i64);
    brna.def_property_ui_text(prop, "Show Safe Areas", "Show TV title safe and action safe areas in Camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_safe_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOW_SAFE_CENTER as i64);
    brna.def_property_ui_text(prop, "Show Center-Cut Safe Areas", "Show safe areas to fit content in a different aspect ratio");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOWNAME as i64);
    brna.def_property_ui_text(prop, "Show Name", "Show the active Camera's name in Camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_sensor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOWSENSOR as i64);
    brna.def_property_ui_text(prop, "Show Sensor Size", "Show sensor size (film gate) in Camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_background_images", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CAM_SHOW_BG_IMAGE as i64);
    brna.def_property_ui_text(prop, "Display Background Images", "Display reference images behind objects in the 3D View");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "lens_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_lens_unit_items);
    brna.def_property_ui_text(prop, "Lens Unit", "Unit to edit lens in for the user interface");
    prop = brna.def_property(srna, "composition_guide_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_ui_text(prop, "Composition Guide Color", "Color and alpha for compositional guide overlays");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_CENTER as i64);
    brna.def_property_ui_text(prop, "Center", "Display center composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_center_diagonal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_CENTER_DIAG as i64);
    brna.def_property_ui_text(prop, "Center Diagonal", "Display diagonal center composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_thirds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_THIRDS as i64);
    brna.def_property_ui_text(prop, "Thirds", "Display rule of thirds composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_golden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_GOLDEN as i64);
    brna.def_property_ui_text(prop, "Golden Ratio", "Display golden ratio composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_golden_tria_a", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_GOLDEN_TRI_A as i64);
    brna.def_property_ui_text(prop, "Golden Triangle A", "Display golden triangle A composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_golden_tria_b", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_GOLDEN_TRI_B as i64);
    brna.def_property_ui_text(prop, "Golden Triangle B", "Display golden triangle B composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_harmony_tri_a", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_HARMONY_TRI_A as i64);
    brna.def_property_ui_text(prop, "Harmonious Triangle A", "Display harmony A composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "show_composition_harmony_tri_b", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("composition_guide_flags"), COMPOSITION_GUIDES_HARMONY_TRI_B as i64);
    brna.def_property_ui_text(prop, "Harmonious Triangle B", "Display harmony B composition guide inside the camera view");
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "panorama_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, panorama_type_items);
    brna.def_property_ui_text(prop, "Panorama Type", "Distortion to use for the calculation");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_fov", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.1745, 31.41592653589793);
    brna.def_property_ui_range(prop, 0.1745, 6.283185307179586, 3.0, 2);
    brna.def_property_ui_text(prop, "Field of View", "Field of view for the fisheye lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_lens", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_range(prop, 0.01, 15.0, 3.0, 2);
    brna.def_property_ui_text(prop, "Fisheye Lens", "Lens focal length (mm)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "latitude_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, -1.5707963267948966, 1.5707963267948966);
    brna.def_property_ui_range(prop, -1.5707963267948966, 1.5707963267948966, 3.0, 2);
    brna.def_property_ui_text(prop, "Min Latitude", "Minimum latitude (vertical angle) for the equirectangular lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "latitude_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, -1.5707963267948966, 1.5707963267948966);
    brna.def_property_ui_range(prop, -1.5707963267948966, 1.5707963267948966, 3.0, 2);
    brna.def_property_ui_text(prop, "Max Latitude", "Maximum latitude (vertical angle) for the equirectangular lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "longitude_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -3.141592653589793, M_PI, 3.0, 2);
    brna.def_property_ui_text(prop, "Min Longitude", "Minimum longitude (horizontal angle) for the equirectangular lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "longitude_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -3.141592653589793, M_PI, 3.0, 2);
    brna.def_property_ui_text(prop, "Max Longitude", "Maximum longitude (horizontal angle) for the equirectangular lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_polynomial_k0", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 6);
    brna.def_property_ui_text(prop, "Fisheye Polynomial K0", "Coefficient K0 of the lens polynomial");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_polynomial_k1", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 6);
    brna.def_property_ui_text(prop, "Fisheye Polynomial K1", "Coefficient K1 of the lens polynomial");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_polynomial_k2", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 6);
    brna.def_property_ui_text(prop, "Fisheye Polynomial K2", "Coefficient K2 of the lens polynomial");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_polynomial_k3", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 6);
    brna.def_property_ui_text(prop, "Fisheye Polynomial K3", "Coefficient K3 of the lens polynomial");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "fisheye_polynomial_k4", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 6);
    brna.def_property_ui_text(prop, "Fisheye Polynomial K4", "Coefficient K4 of the lens polynomial");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "central_cylindrical_range_u_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -3.141592653589793, M_PI, 3.0, 2);
    brna.def_property_ui_text(prop, "Min Longitude", "Minimum Longitude value for the central cylindrical lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "central_cylindrical_range_u_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -3.141592653589793, M_PI, 3.0, 2);
    brna.def_property_ui_text(prop, "Max Longitude", "Maximum Longitude value for the central cylindrical lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "central_cylindrical_range_v_min", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Min Height", "Minimum Height value for the central cylindrical lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "central_cylindrical_range_v_max", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Max Height", "Maximum Height value for the central cylindrical lens");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "central_cylindrical_radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-05, FLT_MAX);
    brna.def_property_ui_range(prop, 1e-05, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Cylinder Radius", "Radius of the virtual cylinder");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "custom_filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "Custom File Path", "Path to the shader defining the custom camera");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_custom_update"));
    prop = brna.def_property(srna, "custom_shader", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Custom Shader", "Shader defining the custom camera");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_custom_update"));
    prop = brna.def_property(srna, "custom_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, None, Some("rna_Camera_custom_mode_set"), None);
    brna.def_property_enum_items(prop, custom_mode_items);
    brna.def_property_ui_text(prop, "Custom shader source", "");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "custom_bytecode", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Camera_custom_bytecode_get"), Some("rna_Camera_custom_bytecode_length"), Some("rna_Camera_custom_bytecode_set"));
    brna.def_property_ui_text(prop, "Custom Bytecode", "Compiled bytecode of the custom shader");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "custom_bytecode_hash", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Custom Bytecode Hash", "Hash of the compiled bytecode of the custom shader, for quick equality checking");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Camera_update"));
    prop = brna.def_property(srna, "dof", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CameraDOFSettings");
    brna.def_property_ui_text(prop, "Depth Of Field", "");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "background_images", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("bg_images"), None);
    brna.def_property_struct_type(prop, "CameraBackgroundImage");
    brna.def_property_ui_text(prop, "Background Images", "List of background images");
    brna.def_property_override_flag(prop, PROPOVERRIDE_LIBRARY_INSERTION | PROPOVERRIDE_NO_PROP_NAME);
    brna.def_property_override_funcs(prop, None, None, Some("rna_Camera_background_images_override_apply"));
    brna.def_property_update(prop, NC_CAMERA | ND_DRAW_RENDER_VIEWPORT, None);
    brna.define_lib_overridable(false);
    rna_def_animdata_common(brna, srna);
    rna_def_camera_background_image(brna);
    rna_def_camera_background_images(brna, prop);
    brna.define_animate_sdna(true);
    rna_def_camera_stereo_data(brna);
    rna_def_camera_dof_settings_data(brna);
    api_camera(brna, srna);
}
