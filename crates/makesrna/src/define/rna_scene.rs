// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_scene.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_exr_codec_items: &[EnumPropertyItem] = &[
    item(R_IMF_EXR_CODEC_NONE, "NONE", 0, "None", "No compression"),
    item(R_IMF_EXR_CODEC_ZIP, "ZIP", 0, "ZIP", "Lossless zip compression of 16 row image blocks"),
    item(R_IMF_EXR_CODEC_PIZ, "PIZ", 0, "PIZ", "Lossless wavelet compression, effective for noisy/grainy images"),
    item(R_IMF_EXR_CODEC_DWAA, "DWAA", 0, "DWAA (lossy)", "JPEG-like lossy compression on 32 row image blocks"),
    item(R_IMF_EXR_CODEC_DWAB, "DWAB", 0, "DWAB (lossy)", "JPEG-like lossy compression on 256 row image blocks"),
    item(R_IMF_EXR_CODEC_HTJ2K, "HTJ2K", 0, "HTJ2K", "Lossless compression based on high throughput JPEG 2000 encoding. It produces smaller files, but it is new and not widely supported by other software yet."),
    item(R_IMF_EXR_CODEC_ZIPS, "ZIPS", 0, "ZIPS", "Lossless zip compression, each image row compressed separately"),
    item(R_IMF_EXR_CODEC_RLE, "RLE", 0, "RLE", "Lossless run length encoding compression"),
    item(R_IMF_EXR_CODEC_PXR24, "PXR24", 0, "Pxr24 (lossy)", "Lossy compression for 32 bit float images (stores 24 bits of each float)"),
    item(R_IMF_EXR_CODEC_B44, "B44", 0, "B44 (lossy)", "Lossy compression for 16 bit float images, at fixed 2.3:1 ratio"),
    item(R_IMF_EXR_CODEC_B44A, "B44A", 0, "B44A (lossy)", "Lossy compression for 16 bit float images, at fixed 2.3:1 ratio"),
];

pub static rna_enum_snap_source_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_SOURCE_CLOSEST, "CLOSEST", 0, "Closest", "Snap closest point onto target"),
    item(SCE_SNAP_SOURCE_CENTER, "CENTER", 0, "Center", "Snap transformation center onto target"),
    item(SCE_SNAP_SOURCE_MEDIAN, "MEDIAN", 0, "Median", "Snap median onto target"),
    item(SCE_SNAP_SOURCE_ACTIVE, "ACTIVE", 0, "Active", "Snap active onto target"),
];

pub static rna_enum_proportional_falloff_items: &[EnumPropertyItem] = &[
    item(PROP_SMOOTH, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", "Smooth falloff"),
    item(PROP_SPHERE, "SPHERE", ICON_SPHERECURVE, "Sphere", "Spherical falloff"),
    item(PROP_ROOT, "ROOT", ICON_ROOTCURVE, "Root", "Root falloff"),
    item(PROP_INVSQUARE, "INVERSE_SQUARE", ICON_INVERSESQUARECURVE, "Inverse Square", "Inverse Square falloff"),
    item(PROP_SHARP, "SHARP", ICON_SHARPCURVE, "Sharp", "Sharp falloff"),
    item(PROP_LIN, "LINEAR", ICON_LINCURVE, "Linear", "Linear falloff"),
    item(PROP_CONST, "CONSTANT", ICON_NOCURVE, "Constant", "Constant falloff"),
    item(PROP_RANDOM, "RANDOM", ICON_RNDCURVE, "Random", "Random falloff"),
];

pub static rna_enum_proportional_falloff_curve_only_items: &[EnumPropertyItem] = &[
    item(PROP_SMOOTH, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", "Smooth falloff"),
    item(PROP_SPHERE, "SPHERE", ICON_SPHERECURVE, "Sphere", "Spherical falloff"),
    item(PROP_ROOT, "ROOT", ICON_ROOTCURVE, "Root", "Root falloff"),
    item(PROP_INVSQUARE, "INVERSE_SQUARE", ICON_INVERSESQUARECURVE, "Inverse Square", "Inverse Square falloff"),
    item(PROP_SHARP, "SHARP", ICON_SHARPCURVE, "Sharp", "Sharp falloff"),
    item(PROP_LIN, "LINEAR", ICON_LINCURVE, "Linear", "Linear falloff"),
];

pub static rna_enum_mesh_select_mode_items: &[EnumPropertyItem] = &[
    item(SCE_SELECT_VERTEX, "VERT", ICON_VERTEXSEL, "Vertex", "Vertex selection mode"),
    item(SCE_SELECT_EDGE, "EDGE", ICON_EDGESEL, "Edge", "Edge selection mode"),
    item(SCE_SELECT_FACE, "FACE", ICON_FACESEL, "Face", "Face selection mode"),
];

pub static rna_enum_mesh_select_mode_uv_items: &[EnumPropertyItem] = &[
    item(UV_SELECT_VERT, "VERTEX", ICON_UV_VERTEXSEL, "Vertex", "Vertex selection mode"),
    item(UV_SELECT_EDGE, "EDGE", ICON_UV_EDGESEL, "Edge", "Edge selection mode"),
    item(UV_SELECT_FACE, "FACE", ICON_UV_FACESEL, "Face", "Face selection mode"),
];

pub static rna_enum_snap_element_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_TO_INCREMENT, "INCREMENT", ICON_SNAP_INCREMENT, "Increment", "Snap to increments"),
    item(SCE_SNAP_TO_GRID, "GRID", ICON_SNAP_GRID, "Grid", "Snap to grid"),
    item(SCE_SNAP_TO_ORIGIN, "ORIGIN", ICON_OBJECT_ORIGIN, "Origin", "Snap to origins"),
    item(SCE_SNAP_TO_VERTEX, "VERTEX", ICON_SNAP_VERTEX, "Vertex", "Snap to vertices"),
    item(SCE_SNAP_TO_EDGE, "EDGE", ICON_SNAP_EDGE, "Edge", "Snap to edges"),
    item(SCE_SNAP_TO_FACE, "FACE", ICON_SNAP_FACE, "Face", "Snap by projecting onto faces"),
    item(SCE_SNAP_TO_VOLUME, "VOLUME", ICON_SNAP_VOLUME, "Volume", "Snap to volume"),
    item(SCE_SNAP_TO_EDGE_MIDPOINT, "EDGE_MIDPOINT", ICON_SNAP_MIDPOINT, "Edge Center", "Snap to the middle of edges"),
    item(SCE_SNAP_TO_EDGE_PERPENDICULAR, "EDGE_PERPENDICULAR", ICON_SNAP_PERPENDICULAR, "Edge Perpendicular", "Snap to the nearest point on an edge"),
    item(SCE_SNAP_TO_FACE_MIDPOINT, "FACE_MIDPOINT", ICON_SNAP_FACE_CENTER, "Face Center", "Snap to the middle of faces"),
    item(SCE_SNAP_INDIVIDUAL_PROJECT, "FACE_PROJECT", ICON_SNAP_FACE, "Face Project", "Snap by projecting onto faces"),
    item(SCE_SNAP_INDIVIDUAL_NEAREST, "FACE_NEAREST", ICON_SNAP_FACE_NEAREST, "Face Nearest", "Snap to nearest point on faces"),
];

pub(crate) static rna_enum_snap_element_base_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_TO_INCREMENT, "INCREMENT", ICON_SNAP_INCREMENT, "Increment", "Snap to increments"),
    item(SCE_SNAP_TO_GRID, "GRID", ICON_SNAP_GRID, "Grid", "Snap to grid"),
    item(SCE_SNAP_TO_ORIGIN, "ORIGIN", ICON_OBJECT_ORIGIN, "Origin", "Snap to origins"),
    item(SCE_SNAP_TO_VERTEX, "VERTEX", ICON_SNAP_VERTEX, "Vertex", "Snap to vertices"),
    item(SCE_SNAP_TO_EDGE, "EDGE", ICON_SNAP_EDGE, "Edge", "Snap to edges"),
    item(SCE_SNAP_TO_FACE, "FACE", ICON_SNAP_FACE, "Face", "Snap by projecting onto faces"),
    item(SCE_SNAP_TO_VOLUME, "VOLUME", ICON_SNAP_VOLUME, "Volume", "Snap to volume"),
    item(SCE_SNAP_TO_EDGE_MIDPOINT, "EDGE_MIDPOINT", ICON_SNAP_MIDPOINT, "Edge Center", "Snap to the middle of edges"),
    item(SCE_SNAP_TO_EDGE_PERPENDICULAR, "EDGE_PERPENDICULAR", ICON_SNAP_PERPENDICULAR, "Edge Perpendicular", "Snap to the nearest point on an edge"),
    item(SCE_SNAP_TO_FACE_MIDPOINT, "FACE_MIDPOINT", ICON_SNAP_FACE_CENTER, "Face Center", "Snap to the middle of faces"),
];

pub static rna_enum_snap_animation_element_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_TO_FRAME, "FRAME", 0, "Frame", "Snap to frame"),
    item(SCE_SNAP_TO_SECOND, "SECOND", 0, "Second", "Snap to seconds"),
    item(SCE_SNAP_TO_MARKERS, "MARKER", 0, "Nearest Marker", "Snap to nearest marker"),
];

pub(crate) static snap_uv_element_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_TO_INCREMENT, "INCREMENT", ICON_SNAP_INCREMENT, "Increment", "Snap to increments of grid"),
    item(SCE_SNAP_TO_GRID, "GRID", ICON_SNAP_GRID, "Grid", "Snap to grid"),
    item(SCE_SNAP_TO_VERTEX, "VERTEX", ICON_SNAP_VERTEX, "Vertex", "Snap to vertices"),
];

pub static rna_enum_snap_playhead_element_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_TO_FRAME, "FRAME", 0, "Frames", "Snap to frame increments"),
    item(SCE_SNAP_TO_SECOND, "SECOND", 0, "Seconds", "Snap to second increments"),
    item(SCE_SNAP_TO_MARKERS, "MARKER", 0, "Markers", "Snap to markers"),
    item(SCE_SNAP_TO_KEYS, "KEY", 0, "Keyframes", "Snap to keyframes"),
    item(SCE_SNAP_TO_STRIPS, "Strip", 0, "Strips", "Snap to Strips"),
];

pub(crate) static rna_enum_scene_display_aa_methods: &[EnumPropertyItem] = &[
    item(SCE_DISPLAY_AA_OFF, "OFF", 0, "No Anti-Aliasing", "Scene will be rendering without any anti-aliasing"),
    item(SCE_DISPLAY_AA_FXAA, "FXAA", 0, "Single Pass Anti-Aliasing", "Scene will be rendered using a single pass anti-aliasing method (FXAA)"),
    item(SCE_DISPLAY_AA_SAMPLES_5, "5", 0, "5 Samples", "Scene will be rendered using 5 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_8, "8", 0, "8 Samples", "Scene will be rendered using 8 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_11, "11", 0, "11 Samples", "Scene will be rendered using 11 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_16, "16", 0, "16 Samples", "Scene will be rendered using 16 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_32, "32", 0, "32 Samples", "Scene will be rendered using 32 anti-aliasing samples"),
];

pub static rna_enum_curve_fit_method_items: &[EnumPropertyItem] = &[
    item(CURVE_PAINT_FIT_METHOD_REFIT, "REFIT", 0, "Refit", "Incrementally refit the curve (high quality)"),
    item(CURVE_PAINT_FIT_METHOD_SPLIT, "SPLIT", 0, "Split", "Split the curve until the tolerance is met (fast)"),
];

pub(crate) static rna_enum_media_type_all_items: &[EnumPropertyItem] = &[
    item(MEDIA_TYPE_IMAGE, "IMAGE", ICON_NONE, "Image", ""),
    item(MEDIA_TYPE_MULTI_LAYER_IMAGE, "MULTI_LAYER_IMAGE", ICON_NONE, "Multi-Layer EXR", ""),
    item(MEDIA_TYPE_VIDEO, "VIDEO", ICON_NONE, "Video", ""),
];

pub static rna_enum_image_type_all_items: &[EnumPropertyItem] = &[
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
    item(R_IMF_IMTYPE_MULTILAYER, "OPEN_EXR_MULTILAYER", 0, "OpenEXR MultiLayer (.exr)", "Output image in multilayer OpenEXR format"),
    item(R_IMF_IMTYPE_FFMPEG, "FFMPEG", ICON_FILE_MOVIE, "FFmpeg Video", ""),
];

pub static rna_enum_image_color_mode_items: &[EnumPropertyItem] = &[
    item(ImColorMode::BW, "BW", 0, "BW", "Images get saved in 8-bit grayscale (only PNG, JPEG, TGA, TIF)"),
    item(ImColorMode::RGB, "RGB", 0, "RGB", "Images are saved with RGB (color) data"),
    item(ImColorMode::RGBA, "RGBA", 0, "RGBA", "Images are saved with RGB and Alpha data (if supported)"),
];

pub static rna_enum_image_color_depth_items: &[EnumPropertyItem] = &[
    item(R_IMF_CHAN_DEPTH_8, "8", 0, "8", "8-bit color channels"),
    item(R_IMF_CHAN_DEPTH_10, "10", 0, "10", "10-bit color channels"),
    item(R_IMF_CHAN_DEPTH_12, "12", 0, "12", "12-bit color channels"),
    item(R_IMF_CHAN_DEPTH_16, "16", 0, "16", "16-bit color channels"),
    item(R_IMF_CHAN_DEPTH_32, "32", 0, "32", "32-bit color channels"),
];

pub static rna_enum_normal_space_items: &[EnumPropertyItem] = &[
    item(R_BAKE_SPACE_OBJECT, "OBJECT", 0, "Object", "Bake the normals in object space"),
    item(R_BAKE_SPACE_TANGENT, "TANGENT", 0, "Tangent", "Bake the normals in tangent space"),
];

pub static rna_enum_normal_swizzle_items: &[EnumPropertyItem] = &[
    item(R_BAKE_POSX, "POS_X", 0, "+X", ""),
    item(R_BAKE_POSY, "POS_Y", 0, "+Y", ""),
    item(R_BAKE_POSZ, "POS_Z", 0, "+Z", ""),
    item(R_BAKE_NEGX, "NEG_X", 0, "-X", ""),
    item(R_BAKE_NEGY, "NEG_Y", 0, "-Y", ""),
    item(R_BAKE_NEGZ, "NEG_Z", 0, "-Z", ""),
];

pub static rna_enum_bake_margin_type_items: &[EnumPropertyItem] = &[
    item(R_BAKE_ADJACENT_FACES, "ADJACENT_FACES", 0, "Adjacent Faces", "Use pixels from adjacent faces across UV seams"),
    item(R_BAKE_EXTEND, "EXTEND", 0, "Extend", "Extend border pixels outwards"),
];

pub static rna_enum_bake_target_items: &[EnumPropertyItem] = &[
    item(R_BAKE_TARGET_IMAGE_TEXTURES, "IMAGE_TEXTURES", 0, "Image Textures", "Bake to image data-blocks associated with active image texture nodes in materials"),
    item(R_BAKE_TARGET_VERTEX_COLORS, "VERTEX_COLORS", 0, "Active Color Attribute", "Bake to the active color attribute on meshes"),
];

pub static rna_enum_bake_save_mode_items: &[EnumPropertyItem] = &[
    item(R_BAKE_SAVE_INTERNAL, "INTERNAL", 0, "Internal", "Save the baking map in an internal image data-block"),
    item(R_BAKE_SAVE_EXTERNAL, "EXTERNAL", 0, "External", "Save the baking map in an external file"),
];

pub(crate) static rna_enum_bake_view_from_items: &[EnumPropertyItem] = &[
    item(R_BAKE_VIEW_FROM_ABOVE_SURFACE, "ABOVE_SURFACE", 0, "Above Surface", "Cast rays from above the surface"),
    item(R_BAKE_VIEW_FROM_ACTIVE_CAMERA, "ACTIVE_CAMERA", 0, "Active Camera", "Use the active camera's position to cast rays"),
];

pub static rna_enum_views_format_items: &[EnumPropertyItem] = &[
    item(R_IMF_VIEWS_INDIVIDUAL, "INDIVIDUAL", 0, "Individual", "Individual files for each view with the prefix as defined by the scene views"),
    item(R_IMF_VIEWS_STEREO_3D, "STEREO_3D", 0, "Stereo 3D", "Single file with an encoded stereo pair"),
];

pub static rna_enum_views_format_multilayer_items: &[EnumPropertyItem] = &[
    item(R_IMF_VIEWS_INDIVIDUAL, "INDIVIDUAL", 0, "Individual", "Individual files for each view with the prefix as defined by the scene views"),
    item(R_IMF_VIEWS_MULTIVIEW, "MULTIVIEW", 0, "Multi-View", "Single file with all the views"),
];

pub static rna_enum_views_format_multiview_items: &[EnumPropertyItem] = &[
    item(R_IMF_VIEWS_INDIVIDUAL, "INDIVIDUAL", 0, "Individual", "Individual files for each view with the prefix as defined by the scene views"),
    item(R_IMF_VIEWS_STEREO_3D, "STEREO_3D", 0, "Stereo 3D", "Single file with an encoded stereo pair"),
    item(R_IMF_VIEWS_MULTIVIEW, "MULTIVIEW", 0, "Multi-View", "Single file with all the views"),
];

pub static rna_enum_stereo3d_display_items: &[EnumPropertyItem] = &[
    item(S3D_DISPLAY_ANAGLYPH, "ANAGLYPH", 0, "Anaglyph", "Render views for left and right eyes as two differently filtered colors in a single image (anaglyph glasses are required)"),
    item(S3D_DISPLAY_INTERLACE, "INTERLACE", 0, "Interlace", "Render views for left and right eyes interlaced in a single image (3D-ready monitor is required)"),
    item(S3D_DISPLAY_PAGEFLIP, "TIMESEQUENTIAL", 0, "Time Sequential", "Render alternate eyes (also known as page flip, quad buffer support in the graphic card is required)"),
    item(S3D_DISPLAY_SIDEBYSIDE, "SIDEBYSIDE", 0, "Side-by-Side", "Render views for left and right eyes side-by-side"),
    item(S3D_DISPLAY_TOPBOTTOM, "TOPBOTTOM", 0, "Top-Bottom", "Render views for left and right eyes one above another"),
];

pub static rna_enum_stereo3d_anaglyph_type_items: &[EnumPropertyItem] = &[
    item(S3D_ANAGLYPH_REDCYAN, "RED_CYAN", 0, "Red-Cyan", ""),
    item(S3D_ANAGLYPH_GREENMAGENTA, "GREEN_MAGENTA", 0, "Green-Magenta", ""),
    item(S3D_ANAGLYPH_YELLOWBLUE, "YELLOW_BLUE", 0, "Yellow-Blue", ""),
];

pub static rna_enum_stereo3d_interlace_type_items: &[EnumPropertyItem] = &[
    item(S3D_INTERLACE_ROW, "ROW_INTERLEAVED", 0, "Row Interleaved", ""),
    item(S3D_INTERLACE_COLUMN, "COLUMN_INTERLEAVED", 0, "Column Interleaved", ""),
    item(S3D_INTERLACE_CHECKERBOARD, "CHECKERBOARD_INTERLEAVED", 0, "Checkerboard Interleaved", ""),
];

pub static rna_enum_bake_pass_filter_type_items: &[EnumPropertyItem] = &[
    item(R_BAKE_PASS_FILTER_NONE, "NONE", 0, "None", ""),
    item(R_BAKE_PASS_FILTER_EMIT, "EMIT", 0, "Emit", ""),
    item(R_BAKE_PASS_FILTER_DIRECT, "DIRECT", 0, "Direct", ""),
    item(R_BAKE_PASS_FILTER_INDIRECT, "INDIRECT", 0, "Indirect", ""),
    item(R_BAKE_PASS_FILTER_COLOR, "COLOR", 0, "Color", ""),
    item(R_BAKE_PASS_FILTER_DIFFUSE, "DIFFUSE", 0, "Diffuse", ""),
    item(R_BAKE_PASS_FILTER_GLOSSY, "GLOSSY", 0, "Glossy", ""),
    item(R_BAKE_PASS_FILTER_TRANSM, "TRANSMISSION", 0, "Transmission", ""),
];

pub(crate) static rna_enum_view_layer_aov_type_items: &[EnumPropertyItem] = &[
    item(AOV_TYPE_COLOR, "COLOR", 0, "Color", ""),
    item(AOV_TYPE_VALUE, "VALUE", 0, "Value", ""),
];

pub static rna_enum_transform_pivot_full_items: &[EnumPropertyItem] = &[
    item(V3D_AROUND_CENTER_BOUNDS, "BOUNDING_BOX_CENTER", ICON_PIVOT_BOUNDBOX, "Bounding Box Center", "Pivot around bounding box center of selected object(s)"),
    item(V3D_AROUND_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "3D Cursor", "Pivot around the 3D cursor"),
    item(V3D_AROUND_LOCAL_ORIGINS, "INDIVIDUAL_ORIGINS", ICON_PIVOT_INDIVIDUAL, "Individual Origins", "Pivot around each object's own origin"),
    item(V3D_AROUND_CENTER_MEDIAN, "MEDIAN_POINT", ICON_PIVOT_MEDIAN, "Median Point", "Pivot around the median point of selected objects"),
    item(V3D_AROUND_ACTIVE, "ACTIVE_ELEMENT", ICON_PIVOT_ACTIVE, "Active Element", "Pivot around active object"),
];

pub static rna_enum_transform_orientation_items: &[EnumPropertyItem] = &[
    item(V3D_ORIENT_GLOBAL, "GLOBAL", ICON_ORIENTATION_GLOBAL, "Global", "Align the transformation axes to world space"),
    item(V3D_ORIENT_LOCAL, "LOCAL", ICON_ORIENTATION_LOCAL, "Local", "Align the transformation axes to the selected objects' local space"),
    item(V3D_ORIENT_NORMAL, "NORMAL", ICON_ORIENTATION_NORMAL, "Normal", "Align the transformation axes to average normal of selected elements (bone Y axis for pose mode)"),
    item(V3D_ORIENT_GIMBAL, "GIMBAL", ICON_ORIENTATION_GIMBAL, "Gimbal", "Align each axis to the Euler rotation axis as used for input"),
    item(V3D_ORIENT_VIEW, "VIEW", ICON_ORIENTATION_VIEW, "View", "Align the transformation axes to the window"),
    item(V3D_ORIENT_CURSOR, "CURSOR", ICON_ORIENTATION_CURSOR, "Cursor", "Align the transformation axes to the 3D cursor"),
    item(V3D_ORIENT_PARENT, "PARENT", ICON_ORIENTATION_PARENT, "Parent", "Align the transformation axes to the object's parent space"),
];

pub(crate) static plane_depth_items: &[EnumPropertyItem] = &[
    item(V3D_PLACE_DEPTH_SURFACE, "SURFACE", 0, "Surface", "Start placing on the surface, using the 3D cursor position as a fallback"),
    item(V3D_PLACE_DEPTH_CURSOR_PLANE, "CURSOR_PLANE", 0, "Cursor Plane", "Start placement using a point projected onto the orientation axis at the 3D cursor position"),
    item(V3D_PLACE_DEPTH_CURSOR_VIEW, "CURSOR_VIEW", 0, "Cursor View", "Start placement using a point projected onto the view plane at the 3D cursor position"),
];

pub(crate) static plane_orientation_items: &[EnumPropertyItem] = &[
    item(V3D_PLACE_ORIENT_SURFACE, "SURFACE", ICON_SNAP_NORMAL, "Surface", "Use the surface normal (using the transform orientation as a fallback)"),
    item(V3D_PLACE_ORIENT_DEFAULT, "DEFAULT", ICON_ORIENTATION_GLOBAL, "Default", "Use the current transform orientation"),
];

pub(crate) static snap_to_items: &[EnumPropertyItem] = &[
    item(SCE_SNAP_TO_GEOM, "GEOMETRY", 0, "Geometry", "Snap to all geometry"),
    item(SCE_SNAP_TO_NONE, "DEFAULT", 0, "Default", "Use the current snap settings"),
];

pub static rna_enum_grease_pencil_selectmode_items: &[EnumPropertyItem] = &[
    item(GP_SELECTMODE_POINT, "POINT", ICON_GP_SELECT_POINTS, "Point", "Select only points"),
    item(GP_SELECTMODE_STROKE, "STROKE", ICON_GP_SELECT_STROKES, "Stroke", "Select all stroke points"),
    item(GP_SELECTMODE_SEGMENT, "SEGMENT", ICON_GP_SELECT_BETWEEN_STROKES, "Segment", "Select all stroke points between other strokes"),
];

pub(crate) static eevee_resolution_scale_items: &[EnumPropertyItem] = &[
    item(1, "1", 0, "1:1", "Full resolution"),
    item(2, "2", 0, "1:2", "Render this effect at 50% render resolution"),
    item(4, "4", 0, "1:4", "Render this effect at 25% render resolution"),
    item(8, "8", 0, "1:8", "Render this effect at 12.5% render resolution"),
    item(16, "16", 0, "1:16", "Render this effect at 6.25% render resolution"),
];

fn rna_def_gpencil_interpolate(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GPencilInterpolateSettings", None);
    brna.def_struct_sdna(srna, "GP_Interpolate_Settings");
    brna.def_struct_ui_text(srna, "Grease Pencil Interpolate Settings", "Settings for Grease Pencil interpolation tools");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "interpolation_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("custom_ipo"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Interpolation Curve", "Custom curve to control 'sequence' interpolation between Grease Pencil frames");
}

