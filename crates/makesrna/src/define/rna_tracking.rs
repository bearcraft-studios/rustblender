// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_tracking.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static tracker_motion_model: &[EnumPropertyItem] = &[
    item(TRACK_MOTION_MODEL_HOMOGRAPHY, "Perspective", 0, "Perspective", "Search for markers that are perspectively deformed (homography) between frames"),
    item(TRACK_MOTION_MODEL_AFFINE, "Affine", 0, "Affine", "Search for markers that are affine-deformed (t, r, k, and skew) between frames"),
    item(TRACK_MOTION_MODEL_TRANSLATION_ROTATION_SCALE, "LocRotScale", 0, "Location, Rotation & Scale", "Search for markers that are translated, rotated, and scaled between frames"),
    item(TRACK_MOTION_MODEL_TRANSLATION_SCALE, "LocScale", 0, "Location & Scale", "Search for markers that are translated and scaled between frames"),
    item(TRACK_MOTION_MODEL_TRANSLATION_ROTATION, "LocRot", 0, "Location & Rotation", "Search for markers that are translated and rotated between frames"),
    item(TRACK_MOTION_MODEL_TRANSLATION, "Loc", 0, "Location", "Search for markers that are translated between frames"),
];

pub(crate) static pattern_match_items: &[EnumPropertyItem] = &[
    item(TRACK_MATCH_KEYFRAME, "KEYFRAME", 0, "Keyframe", "Track pattern from keyframe to next frame"),
    item(TRACK_MATCH_PREVIOUS_FRAME, "PREV_FRAME", 0, "Previous frame", "Track pattern from current frame to next frame"),
];