fn rna_def_transform_orientation(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TransformOrientation", None);
    prop = brna.def_property(srna, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("mat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_3x3);
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_ui_text(prop, "Name", "Name of the custom transform orientation");
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
}

fn rna_def_transform_orientation_slot(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TransformOrientationSlot", None);
    brna.def_struct_sdna(srna, "TransformOrientationSlot");
    brna.def_struct_path_func(srna, Some("rna_TransformOrientationSlot_path"));
    brna.def_struct_ui_text(srna, "Orientation Slot", "");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_transform_orientation_items);
    brna.def_property_enum_funcs(prop, Some("rna_TransformOrientationSlot_type_get"), Some("rna_TransformOrientationSlot_type_set"), Some("rna_TransformOrientation_with_scene_itemf"));
    brna.def_property_ui_text(prop, "Orientation", "Transformation orientation");
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
    prop = brna.def_property(srna, "custom_orientation", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "TransformOrientation");
    brna.def_property_pointer_funcs(prop, Some("rna_TransformOrientationSlot_get"), None, None, None);
    brna.def_property_ui_text(prop, "Current Transform Orientation", "");
    prop = brna.def_property(srna, "use", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Use", "Use scene orientation instead of a custom setting");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_view3d_cursor(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("View3DCursor", None);
    brna.def_struct_sdna(srna, "View3DCursor");
    brna.def_struct_path_func(srna, Some("rna_View3DCursor_path"));
    brna.def_struct_ui_text(srna, "3D Cursor", "");
    brna.def_struct_ui_icon(srna, ICON_CURSOR);
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_XYZ_LENGTH);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("location"));
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_ui_range(prop, -10000.0, 10000.0, 10.0, 4);
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "rotation_quaternion", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("rotation_quaternion"));
    brna.def_property_ui_text(prop, "Quaternion Rotation", "Rotation in quaternions (keep normalized)");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "rotation_axis_angle", PROP_FLOAT, PROP_AXISANGLE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_View3DCursor_rotation_axis_angle_get"), Some("rna_View3DCursor_rotation_axis_angle_set"), None);
    brna.def_property_float_array_default(prop, rna_default_axis_angle);
    brna.def_property_ui_text(prop, "Axis-Angle Rotation", "Angle of Rotation for Axis-Angle rotation representation");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "rotation_euler", PROP_FLOAT, PROP_EULER);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("rotation_euler"));
    brna.def_property_ui_text(prop, "Euler Rotation", "3D rotation");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "rotation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("rotation_mode"));
    brna.def_property_enum_items(prop, rna_enum_object_rotation_mode_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_View3DCursor_rotation_mode_set"), None);
    brna.def_property_ui_text(prop, "Rotation Mode", "The kind of rotation to apply, values from other rotation modes are not used");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_flag(prop, PROP_THICK_WRAP);
    brna.def_property_ui_text(prop, "Transform Matrix", "Matrix combining location and rotation of the cursor");
    brna.def_property_float_funcs(prop, Some("rna_View3DCursor_matrix_get"), Some("rna_View3DCursor_matrix_set"), None);
    brna.def_property_update(prop, NC_WINDOW, None);
}

fn rna_def_tool_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static auto_key_items: &[EnumPropertyItem] = &[
        item(AUTOKEY_MODE_NORMAL & !AUTOKEY_ON, "ADD_REPLACE_KEYS", 0, "Add & Replace", ""),
        item(AUTOKEY_MODE_EDITKEYS & !AUTOKEY_ON, "REPLACE_KEYS", 0, "Replace", ""),
    ];
    static draw_groupuser_items: &[EnumPropertyItem] = &[
        item(OB_DRAW_GROUPUSER_NONE, "NONE", 0, "None", ""),
        item(OB_DRAW_GROUPUSER_ACTIVE, "ACTIVE", 0, "Active", "Show vertices with no weights in the active group"),
        item(OB_DRAW_GROUPUSER_ALL, "ALL", 0, "All", "Show vertices with no weights in any group"),
    ];
    static vertex_group_select_items: &[EnumPropertyItem] = &[
        item(WT_VGROUP_ALL, "ALL", 0, "All", "All Vertex Groups"),
        item(WT_VGROUP_BONE_DEFORM, "BONE_DEFORM", 0, "Deform", "Vertex Groups assigned to Deform Bones"),
        item(WT_VGROUP_BONE_DEFORM_OFF, "OTHER_DEFORM", 0, "Other", "Vertex Groups assigned to non Deform Bones"),
    ];
    static gpencil_stroke_placement_items: &[EnumPropertyItem] = &[
        item(GP_PROJECT_VIEWSPACE, "ORIGIN", ICON_OBJECT_ORIGIN, "Origin", "Draw stroke at Object origin"),
        item(GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "3D Cursor", "Draw stroke at 3D cursor location"),
        item(GP_PROJECT_VIEWSPACE | GP_PROJECT_DEPTH_VIEW, "SURFACE", ICON_SNAP_FACE, "Surface", "Stick stroke to surfaces"),
        item(GP_PROJECT_VIEWSPACE | GP_PROJECT_DEPTH_STROKE, "STROKE", ICON_STROKE, "Stroke", "Stick stroke to other strokes"),
    ];
    static gpencil_stroke_snap_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "All Points", "Snap to all points"),
        item(GP_PROJECT_DEPTH_STROKE_ENDPOINTS, "ENDS", 0, "End Points", "Snap to first and last points and interpolate"),
        item(GP_PROJECT_DEPTH_STROKE_FIRST, "FIRST", 0, "First Point", "Snap to first point"),
    ];
    static annotation_stroke_placement_view2d_items: &[EnumPropertyItem] = &[
        item(GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR, "IMAGE", ICON_IMAGE_DATA, "Image", "Stick stroke to the image"),
        item(0, "VIEW", ICON_RESTRICT_VIEW_ON, "View", "Stick stroke to the view"),
    ];
    static annotation_stroke_placement_view3d_items: &[EnumPropertyItem] = &[
        item(GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "3D Cursor", "Draw stroke at 3D cursor location"),
        item(0, "VIEW", ICON_RESTRICT_VIEW_ON, "View", "Stick stroke to the view"),
        item(GP_PROJECT_VIEWSPACE | GP_PROJECT_DEPTH_VIEW, "SURFACE", ICON_FACESEL, "Surface", "Stick stroke to surfaces"),
    ];
    static uv_sticky_mode_items: &[EnumPropertyItem] = &[
        item(UV_STICKY_DISABLE, "DISABLED", ICON_STICKY_UVS_DISABLE, "Disabled", "Sticky vertex selection disabled"),
        item(UV_STICKY_LOCATION, "SHARED_LOCATION", ICON_STICKY_UVS_LOC, "Shared Location", "Select UVs that are at the same location and share a mesh vertex"),
        item(UV_STICKY_VERT, "SHARED_VERTEX", ICON_STICKY_UVS_VERT, "Shared Vertex", "Select UVs that share a mesh vertex, whether or not they are at the same location"),
    ];
    srna = brna.def_struct("ToolSettings", None);
    brna.def_struct_path_func(srna, Some("rna_ToolSettings_path"));
    brna.def_struct_ui_text(srna, "Tool Settings", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "sculpt", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Sculpt");
    brna.def_property_ui_text(prop, "Sculpt", "");
    prop = brna.def_property(srna, "curves_sculpt", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CurvesSculpt");
    brna.def_property_ui_text(prop, "Curves Sculpt", "");
    prop = brna.def_property(srna, "use_auto_normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE | PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("auto_normalize"), 1);
    brna.def_property_ui_text(prop, "Weight Paint Auto-Normalize", "Ensure all bone-deforming vertex groups add up to 1.0 while weight painting or assigning to vertices");
    brna.def_property_update(prop, 0, Some("rna_Scene_update_active_object_data"));
    prop = brna.def_property(srna, "use_lock_relative", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE | PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("wpaint_lock_relative"), 1);
    brna.def_property_ui_text(prop, "Weight Paint Lock-Relative", "Display bone-deforming groups as if all locked deform groups were deleted, and the remaining ones were re-normalized");
    brna.def_property_update(prop, 0, Some("rna_Scene_update_active_object_data"));
    prop = brna.def_property(srna, "use_multipaint", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE | PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("multipaint"), 1);
    brna.def_property_ui_text(prop, "Weight Paint Multi-Paint", "Paint across the weights of all selected bones, maintaining their relative influence");
    brna.def_property_update(prop, 0, Some("rna_Scene_update_active_object_data"));
    prop = brna.def_property(srna, "vertex_group_user", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE | PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_sdna(prop, None, Some("weightuser"));
    brna.def_property_enum_items(prop, draw_groupuser_items);
    brna.def_property_enum_default(prop, OB_DRAW_GROUPUSER_ACTIVE);
    brna.def_property_ui_text(prop, "Mask Non-Group Vertices", "Display unweighted vertices");
    brna.def_property_update(prop, 0, Some("rna_Scene_update_active_object_data"));
    prop = brna.def_property(srna, "vertex_group_subset", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE | PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_sdna(prop, None, Some("vgroupsubset"));
    brna.def_property_enum_items(prop, vertex_group_select_items);
    brna.def_property_ui_text(prop, "Subset", "Filter Vertex groups for Display");
    brna.def_property_update(prop, 0, Some("rna_Scene_update_active_object_data"));
    prop = brna.def_property(srna, "vertex_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("vpaint"));
    brna.def_property_ui_text(prop, "Vertex Paint", "");
    prop = brna.def_property(srna, "weight_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("wpaint"));
    brna.def_property_ui_text(prop, "Weight Paint", "");
    prop = brna.def_property(srna, "image_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("imapaint"));
    brna.def_property_ui_text(prop, "Image Paint", "");
    prop = brna.def_property(srna, "paint_mode", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("paint_mode"));
    brna.def_property_ui_text(prop, "Paint Mode", "");
    prop = brna.def_property(srna, "uv_sculpt", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("uvsculpt"));
    brna.def_property_ui_text(prop, "UV Sculpt", "");
    prop = brna.def_property(srna, "gpencil_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_paint"));
    brna.def_property_ui_text(prop, "Grease Pencil Paint", "");
    prop = brna.def_property(srna, "gpencil_vertex_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_vertexpaint"));
    brna.def_property_ui_text(prop, "Grease Pencil Vertex Paint", "");
    prop = brna.def_property(srna, "gpencil_sculpt_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_sculptpaint"));
    brna.def_property_ui_text(prop, "Grease Pencil Sculpt Paint", "");
    prop = brna.def_property(srna, "gpencil_weight_paint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_weightpaint"));
    brna.def_property_ui_text(prop, "Grease Pencil Weight Paint", "");
    prop = brna.def_property(srna, "particle_edit", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("particle"));
    brna.def_property_ui_text(prop, "Particle Edit", "");
    prop = brna.def_property(srna, "uv_sculpt_lock_borders", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uv_sculpt_settings"), UV_SCULPT_LOCK_BORDERS as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Lock Borders", "Disable editing of boundary edges");
    prop = brna.def_property(srna, "uv_sculpt_all_islands", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uv_sculpt_settings"), UV_SCULPT_ALL_ISLANDS as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Sculpt All Islands", "Brush operates on all islands");
    prop = brna.def_property(srna, "lock_object_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("object_flag"), SCE_OBJECT_MODE_LOCK as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Lock Object Modes", "Restrict selection to objects using the same mode as the active object, to prevent accidental mode switch when selecting");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    static workspace_tool_items: &[EnumPropertyItem] = &[
        item(SCE_WORKSPACE_TOOL_DEFAULT, "DEFAULT", 0, "Active Tool", ""),
        item(SCE_WORKSPACE_TOOL_FALLBACK, "FALLBACK", 0, "Select", ""),
    ];
    prop = brna.def_property(srna, "workspace_tool_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("workspace_tool_type"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, workspace_tool_items);
    brna.def_property_translation_context(prop, Some("View3D"));
    brna.def_property_ui_text(prop, "Drag", "Action when dragging in the viewport");
    prop = brna.def_property(srna, "use_proportional_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_edit"), PROP_EDIT_USE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Editing", "Proportional edit mode");
    brna.def_property_ui_icon(prop, ICON_PROP_ON, 0);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_proportional_edit_objects", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_objects"), 0);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Editing Objects", "Proportional editing object mode");
    brna.def_property_ui_icon(prop, ICON_PROP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_proportional_projected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_edit"), PROP_EDIT_PROJECTED as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Projected from View", "Proportional Editing using screen space locations");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_proportional_connected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_edit"), PROP_EDIT_CONNECTED as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Connected Only", "Proportional Editing using connected geometry only");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_proportional_edit_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_mask"), 0);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Editing Objects", "Proportional editing mask mode");
    brna.def_property_ui_icon(prop, ICON_PROP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_proportional_action", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_action"), 0);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Editing Actions", "Proportional editing in action editor");
    brna.def_property_ui_icon(prop, ICON_PROP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_proportional_fcurve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proportional_fcurve"), 0);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Editing F-Curves", "Proportional editing in F-Curve editor");
    brna.def_property_ui_icon(prop, ICON_PROP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "lock_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("lock_markers"), 0);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Lock Markers", "Prevent marker editing");
    prop = brna.def_property(srna, "proportional_edit_falloff", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("prop_mode"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_proportional_falloff_items);
    brna.def_property_ui_text(prop, "Proportional Editing Falloff", "Falloff type for proportional editing mode");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "proportional_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("proportional_size"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Size", "Display size for proportional editing circle");
    brna.def_property_range(prop, 1e-05, 5000.0);
    prop = brna.def_property(srna, "proportional_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("proportional_size"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Proportional Size", "Display size for proportional editing circle");
    brna.def_property_range(prop, 1e-05, 5000.0);
    prop = brna.def_property(srna, "double_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("doublimit"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Merge Threshold", "Threshold distance for Auto Merge");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 0.1, 0.01, 6);
    prop = brna.def_property(srna, "transform_pivot_point", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("transform_pivot_point"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_transform_pivot_full_items);
    brna.def_property_ui_text(prop, "Transform Pivot Point", "Pivot center for rotation/scaling");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_transform_pivot_point_align", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transform_flag"), SCE_XFORM_AXIS_ALIGN as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Only Locations", "Only transform object locations, without affecting rotation or scaling");
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
    prop = brna.def_property(srna, "use_transform_data_origin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transform_flag"), SCE_XFORM_DATA_ORIGIN as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Transform Origins", "Transform object origins, while leaving the shape in place");
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
    prop = brna.def_property(srna, "use_transform_skip_children", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transform_flag"), SCE_XFORM_SKIP_CHILDREN as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Transform Parents", "Transform the parents, leaving the children in place");
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
    prop = brna.def_property(srna, "use_transform_data_pivot", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transform_flag"), SCE_XFORM_SCULPT_PIVOT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Transform Pivot", "Transform sculpt pivot, while leaving the shape in place");
    brna.def_property_update(prop, NC_SCENE | ND_TRANSFORM, None);
    prop = brna.def_property(srna, "use_transform_correct_face_attributes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uvcalc_flag"), UVCALC_TRANSFORM_CORRECT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Correct Face Attributes", "Correct data such as UVs and color attributes when transforming");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_transform_correct_keep_connected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uvcalc_flag"), UVCALC_TRANSFORM_CORRECT_KEEP_CONNECTED as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Keep Connected", "During the Face Attributes correction, merge attributes connected to the same vertex");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_mesh_automerge", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("automerge"), AUTO_MERGE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Auto Merge Vertices", "Automatically merge vertices moved to the same location");
    brna.def_property_ui_icon(prop, ICON_AUTOMERGE_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_mesh_automerge_and_split", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("automerge"), AUTO_MERGE_AND_SPLIT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Split Edges & Faces", "Automatically split edges and faces");
    brna.def_property_ui_icon(prop, ICON_AUTOMERGE_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap", "Snap during transform");
    brna.def_property_ui_icon(prop, ICON_SNAP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_node", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_node"), SCE_SNAP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap", "Snap Node during transform");
    brna.def_property_ui_icon(prop, ICON_SNAP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_sequencer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_seq"), SCE_SNAP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Use Snapping", "Snap strips during transform");
    brna.def_property_ui_icon(prop, ICON_SNAP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_uv_flag"), SCE_SNAP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap", "Snap UV during transform");
    brna.def_property_ui_icon(prop, ICON_SNAP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_align_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_ROTATE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Align Rotation to Target", "Align rotation with the snapping target");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_grid_absolute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_ABS_GRID as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Absolute Increment Snap", "Absolute grid alignment while translating (based on the pivot center)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_angle_increment_2d", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("snap_angle_increment_2d"));
    brna.def_property_ui_text(prop, "Rotation Increment", "Angle used for rotation increments in 2D editors");
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.017453292, 3.1415927, 100.0, 2);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_angle_increment_2d_precision", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("snap_angle_increment_2d_precision"));
    brna.def_property_ui_text(prop, "Rotation Precision Increment", "Precision angle used for rotation increments in 2D editors");
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0017453292, 3.1415927, 10.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_angle_increment_3d", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("snap_angle_increment_3d"));
    brna.def_property_ui_text(prop, "Rotation Increment", "Angle used for rotation increments in 3D editors");
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.017453292, 3.1415927, 100.0, 2);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_angle_increment_3d_precision", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("snap_angle_increment_3d_precision"));
    brna.def_property_ui_text(prop, "Rotation Precision Increment", "Precision angle used for rotation increments in 3D editors");
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0017453292, 3.1415927, 10.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_elements", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("snap_mode"));
    brna.def_property_flag(prop, PROP_ENUM_FLAG | PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_snap_element_items);
    brna.def_property_enum_funcs(prop, Some("rna_ToolSettings_snap_mode_get"), Some("rna_ToolSettings_snap_mode_set"), None);
    brna.def_property_ui_text(prop, "Snap Element", "Type of element to snap to");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_elements_base", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("snap_mode"));
    brna.def_property_flag(prop, PROP_ENUM_FLAG | PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_snap_element_base_items);
    brna.def_property_enum_funcs(prop, Some("rna_ToolSettings_snap_mode_get"), Some("rna_ToolSettings_snap_mode_set"), None);
    brna.def_property_ui_text(prop, "Snap Element", "Type of element for the \"Snap Base\" to snap to");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_elements_individual", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("snap_mode"));
    brna.def_property_flag(prop, PROP_ENUM_FLAG | PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_snap_element_individual_items);
    brna.def_property_enum_funcs(prop, Some("rna_ToolSettings_snap_mode_get"), Some("rna_ToolSettings_snap_mode_set"), None);
    brna.def_property_ui_text(prop, "Project Mode", "Type of element for individual transformed elements to snap to");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_face_nearest_steps", PROP_INT, PROP_FACTOR);
    brna.def_property_int_sdna(prop, None, Some("snap_face_nearest_steps"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Face Nearest Steps", "Number of steps to break transformation into for face nearest snapping");
    prop = brna.def_property(srna, "use_snap_to_same_target", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_KEEP_ON_SAME_OBJECT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap to Same Target", "Snap only to target that source was initially near (\"Face Nearest\" only)");
    prop = brna.def_property(srna, "use_snap_anim", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_anim"), SCE_SNAP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap", "Enable snapping when transforming keyframes");
    brna.def_property_ui_icon(prop, ICON_SNAP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_driver", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_driver"), SCE_SNAP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap", "Enable snapping when transforming keys in the Driver Editor");
    brna.def_property_ui_icon(prop, ICON_SNAP_OFF, 1);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_time_absolute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_anim"), SCE_SNAP_ABS_TIME_STEP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Absolute Time Snap", "Absolute time alignment when transforming keyframes");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_driver_absolute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_driver"), SCE_SNAP_ABS_TIME_STEP as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Absolute Snap", "Snap to full values");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_anim_element", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("snap_anim_mode"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_snap_animation_element_items);
    brna.def_property_ui_text(prop, "Snap Animation Element", "Type of element to snap to");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_playhead", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag_playhead"), SCE_SNAP as i64);
    brna.def_property_ui_icon(prop, ICON_PLAYHEAD_SNAP_OFF, 1);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Use Snapping", "Snap playhead when scrubbing");
    brna.def_property_boolean_default(prop, false);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_playhead_element", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("snap_playhead_mode"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, rna_enum_snap_playhead_element_items);
    brna.def_property_ui_text(prop, "Snap Playhead Element", "Type of element to snap to");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_playhead_frame_step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("snap_step_frames"));
    brna.def_property_range(prop, 1.0, 32768.0);
    brna.def_property_ui_text(prop, "Frame Step", "At which interval to snap to frames");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_playhead_second_step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("snap_step_seconds"));
    brna.def_property_ui_text(prop, "Second Step", "At which interval to snap to seconds");
    brna.def_property_range(prop, 1.0, 32768.0);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "playhead_snap_distance", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("playhead_snap_distance"));
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Snap Distance", "Maximum distance for snapping in pixels");
    prop = brna.def_property(srna, "snap_uv_element", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("snap_uv_mode"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY | PROP_ENUM_FLAG);
    brna.def_property_enum_funcs(prop, None, Some("rna_ToolSettings_snap_uv_mode_set"), None);
    brna.def_property_enum_items(prop, snap_uv_element_items);
    brna.def_property_ui_text(prop, "Snap UV Element", "Type of element to snap to");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_target", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("snap_target"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_snap_source_items);
    brna.def_property_ui_text(prop, "Snap Target", "Which part to snap onto the target");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_peel_object", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_PEEL_OBJECT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap Peel Object", "Consider objects as whole when finding volume center");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_backface_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_BACKFACE_CULLING as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Backface Culling", "Exclude back facing geometry from snapping");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_self", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("snap_flag"), SCE_SNAP_NOT_TO_ACTIVE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap onto Active", "Snap onto itself only if enabled (edit mode only)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_TO_INCLUDE_EDITED as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap onto Edited", "Snap onto non-active objects in edit mode (edit mode only)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_nonedit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_TO_INCLUDE_NONEDITED as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap onto Non-edited", "Snap onto objects not in edit mode (edit mode only)");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_selectable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SCE_SNAP_TO_ONLY_SELECTABLE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Snap onto Selectable Only", "Snap only onto objects that are selectable");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_translate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_transform_mode_flag"), SCE_SNAP_TRANSFORM_MODE_TRANSLATE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Use Snap for Translation", "Move is affected by snapping settings");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_rotate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_transform_mode_flag"), SCE_SNAP_TRANSFORM_MODE_ROTATE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Use Snap for Rotation", "Rotate is affected by the snapping settings");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_snap_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_transform_mode_flag"), SCE_SNAP_TRANSFORM_MODE_SCALE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Use Snap for Scale", "Scale is affected by snapping settings");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "plane_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("plane_axis"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_enum_default(prop, 2);
    brna.def_property_ui_text(prop, "Plane Axis", "The axis used for placing the base region");
    prop = brna.def_property(srna, "plane_axis_auto", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_plane_axis_auto"), 1);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Auto Axis", "Select the closest axis when placing objects (surface overrides)");
    prop = brna.def_property(srna, "plane_depth", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("plane_depth"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, plane_depth_items);
    brna.def_property_enum_default(prop, V3D_PLACE_DEPTH_SURFACE);
    brna.def_property_ui_text(prop, "Position", "The initial depth used when placing the cursor");
    prop = brna.def_property(srna, "plane_orientation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("plane_orient"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, plane_orientation_items);
    brna.def_property_enum_default(prop, V3D_PLACE_ORIENT_SURFACE);
    brna.def_property_ui_text(prop, "Orientation", "The initial depth used when placing the cursor");
    prop = brna.def_property(srna, "snap_elements_tool", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("snap_mode_tools"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, snap_to_items);
    brna.def_property_enum_default(prop, SCE_SNAP_TO_GEOM);
    brna.def_property_ui_text(prop, "Snap to", "The target to use while snapping");
    prop = brna.def_property(srna, "use_gpencil_draw_additive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_flags"), GP_TOOL_FLAG_RETAIN_LAST as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Use Additive Drawing", "When creating new frames, the strokes from the previous/active frame are included as the basis for the new one");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_gpencil_draw_onback", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_flags"), GP_TOOL_FLAG_PAINT_ONBACK as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Draw Strokes on Back", "New strokes are drawn below of all strokes in the layer");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_gpencil_thumbnail_list", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gpencil_flags"), GP_TOOL_FLAG_THUMBNAIL_LIST as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Compact List", "Show compact list of colors instead of thumbnails");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_gpencil_weight_data_add", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_flags"), GP_TOOL_FLAG_CREATE_WEIGHTS as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Add weight data for new strokes", "Weight data for new strokes is added according to the current vertex group and weight. If no vertex group selected, weight is not added.");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "use_gpencil_automerge_strokes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_flags"), GP_TOOL_FLAG_AUTOMERGE_STROKE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_icon(prop, ICON_AUTOMERGE_OFF, 1);
    brna.def_property_ui_text(prop, "Automerge", "Join the last drawn stroke with previous strokes in the active layer by distance");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "gpencil_sculpt", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_sculpt"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_struct_type(prop, "GPencilSculptSettings");
    brna.def_property_ui_text(prop, "Grease Pencil Sculpt", "Settings for stroke sculpting tools and brushes");
    prop = brna.def_property(srna, "gpencil_interpolate", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gp_interpolate"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_struct_type(prop, "GPencilInterpolateSettings");
    brna.def_property_ui_text(prop, "Grease Pencil Interpolate", "Settings for Grease Pencil interpolation tools");
    prop = brna.def_property(srna, "gpencil_stroke_placement_view3d", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("gpencil_v3d_align"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, gpencil_stroke_placement_items);
    brna.def_property_ui_text(prop, "Stroke Placement (3D View)", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "gpencil_stroke_snap_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("gpencil_v3d_align"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, gpencil_stroke_snap_items);
    brna.def_property_ui_text(prop, "Stroke Snap", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "gpencil_surface_offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("gpencil_surface_offset"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Surface Offset", "Offset along the normal when drawing on surfaces");
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_float_default(prop, 0.15);
    prop = brna.def_property(srna, "use_gpencil_project_only_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_v3d_align"), -128);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Project Onto Selected", "Project the strokes only onto selected objects");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "gpencil_selectmode_edit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpencil_selectmode_edit"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_grease_pencil_selectmode_items);
    brna.def_property_ui_text(prop, "Select Mode", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_select_mask_point", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_selectmode_sculpt"), GP_SCULPT_MASK_SELECTMODE_POINT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Selection Mask", "Only sculpt selected stroke points");
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_POINTS, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Gpencil_mask_point_update"));
    prop = brna.def_property(srna, "use_gpencil_select_mask_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_selectmode_sculpt"), GP_SCULPT_MASK_SELECTMODE_STROKE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Selection Mask", "Only sculpt selected strokes");
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Gpencil_mask_stroke_update"));
    prop = brna.def_property(srna, "use_gpencil_select_mask_segment", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_selectmode_sculpt"), GP_SCULPT_MASK_SELECTMODE_SEGMENT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Selection Mask", "Only sculpt selected stroke points between other strokes");
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_BETWEEN_STROKES, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Gpencil_mask_segment_update"));
    prop = brna.def_property(srna, "use_gpencil_vertex_select_mask_point", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_selectmode_vertex"), GP_VERTEX_MASK_SELECTMODE_POINT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Selection Mask", "Only paint selected stroke points");
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_POINTS, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Gpencil_vertex_mask_point_update"));
    prop = brna.def_property(srna, "use_gpencil_vertex_select_mask_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_selectmode_vertex"), GP_VERTEX_MASK_SELECTMODE_STROKE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Selection Mask", "Only paint selected strokes");
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Gpencil_vertex_mask_stroke_update"));
    prop = brna.def_property(srna, "use_gpencil_vertex_select_mask_segment", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_selectmode_vertex"), GP_VERTEX_MASK_SELECTMODE_SEGMENT as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Selection Mask", "Only paint selected stroke points between other strokes");
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_BETWEEN_STROKES, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_Gpencil_vertex_mask_segment_update"));
    prop = brna.def_property(srna, "use_grease_pencil_multi_frame_editing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpencil_flags"), GP_USE_MULTI_FRAME_EDITING as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Multi-frame Editing", "Enable multi-frame editing");
    brna.def_property_ui_icon(prop, ICON_GP_MULTIFRAME_EDITING, 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_all_grease_pencil_update"));
    prop = brna.def_property(srna, "annotation_stroke_placement_view2d", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("gpencil_v2d_align"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, annotation_stroke_placement_view2d_items);
    brna.def_property_ui_text(prop, "Stroke Placement (2D View)", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "annotation_stroke_placement_view3d", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("annotate_v3d_align"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, annotation_stroke_placement_view3d_items);
    brna.def_property_enum_default(prop, GP_PROJECT_VIEWSPACE | GP_PROJECT_CURSOR);
    brna.def_property_ui_text(prop, "Annotation Stroke Placement (3D View)", "How annotation strokes are orientated in 3D space");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "use_annotation_stroke_endpoints", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("annotate_v3d_align"), GP_PROJECT_DEPTH_STROKE_ENDPOINTS as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Only Endpoints", "Only use the first and last parts of the stroke for snapping");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "use_annotation_project_only_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("annotate_v3d_align"), -128);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Project Onto Selected", "Project the strokes only onto selected objects");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "annotation_thickness", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("annotate_thickness"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_text(prop, "Annotation Stroke Thickness", "Thickness of annotation strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "use_keyframe_insert_auto", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("autokey_mode"), AUTOKEY_ON as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Auto Keying", "Automatically insert keyframes on modified properties");
    brna.def_property_ui_icon(prop, ICON_RECORD_OFF, 1);
    brna.def_property_update(prop, NC_ANIMATION | ND_KEYFRAME_AUTO, None);
    prop = brna.def_property(srna, "auto_keying_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("autokey_mode"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, auto_key_items);
    brna.def_property_ui_text(prop, "Auto-Keying Mode", "Can add additional constraints on when auto keying can insert keyframes");
    prop = brna.def_property(srna, "use_record_with_nla", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), AUTOKEY_FLAG_LAYERED_RECORD as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Layered", "Add a new NLA Track + Strip for every loop/pass made over the animation to allow non-destructive tweaking");
    prop = brna.def_property(srna, "use_keyframe_insert_keyingset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), AUTOKEY_FLAG_ONLYKEYINGSET as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Auto Keyframe Insert Keying Set", "Automatic keyframe insertion using active Keying Set only");
    brna.def_property_ui_icon(prop, ICON_KEYINGSET, 0);
    prop = brna.def_property(srna, "use_keyframe_cycle_aware", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), KEYING_FLAG_CYCLEAWARE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Cycle-Aware Keying", "For channels with cyclic extrapolation, keyframe insertion is automatically remapped inside the cycle time range, and keeps ends in sync. Curves newly added to actions with a Manual Frame Range and Cyclic Animation are automatically made cyclic.");
    prop = brna.def_property(srna, "keyframe_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("keyframe_type"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_items(prop, rna_enum_beztriple_keyframe_type_items);
    brna.def_property_ui_text(prop, "New Keyframe Type", "Type of keyframes to create when inserting keyframes");
    brna.def_property_translation_context(prop, Some("Action"));
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "anim_mirror_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, None, None, None);
    brna.def_property_ui_text(prop, "Mirror Object", "Object to mirror over. Leave empty and name a bone to always mirror over that bone of the active armature");
    prop = brna.def_property(srna, "anim_mirror_bone", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_ui_text(prop, "Mirror Bone", "Bone to use for the mirroring");
    prop = brna.def_property(srna, "anim_relative_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, None, None, None);
    brna.def_property_ui_text(prop, "Relative Object", "Object to which matrices are made relative");
    prop = brna.def_property(srna, "anim_fix_to_cam_use_loc", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("fix_to_cam_flag"), FIX_TO_CAM_FLAG_USE_LOC as i64);
    brna.def_property_ui_text(prop, "Use Location for Camera Fix", "Create location keys when fixing to the scene camera");
    prop = brna.def_property(srna, "anim_fix_to_cam_use_rot", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("fix_to_cam_flag"), FIX_TO_CAM_FLAG_USE_ROT as i64);
    brna.def_property_ui_text(prop, "Use Rotation for Camera Fix", "Create rotation keys when fixing to the scene camera");
    prop = brna.def_property(srna, "anim_fix_to_cam_use_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("fix_to_cam_flag"), FIX_TO_CAM_FLAG_USE_SCALE as i64);
    brna.def_property_ui_text(prop, "Use Scale for Camera Fix", "Create scale keys when fixing to the scene camera");
    prop = brna.def_property(srna, "uv_select_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("uv_selectmode"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY | PROP_FORCE_UNDO);
    brna.def_property_enum_items(prop, rna_enum_mesh_select_mode_uv_items);
    brna.def_property_ui_text(prop, "UV Selection Mode", "UV selection and display mode");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_Scene_uv_select_mode_update"));
    prop = brna.def_property(srna, "uv_sticky_select_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("uv_sticky"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY | PROP_FORCE_UNDO);
    brna.def_property_enum_items(prop, uv_sticky_mode_items);
    brna.def_property_ui_text(prop, "Sticky Selection Mode", "Method for extending UV vertex selection");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_Scene_uv_sticky_select_mode_update"));
    prop = brna.def_property(srna, "use_uv_select_sync", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uv_flag"), UV_FLAG_SELECT_SYNC as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY | PROP_FORCE_UNDO);
    brna.def_property_ui_text(prop, "UV Sync Selection", "Keep UV and edit mode mesh selection in sync");
    brna.def_property_ui_icon(prop, ICON_UV_SYNC_SELECT, 0);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_Scene_uv_select_sync_update"));
    prop = brna.def_property(srna, "use_uv_select_island", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uv_flag"), UV_FLAG_SELECT_ISLAND as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY | PROP_FORCE_UNDO);
    brna.def_property_ui_text(prop, "UV Island Selection", "Island selection");
    brna.def_property_ui_icon(prop, ICON_UV_ISLANDSEL, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_uv_local_view", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uv_flag"), UV_FLAG_SHOW_SAME_IMAGE as i64);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "UV Local View", "Display only faces with the currently displayed image assigned");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "use_uv_custom_region", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uv_flag"), UV_FLAG_CUSTOM_REGION as i64);
    brna.def_property_flag(prop, PROP_SKIP_SAVE);
    brna.def_property_ui_text(prop, "UV Custom Region", "Custom defined region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "mesh_select_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("selectmode"), 1 << 0, 3);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY | PROP_FORCE_UNDO);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Scene_editmesh_select_mode_set"));
    brna.def_property_ui_text(prop, "Mesh Selection Mode", "Which mesh elements selection works on");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_Scene_editmesh_select_mode_update"));
    prop = brna.def_property(srna, "vertex_group_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("vgroup_weight"));
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Vertex Group Weight", "Weight to assign in vertex groups");
    prop = brna.def_property(srna, "use_edge_path_live_unwrap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_mode_live_unwrap"), 1);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_ui_text(prop, "Live Unwrap", "Changing edge seams recalculates UV unwrap");
    prop = brna.def_property(srna, "normal_vector", PROP_FLOAT, PROP_XYZ);
    brna.def_property_ui_text(prop, "Normal Vector", "Normal vector used to copy, add or multiply");
    brna.def_property_ui_range(prop, -10000.0, 10000.0, 1.0, 3);
    prop = brna.def_property(srna, "curve_paint_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "CurvePaintSettings");
    brna.def_property_ui_text(prop, "Curve Paint Settings", "");
    prop = brna.def_property(srna, "statvis", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "MeshStatVis");
    brna.def_property_ui_text(prop, "Mesh Statistics Visualization", "");
    prop = brna.def_property(srna, "custom_bevel_profile_preset", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("custom_bevel_profile_preset"));
    brna.def_property_struct_type(prop, "CurveProfile");
    brna.def_property_ui_text(prop, "Curve Profile Widget", "Used for defining a profile's path");
    prop = brna.def_property(srna, "sequencer_tool_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SequencerToolSettings");
    brna.def_property_ui_text(prop, "Sequencer Tool Settings", "");
}

fn rna_def_sequencer_tool_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static pivot_points: &[EnumPropertyItem] = &[
        item(V3D_AROUND_CENTER_BOUNDS, "CENTER", ICON_PIVOT_BOUNDBOX, "Bounding Box Center", ""),
        item(V3D_AROUND_CENTER_MEDIAN, "MEDIAN", ICON_PIVOT_MEDIAN, "Median Point", ""),
        item(V3D_AROUND_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "2D Cursor", "Pivot around the 2D cursor"),
        item(V3D_AROUND_LOCAL_ORIGINS, "INDIVIDUAL_ORIGINS", ICON_PIVOT_INDIVIDUAL, "Individual Origins", "Pivot around each selected island's own median point"),
    ];
    srna = brna.def_struct("SequencerToolSettings", None);
    brna.def_struct_path_func(srna, Some("rna_SequencerToolSettings_path"));
    brna.def_struct_ui_text(srna, "Sequencer Tool Settings", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "fit_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_strip_scale_method_items);
    brna.def_property_ui_text(prop, "Fit Method", "Scale fit method");
    prop = brna.def_property(srna, "snap_to_current_frame", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_CURRENT_FRAME as i64);
    brna.def_property_ui_text(prop, "Current Frame", "Snap to current frame");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_hold_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_STRIP_HOLD as i64);
    brna.def_property_ui_text(prop, "Holds", "Snap to underlying strip content start and end in cases where the strip length extends beyond this range, producing holds");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_MARKERS as i64);
    brna.def_property_ui_text(prop, "Markers", "Snap to markers");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_retiming_keys", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_RETIMING as i64);
    brna.def_property_ui_text(prop, "Retiming Keys", "Snap to retiming keys");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_frame_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_FRAME_RANGE as i64);
    brna.def_property_ui_text(prop, "Frame Range", "Snap to preview or scene start and end frame");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_borders", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_PREVIEW_BORDERS as i64);
    brna.def_property_ui_text(prop, "Borders", "Snap to preview borders");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_PREVIEW_CENTER as i64);
    brna.def_property_ui_text(prop, "Center", "Snap to preview center");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_to_strips_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_mode"), SEQ_SNAP_TO_STRIPS_PREVIEW as i64);
    brna.def_property_ui_text(prop, "Other Strips", "Snap to borders and origins of deselected, visible strips");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "snap_ignore_muted", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SEQ_SNAP_IGNORE_MUTED as i64);
    brna.def_property_ui_text(prop, "Ignore Muted Strips", "Don't snap to hidden strips");
    prop = brna.def_property(srna, "snap_ignore_sound", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SEQ_SNAP_IGNORE_SOUND as i64);
    brna.def_property_ui_text(prop, "Ignore Sound Strips", "Don't snap to sound strips");
    prop = brna.def_property(srna, "use_snap_current_frame_to_strips", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SEQ_SNAP_CURRENT_FRAME_TO_STRIPS as i64);
    brna.def_property_ui_text(prop, "Snap Current Frame to Strips", "Snap current frame to strip start or end");
    prop = brna.def_property(srna, "snap_to_all_channels", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("snap_flag"), SEQ_SNAP_TO_ALL_CHANNEL_STRIPS as i64);
    brna.def_property_ui_text(prop, "All Channels", "Allow snapping to any channel. If disabled, only snap to strips currently on the same channel as transformed strips");
    prop = brna.def_property(srna, "snap_distance", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("snap_distance"));
    brna.def_property_int_default(prop, 15);
    brna.def_property_ui_range(prop, 0.0, 50.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Snapping Distance", "Maximum distance for snapping in pixels");
    prop = brna.def_property(srna, "overlap_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_strip_overlap_mode_items);
    brna.def_property_ui_text(prop, "Overlap Mode", "How to resolve overlap after transformation");
    prop = brna.def_property(srna, "ripple_all_channels", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ripple_flag"), SEQ_RIPPLE_ALL_CHANNELS as i64);
    brna.def_property_ui_text(prop, "All Channels", "Ripple strips on other channels too, else only strips on the same channels as the edited strips");
    prop = brna.def_property(srna, "ripple_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ripple_flag"), SEQ_RIPPLE_MARKERS as i64);
    brna.def_property_ui_text(prop, "Markers", "Ripple markers along with strips");
    prop = brna.def_property(srna, "ripple_clear_ranges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ripple_flag"), SEQ_RIPPLE_CLEAR_RANGES as i64);
    brna.def_property_ui_text(prop, "Clear Ranges", "Delete strip contents inside the removed ranges on rippled channels so later strips close the full gap, else ripple later strips only as far as they can");
    prop = brna.def_property(srna, "ripple_insert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ripple_flag"), SEQ_RIPPLE_INSERT as i64);
    brna.def_property_ui_text(prop, "Insert", "Split strips at the leftmost edited handle and push the remainder aside, else ripple only as far as needed to resolve the overlap");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "pivot_point", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, pivot_points);
    brna.def_property_ui_text(prop, "Pivot Point", "Rotation or scaling pivot point");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
}

fn rna_def_curve_paint_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CurvePaintSettings", None);
    brna.def_struct_path_func(srna, Some("rna_CurvePaintSettings_path"));
    brna.def_struct_ui_text(srna, "Curve Paint Settings", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    static curve_type_items: &[EnumPropertyItem] = &[
        item(CU_POLY, "POLY", 0, "Poly", ""),
        item(CU_BEZIER, "BEZIER", 0, "Bézier", ""),
    ];
    prop = brna.def_property(srna, "curve_type", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_sdna(prop, None, Some("curve_type"));
    brna.def_property_enum_items(prop, curve_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of curve to use for new strokes");
    prop = brna.def_property(srna, "use_corners_detect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CURVE_PAINT_FLAG_CORNERS_DETECT as i64);
    brna.def_property_ui_text(prop, "Detect Corners", "Detect corners and use non-aligned handles");
    prop = brna.def_property(srna, "use_pressure_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CURVE_PAINT_FLAG_PRESSURE_RADIUS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Map tablet pressure to curve radius");
    prop = brna.def_property(srna, "use_stroke_endpoints", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CURVE_PAINT_FLAG_DEPTH_STROKE_ENDPOINTS as i64);
    brna.def_property_ui_text(prop, "Only First", "Use the start of the stroke for the depth");
    prop = brna.def_property(srna, "use_offset_absolute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CURVE_PAINT_FLAG_DEPTH_STROKE_OFFSET_ABS as i64);
    brna.def_property_ui_text(prop, "Absolute Offset", "Apply a fixed offset (don't scale by the radius)");
    prop = brna.def_property(srna, "use_project_only_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CURVE_PAINT_FLAG_DEPTH_ONLY_SELECTED as i64);
    brna.def_property_ui_text(prop, "Project Onto Selected", "Project the strokes only onto selected objects");
    prop = brna.def_property(srna, "error_threshold", PROP_INT, PROP_PIXEL);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Tolerance", "Allow deviation for a smoother, less precise line");
    prop = brna.def_property(srna, "fit_method", PROP_ENUM, PROP_PIXEL);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_sdna(prop, None, Some("fit_method"));
    brna.def_property_enum_items(prop, rna_enum_curve_fit_method_items);
    brna.def_property_ui_text(prop, "Method", "Curve fitting method");
    prop = brna.def_property(srna, "corner_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 0.0, M_PI);
    brna.def_property_ui_text(prop, "Corner Angle", "Angles above this are considered corners");
    prop = brna.def_property(srna, "radius_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Radius Min", "Minimum radius when the minimum pressure is applied (also the minimum when tapering)");
    prop = brna.def_property(srna, "radius_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Radius Max", "Radius to use when the maximum pressure is applied (or when a tablet isn't used)");
    prop = brna.def_property(srna, "radius_taper_start", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Radius Min", "Taper factor for the radius of each point along the curve");
    prop = brna.def_property(srna, "radius_taper_end", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Radius Max", "Taper factor for the radius of each point along the curve");
    prop = brna.def_property(srna, "surface_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Offset", "Offset the stroke from the surface");
    static depth_mode_items: &[EnumPropertyItem] = &[
        item(CURVE_PAINT_PROJECT_CURSOR, "CURSOR", 0, "Cursor", ""),
        item(CURVE_PAINT_PROJECT_SURFACE, "SURFACE", 0, "Surface", ""),
    ];
    prop = brna.def_property(srna, "depth_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_sdna(prop, None, Some("depth_mode"));
    brna.def_property_enum_items(prop, depth_mode_items);
    brna.def_property_ui_text(prop, "Depth", "Method of projecting depth");
    static surface_plane_items: &[EnumPropertyItem] = &[
        item(CURVE_PAINT_SURFACE_PLANE_NORMAL_VIEW, "NORMAL_VIEW", 0, "Normal to Surface", "Draw in a plane perpendicular to the surface"),
        item(CURVE_PAINT_SURFACE_PLANE_NORMAL_SURFACE, "NORMAL_SURFACE", 0, "Tangent to Surface", "Draw in the surface plane"),
        item(CURVE_PAINT_SURFACE_PLANE_VIEW, "VIEW", 0, "View", "Draw in a plane aligned to the viewport"),
    ];
    prop = brna.def_property(srna, "surface_plane", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_DEG_SYNC_ONLY);
    brna.def_property_enum_sdna(prop, None, Some("surface_plane"));
    brna.def_property_enum_items(prop, surface_plane_items);
    brna.def_property_ui_text(prop, "Plane", "Plane for projected stroke");
}

fn rna_def_statvis(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static stat_type: &[EnumPropertyItem] = &[
        item(SCE_STATVIS_OVERHANG, "OVERHANG", 0, "Overhang", ""),
        item(SCE_STATVIS_THICKNESS, "THICKNESS", 0, "Thickness", ""),
        item(SCE_STATVIS_INTERSECT, "INTERSECT", 0, "Intersect", ""),
        item(SCE_STATVIS_DISTORT, "DISTORT", 0, "Distortion", ""),
        item(SCE_STATVIS_SHARP, "SHARP", 0, "Sharp", ""),
    ];
    srna = brna.def_struct("MeshStatVis", None);
    brna.def_struct_path_func(srna, Some("rna_MeshStatVis_path"));
    brna.def_struct_ui_text(srna, "Mesh Visualize Statistics", "");
    brna.def_struct_clear_flag(srna, STRUCT_UNDO);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, stat_type);
    brna.def_property_ui_text(prop, "Type", "Type of data to visualize/check");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "overhang_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("overhang_min"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0, 3.1415927, 10.0, 3);
    brna.def_property_ui_text(prop, "Overhang Min", "Minimum angle to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "overhang_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("overhang_max"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0, 3.1415927, 10.0, 3);
    brna.def_property_ui_text(prop, "Overhang Max", "Maximum angle to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "overhang_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("overhang_axis"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_ui_text(prop, "Axis", "");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "thickness_min", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("thickness_min"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Thickness Min", "Minimum for measuring thickness");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "thickness_max", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("thickness_max"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Thickness Max", "Maximum for measuring thickness");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "thickness_samples", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("thickness_samples"));
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_text(prop, "Samples", "Number of samples to test per face");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "distort_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("distort_min"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0, 3.1415927, 10.0, 3);
    brna.def_property_ui_text(prop, "Distort Min", "Minimum angle to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "distort_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("distort_max"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0, 3.1415927, 10.0, 3);
    brna.def_property_ui_text(prop, "Distort Max", "Maximum angle to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "sharp_min", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("sharp_min"));
    brna.def_property_range(prop, -3.1415927, 3.1415927);
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, 3);
    brna.def_property_ui_text(prop, "Sharpness Min", "Minimum angle to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
    prop = brna.def_property(srna, "sharp_max", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("sharp_max"));
    brna.def_property_range(prop, -3.1415927, 3.1415927);
    brna.def_property_ui_range(prop, -3.1415927, 3.1415927, 10.0, 3);
    brna.def_property_ui_text(prop, "Sharpness Max", "Maximum angle to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_EditMesh_update"));
}

fn rna_def_unit_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static unit_systems: &[EnumPropertyItem] = &[
        item(USER_UNIT_NONE, "NONE", 0, "None", ""),
        item(USER_UNIT_METRIC, "METRIC", 0, "Metric", ""),
        item(USER_UNIT_IMPERIAL, "IMPERIAL", 0, "Imperial", ""),
    ];
    static rotation_units: &[EnumPropertyItem] = &[
        item(0, "DEGREES", 0, "Degrees", "Use degrees for measuring angles and rotations"),
        item(USER_UNIT_ROT_RADIANS, "RADIANS", 0, "Radians", ""),
    ];
    srna = brna.def_struct("UnitSettings", None);
    brna.def_struct_ui_text(srna, "Unit Settings", "");
    brna.def_struct_nested(srna, "Scene");
    brna.def_struct_path_func(srna, Some("rna_UnitSettings_path"));
    prop = brna.def_property(srna, "system", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, unit_systems);
    brna.def_property_ui_text(prop, "Unit System", "The unit system to use for user interface controls");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_UnitSettings_system_update"));
    prop = brna.def_property(srna, "system_rotation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rotation_units);
    brna.def_property_ui_text(prop, "Rotation Units", "Unit to use for displaying/editing rotation values");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "scale_length", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Unit Scale", "Scale to use when converting between Blender units and dimensions. When working at microscopic or astronomical scale, a small or large unit scale respectively can be used to avoid numerical precision problems");
    brna.def_property_range(prop, 1e-9, 1000000000.0);
    brna.def_property_ui_range(prop, 0.001, 100.0, 0.1, 6);
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "use_separate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_UNIT_OPT_SPLIT as i64);
    brna.def_property_ui_text(prop, "Separate Units", "Display units in pairs (e.g. 1m 0cm)");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "length_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_UnitSettings_length_unit_itemf"));
    brna.def_property_ui_text(prop, "Length Unit", "Unit that will be used to display length values");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "mass_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_UnitSettings_mass_unit_itemf"));
    brna.def_property_ui_text(prop, "Mass Unit", "Unit that will be used to display mass values");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "time_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_UnitSettings_time_unit_itemf"));
    brna.def_property_ui_text(prop, "Time Unit", "Unit that will be used to display time values");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "temperature_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_UnitSettings_temperature_unit_itemf"));
    brna.def_property_ui_text(prop, "Temperature Unit", "Unit that will be used to display temperature values");
    brna.def_property_update(prop, NC_WINDOW, None);
}

fn rna_def_view_layer_eevee(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ViewLayerEEVEE", None);
    brna.def_struct_path_func(srna, Some("rna_ViewLayerEEVEE_path"));
    brna.def_struct_ui_text(srna, "EEVEE Settings", "View Layer settings for EEVEE");
    prop = brna.def_property(srna, "use_pass_volume_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("render_passes"), EEVEE_RENDER_PASS_VOLUME_LIGHT as i64);
    brna.def_property_ui_text(prop, "Volume Light", "Deliver volume direct light pass");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    prop = brna.def_property(srna, "use_pass_bloom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("render_passes"), 0);
    brna.def_property_ui_text(prop, "Bloom", "Deliver bloom pass (deprecated)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    prop = brna.def_property(srna, "use_pass_transparent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("render_passes"), EEVEE_RENDER_PASS_TRANSPARENT as i64);
    brna.def_property_ui_text(prop, "Transparent", "Deliver alpha blended surfaces in a separate pass");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    prop = brna.def_property(srna, "ambient_occlusion_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Distance", "Distance of object that contribute to the ambient occlusion effect");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "denoising_store_passes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("denoising_pass_flags"), EEVEE_DENOISING_PASS_STORE as i64);
    brna.def_property_ui_text(prop, "Denoising Data", "Deliver denoising passes");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    prop = brna.def_property(srna, "denoising_pass_use_albedo_roughness_weighting", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("denoising_pass_flags"), EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING as i64);
    brna.def_property_ui_text(prop, "Denoising Pass Albedo Roughness Weighting", "Use roughness-based weighting of the albedo for the denoising feature passes");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
}

fn rna_def_view_layer_aovs(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "AOVs");
    srna = brna.def_struct("AOVs", None);
    brna.def_struct_sdna(srna, "ViewLayer");
    brna.def_struct_ui_text(srna, "List of AOVs", "Collection of AOVs");
    func = brna.def_function(srna, "add", Some("BKE_view_layer_add_aov"));
    parm = brna.def_pointer(func, "aov", "AOV", "", "Newly created AOV");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_ViewLayer_remove_aov"));
    parm = brna.def_pointer(func, "aov", "AOV", "", "AOV to remove");
    brna.def_function_ui_description(func, "Remove an AOV");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_view_layer_aov(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AOV", None);
    brna.def_struct_sdna(srna, "ViewLayerAOV");
    brna.def_struct_ui_text(srna, "Shader AOV", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Name", "Name of the AOV");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), AOV_CONFLICT as i64);
    brna.def_property_ui_text(prop, "Valid", "Is the name of the AOV conflicting");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_view_layer_aov_type_items);
    brna.def_property_enum_default(prop, AOV_TYPE_COLOR);
    brna.def_property_ui_text(prop, "Type", "Data type of the AOV");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
}

fn rna_def_view_layer_lightgroups(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "Lightgroups");
    srna = brna.def_struct("Lightgroups", None);
    brna.def_struct_sdna(srna, "ViewLayer");
    brna.def_struct_ui_text(srna, "List of Lightgroups", "Collection of Lightgroups");
    func = brna.def_function(srna, "add", Some("BKE_view_layer_add_lightgroup"));
    parm = brna.def_pointer(func, "lightgroup", "Lightgroup", "", "Newly created Lightgroup");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of newly created lightgroup");
    func = brna.def_function(srna, "remove", Some("BKE_view_layer_remove_lightgroup"));
    parm = brna.def_pointer(func, "lightgroup", "Lightgroup", "", "Lightgroup to remove");
    brna.def_function_ui_description(func, "Remove given light group");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_view_layer_lightgroup(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Lightgroup", None);
    brna.def_struct_sdna(srna, "ViewLayerLightgroup");
    brna.def_struct_ui_text(srna, "Light Group", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_string_funcs(prop, Some("rna_ViewLayerLightgroup_name_get"), Some("rna_ViewLayerLightgroup_name_length"), Some("rna_ViewLayerLightgroup_name_set"));
    brna.def_property_ui_text(prop, "Name", "Name of the Lightgroup");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    brna.def_struct_name_property(srna, prop);
}

pub fn rna_def_view_layer_common(brna: &mut BlenderRna, srna: StructId, scene: bool) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    if scene {
        brna.def_property_string_funcs(prop, None, None, Some("rna_ViewLayer_name_set"));
    } else {
        brna.def_property_string_sdna(prop, None, Some("name"));
    }
    brna.def_property_ui_text(prop, "Name", "View layer name");
    brna.def_struct_name_property(srna, prop);
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    if scene {
        prop = brna.def_property(srna, "material_override", PROP_POINTER, PROP_NONE);
        brna.def_property_pointer_sdna(prop, None, Some("mat_override"));
        brna.def_property_struct_type(prop, "Material");
        brna.def_property_flag(prop, PROP_EDITABLE);
        brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
        brna.def_property_ui_text(prop, "Material Override", "Material to override all other materials in this view layer");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_override_update"));
        prop = brna.def_property(srna, "world_override", PROP_POINTER, PROP_NONE);
        brna.def_property_pointer_sdna(prop, None, Some("world_override"));
        brna.def_property_struct_type(prop, "World");
        brna.def_property_flag(prop, PROP_EDITABLE);
        brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
        brna.def_property_ui_text(prop, "World Override", "Override world in this view layer");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_override_update"));
        prop = brna.def_property(srna, "samples", PROP_INT, PROP_UNSIGNED);
        brna.def_property_ui_text(prop, "Samples", "Override number of render samples for this view layer, 0 will use the scene setting");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
        prop = brna.def_property(srna, "pass_alpha_threshold", PROP_FLOAT, PROP_FACTOR);
        brna.def_property_ui_text(prop, "Alpha Threshold", "Z, Index, normal, UV and vector passes are only affected by surfaces with alpha transparency equal to or higher than this threshold");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
        prop = brna.def_property(srna, "eevee", PROP_POINTER, PROP_NONE);
        brna.def_property_flag(prop, PROP_NEVER_NULL);
        brna.def_property_struct_type(prop, "ViewLayerEEVEE");
        brna.def_property_ui_text(prop, "EEVEE Settings", "View layer settings for EEVEE");
        prop = brna.def_property(srna, "aovs", PROP_COLLECTION, PROP_NONE);
        brna.def_property_collection_sdna(prop, None, Some("aovs"), None);
        brna.def_property_struct_type(prop, "AOV");
        brna.def_property_ui_text(prop, "Shader AOV", "");
        rna_def_view_layer_aovs(brna, prop);
        prop = brna.def_property(srna, "active_aov", PROP_POINTER, PROP_NONE);
        brna.def_property_struct_type(prop, "AOV");
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
        brna.def_property_ui_text(prop, "Shader AOV", "Active AOV");
        prop = brna.def_property(srna, "active_aov_index", PROP_INT, PROP_UNSIGNED);
        brna.def_property_int_funcs(prop, Some("rna_ViewLayer_active_aov_index_get"), Some("rna_ViewLayer_active_aov_index_set"), Some("rna_ViewLayer_active_aov_index_range"));
        brna.def_property_ui_text(prop, "Active AOV Index", "Index of active AOV");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
        prop = brna.def_property(srna, "lightgroups", PROP_COLLECTION, PROP_NONE);
        brna.def_property_collection_sdna(prop, None, Some("lightgroups"), None);
        brna.def_property_struct_type(prop, "Lightgroup");
        brna.def_property_ui_text(prop, "Light Groups", "");
        rna_def_view_layer_lightgroups(brna, prop);
        prop = brna.def_property(srna, "active_lightgroup", PROP_POINTER, PROP_NONE);
        brna.def_property_struct_type(prop, "Lightgroup");
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
        brna.def_property_ui_text(prop, "Light Groups", "Active Lightgroup");
        prop = brna.def_property(srna, "active_lightgroup_index", PROP_INT, PROP_UNSIGNED);
        brna.def_property_int_funcs(prop, Some("rna_ViewLayer_active_lightgroup_index_get"), Some("rna_ViewLayer_active_lightgroup_index_set"), Some("rna_ViewLayer_active_lightgroup_index_range"));
        brna.def_property_ui_text(prop, "Active Lightgroup Index", "Index of active lightgroup");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
        prop = brna.def_property(srna, "use_pass_cryptomatte_object", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("cryptomatte_flag"), VIEW_LAYER_CRYPTOMATTE_OBJECT as i64);
        brna.def_property_ui_text(prop, "Cryptomatte Object", "Render cryptomatte object pass, for isolating objects in compositing");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
        prop = brna.def_property(srna, "use_pass_cryptomatte_material", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("cryptomatte_flag"), VIEW_LAYER_CRYPTOMATTE_MATERIAL as i64);
        brna.def_property_ui_text(prop, "Cryptomatte Material", "Render cryptomatte material pass, for isolating materials in compositing");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
        prop = brna.def_property(srna, "use_pass_cryptomatte_asset", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("cryptomatte_flag"), VIEW_LAYER_CRYPTOMATTE_ASSET as i64);
        brna.def_property_ui_text(prop, "Cryptomatte Asset", "Render cryptomatte asset pass, for isolating groups of objects with the same parent");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
        prop = brna.def_property(srna, "pass_cryptomatte_depth", PROP_INT, PROP_NONE);
        brna.def_property_int_sdna(prop, None, Some("cryptomatte_levels"));
        brna.def_property_range(prop, 2.0, 16.0);
        brna.def_property_ui_text(prop, "Cryptomatte Levels", "Sets how many unique objects can be distinguished per pixel");
        brna.def_property_ui_range(prop, 2.0, 16.0, 2.0, 0);
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
        prop = brna.def_property(srna, "use_pass_cryptomatte_accurate", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("cryptomatte_flag"), VIEW_LAYER_CRYPTOMATTE_ACCURATE as i64);
        brna.def_property_ui_text(prop, "Cryptomatte Accurate", "Generate a more accurate cryptomatte pass");
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    }
    prop = brna.def_property(srna, "use_solid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_SOLID as i64);
    brna.def_property_ui_text(prop, "Solid", "Render Solid faces in this Layer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_sky", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_SKY as i64);
    brna.def_property_ui_text(prop, "Sky", "Render Sky in this Layer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_ao", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_AO as i64);
    brna.def_property_ui_text(prop, "Ambient Occlusion", "Render Ambient Occlusion in this Layer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_strand", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_STRAND as i64);
    brna.def_property_ui_text(prop, "Strand", "Render Strands in this Layer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_volumes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_VOLUMES as i64);
    brna.def_property_ui_text(prop, "Volumes", "Render volumes in this Layer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_motion_blur", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_MOTION_BLUR as i64);
    brna.def_property_ui_text(prop, "Motion Blur", "Render motion blur in this Layer, if enabled in the scene");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("layflag"), SCE_LAY_GREASE_PENCIL as i64);
    brna.def_property_ui_text(prop, "Grease Pencil", "Render Grease Pencil on this layer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_combined", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_COMBINED as i64);
    brna.def_property_ui_text(prop, "Combined", "Deliver full combined RGBA buffer");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_DEPTH as i64);
    brna.def_property_ui_text(prop, "Depth", "Deliver depth values pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_vector", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_VECTOR as i64);
    brna.def_property_ui_text(prop, "Vector", "Deliver speed vector pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_position", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_POSITION as i64);
    brna.def_property_ui_text(prop, "Position", "Deliver position pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_normal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_NORMAL as i64);
    brna.def_property_ui_text(prop, "Normal", "Deliver normal pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_UV as i64);
    brna.def_property_ui_text(prop, "UV", "Deliver texture UV pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_mist", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_MIST as i64);
    brna.def_property_ui_text(prop, "Mist", "Deliver mist factor pass (0.0 to 1.0)");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_object_index", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_INDEXOB as i64);
    brna.def_property_ui_text(prop, "Object Index", "Deliver object index pass");
    brna.def_property_translation_context(prop, Some("Scene"));
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_material_index", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_INDEXMA as i64);
    brna.def_property_ui_text(prop, "Material Index", "Deliver material index pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_SHADOW as i64);
    brna.def_property_ui_text(prop, "Shadow", "Deliver shadow pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_ambient_occlusion", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_AO as i64);
    brna.def_property_ui_text(prop, "Ambient Occlusion", "Deliver Ambient Occlusion pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_emit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_EMIT as i64);
    brna.def_property_ui_text(prop, "Emission", "Deliver emission pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_environment", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_ENVIRONMENT as i64);
    brna.def_property_ui_text(prop, "Environment", "Deliver environment lighting pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_diffuse_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_DIFFUSE_DIRECT as i64);
    brna.def_property_ui_text(prop, "Diffuse Direct", "Deliver diffuse direct pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_diffuse_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_DIFFUSE_INDIRECT as i64);
    brna.def_property_ui_text(prop, "Diffuse Indirect", "Deliver diffuse indirect pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_diffuse_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_DIFFUSE_COLOR as i64);
    brna.def_property_ui_text(prop, "Diffuse Color", "Deliver diffuse color pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_glossy_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_GLOSSY_DIRECT as i64);
    brna.def_property_ui_text(prop, "Glossy Direct", "Deliver glossy direct pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_glossy_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_GLOSSY_INDIRECT as i64);
    brna.def_property_ui_text(prop, "Glossy Indirect", "Deliver glossy indirect pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_glossy_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_GLOSSY_COLOR as i64);
    brna.def_property_ui_text(prop, "Glossy Color", "Deliver glossy color pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_transmission_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_TRANSM_DIRECT as i64);
    brna.def_property_ui_text(prop, "Transmission Direct", "Deliver transmission direct pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_transmission_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_TRANSM_INDIRECT as i64);
    brna.def_property_ui_text(prop, "Transmission Indirect", "Deliver transmission indirect pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_transmission_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_TRANSM_COLOR as i64);
    brna.def_property_ui_text(prop, "Transmission Color", "Deliver transmission color pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_subsurface_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_SUBSURFACE_DIRECT as i64);
    brna.def_property_ui_text(prop, "Subsurface Direct", "Deliver subsurface direct pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_subsurface_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_SUBSURFACE_INDIRECT as i64);
    brna.def_property_ui_text(prop, "Subsurface Indirect", "Deliver subsurface indirect pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    prop = brna.def_property(srna, "use_pass_subsurface_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("passflag"), SCE_PASS_SUBSURFACE_COLOR as i64);
    brna.def_property_ui_text(prop, "Subsurface Color", "Deliver subsurface color pass");
    if scene {
        brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
}

fn rna_def_freestyle_modules(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "FreestyleModules");
    srna = brna.def_struct("FreestyleModules", None);
    brna.def_struct_sdna(srna, "FreestyleSettings");
    brna.def_struct_ui_text(srna, "Style Modules", "A list of style modules (to be applied from top to bottom)");
    func = brna.def_function(srna, "new", Some("rna_FreestyleSettings_module_add"));
    brna.def_function_ui_description(func, "Add a style module to scene render layer Freestyle settings");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "module", "FreestyleModuleSettings", "", "Newly created style module");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_FreestyleSettings_module_remove"));
    brna.def_function_ui_description(func, "Remove a style module from scene render layer Freestyle settings");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "module", "FreestyleModuleSettings", "", "Style module to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_freestyle_linesets(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "Linesets");
    srna = brna.def_struct("Linesets", None);
    brna.def_struct_sdna(srna, "FreestyleSettings");
    brna.def_struct_ui_text(srna, "Line Sets", "Line sets for associating lines and style parameters");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "FreestyleLineSet");
    brna.def_property_pointer_funcs(prop, Some("rna_FreestyleSettings_active_lineset_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Line Set", "Active line set being displayed");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_FreestyleSettings_active_lineset_index_get"), Some("rna_FreestyleSettings_active_lineset_index_set"), Some("rna_FreestyleSettings_active_lineset_index_range"));
    brna.def_property_ui_text(prop, "Active Line Set Index", "Index of active line set slot");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    func = brna.def_function(srna, "new", Some("rna_FreestyleSettings_lineset_add"));
    brna.def_function_ui_description(func, "Add a line set to scene render layer Freestyle settings");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID);
    parm = brna.def_string(func, "name", Some("LineSet"), 0, "", "New name for the line set (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "lineset", "FreestyleLineSet", "", "Newly created line set");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_FreestyleSettings_lineset_remove"));
    brna.def_function_ui_description(func, "Remove a line set from scene render layer Freestyle settings");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "lineset", "FreestyleLineSet", "", "Line set to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

pub fn rna_def_freestyle_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static edge_type_negation_items: &[EnumPropertyItem] = &[
        item(0, "INCLUSIVE", 0, "Inclusive", "Select feature edges satisfying the given edge type conditions"),
        item(FREESTYLE_LINESET_FE_NOT, "EXCLUSIVE", 0, "Exclusive", "Select feature edges not satisfying the given edge type conditions"),
    ];
    static edge_type_combination_items: &[EnumPropertyItem] = &[
        item(0, "OR", 0, "Logical OR", "Select feature edges satisfying at least one of edge type conditions"),
        item(FREESTYLE_LINESET_FE_AND, "AND", 0, "Logical AND", "Select feature edges satisfying all edge type conditions"),
    ];
    static collection_negation_items: &[EnumPropertyItem] = &[
        item(0, "INCLUSIVE", 0, "Inclusive", "Select feature edges belonging to some object in the group"),
        item(FREESTYLE_LINESET_GR_NOT, "EXCLUSIVE", 0, "Exclusive", "Select feature edges not belonging to any object in the group"),
    ];
    static face_mark_negation_items: &[EnumPropertyItem] = &[
        item(0, "INCLUSIVE", 0, "Inclusive", "Select feature edges satisfying the given face mark conditions"),
        item(FREESTYLE_LINESET_FM_NOT, "EXCLUSIVE", 0, "Exclusive", "Select feature edges not satisfying the given face mark conditions"),
    ];
    static face_mark_condition_items: &[EnumPropertyItem] = &[
        item(0, "ONE", 0, "One Face", "Select a feature edge if either of its adjacent faces is marked"),
        item(FREESTYLE_LINESET_FM_BOTH, "BOTH", 0, "Both Faces", "Select a feature edge if both of its adjacent faces are marked"),
    ];
    static freestyle_ui_mode_items: &[EnumPropertyItem] = &[
        item(FREESTYLE_CONTROL_SCRIPT_MODE, "SCRIPT", 0, "Python Scripting", "Advanced mode for using style modules written in Python"),
        item(FREESTYLE_CONTROL_EDITOR_MODE, "EDITOR", 0, "Parameter Editor", "Basic mode for interactive style parameter editing"),
    ];
    static visibility_items: &[EnumPropertyItem] = &[
        item(FREESTYLE_QI_VISIBLE, "VISIBLE", 0, "Visible", "Select visible feature edges"),
        item(FREESTYLE_QI_HIDDEN, "HIDDEN", 0, "Hidden", "Select hidden feature edges"),
        item(FREESTYLE_QI_RANGE, "RANGE", 0, "Quantitative Invisibility", "Select feature edges within a range of quantitative invisibility (QI) values"),
    ];
    srna = brna.def_struct("FreestyleLineSet", None);
    brna.def_struct_ui_text(srna, "Freestyle Line Set", "Line set for associating lines and style parameters");
    prop = brna.def_property(srna, "linestyle", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "FreestyleLineStyle");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_pointer_funcs(prop, Some("rna_FreestyleLineSet_linestyle_get"), Some("rna_FreestyleLineSet_linestyle_set"), None, None);
    brna.def_property_ui_text(prop, "Line Style", "Line style settings");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Line Set Name", "Line set name");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "show_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_LINESET_ENABLED as i64);
    brna.def_property_ui_text(prop, "Render", "Enable or disable this line set during stroke rendering");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_by_visibility", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("selection"), FREESTYLE_SEL_VISIBILITY as i64);
    brna.def_property_ui_text(prop, "Selection by Visibility", "Select feature edges based on visibility");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_by_edge_types", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("selection"), FREESTYLE_SEL_EDGE_TYPES as i64);
    brna.def_property_ui_text(prop, "Selection by Edge Types", "Select feature edges based on edge types");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_by_collection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("selection"), FREESTYLE_SEL_GROUP as i64);
    brna.def_property_ui_text(prop, "Selection by Collection", "Select feature edges based on a collection of objects");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_by_image_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("selection"), FREESTYLE_SEL_IMAGE_BORDER as i64);
    brna.def_property_ui_text(prop, "Selection by Image Border", "Select feature edges by image border (less memory consumption)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_by_face_marks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("selection"), FREESTYLE_SEL_FACE_MARK as i64);
    brna.def_property_ui_text(prop, "Selection by Face Marks", "Select feature edges by face marks");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "edge_type_negation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, edge_type_negation_items);
    brna.def_property_ui_text(prop, "Edge Type Negation", "Specify either inclusion or exclusion of feature edges selected by edge types");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "edge_type_combination", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, edge_type_combination_items);
    brna.def_property_ui_text(prop, "Edge Type Combination", "Specify a logical combination of selection conditions on feature edge types");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "collection", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("group"));
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Collection", "A collection of objects based on which feature edges are selected");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "collection_negation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, collection_negation_items);
    brna.def_property_ui_text(prop, "Collection Negation", "Specify either inclusion or exclusion of feature edges belonging to a collection of objects");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "face_mark_negation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, face_mark_negation_items);
    brna.def_property_ui_text(prop, "Face Mark Negation", "Specify either inclusion or exclusion of feature edges selected by face marks");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "face_mark_condition", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, face_mark_condition_items);
    brna.def_property_ui_text(prop, "Face Mark Condition", "Specify a feature edge selection condition based on face marks");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_silhouette", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_SILHOUETTE as i64);
    brna.def_property_ui_text(prop, "Silhouette", "Select silhouettes (edges at the boundary of visible and hidden faces)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_BORDER as i64);
    brna.def_property_ui_text(prop, "Border", "Select border edges (open mesh edges)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_crease", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_CREASE as i64);
    brna.def_property_ui_text(prop, "Crease", "Select crease edges (those between two faces making an angle smaller than the Crease Angle)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_ridge_valley", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_RIDGE_VALLEY as i64);
    brna.def_property_ui_text(prop, "Ridge & Valley", "Select ridges and valleys (boundary lines between convex and concave areas of surface)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_suggestive_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_SUGGESTIVE_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Suggestive Contour", "Select suggestive contours (almost silhouette/contour edges)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_material_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_MATERIAL_BOUNDARY as i64);
    brna.def_property_ui_text(prop, "Material Boundary", "Select edges at material boundaries");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Contour", "Select contours (outer silhouettes of each object)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_external_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_EXTERNAL_CONTOUR as i64);
    brna.def_property_ui_text(prop, "External Contour", "Select external contours (outer silhouettes of occluding and occluded objects)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "select_edge_mark", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), FREESTYLE_FE_EDGE_MARK as i64);
    brna.def_property_ui_text(prop, "Edge Mark", "Select edge marks (edges annotated by Freestyle edge marks)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_silhouette", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_SILHOUETTE as i64);
    brna.def_property_ui_text(prop, "Silhouette", "Exclude silhouette edges");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_BORDER as i64);
    brna.def_property_ui_text(prop, "Border", "Exclude border edges");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_crease", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_CREASE as i64);
    brna.def_property_ui_text(prop, "Crease", "Exclude crease edges");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_ridge_valley", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_RIDGE_VALLEY as i64);
    brna.def_property_ui_text(prop, "Ridge & Valley", "Exclude ridges and valleys");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_suggestive_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_SUGGESTIVE_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Suggestive Contour", "Exclude suggestive contours");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_material_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_MATERIAL_BOUNDARY as i64);
    brna.def_property_ui_text(prop, "Material Boundary", "Exclude edges at material boundaries");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Contour", "Exclude contours");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_external_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_EXTERNAL_CONTOUR as i64);
    brna.def_property_ui_text(prop, "External Contour", "Exclude external contours");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "exclude_edge_mark", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("exclude_edge_types"), FREESTYLE_FE_EDGE_MARK as i64);
    brna.def_property_ui_text(prop, "Edge Mark", "Exclude edge marks");
    brna.def_property_ui_icon(prop, ICON_X, 0);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "visibility", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("qi"));
    brna.def_property_enum_items(prop, visibility_items);
    brna.def_property_ui_text(prop, "Visibility", "Determine how to use visibility for feature edge selection");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "qi_start", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("qi_start"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Start", "First QI value of the QI range");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "qi_end", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("qi_end"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "End", "Last QI value of the QI range");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    srna = brna.def_struct("FreestyleModuleSettings", None);
    brna.def_struct_sdna(srna, "FreestyleModuleConfig");
    brna.def_struct_ui_text(srna, "Freestyle Module", "Style module configuration for specifying a style module");
    prop = brna.def_property(srna, "script", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Style Module", "Python script to define a style module");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("is_displayed"), 1);
    brna.def_property_ui_text(prop, "Use", "Enable or disable this style module during stroke rendering");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    srna = brna.def_struct("FreestyleSettings", None);
    brna.def_struct_sdna(srna, "FreestyleConfig");
    brna.def_struct_nested(srna, "ViewLayer");
    brna.def_struct_ui_text(srna, "Freestyle Settings", "Freestyle settings for a ViewLayer data-block");
    prop = brna.def_property(srna, "modules", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("modules"), None);
    brna.def_property_struct_type(prop, "FreestyleModuleSettings");
    brna.def_property_ui_text(prop, "Style Modules", "A list of style modules (to be applied from top to bottom)");
    rna_def_freestyle_modules(brna, prop);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, freestyle_ui_mode_items);
    brna.def_property_ui_text(prop, "Control Mode", "Select the Freestyle control mode");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_CULLING as i64);
    brna.def_property_ui_text(prop, "Culling", "If enabled, out-of-view edges are ignored");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use_suggestive_contours", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_SUGGESTIVE_CONTOURS_FLAG as i64);
    brna.def_property_ui_text(prop, "Suggestive Contours", "Enable suggestive contours");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use_ridges_and_valleys", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_RIDGES_AND_VALLEYS_FLAG as i64);
    brna.def_property_ui_text(prop, "Ridges and Valleys", "Enable ridges and valleys");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use_material_boundaries", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_MATERIAL_BOUNDARIES_FLAG as i64);
    brna.def_property_ui_text(prop, "Material Boundaries", "Enable material boundaries");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use_smoothness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_FACE_SMOOTHNESS_FLAG as i64);
    brna.def_property_ui_text(prop, "Face Smoothness", "Take face smoothness into account in view map calculation");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "use_view_map_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_VIEW_MAP_CACHE as i64);
    brna.def_property_ui_text(prop, "View Map Cache", "Keep the computed view map and avoid recalculating it if mesh geometry is unchanged");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_use_view_map_cache_update"));
    prop = brna.def_property(srna, "as_render_pass", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FREESTYLE_AS_RENDER_PASS as i64);
    brna.def_property_ui_text(prop, "As Render Pass", "Renders Freestyle output to a separate pass instead of overlaying it on the Combined pass");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    prop = brna.def_property(srna, "sphere_radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("sphere_radius"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Sphere Radius", "Sphere radius for computing curvatures");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "kr_derivative_epsilon", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_float_sdna(prop, None, Some("dkr_epsilon"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_text(prop, "Kr Derivative Epsilon", "Kr derivative epsilon for computing suggestive contours");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "crease_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("crease_angle"));
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_ui_text(prop, "Crease Angle", "Angular threshold for detecting crease edges");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "linesets", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("linesets"), None);
    brna.def_property_struct_type(prop, "FreestyleLineSet");
    brna.def_property_ui_text(prop, "Line Sets", "");
    rna_def_freestyle_linesets(brna, prop);
}

fn rna_def_bake_data(brna: &mut BlenderRna) {
    static bake_type_items: &[EnumPropertyItem] = &[
        item(R_BAKE_NORMALS, "NORMALS", 0, "Normals", "Bake normals"),
        item(R_BAKE_DISPLACEMENT, "DISPLACEMENT", 0, "Displacement", "Bake displacement"),
        item(R_BAKE_VECTOR_DISPLACEMENT, "VECTOR_DISPLACEMENT", 0, "Vector Displacement", "Bake vector displacement"),
    ];
    static displacement_space_items: &[EnumPropertyItem] = &[
        item(R_BAKE_SPACE_OBJECT, "OBJECT", 0, "Object", "Bake the displacement in object space"),
        item(R_BAKE_SPACE_TANGENT, "TANGENT", 0, "Tangent", "Bake the displacement in tangent space"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BakeSettings", None);
    brna.def_struct_sdna(srna, "BakeData");
    brna.def_struct_nested(srna, "RenderSettings");
    brna.def_struct_ui_text(srna, "Bake Data", "Bake data for a Scene data-block");
    brna.def_struct_path_func(srna, Some("rna_BakeSettings_path"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, bake_type_items);
    brna.def_property_ui_text(prop, "Bake Type", "Choose shading information to bake into the image");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "cage_object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Cage Object", "Object to use as cage instead of calculating the cage from the active object with cage extrusion");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File Path", "Image filepath to use when saving externally");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "width", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 4.0, 10000.0);
    brna.def_property_ui_text(prop, "Width", "Horizontal dimension of the baking map");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "height", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 4.0, 10000.0);
    brna.def_property_ui_text(prop, "Height", "Vertical dimension of the baking map");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "margin", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 0.0, 64.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Margin", "Extends the baked result as a post process filter");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "margin_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_bake_margin_type_items);
    brna.def_property_ui_text(prop, "Margin Type", "Algorithm to extend the baked result");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "max_ray_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Max Ray Distance", "The maximum ray distance for matching points between the active and selected objects. If zero, there is no limit.");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "cage_extrusion", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Cage Extrusion", "Inflate the active object by the specified distance for baking. This helps matching to points nearer to the outside of the selected object meshes.");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "normal_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("normal_space"));
    brna.def_property_enum_items(prop, rna_enum_normal_space_items);
    brna.def_property_ui_text(prop, "Normal Space", "Choose normal space for baking");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "normal_r", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("normal_swizzle[0]"));
    brna.def_property_enum_items(prop, rna_enum_normal_swizzle_items);
    brna.def_property_ui_text(prop, "Normal Space", "Axis to bake in red channel");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "normal_g", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("normal_swizzle[1]"));
    brna.def_property_enum_items(prop, rna_enum_normal_swizzle_items);
    brna.def_property_ui_text(prop, "Normal Space", "Axis to bake in green channel");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "normal_b", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("normal_swizzle[2]"));
    brna.def_property_enum_items(prop, rna_enum_normal_swizzle_items);
    brna.def_property_ui_text(prop, "Normal Space", "Axis to bake in blue channel");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "image_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("im_format"));
    brna.def_property_struct_type(prop, "ImageFormatSettings");
    brna.def_property_ui_text(prop, "Image Format", "");
    prop = brna.def_property(srna, "target", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_bake_target_items);
    brna.def_property_ui_text(prop, "Target", "Where to output the baked map");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "save_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("save_mode"));
    brna.def_property_enum_items(prop, rna_enum_bake_save_mode_items);
    brna.def_property_ui_text(prop, "Save Mode", "Where to save baked image textures");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "view_from", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_bake_view_from_items);
    brna.def_property_ui_text(prop, "View From", "Source of reflection ray directions");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_selected_to_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_TO_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Selected to Active", "Bake shading on the surface of selected objects to the active object");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_clear", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_CLEAR as i64);
    brna.def_property_ui_text(prop, "Clear", "Clear Images before baking (internal only)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_split_materials", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_SPLIT_MAT as i64);
    brna.def_property_ui_text(prop, "Split Materials", "Split external images per material (external only)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_automatic_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_AUTO_NAME as i64);
    brna.def_property_ui_text(prop, "Automatic Name", "Automatically name the output file with the pass type (external only)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_cage", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_CAGE as i64);
    brna.def_property_ui_text(prop, "Cage", "Cast rays to active object from a cage");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_pass_emit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_EMIT as i64);
    brna.def_property_ui_text(prop, "Emission", "Add emission contribution");
    prop = brna.def_property(srna, "use_pass_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_DIRECT as i64);
    brna.def_property_ui_text(prop, "Direct", "Add direct lighting contribution");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_pass_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_INDIRECT as i64);
    brna.def_property_ui_text(prop, "Indirect", "Add indirect lighting contribution");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_pass_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_COLOR as i64);
    brna.def_property_ui_text(prop, "Color", "Color the pass");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_pass_diffuse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_DIFFUSE as i64);
    brna.def_property_ui_text(prop, "Diffuse", "Add diffuse contribution");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_pass_glossy", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_GLOSSY as i64);
    brna.def_property_ui_text(prop, "Glossy", "Add glossy contribution");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_pass_transmission", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pass_filter"), R_BAKE_PASS_FILTER_TRANSM as i64);
    brna.def_property_ui_text(prop, "Transmission", "Add transmission contribution");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "pass_filter", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("pass_filter"));
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, rna_enum_bake_pass_filter_type_items);
    brna.def_property_ui_text(prop, "Pass Filter", "Passes to include in the active baking pass");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "use_multires", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_MULTIRES as i64);
    brna.def_property_ui_text(prop, "Bake from Multires", "Bake directly from multires object");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_lores_mesh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_BAKE_LORES_MESH as i64);
    brna.def_property_ui_text(prop, "Low Resolution Mesh", "Calculate heights against unsubdivided low resolution mesh");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "displacement_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("displacement_space"));
    brna.def_property_enum_items(prop, displacement_space_items);
    brna.def_property_ui_text(prop, "Displacement Space", "Choose displacement space for baking");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
}