fn rna_def_trackingSettings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static speed_items: &[EnumPropertyItem] = &[
        item(0, "FASTEST", 0, "Fastest", "Track as fast as possible"),
        item(TRACKING_SPEED_DOUBLE, "DOUBLE", 0, "Double", "Track with double speed"),
        item(TRACKING_SPEED_REALTIME, "REALTIME", 0, "Realtime", "Track with realtime speed"),
        item(TRACKING_SPEED_HALF, "HALF", 0, "Half", "Track with half of realtime speed"),
        item(TRACKING_SPEED_QUARTER, "QUARTER", 0, "Quarter", "Track with quarter of realtime speed"),
    ];
    static cleanup_items: &[EnumPropertyItem] = &[
        item(TrackingCleanAction::Select, "SELECT", 0, "Select", "Select unclean tracks"),
        item(TrackingCleanAction::DeleteTrack, "DELETE_TRACK", 0, "Delete Track", "Delete unclean tracks"),
        item(TrackingCleanAction::DeleteSegment, "DELETE_SEGMENTS", 0, "Delete Segments", "Delete unclean segments of tracks"),
    ];
    srna = brna.def_struct("MovieTrackingSettings", None);
    brna.def_struct_path_func(srna, Some("rna_trackingSettings_path"));
    brna.def_struct_ui_text(srna, "Movie tracking settings", "Match moving settings");
    prop = brna.def_property(srna, "speed", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, speed_items);
    brna.def_property_ui_text(prop, "Speed", "Limit speed of tracking to make visual feedback easier (this does not affect the tracking quality)");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    prop = brna.def_property(srna, "use_keyframe_selection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("reconstruction_flag"), TRACKING_USE_KEYFRAME_SELECTION as i64);
    brna.def_property_ui_text(prop, "Keyframe Selection", "Automatically select keyframes when solving camera/object motion");
    prop = brna.def_property(srna, "refine_intrinsics_focal_length", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("refine_camera_intrinsics"), REFINE_FOCAL_LENGTH as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Refine Focal Length", "Refine focal length during camera solving");
    prop = brna.def_property(srna, "refine_intrinsics_principal_point", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("refine_camera_intrinsics"), REFINE_PRINCIPAL_POINT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Refine Principal Point", "Refine principal point during camera solving");
    prop = brna.def_property(srna, "refine_intrinsics_radial_distortion", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("refine_camera_intrinsics"), REFINE_RADIAL_DISTORTION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Refine Radial", "Refine radial coefficients of distortion model during camera solving");
    prop = brna.def_property(srna, "refine_intrinsics_tangential_distortion", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("refine_camera_intrinsics"), REFINE_TANGENTIAL_DISTORTION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Refine Tangential", "Refine tangential coefficients of distortion model during camera solving");
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("dist"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Distance", "Distance between two bundles used for scene scaling");
    prop = brna.def_property(srna, "clean_frames", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("clean_frames"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Tracked Frames", "Effect on tracks which are tracked less than the specified amount of frames");
    prop = brna.def_property(srna, "clean_error", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("clean_error"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Reprojection Error", "Effect on tracks which have a larger re-projection error");
    prop = brna.def_property(srna, "clean_action", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("clean_action"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, cleanup_items);
    brna.def_property_ui_text(prop, "Action", "Cleanup action to execute");
    prop = brna.def_property(srna, "use_tripod_solver", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("motion_flag"), TRACKING_MOTION_TRIPOD as i64);
    brna.def_property_ui_text(prop, "Tripod Motion", "Use special solver to track a stable camera position, such as a tripod");
    prop = brna.def_property(srna, "default_frames_limit", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("default_frames_limit"));
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Frames Limit", "Every tracking cycle, this number of frames are tracked");
    prop = brna.def_property(srna, "default_pattern_match", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("default_pattern_match"));
    brna.def_property_enum_items(prop, pattern_match_items);
    brna.def_property_ui_text(prop, "Pattern Match", "Track pattern from given frame when tracking marker to next frame");
    prop = brna.def_property(srna, "default_margin", PROP_INT, PROP_PIXEL);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("default_margin"));
    brna.def_property_range(prop, 0.0, 300.0);
    brna.def_property_ui_text(prop, "Margin", "Default distance from image boundary at which marker stops tracking");
    prop = brna.def_property(srna, "default_motion_model", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, tracker_motion_model);
    brna.def_property_ui_text(prop, "Motion Model", "Default motion model to use for tracking");
    prop = brna.def_property(srna, "use_default_brute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("default_algorithm_flag"), TRACK_ALGORITHM_FLAG_USE_BRUTE as i64);
    brna.def_property_ui_text(prop, "Prepass", "Use a brute-force translation-only initialization when tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_default_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("default_algorithm_flag"), TRACK_ALGORITHM_FLAG_USE_MASK as i64);
    brna.def_property_ui_text(prop, "Use Mask", "Use a Grease Pencil data-block as a mask to use only specified areas of pattern when tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_default_normalization", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("default_algorithm_flag"), TRACK_ALGORITHM_FLAG_USE_NORMALIZATION as i64);
    brna.def_property_ui_text(prop, "Normalize", "Normalize light intensities while tracking (slower)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "default_correlation_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("default_minimum_correlation"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 3);
    brna.def_property_ui_text(prop, "Correlation", "Default minimum value of correlation between matched pattern and reference that is still treated as successful tracking");
    prop = brna.def_property(srna, "default_pattern_size", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("default_pattern_size"));
    brna.def_property_range(prop, 5.0, 1000.0);
    brna.def_property_update(prop, 0, Some("rna_tracking_defaultSettings_patternUpdate"));
    brna.def_property_ui_text(prop, "Pattern Size", "Size of pattern area for newly created tracks");
    prop = brna.def_property(srna, "default_search_size", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("default_search_size"));
    brna.def_property_range(prop, 5.0, 1000.0);
    brna.def_property_update(prop, 0, Some("rna_tracking_defaultSettings_searchUpdate"));
    brna.def_property_ui_text(prop, "Search Size", "Size of search area for newly created tracks");
    prop = brna.def_property(srna, "use_default_red_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("default_flag"), TRACK_DISABLE_RED as i64);
    brna.def_property_ui_text(prop, "Use Red Channel", "Use red channel from footage for tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_default_green_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("default_flag"), TRACK_DISABLE_GREEN as i64);
    brna.def_property_ui_text(prop, "Use Green Channel", "Use green channel from footage for tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_default_blue_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("default_flag"), TRACK_DISABLE_BLUE as i64);
    brna.def_property_ui_text(prop, "Use Blue Channel", "Use blue channel from footage for tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "default_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Weight", "Influence of newly created track on a final solution");
    prop = brna.def_property(srna, "object_distance", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("object_distance"));
    brna.def_property_ui_text(prop, "Distance", "Distance between two bundles used for object scaling");
    brna.def_property_range(prop, 0.001, 10000.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_range(prop, 0.001, 10000.0, 1.0, 3);
}

fn rna_def_trackingCamera(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static distortion_model_items: &[EnumPropertyItem] = &[
        item(TRACKING_DISTORTION_MODEL_POLYNOMIAL, "POLYNOMIAL", 0, "Polynomial", "Radial distortion model which fits common cameras"),
        item(TRACKING_DISTORTION_MODEL_DIVISION, "DIVISION", 0, "Divisions", "Division distortion model which better represents wide-angle cameras"),
        item(TRACKING_DISTORTION_MODEL_NUKE, "NUKE", 0, "Nuke", "Nuke distortion model"),
        item(TRACKING_DISTORTION_MODEL_BROWN, "BROWN", 0, "Brown", "Brown-Conrady distortion model"),
    ];
    static camera_units_items: &[EnumPropertyItem] = &[
        item(CAMERA_UNITS_PX, "PIXELS", 0, "px", "Use pixels for units of focal length"),
        item(CAMERA_UNITS_MM, "MILLIMETERS", 0, "mm", "Use millimeters for units of focal length"),
    ];
    srna = brna.def_struct("MovieTrackingCamera", None);
    brna.def_struct_path_func(srna, Some("rna_trackingCamera_path"));
    brna.def_struct_ui_text(srna, "Movie tracking camera data", "Match-moving camera data for tracking");
    prop = brna.def_property(srna, "distortion_model", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, distortion_model_items);
    brna.def_property_ui_text(prop, "Distortion Model", "Distortion model used for camera lenses");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_resetIntrinsics"));
    prop = brna.def_property(srna, "sensor_width", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("sensor_width"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 500.0);
    brna.def_property_ui_text(prop, "Sensor", "Width of CCD sensor in millimeters");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "focal_length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("focal"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 5000.0, 1.0, 2);
    brna.def_property_float_funcs(prop, Some("rna_trackingCamera_focal_mm_get"), Some("rna_trackingCamera_focal_mm_set"), None);
    brna.def_property_ui_text(prop, "Focal Length", "Camera's focal length");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "focal_length_pixels", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("focal"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 5000.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Focal Length", "Camera's focal length");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "units", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("units"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, camera_units_items);
    brna.def_property_ui_text(prop, "Units", "Units used for camera focal length");
    prop = brna.def_property(srna, "principal_point", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 2);
    brna.def_property_float_sdna(prop, None, Some("principal_point"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.1, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Principal Point", "Optical center of lens");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "principal_point_pixels", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_array(prop, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_funcs(prop, Some("rna_trackingCamera_principal_point_pixels_get"), Some("rna_trackingCamera_principal_point_pixels_set"), None);
    brna.def_property_ui_text(prop, "Principal Point", "Optical center of lens in pixels");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "k1", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("k1"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K1", "First coefficient of third order polynomial radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "k2", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("k2"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K2", "Second coefficient of third order polynomial radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "k3", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("k3"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K3", "Third coefficient of third order polynomial radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "division_k1", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K1", "First coefficient of second order division distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "division_k2", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K2", "Second coefficient of second order division distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "nuke_k1", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K1", "First coefficient of second order Nuke distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "nuke_k2", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K2", "Second coefficient of second order Nuke distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "nuke_p1", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "P1", "First coefficient of tangential Nuke distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "nuke_p2", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "P2", "Second coefficient of tangential Nuke distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "brown_k1", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K1", "First coefficient of fourth order Brown-Conrady radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "brown_k2", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K2", "Second coefficient of fourth order Brown-Conrady radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "brown_k3", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K3", "Third coefficient of fourth order Brown-Conrady radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "brown_k4", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "K4", "Fourth coefficient of fourth order Brown-Conrady radial distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "brown_p1", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "P1", "First coefficient of second order Brown-Conrady tangential distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "brown_p2", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "P2", "Second coefficient of second order Brown-Conrady tangential distortion");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "pixel_aspect", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("pixel_aspect"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.1, FLT_MAX);
    brna.def_property_ui_range(prop, 0.1, 5000.0, 1.0, 2);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Pixel Aspect Ratio", "Pixel aspect ratio");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
}

fn rna_def_trackingMarker(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static boundbox_dimsize: &[i32] = &[2, 2];
    srna = brna.def_struct("MovieTrackingMarker", None);
    brna.def_struct_ui_text(srna, "Movie tracking marker data", "Match-moving marker data for tracking");
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_float_sdna(prop, None, Some("pos"));
    brna.def_property_ui_text(prop, "Position", "Marker position at frame in normalized coordinates");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "frame", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("framenr"));
    brna.def_property_ui_text(prop, "Frame", "Frame number marker is keyframed on");
    brna.def_property_int_funcs(prop, None, Some("rna_trackingMarker_frame_set"), None);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MARKER_DISABLED as i64);
    brna.def_property_ui_text(prop, "Mode", "Is marker muted for current frame");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "pattern_corners", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("pattern_corners"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Pattern Corners", "Array of coordinates which represents pattern's corners in normalized coordinates relative to marker position");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_markerPattern_update"));
    prop = brna.def_property(srna, "pattern_bound_box", PROP_FLOAT, PROP_NONE);
    brna.def_property_multi_array(prop, 2, boundbox_dimsize);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_tracking_markerPattern_boundbox_get"), None, None);
    brna.def_property_ui_text(prop, "Pattern Bounding Box", "Pattern area bounding box in normalized coordinates");
    prop = brna.def_property(srna, "search_min", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_float_sdna(prop, None, Some("search_min"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Search Min", "Left-bottom corner of search area in normalized coordinates relative to marker position");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_markerSearch_update"));
    prop = brna.def_property(srna, "search_max", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_float_sdna(prop, None, Some("search_max"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Search Max", "Right-bottom corner of search area in normalized coordinates relative to marker position");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_tracking_markerSearch_update"));
    prop = brna.def_property(srna, "is_keyed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), MARKER_TRACKED as i64);
    brna.def_property_ui_text(prop, "Keyframed", "Whether the position of the marker is keyframed or tracked");
}

fn rna_def_trackingMarkers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MovieTrackingMarkers");
    srna = brna.def_struct("MovieTrackingMarkers", None);
    brna.def_struct_sdna(srna, "MovieTrackingTrack");
    brna.def_struct_ui_text(srna, "Movie Tracking Markers", "Collection of markers for movie tracking track");
    func = brna.def_function(srna, "find_frame", Some("rna_trackingMarkers_find_frame"));
    brna.def_function_ui_description(func, "Get marker for specified frame");
    parm = brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to find marker for", MINFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "exact", true, "Exact", "Get marker at exact frame number rather than get estimated marker");
    parm = brna.def_pointer(func, "marker", "MovieTrackingMarker", "", "Marker for specified frame");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "insert_frame", Some("rna_trackingMarkers_insert_frame"));
    brna.def_function_ui_description(func, "Insert a new marker at the specified frame");
    parm = brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to insert marker to", MINFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_float_vector(func, "co", 2, NO_FLOATS, -1.0, 1.0, "Coordinate", "Place new marker at the given frame using specified in normalized space coordinates", -1.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "marker", "MovieTrackingMarker", "", "Newly created marker");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "delete_frame", Some("rna_trackingMarkers_delete_frame"));
    brna.def_function_ui_description(func, "Delete marker at specified frame");
    parm = brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to delete marker from", MINFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_trackingTrack(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_trackingMarker(brna);
    srna = brna.def_struct("MovieTrackingTrack", None);
    brna.def_struct_path_func(srna, Some("rna_trackingTrack_path"));
    brna.def_struct_ui_text(srna, "Movie tracking track data", "Match-moving track data for tracking");
    brna.def_struct_ui_icon(srna, ICON_ANIM_DATA);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique name of track");
    brna.def_property_string_funcs(prop, None, None, Some("rna_trackingTrack_name_set"));
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "frames_limit", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("frames_limit"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Frames Limit", "Every tracking cycle, this number of frames are tracked");
    prop = brna.def_property(srna, "pattern_match", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("pattern_match"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, pattern_match_items);
    brna.def_property_ui_text(prop, "Pattern Match", "Track pattern from given frame when tracking marker to next frame");
    prop = brna.def_property(srna, "margin", PROP_INT, PROP_PIXEL);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("margin"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 300.0);
    brna.def_property_ui_text(prop, "Margin", "Distance from image boundary at which marker stops tracking");
    prop = brna.def_property(srna, "motion_model", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, tracker_motion_model);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Motion Model", "Default motion model to use for tracking");
    prop = brna.def_property(srna, "correlation_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("minimum_correlation"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 3);
    brna.def_property_ui_text(prop, "Correlation", "Minimal value of correlation between matched pattern and reference that is still treated as successful tracking");
    prop = brna.def_property(srna, "use_brute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("algorithm_flag"), TRACK_ALGORITHM_FLAG_USE_BRUTE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Prepass", "Use a brute-force translation only pre-track before refinement");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("algorithm_flag"), TRACK_ALGORITHM_FLAG_USE_MASK as i64);
    brna.def_property_ui_text(prop, "Use Mask", "Use a Grease Pencil data-block as a mask to use only specified areas of pattern when tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_normalization", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("algorithm_flag"), TRACK_ALGORITHM_FLAG_USE_NORMALIZATION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Normalize", "Normalize light intensities while tracking (slower)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "markers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingMarker");
    brna.def_property_collection_sdna(prop, None, Some("markers"), Some("markersnr"));
    brna.def_property_ui_text(prop, "Markers", "Collection of markers in track");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    rna_def_trackingMarkers(brna, prop);
    prop = brna.def_property(srna, "use_red_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), TRACK_DISABLE_RED as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Red Channel", "Use red channel from footage for tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_green_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), TRACK_DISABLE_GREEN as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Green Channel", "Use green channel from footage for tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_blue_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), TRACK_DISABLE_BLUE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Blue Channel", "Use blue channel from footage for tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_grayscale_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACK_PREVIEW_GRAYSCALE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Grayscale", "Display what the tracking algorithm sees in the preview");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_alpha_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACK_PREVIEW_ALPHA as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Alpha", "Apply track's mask on displaying preview");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "has_bundle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACK_HAS_BUNDLE as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Bundle", "True if track has a valid bundle");
    prop = brna.def_property(srna, "bundle", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_sdna(prop, None, Some("bundle_pos"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Bundle", "Position of bundle reconstructed from this track");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACK_HIDDEN as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide", "Track is hidden");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_trackingTrack_select_get"), Some("rna_trackingTrack_select_set"));
    brna.def_property_ui_text(prop, "Select", "Track is selected");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "select_anchor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select Anchor", "Track's anchor point is selected");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "select_pattern", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pat_flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select Pattern", "Track's pattern area is selected");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "select_search", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("search_flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select Search", "Track's search area is selected");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACK_LOCKED as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Lock", "Track is locked and all changes to it are disabled");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_custom_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACK_CUSTOMCOLOR as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Custom Color", "Use custom color instead of theme-defined");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Color", "Color of the track in the Movie Clip Editor and the 3D viewport after a solve");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "average_error", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("error"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Average Error", "Average error of re-projection");
    prop = brna.def_property(srna, "annotation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gpd"));
    brna.def_property_struct_type(prop, "Annotation");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_GPencil_datablocks_annotations_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Annotation", "Annotation data for this track");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Weight", "Influence of this track on a final solution");
    prop = brna.def_property(srna, "weight_stab", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("weight_stab"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Stab Weight", "Influence of this track on 2D stabilization");
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Offset", "Offset of track from the parenting point");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
}

fn rna_def_trackingPlaneMarker(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieTrackingPlaneMarker", None);
    brna.def_struct_ui_text(srna, "Movie Tracking Plane Marker Data", "Match-moving plane marker data for tracking");
    prop = brna.def_property(srna, "frame", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("framenr"));
    brna.def_property_ui_text(prop, "Frame", "Frame number marker is keyframed on");
    brna.def_property_int_funcs(prop, None, Some("rna_trackingPlaneMarker_frame_set"), None);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "corners", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("corners"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Corners", "Array of coordinates which represents UI rectangle corners in frame normalized coordinates");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PLANE_MARKER_DISABLED as i64);
    brna.def_property_ui_text(prop, "Mode", "Is marker muted for current frame");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
}

fn rna_def_trackingPlaneMarkers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MovieTrackingPlaneMarkers");
    srna = brna.def_struct("MovieTrackingPlaneMarkers", None);
    brna.def_struct_sdna(srna, "MovieTrackingPlaneTrack");
    brna.def_struct_ui_text(srna, "Movie Tracking Plane Markers", "Collection of markers for movie tracking plane track");
    func = brna.def_function(srna, "find_frame", Some("rna_trackingPlaneMarkers_find_frame"));
    brna.def_function_ui_description(func, "Get plane marker for specified frame");
    parm = brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to find marker for", MINFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "exact", true, "Exact", "Get plane marker at exact frame number rather than get estimated marker");
    parm = brna.def_pointer(func, "plane_marker", "MovieTrackingPlaneMarker", "", "Plane marker for specified frame");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "insert_frame", Some("rna_trackingPlaneMarkers_insert_frame"));
    brna.def_function_ui_description(func, "Insert a new plane marker at the specified frame");
    parm = brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to insert marker to", MINFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "plane_marker", "MovieTrackingPlaneMarker", "", "Newly created plane marker");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "delete_frame", Some("rna_trackingPlaneMarkers_delete_frame"));
    brna.def_function_ui_description(func, "Delete plane marker at specified frame");
    parm = brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to delete plane marker from", MINFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_trackingPlaneTrack(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_trackingPlaneMarker(brna);
    srna = brna.def_struct("MovieTrackingPlaneTrack", None);
    brna.def_struct_path_func(srna, Some("rna_trackingPlaneTrack_path"));
    brna.def_struct_ui_text(srna, "Movie tracking plane track data", "Match-moving plane track data for tracking");
    brna.def_struct_ui_icon(srna, ICON_ANIM_DATA);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique name of track");
    brna.def_property_string_funcs(prop, None, None, Some("rna_trackingPlaneTrack_name_set"));
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "markers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingPlaneMarker");
    brna.def_property_collection_sdna(prop, None, Some("markers"), Some("markersnr"));
    brna.def_property_ui_text(prop, "Markers", "Collection of markers in track");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    rna_def_trackingPlaneMarkers(brna, prop);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Plane track is selected");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_auto_keying", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PLANE_TRACK_AUTOKEY as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Auto Keyframe", "Automatic keyframe insertion when moving plane corners");
    brna.def_property_ui_icon(prop, ICON_REC, 0);
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Image", "Image displayed in the track during editing in clip editor");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    prop = brna.def_property(srna, "image_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Image Opacity", "Opacity of the image");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
}

fn rna_def_trackingStabilization(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static filter_items: &[EnumPropertyItem] = &[
        item(TRACKING_FILTER_NEAREST, "NEAREST", 0, "Nearest", "No interpolation, use nearest neighbor pixel"),
        item(TRACKING_FILTER_BILINEAR, "BILINEAR", 0, "Bilinear", "Simple interpolation between adjacent pixels"),
        item(TRACKING_FILTER_BICUBIC, "BICUBIC", 0, "Bicubic", "High quality pixel interpolation"),
    ];
    srna = brna.def_struct("MovieTrackingStabilization", None);
    brna.def_struct_path_func(srna, Some("rna_trackingStabilization_path"));
    brna.def_struct_ui_text(srna, "Movie tracking stabilization data", "2D stabilization based on tracking markers");
    prop = brna.def_property(srna, "use_2d_stabilization", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_2D_STABILIZATION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use 2D Stabilization", "Use 2D stabilization for footage");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "use_stabilize_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_STABILIZE_ROTATION as i64);
    brna.def_property_ui_text(prop, "Stabilize Rotation", "Stabilize detected rotation around center of frame");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "use_stabilize_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_STABILIZE_SCALE as i64);
    brna.def_property_ui_text(prop, "Stabilize Scale", "Compensate any scale changes relative to center of rotation");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_tracking_stabTracks_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_ui_text(prop, "Translation Tracks", "Collection of tracks used for 2D stabilization (translation)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "active_track_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("act_track"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_tracking_stabTracks_active_index_get"), Some("rna_tracking_stabTracks_active_index_set"), Some("rna_tracking_stabTracks_active_index_range"));
    brna.def_property_ui_text(prop, "Active Track Index", "Index of active track in translation stabilization tracks list");
    prop = brna.def_property(srna, "rotation_tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_tracking_stabRotTracks_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_ui_text(prop, "Rotation Tracks", "Collection of tracks used for 2D stabilization (translation)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "active_rotation_track_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("act_rot_track"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_tracking_stabRotTracks_active_index_get"), Some("rna_tracking_stabRotTracks_active_index_set"), Some("rna_tracking_stabRotTracks_active_index_range"));
    brna.def_property_ui_text(prop, "Active Rotation Track Index", "Index of active track in rotation stabilization tracks list");
    prop = brna.def_property(srna, "anchor_frame", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("anchor_frame"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Anchor Frame", "Reference point to anchor stabilization (other frames will be adjusted relative to this frame's position)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "target_position", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_float_sdna(prop, None, Some("target_pos"));
    brna.def_property_ui_text(prop, "Expected Position", "Known relative offset of original shot, will be subtracted (e.g. for panning shot, can be animated)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "target_rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("target_rot"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Expected Rotation", "Rotation present on original shot, will be compensated (e.g. for deliberate tilting)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "target_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_range(prop, 1.1920929e-7, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 10.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Expected Scale", "Explicitly scale resulting frame to compensate zoom of original shot");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "use_autoscale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_AUTOSCALE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Autoscale", "Automatically scale footage to cover unfilled areas when stabilizing");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "scale_max", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("maxscale"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Maximal Scale", "Limit the amount of automatic scaling");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "influence_location", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("locinf"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Location Influence", "Influence of stabilization algorithm on footage location");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "influence_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("scaleinf"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Scale Influence", "Influence of stabilization algorithm on footage scale");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "influence_rotation", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("rotinf"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Rotation Influence", "Influence of stabilization algorithm on footage rotation");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "filter_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("filter"));
    brna.def_property_enum_items(prop, filter_items);
    brna.def_property_ui_text(prop, "Interpolate", "Interpolation to use for sub-pixel shifts and rotations due to stabilization");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_tracking_flushUpdate"));
    prop = brna.def_property(srna, "show_tracks_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_SHOW_STAB_TRACKS as i64);
    brna.def_property_ui_text(prop, "Show Tracks", "Show UI list of tracks participating in stabilization");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
}

fn rna_def_reconstructedCamera(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieReconstructedCamera", None);
    brna.def_struct_ui_text(srna, "Movie tracking reconstructed camera data", "Match-moving reconstructed camera data from tracker");
    prop = brna.def_property(srna, "frame", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_sdna(prop, None, Some("framenr"));
    brna.def_property_ui_text(prop, "Frame", "Frame number marker is keyframed on");
    prop = brna.def_property(srna, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("mat"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Matrix", "Worldspace transformation matrix");
    prop = brna.def_property(srna, "average_error", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("error"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Average Error", "Average error of reconstruction");
}

fn rna_def_trackingReconstructedCameras(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("MovieTrackingReconstructedCameras", None);
    brna.def_struct_sdna(srna, "MovieTrackingReconstruction");
    brna.def_struct_ui_text(srna, "Reconstructed Cameras", "Collection of solved cameras");
    func = brna.def_function(srna, "find_frame", Some("rna_trackingCameras_find_frame"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Find a reconstructed camera for a give frame number");
    brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to find camera for", MINFRAME, MAXFRAME);
    parm = brna.def_pointer(func, "camera", "MovieReconstructedCamera", "", "Camera for a given frame");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "matrix_from_frame", Some("rna_trackingCameras_matrix_from_frame"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Return interpolated camera matrix for a given frame");
    brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to find camera for", MINFRAME, MAXFRAME);
    parm = brna.def_float_matrix(func, "matrix", 4, 4, NO_FLOATS, -f32::MAX, f32::MAX, "Matrix", "Interpolated camera matrix for a given frame", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}

fn rna_def_trackingReconstruction(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_reconstructedCamera(brna);
    srna = brna.def_struct("MovieTrackingReconstruction", None);
    brna.def_struct_ui_text(srna, "Movie tracking reconstruction data", "Match-moving reconstruction data from tracker");
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_RECONSTRUCTED as i64);
    brna.def_property_ui_text(prop, "Reconstructed", "Whether the tracking data contains valid reconstruction information");
    prop = brna.def_property(srna, "average_error", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("error"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Average Error", "Average error of reconstruction");
    prop = brna.def_property(srna, "cameras", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieReconstructedCamera");
    brna.def_property_collection_sdna(prop, None, Some("cameras"), Some("camnr"));
    brna.def_property_ui_text(prop, "Cameras", "Collection of solved cameras");
    brna.def_property_srna(prop, "MovieTrackingReconstructedCameras");
}

fn rna_def_trackingTracks(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    let mut parm: PropId;
    srna = brna.def_struct("MovieTrackingTracks", None);
    brna.def_struct_sdna(srna, "MovieTracking");
    brna.def_struct_ui_text(srna, "Movie Tracks", "Collection of movie tracking tracks");
    func = brna.def_function(srna, "new", Some("rna_trackingTracks_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Create new motion track in this movie clip");
    brna.def_string(func, "name", None, 0, "", "Name of new track");
    brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to add track on", MINFRAME, MAXFRAME);
    parm = brna.def_pointer(func, "track", "MovieTrackingTrack", "", "Newly created track");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_pointer_funcs(prop, Some("rna_tracking_active_track_get"), Some("rna_tracking_active_track_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Track", "Active track in this tracking data object. Deprecated, use objects[name].tracks.active");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_MOVIECLIP | ND_SELECT, None);
}

fn rna_def_trackingPlaneTracks(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieTrackingPlaneTracks", None);
    brna.def_struct_sdna(srna, "MovieTracking");
    brna.def_struct_ui_text(srna, "Movie Plane Tracks", "Collection of movie tracking plane tracks");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingPlaneTrack");
    brna.def_property_pointer_funcs(prop, Some("rna_tracking_active_plane_track_get"), Some("rna_tracking_active_plane_track_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Plane Track", "Active plane track in this tracking data object. Deprecated, use objects[name].plane_tracks.active");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_SELECT, None);
}

fn rna_def_trackingObjectTracks(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    let mut parm: PropId;
    srna = brna.def_struct("MovieTrackingObjectTracks", None);
    brna.def_struct_sdna(srna, "MovieTrackingObject");
    brna.def_struct_ui_text(srna, "Movie Tracks", "Collection of movie tracking tracks");
    func = brna.def_function(srna, "new", Some("rna_trackingObject_tracks_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "create new motion track in this movie clip");
    brna.def_string(func, "name", None, 0, "", "Name of new track");
    brna.def_int(func, "frame", 1, MINFRAME, MAXFRAME, "Frame", "Frame number to add tracks on", MINFRAME, MAXFRAME);
    parm = brna.def_pointer(func, "track", "MovieTrackingTrack", "", "Newly created track");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_pointer_funcs(prop, Some("rna_tracking_object_active_track_get"), Some("rna_tracking_object_active_track_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Track", "Active track in this tracking data object");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_MOVIECLIP | ND_SELECT, None);
}

fn rna_def_trackingObjectPlaneTracks(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieTrackingObjectPlaneTracks", None);
    brna.def_struct_sdna(srna, "MovieTrackingObject");
    brna.def_struct_ui_text(srna, "Plane Tracks", "Collection of tracking plane tracks");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_pointer_funcs(prop, Some("rna_tracking_object_active_plane_track_get"), Some("rna_tracking_object_active_plane_track_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Track", "Active track in this tracking data object");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_MOVIECLIP | ND_SELECT, None);
}

fn rna_def_trackingObject(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieTrackingObject", None);
    brna.def_struct_ui_text(srna, "Movie tracking object data", "Match-moving object tracking and reconstruction data");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique name of object");
    brna.def_property_string_funcs(prop, None, None, Some("rna_trackingObject_name_set"));
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "is_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_OBJECT_CAMERA as i64);
    brna.def_property_ui_text(prop, "Camera", "Object is used for camera tracking");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_trackingObject_tracks_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_ui_text(prop, "Tracks", "Collection of tracks in this tracking data object");
    brna.def_property_srna(prop, "MovieTrackingObjectTracks");
    prop = brna.def_property(srna, "plane_tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_trackingObject_plane_tracks_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingPlaneTrack");
    brna.def_property_ui_text(prop, "Plane Tracks", "Collection of plane tracks in this tracking data object");
    brna.def_property_srna(prop, "MovieTrackingObjectPlaneTracks");
    prop = brna.def_property(srna, "reconstruction", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingReconstruction");
    brna.def_property_pointer_funcs(prop, Some("rna_trackingObject_reconstruction_get"), None, None, None);
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_range(prop, 0.0001, 10000.0);
    brna.def_property_ui_range(prop, 0.0001, 10000.0, 1.0, 4);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Scale", "Scale of object solution in camera space");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_trackingObject_flushUpdate"));
    prop = brna.def_property(srna, "keyframe_a", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("keyframe1"));
    brna.def_property_ui_text(prop, "Keyframe A", "First keyframe used for reconstruction initialization");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "keyframe_b", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("keyframe2"));
    brna.def_property_ui_text(prop, "Keyframe B", "Second keyframe used for reconstruction initialization");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
}

fn rna_def_trackingObjects(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MovieTrackingObjects");
    srna = brna.def_struct("MovieTrackingObjects", None);
    brna.def_struct_sdna(srna, "MovieTracking");
    brna.def_struct_ui_text(srna, "Movie Objects", "Collection of movie tracking objects");
    func = brna.def_function(srna, "new", Some("rna_trackingObject_new"));
    brna.def_function_ui_description(func, "Add tracking object to this movie clip");
    parm = brna.def_string(func, "name", None, 0, "", "Name of new object");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "object", "MovieTrackingObject", "", "New motion tracking object");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_trackingObject_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove tracking object from this movie clip");
    parm = brna.def_pointer(func, "object", "MovieTrackingObject", "", "Motion tracking object to be removed");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingObject");
    brna.def_property_pointer_funcs(prop, Some("rna_tracking_active_object_get"), Some("rna_tracking_active_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Object", "Active object in this tracking data object");
}

fn rna_def_trackingDopesheet(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static sort_items: &[EnumPropertyItem] = &[
        item(TRACKING_DOPE_SORT_NAME, "NAME", 0, "Name", "Sort channels by their names"),
        item(TRACKING_DOPE_SORT_LONGEST, "LONGEST", 0, "Longest", "Sort channels by longest tracked segment"),
        item(TRACKING_DOPE_SORT_TOTAL, "TOTAL", 0, "Total", "Sort channels by overall amount of tracked segments"),
        item(TRACKING_DOPE_SORT_AVERAGE_ERROR, "AVERAGE_ERROR", 0, "Average Error", "Sort channels by average reprojection error of tracks after solve"),
        item(TRACKING_DOPE_SORT_START, "START", 0, "Start Frame", "Sort channels by first frame number"),
        item(TRACKING_DOPE_SORT_END, "END", 0, "End Frame", "Sort channels by last frame number"),
    ];
    srna = brna.def_struct("MovieTrackingDopesheet", None);
    brna.def_struct_path_func(srna, Some("rna_trackingDopesheet_path"));
    brna.def_struct_ui_text(srna, "Movie Tracking Dopesheet", "Match-moving dopesheet data");
    prop = brna.def_property(srna, "sort_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("sort_method"));
    brna.def_property_enum_items(prop, sort_items);
    brna.def_property_ui_text(prop, "Dopesheet Sort Field", "Method to be used to sort channels in dopesheet view");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_trackingDopesheet_tagUpdate"));
    prop = brna.def_property(srna, "use_invert_sort", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_DOPE_SORT_INVERSE as i64);
    brna.def_property_ui_text(prop, "Invert Dopesheet Sort", "Invert sort order of dopesheet channels");
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_trackingDopesheet_tagUpdate"));
    prop = brna.def_property(srna, "show_only_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_DOPE_SELECTED_ONLY as i64);
    brna.def_property_ui_text(prop, "Only Show Selected", "Only include channels relating to selected objects and data");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, 0);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_trackingDopesheet_tagUpdate"));
    prop = brna.def_property(srna, "show_hidden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TRACKING_DOPE_SHOW_HIDDEN as i64);
    brna.def_property_ui_text(prop, "Display Hidden", "Include channels from objects/bone that are not visible");
    brna.def_property_ui_icon(prop, ICON_GHOST_ENABLED, 0);
    brna.def_property_update(prop, NC_MOVIECLIP | NA_EDITED, Some("rna_trackingDopesheet_tagUpdate"));
}

fn rna_def_tracking(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_trackingSettings(brna);
    rna_def_trackingCamera(brna);
    rna_def_trackingTrack(brna);
    rna_def_trackingPlaneTrack(brna);
    rna_def_trackingTracks(brna);
    rna_def_trackingPlaneTracks(brna);
    rna_def_trackingObjectTracks(brna);
    rna_def_trackingObjectPlaneTracks(brna);
    rna_def_trackingStabilization(brna);
    rna_def_trackingReconstructedCameras(brna);
    rna_def_trackingReconstruction(brna);
    rna_def_trackingObject(brna);
    rna_def_trackingDopesheet(brna);
    srna = brna.def_struct("MovieTracking", None);
    brna.def_struct_path_func(srna, Some("rna_tracking_path"));
    brna.def_struct_ui_text(srna, "Movie tracking data", "Match-moving data for tracking");
    prop = brna.def_property(srna, "settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingSettings");
    prop = brna.def_property(srna, "camera", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingCamera");
    prop = brna.def_property(srna, "tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_trackingTracks_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingTrack");
    brna.def_property_ui_text(prop, "Tracks", "Collection of tracks in this tracking data object. Deprecated, use objects[name].tracks");
    brna.def_property_srna(prop, "MovieTrackingTracks");
    prop = brna.def_property(srna, "plane_tracks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_trackingPlaneTracks_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingPlaneTrack");
    brna.def_property_ui_text(prop, "Plane Tracks", "Collection of plane tracks in this tracking data object. Deprecated, use objects[name].plane_tracks");
    brna.def_property_srna(prop, "MovieTrackingPlaneTracks");
    prop = brna.def_property(srna, "stabilization", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingStabilization");
    prop = brna.def_property(srna, "reconstruction", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("reconstruction_legacy"));
    brna.def_property_pointer_funcs(prop, Some("rna_trackingReconstruction_get"), None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingReconstruction");
    prop = brna.def_property(srna, "objects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_trackingObjects_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "MovieTrackingObject");
    brna.def_property_ui_text(prop, "Objects", "Collection of objects in this tracking data object");
    rna_def_trackingObjects(brna, prop);
    prop = brna.def_property(srna, "active_object_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("objectnr"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_tracking_active_object_index_get"), Some("rna_tracking_active_object_index_set"), Some("rna_tracking_active_object_index_range"));
    brna.def_property_ui_text(prop, "Active Object Index", "Index of active object");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "dopesheet", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTrackingDopesheet");
}

pub fn def_tracking(brna: &mut BlenderRna) {
    rna_def_tracking(brna);
}