fn rna_def_view_layers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ViewLayers");
    srna = brna.def_struct("ViewLayers", None);
    brna.def_struct_sdna(srna, "Scene");
    brna.def_struct_ui_text(srna, "Render Layers", "Collection of render layers");
    func = brna.def_function(srna, "new", Some("rna_ViewLayer_new"));
    brna.def_function_ui_description(func, "Add a view layer to scene");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_string(func, "name", Some("ViewLayer"), 0, "", "New name for the view layer (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "ViewLayer", "", "Newly created view layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_ViewLayer_remove"));
    brna.def_function_ui_description(func, "Remove a view layer");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "layer", "ViewLayer", "", "View layer to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move", Some("rna_ViewLayer_move"));
    brna.def_function_ui_description(func, "Move a view layer");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, INT_MIN, INT_MAX, "From Index", "Index to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, INT_MIN, INT_MAX, "To Index", "Target index", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_scene_render_view(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SceneRenderView", None);
    brna.def_struct_ui_text(srna, "Scene Render View", "Render viewpoint for 3D stereo and multiview rendering");
    brna.def_struct_ui_icon(srna, ICON_RESTRICT_RENDER_OFF);
    brna.def_struct_path_func(srna, Some("rna_SceneRenderView_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_SceneRenderView_name_set"));
    brna.def_property_ui_text(prop, "Name", "Render view name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "file_suffix", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("suffix"));
    brna.def_property_ui_text(prop, "File Suffix", "Suffix added to the render images for this view");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "camera_suffix", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("suffix"));
    brna.def_property_ui_text(prop, "Camera Suffix", "Suffix to identify the cameras to use, and added to the render images for this view");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("viewflag"), SCE_VIEW_DISABLE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Enabled", "Disable or enable the render view");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS | NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
}

fn rna_def_render_views(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "RenderViews");
    srna = brna.def_struct("RenderViews", None);
    brna.def_struct_sdna(srna, "RenderData");
    brna.def_struct_ui_text(srna, "Render Views", "Collection of render views");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("actview"));
    brna.def_property_int_funcs(prop, Some("rna_RenderSettings_active_view_index_get"), Some("rna_RenderSettings_active_view_index_set"), Some("rna_RenderSettings_active_view_index_range"));
    brna.def_property_ui_text(prop, "Active View Index", "Active index in render view array");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneRenderView");
    brna.def_property_pointer_funcs(prop, Some("rna_RenderSettings_active_view_get"), Some("rna_RenderSettings_active_view_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Active Render View", "Active Render View");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    func = brna.def_function(srna, "new", Some("rna_RenderView_new"));
    brna.def_function_ui_description(func, "Add a render view to scene");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_string(func, "name", Some("RenderView"), 0, "", "New name for the render view (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "SceneRenderView", "", "Newly created render view");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_RenderView_remove"));
    brna.def_function_ui_description(func, "Remove a render view");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "view", "SceneRenderView", "", "Render view to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_image_format_stereo3d_format(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static stereo3d_display_items: &[EnumPropertyItem] = &[
        item(S3D_DISPLAY_ANAGLYPH, "ANAGLYPH", 0, "Anaglyph", "Render views for left and right eyes as two differently filtered colors in a single image (anaglyph glasses are required)"),
        item(S3D_DISPLAY_INTERLACE, "INTERLACE", 0, "Interlace", "Render views for left and right eyes interlaced in a single image (3D-ready monitor is required)"),
        item(S3D_DISPLAY_SIDEBYSIDE, "SIDEBYSIDE", 0, "Side-by-Side", "Render views for left and right eyes side-by-side"),
        item(S3D_DISPLAY_TOPBOTTOM, "TOPBOTTOM", 0, "Top-Bottom", "Render views for left and right eyes one above another"),
    ];
    srna = brna.def_struct("Stereo3dFormat", None);
    brna.def_struct_sdna(srna, "Stereo3dFormat");
    brna.def_struct_ui_text(srna, "Stereo Output", "Settings for stereo output");
    prop = brna.def_property(srna, "display_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("display_mode"));
    brna.def_property_enum_items(prop, stereo3d_display_items);
    brna.def_property_ui_text(prop, "Stereo Mode", "");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Stereo3dFormat_update"));
    prop = brna.def_property(srna, "anaglyph_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_stereo3d_anaglyph_type_items);
    brna.def_property_ui_text(prop, "Anaglyph Type", "");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Stereo3dFormat_update"));
    prop = brna.def_property(srna, "interlace_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_stereo3d_interlace_type_items);
    brna.def_property_ui_text(prop, "Interlace Type", "");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Stereo3dFormat_update"));
    prop = brna.def_property(srna, "use_interlace_swap", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), S3D_INTERLACE_SWAP as i64);
    brna.def_property_ui_text(prop, "Swap Left/Right", "Swap left and right stereo channels");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Stereo3dFormat_update"));
    prop = brna.def_property(srna, "use_sidebyside_crosseyed", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), S3D_SIDEBYSIDE_CROSSEYED as i64);
    brna.def_property_ui_text(prop, "Cross-Eyed", "Right eye should see left image and vice versa");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Stereo3dFormat_update"));
    prop = brna.def_property(srna, "use_squeezed_frame", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), S3D_SQUEEZED_FRAME as i64);
    brna.def_property_ui_text(prop, "Squeezed Frame", "Combine both views in a squeezed image");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Stereo3dFormat_update"));
}

fn rna_def_scene_image_format_data(brna: &mut BlenderRna) {
    static jp2_codec_items: &[EnumPropertyItem] = &[
        item(R_IMF_JP2_CODEC_JP2, "JP2", 0, "JP2", ""),
        item(R_IMF_JP2_CODEC_J2K, "J2K", 0, "J2K", ""),
    ];
    static tiff_codec_items: &[EnumPropertyItem] = &[
        item(R_IMF_TIFF_CODEC_NONE, "NONE", 0, "None", ""),
        item(R_IMF_TIFF_CODEC_DEFLATE, "DEFLATE", 0, "Deflate", ""),
        item(R_IMF_TIFF_CODEC_LZW, "LZW", 0, "LZW", ""),
        item(R_IMF_TIFF_CODEC_PACKBITS, "PACKBITS", 0, "Pack Bits", ""),
    ];
    static color_management_items: &[EnumPropertyItem] = &[
        item(R_IMF_COLOR_MANAGEMENT_FOLLOW_SCENE, "FOLLOW_SCENE", 0, "Follow Scene", ""),
        item(R_IMF_COLOR_MANAGEMENT_OVERRIDE, "OVERRIDE", 0, "Override", ""),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_image_format_stereo3d_format(brna);
    srna = brna.def_struct("ImageFormatSettings", None);
    brna.def_struct_sdna(srna, "ImageFormatData");
    brna.def_struct_nested(srna, "Scene");
    brna.def_struct_path_func(srna, Some("rna_ImageFormatSettings_path"));
    brna.def_struct_ui_text(srna, "Image Format", "Settings for image formats");
    prop = brna.def_property(srna, "media_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("media_type"));
    brna.def_property_enum_items(prop, rna_enum_media_type_all_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_ImageFormatSettings_media_type_set"), Some("rna_ImageFormatSettings_media_type_itemf"));
    brna.def_property_ui_text(prop, "Media Type", "The type of media to save");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "file_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("imtype"));
    brna.def_property_enum_items(prop, rna_enum_image_type_all_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_ImageFormatSettings_file_format_set"), Some("rna_ImageFormatSettings_file_format_itemf"));
    brna.def_property_ui_text(prop, "File Format", "File format to save the rendered images as");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("color_mode"));
    brna.def_property_enum_items(prop, rna_enum_image_color_mode_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_ImageFormatSettings_color_mode_itemf"));
    brna.def_property_ui_text(prop, "Color Mode", "Choose BW for saving grayscale images, RGB for saving red, green and blue channels, and RGBA for saving red, green, blue and alpha channels");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "color_depth", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("depth"));
    brna.def_property_enum_items(prop, rna_enum_image_color_depth_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_ImageFormatSettings_color_depth_itemf"));
    brna.def_property_ui_text(prop, "Color Depth", "Bit depth per channel");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "quality", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("quality"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Quality", "Quality for image formats that support lossy compression");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "compression", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("compress"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Compression", "Amount of time to determine best compression: 0 = no compression with fast file output, 100 = maximum lossless compression with slow file output");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), R_IMF_FLAG_PREVIEW_JPG as i64);
    brna.def_property_ui_text(prop, "Preview", "When rendering animations, save JPG preview images in same directory");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "exr_codec", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("exr_codec"));
    brna.def_property_enum_items(prop, rna_enum_exr_codec_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_ImageFormatSettings_exr_codec_itemf"));
    brna.def_property_ui_text(prop, "Codec", "Compression codec settings for OpenEXR");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_exr_interleave", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("exr_flag"), R_IMF_EXR_FLAG_MULTIPART as i64);
    brna.def_property_ui_text(prop, "Interleave", "Use legacy interleaved storage of views, layers and passes for compatibility with applications that do not support more efficient multi-part OpenEXR files.");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_jpeg2k_ycc", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("jp2_flag"), R_IMF_JP2_FLAG_YCC as i64);
    brna.def_property_ui_text(prop, "YCC", "Save luminance-chrominance-chrominance channels instead of RGB colors");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_jpeg2k_cinema_preset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("jp2_flag"), R_IMF_JP2_FLAG_CINE_PRESET as i64);
    brna.def_property_ui_text(prop, "Cinema", "Use OpenJPEG Cinema Preset");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_jpeg2k_cinema_48", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("jp2_flag"), R_IMF_JP2_FLAG_CINE_48 as i64);
    brna.def_property_ui_text(prop, "Cinema (48)", "Use OpenJPEG Cinema Preset (48fps)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "jpeg2k_codec", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("jp2_codec"));
    brna.def_property_enum_items(prop, jp2_codec_items);
    brna.def_property_ui_text(prop, "Codec", "Codec settings for JPEG 2000");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "tiff_codec", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("tiff_codec"));
    brna.def_property_enum_items(prop, tiff_codec_items);
    brna.def_property_ui_text(prop, "Compression", "Compression mode for TIFF");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_cineon_log", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cineon_flag"), R_IMF_CINEON_FLAG_LOG as i64);
    brna.def_property_ui_text(prop, "Log", "Convert to logarithmic color space");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "cineon_black", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("cineon_black"));
    brna.def_property_range(prop, 0.0, 1024.0);
    brna.def_property_ui_text(prop, "Black", "Log conversion reference blackpoint");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "cineon_white", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("cineon_white"));
    brna.def_property_range(prop, 0.0, 1024.0);
    brna.def_property_ui_text(prop, "White", "Log conversion reference whitepoint");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "cineon_gamma", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cineon_gamma"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Gamma", "Log conversion gamma");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "views_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("views_format"));
    brna.def_property_enum_items(prop, rna_enum_views_format_multiview_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_ImageFormatSettings_views_format_itemf"));
    brna.def_property_ui_text(prop, "Views Format", "Format of multiview media");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "stereo_3d_format", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("stereo3d_format"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "Stereo3dFormat");
    brna.def_property_ui_text(prop, "Stereo 3D Format", "Settings for stereo 3D");
    prop = brna.def_property(srna, "color_management", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, color_management_items);
    brna.def_property_ui_text(prop, "Color Management", "Which color management settings to use for file saving");
    brna.def_property_enum_funcs(prop, None, Some("rna_ImageFormatSettings_color_management_set"), None);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "view_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ColorManagedViewSettings");
    brna.def_property_ui_text(prop, "View Settings", "Color management settings applied on image before saving");
    prop = brna.def_property(srna, "display_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ColorManagedDisplaySettings");
    brna.def_property_ui_text(prop, "Display Settings", "Settings of device saved image would be displayed on");
    prop = brna.def_property(srna, "linear_colorspace_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ColorManagedInputColorspaceSettings");
    brna.def_property_ui_text(prop, "Color Space Settings", "Output color space settings");
    prop = brna.def_property(srna, "has_linear_colorspace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_ImageFormatSettings_has_linear_colorspace_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Linear Color Space", "File format expects linear color space");
}

fn rna_def_scene_ffmpeg_settings(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static ffmpeg_format_items: &[EnumPropertyItem] = &[
        item(FFMPEG_MPEG4, "MPEG4", 0, "MPEG-4", ""),
        item(FFMPEG_MKV, "MKV", 0, "Matroska", ""),
        item(FFMPEG_WEBM, "WEBM", 0, "WebM", ""),
        item_opt(0, "", 0, None, None),
        item(FFMPEG_AVI, "AVI", 0, "AVI", ""),
        item(FFMPEG_DV, "DV", 0, "DV", ""),
        item(FFMPEG_FLV, "FLASH", 0, "Flash", ""),
        item(FFMPEG_MPEG1, "MPEG1", 0, "MPEG-1", ""),
        item(FFMPEG_MPEG2, "MPEG2", 0, "MPEG-2", ""),
        item(FFMPEG_OGG, "OGG", 0, "Ogg", ""),
        item(FFMPEG_MOV, "QUICKTIME", 0, "QuickTime", ""),
    ];
    static ffmpeg_codec_items: &[EnumPropertyItem] = &[
        item(FFMPEG_CODEC_ID_NONE, "NONE", 0, "No Video", "Disables video output, for audio-only renders"),
        item(FFMPEG_CODEC_ID_AV1, "AV1", 0, "AV1", ""),
        item(FFMPEG_CODEC_ID_H264, "H264", 0, "H.264", ""),
        item(FFMPEG_CODEC_ID_H265, "H265", 0, "H.265 / HEVC", ""),
        item(FFMPEG_CODEC_ID_VP9, "WEBM", 0, "WebM / VP9", ""),
        item_opt(0, "", 0, None, None),
        item(FFMPEG_CODEC_ID_DNXHD, "DNXHD", 0, "DNxHD", ""),
        item(FFMPEG_CODEC_ID_DVVIDEO, "DV", 0, "DV", ""),
        item(FFMPEG_CODEC_ID_FFV1, "FFV1", 0, "FFmpeg video codec #1", ""),
        item(FFMPEG_CODEC_ID_FLV1, "FLASH", 0, "Flash Video", ""),
        item(FFMPEG_CODEC_ID_HUFFYUV, "HUFFYUV", 0, "HuffYUV", ""),
        item(FFMPEG_CODEC_ID_MPEG1VIDEO, "MPEG1", 0, "MPEG-1", ""),
        item(FFMPEG_CODEC_ID_MPEG2VIDEO, "MPEG2", 0, "MPEG-2", ""),
        item(FFMPEG_CODEC_ID_MPEG4, "MPEG4", 0, "MPEG-4 (divx)", ""),
        item(FFMPEG_CODEC_ID_PNG, "PNG", 0, "PNG", ""),
        item(FFMPEG_CODEC_ID_PRORES, "PRORES", 0, "ProRes", ""),
        item(FFMPEG_CODEC_ID_QTRLE, "QTRLE", 0, "QuickTime Animation", ""),
        item(FFMPEG_CODEC_ID_THEORA, "THEORA", 0, "Theora", ""),
    ];
    static ffmpeg_preset_items: &[EnumPropertyItem] = &[
        item(FFM_PRESET_BEST, "BEST", 0, "Slowest", "Recommended if you have lots of time and want the best compression efficiency"),
        item(FFM_PRESET_GOOD, "GOOD", 0, "Good", "The default and recommended for most applications"),
        item(FFM_PRESET_REALTIME, "REALTIME", 0, "Realtime", "Recommended for fast encoding"),
    ];
    static ffmpeg_prores_profiles_items: &[EnumPropertyItem] = &[
        item(FFM_PRORES_PROFILE_422_PROXY, "422_PROXY", 0, "ProRes 422 Proxy", ""),
        item(FFM_PRORES_PROFILE_422_LT, "422_LT", 0, "ProRes 422 LT", ""),
        item(FFM_PRORES_PROFILE_422_STD, "422_STD", 0, "ProRes 422", ""),
        item(FFM_PRORES_PROFILE_422_HQ, "422_HQ", 0, "ProRes 422 HQ", ""),
        item(FFM_PRORES_PROFILE_4444, "4444", 0, "ProRes 4444", ""),
        item(FFM_PRORES_PROFILE_4444_XQ, "4444_XQ", 0, "ProRes 4444 XQ", ""),
    ];
    static ffmpeg_crf_items: &[EnumPropertyItem] = &[
        item(FFM_CRF_NONE, "NONE", 0, "Constant Bitrate", "Configure constant bit rate, rather than constant output quality"),
        item(FFM_CRF_LOSSLESS, "LOSSLESS", 0, "Lossless", ""),
        item(FFM_CRF_PERC_LOSSLESS, "PERC_LOSSLESS", 0, "Perceptually Lossless", ""),
        item(FFM_CRF_HIGH, "HIGH", 0, "High Quality", ""),
        item(FFM_CRF_MEDIUM, "MEDIUM", 0, "Medium Quality", ""),
        item(FFM_CRF_LOW, "LOW", 0, "Low Quality", ""),
        item(FFM_CRF_VERYLOW, "VERYLOW", 0, "Very Low Quality", ""),
        item(FFM_CRF_LOWEST, "LOWEST", 0, "Lowest Quality", ""),
        item(FFM_CRF_CUSTOM, "CUSTOM", 0, "Custom Quality", "Set a custom Constant Rate Factor (CRF)."),
    ];
    static ffmpeg_audio_codec_items: &[EnumPropertyItem] = &[
        item(FFMPEG_CODEC_ID_NONE, "NONE", 0, "No Audio", "Disables audio output, for video-only renders"),
        item(FFMPEG_CODEC_ID_AAC, "AAC", 0, "AAC", ""),
        item(FFMPEG_CODEC_ID_AC3, "AC3", 0, "AC3", ""),
        item(FFMPEG_CODEC_ID_FLAC, "FLAC", 0, "FLAC", ""),
        item(FFMPEG_CODEC_ID_MP2, "MP2", 0, "MP2", ""),
        item(FFMPEG_CODEC_ID_MP3, "MP3", 0, "MP3", ""),
        item(FFMPEG_CODEC_ID_OPUS, "OPUS", 0, "Opus", ""),
        item(FFMPEG_CODEC_ID_PCM_S16LE, "PCM", 0, "PCM", ""),
        item(FFMPEG_CODEC_ID_VORBIS, "VORBIS", 0, "Vorbis", ""),
    ];
    static audio_channel_items: &[EnumPropertyItem] = &[
        item(FFM_CHANNELS_MONO, "MONO", 0, "Mono", "Set audio channels to mono"),
        item(FFM_CHANNELS_STEREO, "STEREO", 0, "Stereo", "Set audio channels to stereo"),
        item(FFM_CHANNELS_SURROUND4, "SURROUND4", 0, "4 Channels", "Set audio channels to 4 channels"),
        item(FFM_CHANNELS_SURROUND51, "SURROUND51", 0, "5.1 Surround", "Set audio channels to 5.1 surround sound"),
        item(FFM_CHANNELS_SURROUND71, "SURROUND71", 0, "7.1 Surround", "Set audio channels to 7.1 surround sound"),
    ];
    srna = brna.def_struct("FFmpegSettings", None);
    brna.def_struct_sdna(srna, "FFMpegCodecData");
    brna.def_struct_path_func(srna, Some("rna_FFmpegSettings_path"));
    brna.def_struct_ui_text(srna, "FFmpeg Settings", "FFmpeg related settings for the scene");
    prop = brna.def_property(srna, "format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("type"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, ffmpeg_format_items);
    brna.def_property_enum_default(prop, FFMPEG_MKV);
    brna.def_property_ui_text(prop, "Container", "Output file container");
    prop = brna.def_property(srna, "codec", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("codec"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, ffmpeg_codec_items);
    brna.def_property_enum_default(prop, FFMPEG_CODEC_ID_H264);
    brna.def_property_ui_text(prop, "Video Codec", "FFmpeg codec to use for video output");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_FFmpegSettings_codec_update"));
    prop = brna.def_property(srna, "video_bitrate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("video_bitrate"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Bitrate", "Video bitrate (kbit/s)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "minrate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("rc_min_rate"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Min Rate", "Rate control: min rate (kbit/s)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "maxrate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("rc_max_rate"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Max Rate", "Rate control: max rate (kbit/s)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "muxrate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mux_rate"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 100000000.0);
    brna.def_property_ui_text(prop, "Mux Rate", "Mux rate (bits/second)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "gopsize", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("gop_size"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 500.0);
    brna.def_property_int_default(prop, 25);
    brna.def_property_ui_text(prop, "Keyframe Interval", "Distance between key frames, also known as GOP size; influences file size and seekability");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "max_b_frames", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("max_b_frames"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 16.0);
    brna.def_property_ui_text(prop, "Max B-Frames", "Maximum number of B-frames between non-B-frames; influences file size and seekability");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_max_b_frames", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FFMPEG_USE_MAX_B_FRAMES as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Max B-Frames", "Set a maximum number of B-frames");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "buffersize", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("rc_buffer_size"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 2000.0);
    brna.def_property_ui_text(prop, "Buffersize", "Rate control: buffer size (kb)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "packetsize", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mux_packet_size"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 16384.0);
    brna.def_property_ui_text(prop, "Mux Packet Size", "Mux packet size (byte)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "constant_rate_factor", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("constant_rate_factor"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, ffmpeg_crf_items);
    brna.def_property_enum_default(prop, FFM_CRF_MEDIUM);
    brna.def_property_ui_text(prop, "Output Quality", "Constant Rate Factor (CRF); tradeoff between video quality and file size");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "custom_constant_rate_factor", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("custom_constant_rate_factor"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 63.0);
    brna.def_property_ui_text(prop, "CRF", "A smaller Constant Rate Factor (CRF) results in better video quality but larger file size. The range of allowed CRF values is dependent on the codec.");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "ffmpeg_preset", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("ffmpeg_preset"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, ffmpeg_preset_items);
    brna.def_property_enum_default(prop, FFM_PRESET_GOOD);
    brna.def_property_ui_text(prop, "Encoding Speed", "Tradeoff between encoding speed and compression ratio");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "ffmpeg_prores_profile", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("ffmpeg_prores_profile"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, ffmpeg_prores_profiles_items);
    brna.def_property_enum_default(prop, FFM_PRORES_PROFILE_422_STD);
    brna.def_property_ui_text(prop, "Profile", "ProRes Profile");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_autosplit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FFMPEG_AUTOSPLIT_OUTPUT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Autosplit Output", "Autosplit output at 2GB boundary");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_lossless_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), FFMPEG_LOSSLESS_OUTPUT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_funcs(prop, None, Some("rna_FFmpegSettings_lossless_output_set"));
    brna.def_property_ui_text(prop, "Lossless Output", "Use lossless output for video streams");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "audio_codec", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("audio_codec"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, ffmpeg_audio_codec_items);
    brna.def_property_ui_text(prop, "Audio Codec", "FFmpeg audio codec to use");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "audio_bitrate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("audio_bitrate"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 32.0, 2048.0);
    brna.def_property_ui_text(prop, "Bitrate", "Audio bitrate (kb/s)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "audio_volume", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("audio_volume"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Volume", "Audio volume");
    brna.def_property_translation_context(prop, Some("Sound"));
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "audio_mixrate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("audio_mixrate"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 8000.0, 192000.0);
    brna.def_property_ui_text(prop, "Sample Rate", "Audio sample rate (samples/s)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "audio_channels", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("audio_channels"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, audio_channel_items);
    brna.def_property_ui_text(prop, "Audio Channels", "Audio channel count");
}

fn rna_def_scene_render_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static pixel_size_items: &[EnumPropertyItem] = &[
        item(0, "AUTO", 0, "Automatic", "Automatic pixel size, depends on the user interface scale"),
        item(1, "1", 0, "1×", "Render at full resolution"),
        item(2, "2", 0, "2×", "Render at 50% resolution"),
        item(4, "4", 0, "4×", "Render at 25% resolution"),
        item(8, "8", 0, "8×", "Render at 12.5% resolution"),
    ];
    static anisotropic_items: &[EnumPropertyItem] = &[
        item(1, "FILTER_0", 0, "Off", "Turn off anisotropic filtering"),
        item(2, "FILTER_2", 0, "2×", "Use 2 samples for anisotropic filtering"),
        item(4, "FILTER_4", 0, "4×", "Use 4 samples for anisotropic filtering"),
        item(8, "FILTER_8", 0, "8×", "Use 8 samples for anisotropic filtering"),
        item(16, "FILTER_16", 0, "16×", "Use 16 samples for anisotropic filtering"),
    ];
    static threads_mode_items: &[EnumPropertyItem] = &[
        item(0, "AUTO", 0, "Auto-Detect", "Automatically determine the number of threads, based on CPUs"),
        item(R_FIXED_THREADS, "FIXED", 0, "Fixed", "Manually determine the number of threads"),
    ];
    static engine_items: &[EnumPropertyItem] = &[
        item(0, "BLENDER_EEVEE", 0, "EEVEE", ""),
    ];
    static freestyle_thickness_items: &[EnumPropertyItem] = &[
        item(R_LINE_THICKNESS_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Specify unit line thickness in pixels"),
        item(R_LINE_THICKNESS_RELATIVE, "RELATIVE", 0, "Relative", "Unit line thickness is scaled by the proportion of the present vertical image resolution to 480 pixels"),
    ];
    static views_format_items: &[EnumPropertyItem] = &[
        item(SCE_VIEWS_FORMAT_STEREO_3D, "STEREO_3D", 0, "Stereo 3D", "Single stereo camera system, adjust the stereo settings in the camera panel"),
        item(SCE_VIEWS_FORMAT_MULTIVIEW, "MULTIVIEW", 0, "Multi-View", "Multi camera system, adjust the cameras individually"),
    ];
    static motion_blur_position_items: &[EnumPropertyItem] = &[
        item(SCE_MB_START, "START", 0, "Start on Frame", "The shutter opens at the current frame"),
        item(SCE_MB_CENTER, "CENTER", 0, "Center on Frame", "The shutter is open during the current frame"),
        item(SCE_MB_END, "END", 0, "End on Frame", "The shutter closes at the current frame"),
    ];
    static hair_shape_type_items: &[EnumPropertyItem] = &[
        item(SCE_HAIR_SHAPE_STRAND, "STRAND", 0, "Strand", ""),
        item(SCE_HAIR_SHAPE_STRIP, "STRIP", 0, "Strip", ""),
        item(SCE_HAIR_SHAPE_CYLINDER, "CYLINDER", 0, "Cylinder", ""),
    ];
    static meta_input_items: &[EnumPropertyItem] = &[
        item(0, "SCENE", 0, "Scene", "Use metadata from the current scene"),
        item(R_STAMP_STRIPMETA, "STRIPS", 0, "Sequencer Strips", "Use metadata from the strips in the sequencer"),
    ];
    static compositor_device_items: &[EnumPropertyItem] = &[
        item(SCE_COMPOSITOR_DEVICE_CPU, "CPU", 0, "CPU", ""),
        item(SCE_COMPOSITOR_DEVICE_GPU, "GPU", 0, "GPU", ""),
    ];
    static compositor_precision_items: &[EnumPropertyItem] = &[
        item(SCE_COMPOSITOR_PRECISION_AUTO, "AUTO", 0, "Auto", "Full precision for final renders, half precision otherwise"),
        item(SCE_COMPOSITOR_PRECISION_FULL, "FULL", 0, "Full", "Full precision"),
    ];
    static compositor_denoise_device_items: &[EnumPropertyItem] = &[
        item(SCE_COMPOSITOR_DENOISE_DEVICE_AUTO, "AUTO", 0, "Auto", "Use the same device used by the compositor to process the denoise node"),
        item(SCE_COMPOSITOR_DENOISE_DEVICE_CPU, "CPU", 0, "CPU", "Use the CPU to process the denoise node"),
        item(SCE_COMPOSITOR_DENOISE_DEVICE_GPU, "GPU", 0, "GPU", "Use the GPU to process the denoise node if available, otherwise fallback to CPU"),
    ];
    static compositor_denoise_quality_items: &[EnumPropertyItem] = &[
        item(SCE_COMPOSITOR_DENOISE_HIGH, "HIGH", 0, "High", "High quality"),
        item(SCE_COMPOSITOR_DENOISE_BALANCED, "BALANCED", 0, "Balanced", "Balanced between performance and quality"),
        item(SCE_COMPOSITOR_DENOISE_FAST, "FAST", 0, "Fast", "High performance"),
    ];
    rna_def_scene_ffmpeg_settings(brna);
    srna = brna.def_struct("RenderSettings", None);
    brna.def_struct_sdna(srna, "RenderData");
    brna.def_struct_nested(srna, "Scene");
    brna.def_struct_path_func(srna, Some("rna_RenderSettings_path"));
    brna.def_struct_ui_text(srna, "Render Data", "Rendering settings for a Scene data-block");
    prop = brna.def_property(srna, "image_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("im_format"));
    brna.def_property_struct_type(prop, "ImageFormatSettings");
    brna.def_property_ui_text(prop, "Image Format", "");
    prop = brna.def_property(srna, "resolution_x", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("xsch"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 4.0, 65536.0);
    brna.def_property_ui_text(prop, "Resolution X", "Number of horizontal pixels in the rendered image");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_SceneCamera_update"));
    prop = brna.def_property(srna, "resolution_y", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("ysch"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 4.0, 65536.0);
    brna.def_property_ui_text(prop, "Resolution Y", "Number of vertical pixels in the rendered image");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_SceneCamera_update"));
    prop = brna.def_property(srna, "resolution_percentage", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("size"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 1.0, 100.0, 10.0, 1);
    brna.def_property_ui_text(prop, "Resolution Scale", "Percentage scale for render resolution");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_SceneSequencer_update"));
    prop = brna.def_property(srna, "preview_pixel_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("preview_pixel_size"));
    brna.def_property_enum_items(prop, pixel_size_items);
    brna.def_property_ui_text(prop, "Pixel Size", "Pixel size for viewport rendering");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "pixel_aspect_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("xasp"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 200.0);
    brna.def_property_ui_text(prop, "Pixel Aspect X", "Horizontal aspect ratio - for anamorphic or non-square pixel output");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_SceneCamera_update"));
    prop = brna.def_property(srna, "pixel_aspect_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("yasp"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 200.0);
    brna.def_property_ui_text(prop, "Pixel Aspect Y", "Vertical aspect ratio - for anamorphic or non-square pixel output");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_SceneCamera_update"));
    prop = brna.def_property(srna, "ppm_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ppm_factor"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1e-05, 1000000.0);
    brna.def_property_ui_range(prop, 0.0001, 10000.0, 2.0, 2);
    brna.def_property_ui_text(prop, "PPM Factor", "The pixel density meta-data written to supported image formats. This value is multiplied by the PPM-base which defines the unit (typically inches or meters)");
    prop = brna.def_property(srna, "ppm_base", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ppm_base"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1e-05, 1000000.0);
    brna.def_property_ui_range(prop, 0.0001, 10000.0, 2.0, 4);
    brna.def_property_ui_text(prop, "PPM Base", "The base unit for pixels per meter.");
    prop = brna.def_property(srna, "ffmpeg", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "FFmpegSettings");
    brna.def_property_pointer_sdna(prop, None, Some("ffcodecdata"));
    brna.def_property_flag(prop, PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "FFmpeg Settings", "FFmpeg related settings for the scene");
    prop = brna.def_property(srna, "fps", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("frs_sec"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 1.0, 240.0, 1.0, -1);
    brna.def_property_ui_text(prop, "FPS", "Framerate, expressed in frames per second");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_fps_update"));
    prop = brna.def_property(srna, "fps_base", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frs_sec_base"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1e-05, 1000000.0);
    brna.def_property_ui_range(prop, 0.1, 120.0, 2.0, 3);
    brna.def_property_ui_text(prop, "FPS Base", "Framerate base");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_fps_update"));
    prop = brna.def_property(srna, "frame_map_old", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("framapto"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 900.0);
    brna.def_property_ui_text(prop, "Frame Map Old", "Old mapping value in frames");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, Some("rna_Scene_framelen_update"));
    prop = brna.def_property(srna, "frame_map_new", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("images"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 900.0);
    brna.def_property_ui_text(prop, "Frame Map New", "How many frames the Map Old will last");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, Some("rna_Scene_framelen_update"));
    prop = brna.def_property(srna, "dither_intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("dither_intensity"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Dither Intensity", "Amount of dithering noise added to the rendered image to break up banding");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "filter_size", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("gauss"));
    brna.def_property_range(prop, 0.0, 500.0);
    brna.def_property_ui_range(prop, 0.01, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Filter Size", "Width over which the reconstruction filter combines samples");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "film_transparent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("alphamode"), R_ALPHAPREMUL as i64);
    brna.def_property_ui_text(prop, "Transparent", "World background is transparent, for compositing the render over another background");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    prop = brna.def_property(srna, "use_freestyle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_EDGE_FRS as i64);
    brna.def_property_ui_text(prop, "Use Freestyle", "Draw stylized strokes using Freestyle");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_use_freestyle_update"));
    prop = brna.def_property(srna, "threads", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("threads"));
    brna.def_property_range(prop, 1.0, BLENDER_MAX_THREADS as f64);
    brna.def_property_int_funcs(prop, Some("rna_RenderSettings_threads_get"), None, None);
    brna.def_property_ui_text(prop, "Threads", "Maximum number of CPU cores to use simultaneously while rendering (for multi-core/CPU systems)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "threads_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, threads_mode_items);
    brna.def_property_enum_funcs(prop, Some("rna_RenderSettings_threads_mode_get"), None, None);
    brna.def_property_ui_text(prop, "Threads Mode", "Determine the amount of render threads used");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_motion_blur", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_MBLUR as i64);
    brna.def_property_ui_text(prop, "Motion Blur", "Use multi-sampled 3D scene motion blur");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    prop = brna.def_property(srna, "motion_blur_shutter", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Shutter", "Time taken in frames between shutter open and close");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    prop = brna.def_property(srna, "motion_blur_position", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, motion_blur_position_items);
    brna.def_property_ui_text(prop, "Motion Blur Position", "Offset for the shutter's time interval, allows to change the motion blur trails");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "motion_blur_shutter_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mblur_shutter_curve"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Shutter Curve", "Curve defining the shutter's openness over time");
    prop = brna.def_property(srna, "hair_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, hair_shape_type_items);
    brna.def_property_ui_text(prop, "Curves Shape Type", "Curves shape type");
    brna.def_property_translation_context(prop, Some("Curves"));
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    prop = brna.def_property(srna, "hair_subdiv", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 3.0);
    brna.def_property_ui_text(prop, "Additional Subdivision", "Additional subdivision along the curves");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    prop = brna.def_property(srna, "use_high_quality_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("perf_flag"), SCE_PERF_HQ_NORMALS as i64);
    brna.def_property_ui_text(prop, "High Quality Normals", "Use high quality tangent space at the cost of lower performance");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_mesh_quality_update"));
    prop = brna.def_property(srna, "anisotropic_filter", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("anisotropic_filter"));
    brna.def_property_enum_items(prop, anisotropic_items);
    brna.def_property_ui_text(prop, "Anisotropic Filtering", "Quality of anisotropic filtering in materials");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_render_update"));
    prop = brna.def_property(srna, "use_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_BORDER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Render Region", "Render a user-defined render region, within the frame size");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "border_min_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("border.xmin"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Region Minimum X", "Minimum X value for the render region");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "border_min_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("border.ymin"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Region Minimum Y", "Minimum Y value for the render region");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "border_max_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("border.xmax"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Region Maximum X", "Maximum X value for the render region");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "border_max_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("border.ymax"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Region Maximum Y", "Maximum Y value for the render region");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_crop_to_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_CROP as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Crop to Render Region", "Crop the rendered frame to the defined render region size");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_placeholder", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_TOUCH as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Placeholders", "Create empty placeholder files while rendering frames (similar to Unix 'touch')");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_overwrite", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("mode"), R_NO_OVERWRITE as i64);
    brna.def_property_ui_text(prop, "Overwrite", "Overwrite existing files while rendering");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "save_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_SAVE_OUTPUT as i64);
    brna.def_property_ui_text(prop, "Save Output", "Write frames to disk for animation renders");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_compositing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_DOCOMP as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Compositing", "Process the render result through the compositing pipeline, if a compositing node group is assigned to the scene");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_sequencer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_DOSEQ as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Sequencer", "Process the render (and composited) result through the video sequence editor pipeline, if sequencer strips exist");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_file_extension", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_EXTENSION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "File Extensions", "Add the file format extensions to the rendered file name (eg: filename + .jpg)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "file_extension", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_SceneRender_file_ext_get"), Some("rna_SceneRender_file_ext_length"), None);
    brna.def_property_ui_text(prop, "Extension", "The file extension used for saving renders");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_movie_format", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_RenderSettings_is_movie_format_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Movie Format", "When true the format is a movie");
    prop = brna.def_property(srna, "use_lock_interface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_lock_interface"), 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "Lock Interface", "Lock interface during rendering in favor of giving more memory to the renderer");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("pic"));
    brna.def_property_flag(prop, PROP_PATH_OUTPUT | PROP_PATH_SUPPORTS_BLEND_RELATIVE | PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_path_template_type(prop, PROP_VARIABLES_RENDER_OUTPUT);
    brna.def_property_ui_text(prop, "Output Path", "Directory/name to save animations, # characters define the position and padding of frame numbers");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_render_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_EXR_CACHE_FILE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Cache Result", "Save render cache to EXR files (useful for heavy compositing, Note: affects indirectly rendered scenes)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_time", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_TIME as i64);
    brna.def_property_ui_text(prop, "Stamp Time", "Include the rendered frame timecode as HH:MM:SS.FF in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_date", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_DATE as i64);
    brna.def_property_ui_text(prop, "Stamp Date", "Include the current date in image/video metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_frame", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_FRAME as i64);
    brna.def_property_ui_text(prop, "Stamp Frame", "Include the frame number in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_frame_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_FRAME_RANGE as i64);
    brna.def_property_ui_text(prop, "Stamp Frame", "Include the rendered frame range in image/video metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_CAMERA as i64);
    brna.def_property_ui_text(prop, "Stamp Camera", "Include the name of the active camera in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_lens", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_CAMERALENS as i64);
    brna.def_property_ui_text(prop, "Stamp Lens", "Include the active camera's lens in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_scene", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_SCENE as i64);
    brna.def_property_ui_text(prop, "Stamp Scene", "Include the name of the active scene in image/video metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_note", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_NOTE as i64);
    brna.def_property_ui_text(prop, "Stamp Note", "Include a custom note in image/video metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_marker", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_MARKER as i64);
    brna.def_property_ui_text(prop, "Stamp Marker", "Include the name of the last marker in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_filename", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_FILENAME as i64);
    brna.def_property_ui_text(prop, "Stamp Filename", "Include the .blend filename in image/video metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_sequencer_strip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_SEQSTRIP as i64);
    brna.def_property_ui_text(prop, "Stamp Sequence Strip", "Include the name of the foreground sequence strip in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_render_time", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_RENDERTIME as i64);
    brna.def_property_ui_text(prop, "Stamp Render Time", "Include the render time in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "stamp_note_text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("stamp_udata"));
    brna.def_property_ui_text(prop, "Stamp Note Text", "Custom text to appear in the stamp note");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_DRAW as i64);
    brna.def_property_ui_text(prop, "Stamp Output", "Render the stamp info text in the rendered image");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_labels", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("stamp"), R_STAMP_HIDE_LABELS as i64);
    brna.def_property_ui_text(prop, "Stamp Labels", "Display stamp labels (\"Camera\" in front of camera name, etc.)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "metadata_input", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("stamp"));
    brna.def_property_enum_items(prop, meta_input_items);
    brna.def_property_ui_text(prop, "Metadata Input", "Where to take the metadata from");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_memory", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_MEMORY as i64);
    brna.def_property_ui_text(prop, "Stamp Peak Memory", "Include the peak memory usage in image metadata");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_stamp_hostname", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stamp"), R_STAMP_HOSTNAME as i64);
    brna.def_property_ui_text(prop, "Stamp Hostname", "Include the hostname of the machine that rendered the frame");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "stamp_font_size", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("stamp_font_id"));
    brna.def_property_range(prop, 8.0, 64.0);
    brna.def_property_ui_text(prop, "Font Size", "Size of the font used when rendering stamp text");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "stamp_foreground", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("fg_stamp"));
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Text Color", "Color to use for stamp text");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "stamp_background", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("bg_stamp"));
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Background", "Color to use behind stamp text");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "sequencer_gl_preview", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("seq_prev_type"));
    brna.def_property_enum_items(prop, rna_enum_shading_type_items);
    brna.def_property_ui_text(prop, "Sequencer Preview Shading", "Display method used in the sequencer view");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_SceneSequencer_update"));
    prop = brna.def_property(srna, "use_sequencer_override_scene_strip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("seq_flag"), R_SEQ_OVERRIDE_SCENE_SETTINGS as i64);
    brna.def_property_ui_text(prop, "Override Scene Settings", "Use Workbench render and world settings from the sequencer scene, instead of each strip's scene");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_SceneSequencer_update"));
    prop = brna.def_property(srna, "use_single_layer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_SINGLE_LAYER as i64);
    brna.def_property_ui_text(prop, "Render Single Layer", "Only render the active layer. Only affects rendering from the interface, ignored for rendering from command line.");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "views", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneRenderView");
    brna.def_property_ui_text(prop, "Render Views", "");
    rna_def_render_views(brna, prop);
    prop = brna.def_property(srna, "stereo_views", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("views"), None);
    brna.def_property_collection_funcs(prop, Some("rna_RenderSettings_stereoViews_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "SceneRenderView");
    brna.def_property_ui_text(prop, "Render Views", "");
    prop = brna.def_property(srna, "use_multiview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_MULTIVIEW as i64);
    brna.def_property_ui_text(prop, "Multiple Views", "Use multiple views in the scene");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "views_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, views_format_items);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Setup Stereo Mode", "");
    brna.def_property_enum_funcs(prop, None, Some("rna_RenderSettings_views_format_set"), None);
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "engine", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, engine_items);
    brna.def_property_enum_funcs(prop, Some("rna_RenderSettings_engine_get"), Some("rna_RenderSettings_engine_set"), Some("rna_RenderSettings_engine_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Engine", "Engine to use for rendering");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_RenderSettings_engine_update"));
    prop = brna.def_property(srna, "has_multiple_engines", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_RenderSettings_multiple_engines_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Multiple Engines", "More than one rendering engine is available");
    prop = brna.def_property(srna, "use_spherical_stereo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_RenderSettings_use_spherical_stereo_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Use Spherical Stereo", "Active render engine supports spherical stereo rendering");
    prop = brna.def_property(srna, "use_simplify", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_SIMPLIFY as i64);
    brna.def_property_ui_text(prop, "Use Simplify", "Enable simplification of scene for quicker preview renders");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_Scene_use_simplify_update"));
    prop = brna.def_property(srna, "simplify_subdivision", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("simplify_subsurf"));
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Simplify Subdivision", "Global maximum subdivision level");
    brna.def_property_update(prop, 0, Some("rna_Scene_simplify_update"));
    prop = brna.def_property(srna, "simplify_child_particles", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("simplify_particles"));
    brna.def_property_ui_text(prop, "Simplify Child Particles", "Global child particles percentage");
    brna.def_property_update(prop, 0, Some("rna_Scene_simplify_update"));
    prop = brna.def_property(srna, "simplify_subdivision_render", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("simplify_subsurf_render"));
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Simplify Subdivision", "Global maximum subdivision level during rendering");
    brna.def_property_update(prop, 0, Some("rna_Scene_simplify_update"));
    prop = brna.def_property(srna, "simplify_child_particles_render", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("simplify_particles_render"));
    brna.def_property_ui_text(prop, "Simplify Child Particles", "Global child particles percentage during rendering");
    brna.def_property_update(prop, 0, Some("rna_Scene_simplify_update"));
    prop = brna.def_property(srna, "simplify_volumes", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Simplify Volumes", "Resolution percentage of volume objects in viewport");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_Scene_simplify_volume_update"));
    prop = brna.def_property(srna, "use_simplify_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_SIMPLIFY_NORMALS as i64);
    brna.def_property_ui_text(prop, "Mesh Normals", "Skip computing custom normals and face corner normals for displaying meshes in the viewport");
    brna.def_property_update(prop, 0, Some("rna_Scene_use_simplify_normals_update"));
    prop = brna.def_property(srna, "use_texture_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_USE_TEXTURE_CACHE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Texture Cache", "Load texture tiles at appropriate resolution on demand to reduce memory usage. This avoids loading all textures into memory, at the cost of extra disk space and some performance");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_auto_generate_texture_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("scemode"), R_TEXTURE_CACHE_AUTO_GENERATE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Auto Generate Texture Cache", "Automatically create tx files from image files when rendering, if the files do not exist or are outdated. The path to store the texture cache files is configured in the preferences");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "simplify_gpencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_ENABLE as i64);
    brna.def_property_ui_text(prop, "Simplify", "Simplify Grease Pencil drawing");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "simplify_gpencil_onplay", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_ON_PLAY as i64);
    brna.def_property_ui_text(prop, "Playback Only", "Simplify Grease Pencil only during animation playback");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "simplify_gpencil_antialiasing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_AA as i64);
    brna.def_property_ui_text(prop, "Antialiasing", "Use Antialiasing to smooth stroke edges");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "simplify_gpencil_view_fill", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_FILL as i64);
    brna.def_property_ui_text(prop, "Fill", "Display fill strokes in the viewport");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "simplify_gpencil_modifier", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_MODIFIER as i64);
    brna.def_property_ui_text(prop, "Modifiers", "Display modifiers");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "simplify_gpencil_shader_fx", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_FX as i64);
    brna.def_property_ui_text(prop, "Shader Effects", "Display Shader Effects");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "simplify_gpencil_tint", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("simplify_gpencil"), SIMPLIFY_GPENCIL_TINT as i64);
    brna.def_property_ui_text(prop, "Layers Tinting", "Display layer tint");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "use_persistent_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), R_PERSISTENT_DATA as i64);
    brna.def_property_ui_text(prop, "Persistent Data", "Keep render data around for faster re-renders and animation renders, at the cost of increased memory usage");
    brna.def_property_update(prop, 0, Some("rna_Scene_use_persistent_data_update"));
    prop = brna.def_property(srna, "line_thickness_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("line_thickness_mode"));
    brna.def_property_enum_items(prop, freestyle_thickness_items);
    brna.def_property_ui_text(prop, "Line Thickness Mode", "Line thickness mode for Freestyle line drawing");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "line_thickness", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("unit_line_thickness"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Line Thickness", "Line thickness in pixels");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_Scene_freestyle_update"));
    prop = brna.def_property(srna, "bake", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("bake"));
    brna.def_property_struct_type(prop, "BakeSettings");
    brna.def_property_ui_text(prop, "Bake Data", "");
    prop = brna.def_property(srna, "compositor_device", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, compositor_device_items);
    brna.def_property_ui_text(prop, "Compositor Device", "Set how compositing is executed");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "use_compositor_frames_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("compositor_cache_flags"), SCE_COMPOSITOR_CACHE_FRAMES as i64);
    brna.def_property_ui_text(prop, "Compositor Frames Cache", "Cache the result of the interactive compositor across frames");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "compositor_precision", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("compositor_precision"));
    brna.def_property_enum_items(prop, compositor_precision_items);
    brna.def_property_ui_text(prop, "Compositor Precision", "The precision of compositor intermediate result");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "compositor_denoise_device", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("compositor_denoise_device"));
    brna.def_property_enum_items(prop, compositor_denoise_device_items);
    brna.def_property_enum_default(prop, SCE_COMPOSITOR_DENOISE_DEVICE_AUTO);
    brna.def_property_ui_text(prop, "Compositor Denoise Node Device", "The device to use to process the denoise nodes in the compositor");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "compositor_denoise_preview_quality", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("compositor_denoise_preview_quality"));
    brna.def_property_enum_items(prop, compositor_denoise_quality_items);
    brna.def_property_enum_default(prop, SCE_COMPOSITOR_DENOISE_BALANCED);
    brna.def_property_ui_text(prop, "Compositor Preview Denoise Quality", "The quality used by denoise nodes during viewport and interactive compositing if the nodes' quality option is set to Follow Scene");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "compositor_denoise_final_quality", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("compositor_denoise_final_quality"));
    brna.def_property_enum_items(prop, compositor_denoise_quality_items);
    brna.def_property_enum_default(prop, SCE_COMPOSITOR_DENOISE_HIGH);
    brna.def_property_ui_text(prop, "Compositor Final Denoise Quality", "The quality used by denoise nodes during the compositing of final renders if the nodes' quality option is set to Follow Scene");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_Scene_compositor_update"));
    brna.define_animate_sdna(false);
    rna_def_bake_data(brna);
    brna.define_animate_sdna(true);
    api_scene_render(brna, srna);
}

fn rna_def_scene_objects(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "SceneObjects");
    srna = brna.def_struct("SceneObjects", None);
    brna.def_struct_sdna(srna, "Scene");
    brna.def_struct_ui_text(srna, "Scene Objects", "All of the scene objects");
}

fn rna_def_timeline_markers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "TimelineMarkers");
    srna = brna.def_struct("TimelineMarkers", None);
    brna.def_struct_sdna(srna, "Scene");
    brna.def_struct_ui_text(srna, "Timeline Markers", "Collection of timeline markers");
    func = brna.def_function(srna, "new", Some("rna_TimeLine_add"));
    brna.def_function_ui_description(func, "Add a timeline marker");
    parm = brna.def_string(func, "name", Some("Marker"), 0, "", "New name for the marker (not unique)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame", 1, -MAXFRAME, MAXFRAME, "", "The frame for the new marker", -MAXFRAME, MAXFRAME);
    parm = brna.def_pointer(func, "marker", "TimelineMarker", "", "Newly created timeline marker");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_TimeLine_remove"));
    brna.def_function_ui_description(func, "Remove a timeline marker");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "marker", "TimelineMarker", "", "Timeline marker to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_TimeLine_clear"));
    brna.def_function_ui_description(func, "Remove all timeline markers");
}

fn rna_def_scene_keying_sets(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "KeyingSets");
    srna = brna.def_struct("KeyingSets", None);
    brna.def_struct_sdna(srna, "Scene");
    brna.def_struct_ui_text(srna, "Keying Sets", "Scene keying sets");
    func = brna.def_function(srna, "new", Some("rna_Scene_keying_set_new"));
    brna.def_function_ui_description(func, "Add a new Keying Set to Scene");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_string(func, "idname", Some("KeyingSet"), MAX_NAME, "IDName", "Internal identifier of Keying Set");
    brna.def_string(func, "name", Some("KeyingSet"), MAX_NAME, "Name", "User visible name of Keying Set");
    parm = brna.def_pointer(func, "keyingset", "KeyingSet", "", "Newly created Keying Set");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyingSet");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_Scene_active_keying_set_get"), Some("rna_Scene_active_keying_set_set"), None, None);
    brna.def_property_ui_text(prop, "Active Keying Set", "Active Keying Set used to insert/delete keyframes");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET, None);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("active_keyingset"));
    brna.def_property_int_funcs(prop, Some("rna_Scene_active_keying_set_index_get"), Some("rna_Scene_active_keying_set_index_set"), None);
    brna.def_property_ui_text(prop, "Active Keying Set Index", "Current Keying Set index (negative for 'builtin' and positive for 'absolute')");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET, None);
}

fn rna_def_scene_keying_sets_all(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "KeyingSetsAll");
    srna = brna.def_struct("KeyingSetsAll", None);
    brna.def_struct_sdna(srna, "Scene");
    brna.def_struct_path_func(srna, Some("rna_Scene_KeyingsSetsAll_path"));
    brna.def_struct_ui_text(srna, "Keying Sets All", "All available keying sets");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyingSet");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_Scene_active_keying_set_get"), Some("rna_Scene_active_keying_set_set"), None, None);
    brna.def_property_ui_text(prop, "Active Keying Set", "Active Keying Set used to insert/delete keyframes");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET, None);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("active_keyingset"));
    brna.def_property_int_funcs(prop, Some("rna_Scene_active_keying_set_index_get"), Some("rna_Scene_active_keying_set_index_set"), None);
    brna.def_property_ui_text(prop, "Active Keying Set Index", "Current Keying Set index (negative for 'builtin' and positive for 'absolute')");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET, None);
}

fn rna_def_selected_uv_element(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SelectedUvElement", Some("PropertyGroup"));
    brna.def_struct_ui_text(srna, "Selected UV Element", "");
    prop = brna.def_property(srna, "element_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_ui_text(prop, "Element Index", "");
    prop = brna.def_property(srna, "face_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_ui_text(prop, "Face Index", "");
}

fn rna_def_display_safe_areas(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("DisplaySafeAreas", None);
    brna.def_struct_ui_text(srna, "Safe Areas", "Safe areas used in 3D view and the sequencer");
    brna.def_struct_sdna(srna, "DisplaySafeAreas");
    prop = brna.def_property(srna, "title", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("title"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Title Safe Margins", "Safe area for text and graphics");
    brna.def_property_update(prop, NC_SCENE | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "action", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("action"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Action Safe Margins", "Safe area for general elements");
    brna.def_property_update(prop, NC_SCENE | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "title_center", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("title_center"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Center Title Safe Margins", "Safe area for text and graphics in a different aspect ratio");
    brna.def_property_update(prop, NC_SCENE | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "action_center", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("action_center"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Center Action Safe Margins", "Safe area for general elements in a different aspect ratio");
    brna.def_property_update(prop, NC_SCENE | ND_DRAW_RENDER_VIEWPORT, None);
}

fn rna_def_scene_display(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SceneDisplay", None);
    brna.def_struct_ui_text(srna, "Scene Display", "Scene display settings for 3D viewport");
    brna.def_struct_sdna(srna, "SceneDisplay");
    prop = brna.def_property(srna, "light_direction", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_float_sdna(prop, None, Some("light_direction"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Light Direction", "Direction of the light for shadows and highlights");
    brna.def_property_update(prop, NC_SCENE | NA_EDITED, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "shadow_shift", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_text(prop, "Shadow Shift", "Shadow termination angle");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | NA_EDITED, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "shadow_focus", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_ui_text(prop, "Shadow Focus", "Shadow factor hardness");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | NA_EDITED, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "matcap_ssao_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Distance", "Distance of object that contribute to the cavity/edge effect");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    prop = brna.def_property(srna, "matcap_ssao_attenuation", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Attenuation", "Attenuation constant");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    prop = brna.def_property(srna, "matcap_ssao_samples", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Samples", "Number of samples");
    brna.def_property_range(prop, 1.0, 500.0);
    prop = brna.def_property(srna, "render_aa", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_scene_display_aa_methods);
    brna.def_property_ui_text(prop, "Render Anti-Aliasing", "Method of anti-aliasing when rendering final image");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "viewport_aa", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_scene_display_aa_methods);
    brna.def_property_ui_text(prop, "Viewport Anti-Aliasing", "Method of anti-aliasing when rendering 3d viewport");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "shading", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Shading Settings", "Shading settings for OpenGL render engine");
}

fn rna_def_raytrace_eevee(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("RaytraceEEVEE", None);
    brna.def_struct_path_func(srna, Some("rna_RaytraceEEVEE_path"));
    brna.def_struct_ui_text(srna, "EEVEE Raytrace Options", "Quality options for the raytracing pipeline");
    prop = brna.def_property(srna, "resolution_scale", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_resolution_scale_items);
    brna.def_property_ui_text(prop, "Resolution", "Determines the number of rays per pixel. Higher resolution uses more memory.");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_backface_hit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), RAYTRACE_EEVEE_USE_BACKFACE as i64);
    brna.def_property_ui_text(prop, "Hit Backfaces", "Consider rays hitting backfaces as valid");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "backface_radiance_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Backface Radiance Scale", "Amount of the front face lighting to reuse for backface lighting approximation");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_denoise", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), RAYTRACE_EEVEE_USE_DENOISE as i64);
    brna.def_property_ui_text(prop, "Denoise", "Enable noise reduction techniques for raytraced effects");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "denoise_spatial", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("denoise_stages"), RAYTRACE_EEVEE_DENOISE_SPATIAL as i64);
    brna.def_property_ui_text(prop, "Spatial Reuse", "Reuse neighbor pixels' rays");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "denoise_temporal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("denoise_stages"), RAYTRACE_EEVEE_DENOISE_TEMPORAL as i64);
    brna.def_property_ui_text(prop, "Temporal Accumulation", "Accumulate samples by reprojecting last tracing results");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "denoise_bilateral", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("denoise_stages"), RAYTRACE_EEVEE_DENOISE_BILATERAL as i64);
    brna.def_property_ui_text(prop, "Bilateral Filter", "Blur the resolved radiance using a bilateral filter");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "screen_trace_thickness", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Screen-Trace Thickness", "Surface thickness used to detect intersection when using screen-tracing");
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 5.0, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "trace_max_roughness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Raytrace Max Roughness", "Maximum roughness to use the tracing pipeline for. Higher roughness surfaces will use fast GI approximation. A value of 1 will disable fast GI approximation.");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "screen_trace_quality", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Screen-Trace Precision", "Precision of the screen space ray-tracing");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
}

fn rna_def_scene_eevee(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static eevee_shadow_size_items: &[EnumPropertyItem] = &[
        item(128, "128", 0, "128 px", ""),
        item(256, "256", 0, "256 px", ""),
        item(512, "512", 0, "512 px", ""),
        item(1024, "1024", 0, "1024 px", ""),
        item(2048, "2048", 0, "2048 px", ""),
        item(4096, "4096", 0, "4096 px", ""),
    ];
    static eevee_pool_size_items: &[EnumPropertyItem] = &[
        item(16, "16", 0, "16 MB", ""),
        item(32, "32", 0, "32 MB", ""),
        item(64, "64", 0, "64 MB", ""),
        item(128, "128", 0, "128 MB", ""),
        item(256, "256", 0, "256 MB", ""),
        item(512, "512", 0, "512 MB", ""),
        item(1024, "1024", 0, "1 GB", ""),
    ];
    static eevee_shadow_pool_size_items: &[EnumPropertyItem] = &[
        item(16, "16", 0, "16 MB", ""),
        item(32, "32", 0, "32 MB", ""),
        item(64, "64", 0, "64 MB", ""),
        item(128, "128", 0, "128 MB", ""),
        item(256, "256", 0, "256 MB", ""),
        item(512, "512", 0, "512 MB", ""),
        item(1024, "1024", 0, "1 GB", ""),
        item(1536, "1536", 0, "1.5 GB", ""),
        item(2048, "2048", 0, "2 GB", ""),
    ];
    static eevee_gi_visibility_size_items: &[EnumPropertyItem] = &[
        item(8, "8", 0, "8 px", ""),
        item(16, "16", 0, "16 px", ""),
        item(32, "32", 0, "32 px", ""),
        item(64, "64", 0, "64 px", ""),
    ];
    static ray_tracing_method_items: &[EnumPropertyItem] = &[
        item(RAYTRACE_EEVEE_METHOD_PROBE, "PROBE", 0, "Light Probe", "Use light probes to find scene intersection"),
        item(RAYTRACE_EEVEE_METHOD_SCREEN, "SCREEN", 0, "Screen-Trace", "Raytrace against the depth buffer. Fallback to light probes for invalid rays."),
    ];
    static fast_gi_method_items: &[EnumPropertyItem] = &[
        item(FAST_GI_AO_ONLY, "AMBIENT_OCCLUSION_ONLY", 0, "Ambient Occlusion", "Use ambient occlusion instead of full global illumination"),
        item(FAST_GI_FULL, "GLOBAL_ILLUMINATION", 0, "Global Illumination", "Compute global illumination taking into account light bouncing off surrounding objects"),
    ];
    srna = brna.def_struct("SceneEEVEE", None);
    brna.def_struct_path_func(srna, Some("rna_SceneEEVEE_path"));
    brna.def_struct_ui_text(srna, "Scene Display", "Scene display settings for 3D viewport");
    prop = brna.def_property(srna, "gi_diffuse_bounces", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Diffuse Bounces", "Number of times the light is reinjected inside light grids, 0 disable indirect diffuse light");
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "gi_cubemap_resolution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_shadow_size_items);
    brna.def_property_ui_text(prop, "Cubemap Size", "Size of every cubemaps");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_SceneEEVEE_gi_cubemap_resolution_update"));
    prop = brna.def_property(srna, "gi_visibility_resolution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_gi_visibility_size_items);
    brna.def_property_ui_text(prop, "Irradiance Visibility Size", "Size of the shadow map applied to each irradiance sample");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "gi_glossy_clamp", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Clamp Glossy", "Clamp pixel intensity to reduce noise inside glossy reflections from reflection cubemaps (0 to disable)");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "gi_irradiance_pool_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_pool_size_items);
    brna.def_property_ui_text(prop, "Irradiance Pool Size", "Size of the irradiance pool, a bigger pool size allows for more irradiance grid in the scene but might not fit into GPU memory and decrease performance");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "taa_samples", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Viewport Samples", "Number of samples, unlimited if 0");
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "taa_render_samples", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Render Samples", "Number of samples per pixel for rendering");
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_taa_reprojection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_TAA_REPROJECTION as i64);
    brna.def_property_ui_text(prop, "Viewport Denoising", "Denoise image using temporal reprojection (can leave some ghosting)");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "ray_tracing_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, ray_tracing_method_items);
    brna.def_property_ui_text(prop, "Tracing Method", "Select the tracing method used to find scene-ray intersections");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_shadow_jitter_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_SHADOW_JITTERED_VIEWPORT as i64);
    brna.def_property_ui_text(prop, "Jittered Shadows (Viewport)", "Enable jittered shadows on the viewport. (Jittered shadows are always enabled for final renders).");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "time_limit", PROP_FLOAT, PROP_TIME_ABSOLUTE);
    brna.def_property_ui_text(prop, "Time Limit", "Limit the render time. Zero disables the limit.");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "clamp_surface_direct", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Clamp Surface Direct", "If non-zero, the maximum value for lights contribution on a surface. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by light objects.");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "clamp_surface_indirect", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Clamp Surface Indirect", "If non-zero, the maximum value for indirect lighting on surface. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by ray-tracing and light-probes.");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_SceneEEVEE_clamp_surface_indirect_update"));
    prop = brna.def_property(srna, "clamp_volume_direct", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Clamp Volume Direct", "If non-zero, the maximum value for lights contribution in volumes. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by light objects.");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "clamp_volume_indirect", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Clamp Volume Indirect", "If non-zero, the maximum value for indirect lighting in volumes. Higher values will be scaled down to avoid too much noise and slow convergence at the cost of accuracy. Used by light-probes.");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "direct_light_intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Direct Light Strength", "Scale the contribution of direct lighting");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 3.0, 1.0, 3);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "indirect_light_intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Indirect Light Strength", "Scale the contribution of indirect lighting");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 3.0, 1.0, 3);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Start", "Start distance of the volumetric effect");
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_end", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "End", "End distance of the volumetric effect");
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_tile_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_resolution_scale_items);
    brna.def_property_ui_text(prop, "Resolution", "Control the quality of the volumetric effects. Higher resolution uses more memory.");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_samples", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Steps", "Number of steps to compute volumetric effects. Higher step count increase VRAM usage and quality.");
    brna.def_property_range(prop, 1.0, 256.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_sample_distribution", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Exponential Sampling", "Distribute more samples closer to the camera");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_ray_depth", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Volume Max Ray Depth", "Maximum surface intersection count used by the accurate volume intersection method. Will create artifact if it is exceeded. Higher count increases VRAM usage.");
    brna.def_property_range(prop, 1.0, 16.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_light_clamp", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Clamp", "Maximum light contribution, reducing noise");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_volumetric_shadows", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_VOLUMETRIC_SHADOWS as i64);
    brna.def_property_ui_text(prop, "Volumetric Shadows", "Cast shadows from volumetric materials onto volumetric materials (Very expensive)");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "volumetric_shadow_samples", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 128.0);
    brna.def_property_ui_text(prop, "Volumetric Shadow Samples", "Number of samples to compute volumetric shadowing");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_volume_custom_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_VOLUME_CUSTOM_RANGE as i64);
    brna.def_property_ui_text(prop, "Volume Custom Range", "Enable custom start and end clip distances for volume computation");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_fast_gi", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_FAST_GI_ENABLED as i64);
    brna.def_property_ui_text(prop, "Fast GI Approximation", "Use faster global illumination technique for high roughness surfaces");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_thickness_near", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("fast_gi_thickness_near"));
    brna.def_property_ui_text(prop, "Thickness", "Geometric thickness of the surfaces when computing fast GI and ambient occlusion. Reduces light leaking and missing contact occlusion.");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_quality", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Trace Precision", "Precision of the fast GI ray marching");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_step_count", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 1.0, 64.0);
    brna.def_property_ui_text(prop, "Step Count", "Amount of screen sample per GI ray");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_ray_count", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 1.0, 16.0);
    brna.def_property_ui_text(prop, "Ray Count", "Amount of GI ray to trace for each pixel");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, fast_gi_method_items);
    brna.def_property_ui_text(prop, "Method", "Fast GI approximation method");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Distance", "If non-zero, the maximum distance at which other surfaces will contribute to the fast GI approximation");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Bias", "Bias the shading normal to reduce self intersection artifacts");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 0.5, 1.0, 2);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "fast_gi_resolution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_resolution_scale_items);
    brna.def_property_ui_text(prop, "Resolution", "Control the quality of the fast GI lighting. Higher resolution uses more memory.");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "bokeh_max_size", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_ui_text(prop, "Max Size", "Max size of the bokeh shape for the depth of field (lower is faster)");
    brna.def_property_range(prop, 0.0, 2000.0);
    brna.def_property_ui_range(prop, 0.0, 200.0, 100.0, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "bokeh_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Sprite Threshold", "Brightness threshold for using sprite base depth of field");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 10.0, 2);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "bokeh_neighbor_max", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Neighbor Rejection", "Maximum brightness to consider when rejecting bokeh sprites based on neighborhood (lower is faster)");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 40.0, 10.0, 2);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_bokeh_jittered", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_DOF_JITTER as i64);
    brna.def_property_ui_text(prop, "Jitter Camera", "Jitter camera position to create accurate blurring using render samples (only for final render)");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "bokeh_overblur", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_ui_text(prop, "Over-blur", "Apply blur to each jittered sample to reduce under-sampling artifacts");
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 20.0, 1.0, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "motion_blur_depth_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Bleeding Bias", "Lower values will reduce background bleeding onto foreground elements");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 1000.0, 1.0, 2);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "motion_blur_max", PROP_INT, PROP_PIXEL);
    brna.def_property_ui_text(prop, "Max Blur", "Maximum blur distance a pixel can spread over");
    brna.def_property_range(prop, 0.0, 2048.0);
    brna.def_property_ui_range(prop, 0.0, 512.0, 1.0, -1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "motion_blur_steps", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Motion steps", "Controls accuracy of motion blur, more steps means longer render time");
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_ui_range(prop, 1.0, 64.0, 1.0, -1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_shadows", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_SHADOW_ENABLED as i64);
    brna.def_property_ui_text(prop, "Shadows", "Enable shadow casting from lights");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "shadow_pool_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, eevee_shadow_pool_size_items);
    brna.def_property_ui_text(prop, "Shadow Pool Size", "Size of the shadow pool, a bigger pool size allows for more shadows in the scene but might not fit into GPU memory");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "shadow_ray_count", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 1.0, 4.0);
    brna.def_property_ui_text(prop, "Shadow Ray Count", "Amount of shadow ray to trace for each light");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "shadow_step_count", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 1.0, 16.0);
    brna.def_property_ui_text(prop, "Shadow Step Count", "Amount of shadow map sample per shadow ray");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "light_threshold", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Light Threshold", "Minimum light intensity for a light to contribute to the lighting");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "use_overscan", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_OVERSCAN as i64);
    brna.def_property_ui_text(prop, "Overscan", "Internally render past the image border to avoid screen-space effects disappearing");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "overscan_size", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, None, Some("overscan"));
    brna.def_property_ui_text(prop, "Overscan Size", "Percentage of render size to add as overscan to the internal render buffers");
    brna.def_property_range(prop, 0.0, 50.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 2);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "ray_tracing_options", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RaytraceEEVEE");
    brna.def_property_ui_text(prop, "Reflection Trace Options", "EEVEE settings for tracing reflections");
    prop = brna.def_property(srna, "use_raytracing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_EEVEE_SSR_ENABLED as i64);
    brna.def_property_ui_text(prop, "Use Ray-Tracing", "Enable the ray-tracing module");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "shadow_resolution_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Shadows Resolution Scale", "Resolution percentage of shadow maps");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_SceneEEVEE_shadow_resolution_update"));
}

fn rna_def_scene_gpencil(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SceneGpencil", None);
    brna.def_struct_path_func(srna, Some("rna_SceneGpencil_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Render", "Render settings");
    prop = brna.def_property(srna, "antialias_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("smaa_threshold"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "SMAA Threshold Viewport", "Threshold for edge detection algorithm (higher values might over-blur some part of the image)");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "antialias_threshold_render", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("smaa_threshold_render"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_ui_text(prop, "SMAA Threshold Render", "Threshold for edge detection algorithm (higher values might over-blur some part of the image). Only applies to final render");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    prop = brna.def_property(srna, "aa_samples", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Anti-Aliasing Samples", "Number of supersampling anti-aliasing samples per pixel for final render");
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_ui_range(prop, 1.0, 256.0, 1.0, 3);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "motion_blur_steps", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Motion Blur Steps", "Controls accuracy of motion blur, more steps result in longer render time. Only used when Motion Blur is enabled. Set to 0 to disable motion blur for Grease Pencil");
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_range(prop, 0.0, 64.0, 1.0, -1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    brna.def_property_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
}

fn rna_def_compositor_effect_nodes_properties(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("SceneCompositorEffectProperties", None);
    brna.def_struct_ui_text(srna, "Scene Effect Properties", "");
    brna.def_struct_refine_func(srna, Some("rna_SceneCompositorEffectProperties_refine"));
    brna.def_struct_system_idprops_func(srna, Some("rna_SceneCompositorEffect_idprops"));
    brna.def_struct_path_func(srna, Some("rna_SceneCompositorEffectProperties_path"));
    srna = brna.def_struct("SceneCompositorEffectPropertiesEmpty", None);
    brna.def_struct_ui_text(srna, "Scene Effect Empty Properties", "");
    brna.def_struct_system_idprops_func(srna, Some("rna_SceneCompositorEffect_idprops"));
    brna.def_struct_path_func(srna, Some("rna_SceneCompositorEffectProperties_path"));
}

fn rna_def_compositor_effect(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SceneCompositorEffect", None);
    brna.def_struct_sdna(srna, "SceneCompositorEffect");
    brna.def_struct_ui_text(srna, "Scene Effect", "Compositor effect for scene");
    brna.def_struct_ui_icon(srna, ICON_NODE_COMPOSITING);
    brna.def_struct_path_func(srna, Some("rna_SceneCompositorEffect_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_SceneCompositorEffect_name_set"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "enable_for_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SceneCompositorEffectFlags::EnableForRender as i64);
    brna.def_property_ui_text(prop, "Render", "Use effect during render");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_ON, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_COMPO_RESULT, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "enable_for_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SceneCompositorEffectFlags::EnableForPreview as i64);
    brna.def_property_ui_text(prop, "Preview", "Use effect during preview");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_ON, 1);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_COMPO_RESULT, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "is_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SceneCompositorEffectFlags::IsActive as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_SceneCompositorEffect_is_active_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Is Active", "This effect is active");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SCENE | ND_COMPO_RESULT, Some("rna_Scene_compositor_update"));
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("ui_panel_data_expansion"), UI_PANEL_DATA_EXPAND_ROOT as i64);
    brna.def_property_ui_text(prop, "Expanded", "Show effect expanded");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
    prop = brna.def_property(srna, "show_node_group_selector", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SceneCompositorEffectFlags::ShowNodeGroupSelector as i64);
    brna.def_property_ui_text(prop, "Show Node Group Selector", "");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
    prop = brna.def_property(srna, "node_group", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Node Group", "Node group that controls what this effect does");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_SceneCompositorEffect_node_group_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_SceneCompositorEffect_node_group_update"));
    rna_def_compositor_effect_nodes_properties(brna);
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneCompositorEffectProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    brna.def_property_pointer_funcs(prop, Some("rna_SceneCompositorEffectProperties_get"), None, None, None);
}

fn rna_def_compositor_effects(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "SceneCompositorEffects");
    srna = brna.def_struct("SceneCompositorEffects", None);
    brna.def_struct_sdna(srna, "Scene");
    brna.def_struct_ui_text(srna, "Scene Effects", "Collection of scene effects");
    func = brna.def_function(srna, "new", Some("rna_SceneCompositorEffects_new"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Add a new effect");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "New name for the effect");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "effect", "SceneCompositorEffect", "", "Newly created effect");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_SceneCompositorEffects_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an existing effect from the scene");
    parm = brna.def_pointer(func, "effect", "SceneCompositorEffect", "", "Effect to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_SceneCompositorEffects_clear"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Remove all effects from the strip");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneCompositorEffect");
    brna.def_property_pointer_funcs(prop, Some("rna_SceneCompositorEffects_active_get"), Some("rna_SceneCompositorEffects_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Active Effect", "The active strip effect in the list");
    brna.def_property_update(prop, NC_SCENE | ND_COMPO_RESULT, Some("rna_Scene_compositor_update"));
}

fn rna_def_scene_hydra(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static hydra_export_method_items: &[EnumPropertyItem] = &[
        item(SCE_HYDRA_EXPORT_HYDRA, "HYDRA", 0, "Hydra", "Fast interactive editing through native Hydra integration"),
        item(SCE_HYDRA_EXPORT_USD, "USD", 0, "USD", "Export scene through USD file, for accurate comparison with USD file export"),
    ];
    srna = brna.def_struct("SceneHydra", None);
    brna.def_struct_path_func(srna, Some("rna_SceneHydra_path"));
    brna.def_struct_ui_text(srna, "Scene Hydra", "Scene Hydra render engine settings");
    prop = brna.def_property(srna, "export_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, hydra_export_method_items);
    brna.def_property_ui_text(prop, "Export Method", "How to export the Blender scene to the Hydra render engine");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
}

pub fn def_scene(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static audio_distance_model_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", "No distance attenuation"),
        item(1, "INVERSE", 0, "Inverse", "Inverse distance model"),
        item(2, "INVERSE_CLAMPED", 0, "Inverse Clamped", "Inverse distance model with clamping"),
        item(3, "LINEAR", 0, "Linear", "Linear distance model"),
        item(4, "LINEAR_CLAMPED", 0, "Linear Clamped", "Linear distance model with clamping"),
        item(5, "EXPONENT", 0, "Exponential", "Exponential distance model"),
        item(6, "EXPONENT_CLAMPED", 0, "Exponential Clamped", "Exponential distance model with clamping"),
    ];
    static sync_mode_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "Play Every Frame", "Do not sync, play every frame"),
        item(SCE_FRAME_DROP, "FRAME_DROP", 0, "Frame Dropping", "Drop frames if playback is too slow"),
        item(AUDIO_SYNC, "AUDIO_SYNC", 0, "Sync to Audio", "Sync to audio playback, dropping frames"),
    ];
    static playback_loop_mode_items: &[EnumPropertyItem] = &[
        item(SCE_LOOP_MODE_INFINITE, "INFINITE", 0, "Infinite", "After the last frame, jump back to the first and keep playing, infinitely"),
        item(SCE_LOOP_MODE_STOP_END_FRAME, "STOP_END_FRAME", 0, "Stop at End Frame", "Stop playback at the last frame, without looping"),
        item(SCE_LOOP_MODE_STOP_START_FRAME, "STOP_START_FRAME", 0, "Stop at Start Frame", "After the last frame, jump back to the first and stop playback"),
        item(SCE_LOOP_MODE_RESTORE, "RESTORE", 0, "Restore Frame", "After the last frame, stop at the frame the playback started from"),
        item(SCE_LOOP_MODE_BOUNCE, "BOUNCE", 0, "Bounce", "At the last frame, reverse playback"),
    ];
    static time_jump_unit_items: &[EnumPropertyItem] = &[
        item(SCE_TIME_JUMP_FRAME, "FRAME", 0, "Frame", "Jump by frames"),
        item(SCE_TIME_JUMP_SECOND, "SECOND", 0, "Second", "Jump by seconds"),
    ];
    srna = brna.def_struct("Scene", Some("ID"));
    brna.def_struct_ui_text(srna, "Scene", "Scene data-block, consisting in objects and defining time and render related settings");
    brna.def_struct_ui_icon(srna, ICON_SCENE_DATA);
    brna.def_struct_clear_flag(srna, STRUCT_ID_REFCOUNT);
    prop = brna.def_property(srna, "camera", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Camera_object_poll"));
    brna.def_property_ui_text(prop, "Camera", "Active camera, used for rendering the scene");
    brna.def_property_update(prop, NC_SCENE | NA_EDITED, Some("rna_Scene_camera_update"));
    prop = brna.def_property(srna, "background_set", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("set"));
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, None, Some("rna_Scene_set_set"), None, None);
    brna.def_property_ui_text(prop, "Background Scene", "Background set scene");
    brna.def_property_update(prop, NC_SCENE | NA_EDITED, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "world", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "World", "World used for rendering the scene");
    brna.def_property_translation_context(prop, Some("World"));
    brna.def_property_update(prop, NC_SCENE | ND_WORLD, Some("rna_Scene_world_update"));
    prop = brna.def_property(srna, "objects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_ui_text(prop, "Objects", "");
    brna.def_property_collection_funcs(prop, Some("rna_Scene_objects_begin"), Some("rna_Scene_objects_next"), Some("rna_Scene_objects_end"), Some("rna_Scene_objects_get"), None, None, None, None);
    rna_def_scene_objects(brna, prop);
    prop = brna.def_property(srna, "frame_current", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("r.cfra"));
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_int_funcs(prop, None, Some("rna_Scene_frame_current_set"), None);
    brna.def_property_ui_text(prop, "Current Frame", "Current frame, to update animation data from Python frame_set() instead");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, Some("rna_Scene_frame_update_context"));
    prop = brna.def_property(srna, "frame_subframe", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("r.subframe"));
    brna.def_property_ui_text(prop, "Current Subframe", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 2);
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, Some("rna_Scene_frame_update"));
    prop = brna.def_property(srna, "frame_float", PROP_FLOAT, PROP_TIME);
    brna.def_property_ui_text(prop, "Current Subframe", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_range(prop, MINAFRAME as f64, MAXFRAME as f64, 0.1, 2);
    brna.def_property_float_funcs(prop, Some("rna_Scene_frame_float_get"), Some("rna_Scene_frame_float_set"), None);
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, Some("rna_Scene_frame_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("r.sfra"));
    brna.def_property_int_funcs(prop, None, Some("rna_Scene_start_frame_set"), None);
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Start Frame", "First frame of the playback/rendering range");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME_RANGE, Some("rna_Scene_frame_range_update"));
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("r.efra"));
    brna.def_property_int_funcs(prop, None, Some("rna_Scene_end_frame_set"), None);
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "End Frame", "Final frame of the playback/rendering range");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME_RANGE, Some("rna_Scene_frame_range_update"));
    prop = brna.def_property(srna, "frame_step", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("r.frame_step"));
    brna.def_property_range(prop, 0.0, MAXFRAME as f64);
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Frame Step", "Number of frames to skip forward while rendering/playing back each frame");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "time_jump_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("r.time_jump_unit"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, time_jump_unit_items);
    brna.def_property_ui_text(prop, "Time Jump Unit", "Which unit to use for time jumps in the timeline");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_SCENE | ND_FRAME_RANGE, None);
    prop = brna.def_property(srna, "time_jump_delta", PROP_FLOAT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_sdna(prop, None, Some("r.time_jump_delta"));
    brna.def_property_range(prop, 0.1, FLT_MAX);
    brna.def_property_ui_text(prop, "Time Jump Delta", "Number of frames or seconds to jump forward or backward");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME_RANGE, None);
    prop = brna.def_property(srna, "frame_current_final", PROP_FLOAT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE | PROP_EDITABLE);
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_float_funcs(prop, Some("rna_Scene_frame_current_final_get"), None, None);
    brna.def_property_ui_text(prop, "Current Frame Final", "Current frame with subframe and time remapping applied");
    prop = brna.def_property(srna, "lock_frame_selection_to_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("r.flag"), SCER_LOCK_FRAME_SELECTION as i64);
    brna.def_property_ui_text(prop, "Lock Frame Selection", "Don't allow frame to be selected with mouse outside of frame range");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "allow_preroll", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("r.flag"), SCER_ALLOW_PREROLL as i64);
    brna.def_property_ui_text(prop, "Allow Preroll", "Allows playing back frames before the playback start frame");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "use_preview_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("r.flag"), SCER_PRV_RANGE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Scene_use_preview_range_set"));
    brna.def_property_ui_text(prop, "Use Preview Range", "Use an alternative start/end frame range for animation playback and view renders");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    brna.def_property_ui_icon(prop, ICON_PREVIEW_RANGE, 0);
    prop = brna.def_property(srna, "frame_preview_start", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("r.psfra"));
    brna.def_property_int_funcs(prop, None, Some("rna_Scene_preview_range_start_frame_set"), None);
    brna.def_property_ui_text(prop, "Preview Range Start Frame", "Alternative start frame for UI playback");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "frame_preview_end", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("r.pefra"));
    brna.def_property_int_funcs(prop, None, Some("rna_Scene_preview_range_end_frame_set"), None);
    brna.def_property_ui_text(prop, "Preview Range End Frame", "Alternative end frame for UI playback");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "show_subframe", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("r.flag"), SCER_SHOW_SUBFRAME as i64);
    brna.def_property_ui_text(prop, "Show Subframe", "Display and allow setting fractional frame values for the current frame");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, Some("rna_Scene_show_subframe_update"));
    prop = brna.def_property(srna, "show_keys_from_selected_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SCE_KEYS_NO_SELONLY as i64);
    brna.def_property_ui_text(prop, "Only Show Selected", "Only include channels relating to selected objects and data");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "wrap_timeline_navigation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_boolean_sdna(prop, None, Some("r.flag"), SCER_WRAP_TIMELINE_NAVIGATION as i64);
    brna.def_property_ui_text(prop, "Wrap Timeline", "Wrap the playhead around the playback range when navigating the timeline");
    brna.def_property_update(prop, NC_SCENE | ND_FRAME, None);
    prop = brna.def_property(srna, "use_stamp_note", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("r.stamp_udata"));
    brna.def_property_ui_text(prop, "Stamp Note", "User defined note for the render stamping");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, None);
    rna_def_animdata_common(brna, srna);
    prop = brna.def_property(srna, "is_nla_tweakmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_NLA_EDIT_ON as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "NLA Tweak Mode", "Whether there is any action referenced by NLA being edited (strictly read-only)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "use_custom_simulation_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SCE_CUSTOM_SIMULATION_RANGE as i64);
    brna.def_property_ui_text(prop, "Custom Simulation Range", "Use a simulation range that is different from the scene range for simulation nodes that don't override the frame range themselves");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "simulation_frame_start", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Simulation Frame Start", "Frame at which simulations start");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "simulation_frame_end", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Simulation Frame End", "Frame at which simulations end");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_set_update"));
    prop = brna.def_property(srna, "sync_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_Scene_sync_mode_get"), Some("rna_Scene_sync_mode_set"), None);
    brna.def_property_enum_items(prop, sync_mode_items);
    brna.def_property_enum_default(prop, AUDIO_SYNC);
    brna.def_property_ui_text(prop, "Sync Mode", "How to sync playback");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "playback_loop_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, playback_loop_mode_items);
    brna.def_property_enum_default(prop, SCE_LOOP_MODE_INFINITE);
    brna.def_property_ui_text(prop, "Loop Mode", "What to do when playback reaches the last frame");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "compositor_effects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneCompositorEffect");
    brna.def_property_ui_text(prop, "Scene Effects", "Compositor effects for this scene");
    rna_def_compositor_effects(brna, prop);
    prop = brna.def_property(srna, "compositing_node_group", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeTree");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "Returns and sets the node group of the active scene compositor effect. Creates a new effect if none exists");
    brna.def_property_update(prop, 0, Some("rna_Scene_compositing_node_group_update"));
    brna.def_property_pointer_funcs(prop, Some("rna_Scene_compositing_node_group_get"), Some("rna_Scene_compositing_node_group_set"), None, Some("rna_Scene_compositing_node_group_poll"));
    brna.def_property_deprecated(prop, "Use compositor_effects instead.", 500, 600);
    prop = brna.def_property(srna, "use_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_nodes"), 1);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Use Nodes", "Enable the compositing node group.");
    brna.def_property_boolean_funcs(prop, Some("rna_Scene_use_nodes_get"), Some("rna_Scene_use_nodes_set"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility reasons. Setting the property has no effect, and getting it always returns True. Use #scene.render.use_compositing to turn compositing to enable or disable compositing.", 500, 600);
    prop = brna.def_property(srna, "sequence_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ed"));
    brna.def_property_struct_type(prop, "SequenceEditor");
    brna.def_property_ui_text(prop, "Sequence Editor", "");
    prop = brna.def_property(srna, "keying_sets", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("keyingsets"), None);
    brna.def_property_struct_type(prop, "KeyingSet");
    brna.def_property_ui_text(prop, "Absolute Keying Sets", "Absolute Keying Sets for this Scene");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET, None);
    rna_def_scene_keying_sets(brna, prop);
    prop = brna.def_property(srna, "keying_sets_all", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Scene_all_keyingsets_begin"), Some("rna_Scene_all_keyingsets_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "KeyingSet");
    brna.def_property_ui_text(prop, "All Keying Sets", "All Keying Sets available for use (Builtins and Absolute Keying Sets for this Scene)");
    brna.def_property_update(prop, NC_SCENE | ND_KEYINGSET, None);
    rna_def_scene_keying_sets_all(brna, prop);
    prop = brna.def_property(srna, "rigidbody_world", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("rigidbody_world"));
    brna.def_property_struct_type(prop, "RigidBodyWorld");
    brna.def_property_ui_text(prop, "Rigid Body World", "");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Physics_relations_update"));
    prop = brna.def_property(srna, "tool_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_pointer_sdna(prop, None, Some("toolsettings"));
    brna.def_property_struct_type(prop, "ToolSettings");
    brna.def_property_ui_text(prop, "Tool Settings", "");
    prop = brna.def_property(srna, "unit_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("unit"));
    brna.def_property_struct_type(prop, "UnitSettings");
    brna.def_property_ui_text(prop, "Unit Settings", "Unit editing settings");
    prop = brna.def_property(srna, "gravity", PROP_FLOAT, PROP_ACCELERATION);
    brna.def_property_float_sdna(prop, None, Some("physics_settings.gravity"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_range(prop, -200.0, 200.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Gravity", "Constant acceleration in a given direction");
    brna.def_property_update(prop, 0, Some("rna_Physics_update"));
    prop = brna.def_property(srna, "use_gravity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("physics_settings.flag"), PHYS_GLOBAL_GRAVITY as i64);
    brna.def_property_ui_text(prop, "Global Gravity", "Use global gravity for all dynamics");
    brna.def_property_update(prop, 0, Some("rna_Physics_update"));
    prop = brna.def_property(srna, "render", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("r"));
    brna.def_property_struct_type(prop, "RenderSettings");
    brna.def_property_ui_text(prop, "Render Data", "");
    prop = brna.def_property(srna, "safe_areas", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("safe_areas"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "DisplaySafeAreas");
    brna.def_property_ui_text(prop, "Safe Areas", "");
    prop = brna.def_property(srna, "timeline_markers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("markers"), None);
    brna.def_property_struct_type(prop, "TimelineMarker");
    brna.def_property_ui_text(prop, "Timeline Markers", "Markers used in all timelines for the current scene");
    rna_def_timeline_markers(brna, prop);
    prop = brna.def_property(srna, "transform_orientation_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Scene_transform_orientation_slots_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Scene_transform_orientation_slots_length"), None, None, None);
    brna.def_property_struct_type(prop, "TransformOrientationSlot");
    brna.def_property_ui_text(prop, "Transform Orientation Slots", "");
    prop = brna.def_property(srna, "cursor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("cursor"));
    brna.def_property_struct_type(prop, "View3DCursor");
    brna.def_property_ui_text(prop, "3D Cursor", "");
    prop = brna.def_property(srna, "use_audio", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Scene_use_audio_get"), Some("rna_Scene_use_audio_set"));
    brna.def_property_ui_text(prop, "Play Audio", "Play back of audio from Sequence Editor, otherwise mute audio");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_use_audio_update"));
    prop = brna.def_property(srna, "use_audio_scrub", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("audio.flag"), AUDIO_SCRUB as i64);
    brna.def_property_ui_text(prop, "Audio Scrubbing", "Play audio from Sequence Editor while scrubbing");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "audio_doppler_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("audio.speed_of_sound"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.01, FLT_MAX);
    brna.def_property_ui_text(prop, "Speed of Sound", "Speed of sound for Doppler effect calculation");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_listener_update"));
    prop = brna.def_property(srna, "audio_doppler_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("audio.doppler_factor"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Doppler Factor", "Pitch factor for Doppler effect calculation");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_listener_update"));
    prop = brna.def_property(srna, "audio_distance_model", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("audio.distance_model"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, audio_distance_model_items);
    brna.def_property_ui_text(prop, "Distance Model", "Distance model for distance attenuation calculation");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_listener_update"));
    prop = brna.def_property(srna, "audio_volume", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("audio.volume"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Volume", "Audio volume");
    brna.def_property_translation_context(prop, Some("Sound"));
    brna.def_property_update(prop, NC_SCENE, None);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Scene_volume_update"));
    func = brna.def_function(srna, "update_render_engine", Some("rna_Scene_update_render_engine"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Trigger a render engine update");
    func = brna.def_function(srna, "statistics", Some("rna_Scene_statistics_string_get"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "view_layer", "ViewLayer", "View Layer", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "statistics", None, 0, "Statistics", "");
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "annotation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gpd"));
    brna.def_property_struct_type(prop, "Annotation");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_GPencil_datablocks_annotations_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Annotations", "Data-block used for annotations in the 3D view");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_EDITED, None);
    prop = brna.def_property(srna, "active_clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("clip"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_ui_text(prop, "Active Movie Clip", "Active Movie Clip that can be used by motion tracking constraints or as a camera's background image");
    brna.def_property_update(prop, NC_SCENE | ND_DRAW_RENDER_VIEWPORT, None);
    prop = brna.def_property(srna, "view_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("view_settings"));
    brna.def_property_struct_type(prop, "ColorManagedViewSettings");
    brna.def_property_ui_text(prop, "View Settings", "Color management settings applied on image before saving");
    prop = brna.def_property(srna, "display_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("display_settings"));
    brna.def_property_struct_type(prop, "ColorManagedDisplaySettings");
    brna.def_property_ui_text(prop, "Display Settings", "Settings of device saved image would be displayed on");
    prop = brna.def_property(srna, "sequencer_colorspace_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("sequencer_colorspace_settings"));
    brna.def_property_struct_type(prop, "ColorManagedSequencerColorspaceSettings");
    brna.def_property_ui_text(prop, "Sequencer Color Space Settings", "Settings of color space sequencer is working in");
    prop = brna.def_property(srna, "view_layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("view_layers"), None);
    brna.def_property_struct_type(prop, "ViewLayer");
    brna.def_property_ui_text(prop, "View Layers", "");
    rna_def_view_layers(brna, prop);
    prop = brna.def_property(srna, "collection", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("master_collection"));
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Collection", "Scene root collection that owns all the objects and other collections instantiated in the scene");
    prop = brna.def_property(srna, "display", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("display"));
    brna.def_property_struct_type(prop, "SceneDisplay");
    brna.def_property_ui_text(prop, "Scene Display", "Scene display settings for 3D viewport");
    prop = brna.def_property(srna, "eevee", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneEEVEE");
    brna.def_property_ui_text(prop, "EEVEE", "EEVEE settings for the scene");
    prop = brna.def_property(srna, "grease_pencil_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneGpencil");
    brna.def_property_ui_text(prop, "Grease Pencil", "Grease Pencil settings for the scene");
    prop = brna.def_property(srna, "hydra", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SceneHydra");
    brna.def_property_ui_text(prop, "Hydra", "Hydra settings for the scene");
    brna.define_animate_sdna(false);
    rna_def_tool_settings(brna);
    rna_def_gpencil_interpolate(brna);
    rna_def_curve_paint_settings(brna);
    rna_def_sequencer_tool_settings(brna);
    rna_def_statvis(brna);
    rna_def_unit_settings(brna);
    rna_def_scene_image_format_data(brna);
    rna_def_transform_orientation(brna);
    rna_def_transform_orientation_slot(brna);
    rna_def_view3d_cursor(brna);
    rna_def_selected_uv_element(brna);
    rna_def_display_safe_areas(brna);
    rna_def_scene_display(brna);
    rna_def_raytrace_eevee(brna);
    rna_def_scene_eevee(brna);
    rna_def_scene_hydra(brna);
    rna_def_view_layer_aov(brna);
    rna_def_view_layer_lightgroup(brna);
    rna_def_view_layer_eevee(brna);
    rna_def_scene_gpencil(brna);
    brna.define_animate_sdna(true);
    rna_def_compositor_effect(brna);
    rna_def_scene_render_data(brna);
    rna_def_scene_render_view(brna);
    api_scene(brna, srna);
}

// By hand (tools/by_hand).

/// The last two snap elements, which snap each object on its own.
static rna_enum_snap_element_individual_items: &[EnumPropertyItem] =
    rna_enum_snap_element_items.split_at(rna_enum_snap_element_items.len() - 2).1;
