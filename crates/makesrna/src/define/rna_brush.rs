// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_brush.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static prop_direction_items: &[EnumPropertyItem] = &[
    item(0, "ADD", ICON_ADD, "Add", "Add effect of brush"),
    item(BRUSH_DIR_IN, "SUBTRACT", ICON_REMOVE, "Subtract", "Subtract effect of brush"),
];

pub(crate) static sculpt_stroke_method_items: &[EnumPropertyItem] = &[
    item(BRUSH_STROKE_DOTS, "DOTS", 0, "Dots", "Apply paint on each mouse move step"),
    item(BRUSH_STROKE_DRAG_DOT, "DRAG_DOT", 0, "Drag Dot", "Allows a single dot to be carefully positioned"),
    item(BRUSH_STROKE_SPACE, "SPACE", 0, "Space", "Limit brush application to the distance specified by spacing"),
    item(BRUSH_STROKE_AIRBRUSH, "AIRBRUSH", 0, "Airbrush", "Keep applying paint effect while holding mouse (spray)"),
    item(BRUSH_STROKE_ANCHORED, "ANCHORED", 0, "Anchored", "Keep the brush anchored to the initial location"),
    item(BRUSH_STROKE_LINE, "LINE", 0, "Line", "Draw a line with dabs separated according to spacing"),
    item(BRUSH_STROKE_CURVE, "CURVE", 0, "Curve", "Define the stroke curve with a Bézier curve (dabs are separated according to spacing)"),
];

pub(crate) static rna_enum_brush_texture_slot_map_all_mode_items: &[EnumPropertyItem] = &[
    item(MTEX_MAP_MODE_VIEW, "VIEW_PLANE", 0, "View Plane", ""),
    item(MTEX_MAP_MODE_AREA, "AREA_PLANE", 0, "Area Plane", ""),
    item(MTEX_MAP_MODE_TILED, "TILED", 0, "Tiled", ""),
    item(MTEX_MAP_MODE_3D, "3D", 0, "3D", ""),
    item(MTEX_MAP_MODE_RANDOM, "RANDOM", 0, "Random", ""),
    item(MTEX_MAP_MODE_STENCIL, "STENCIL", 0, "Stencil", ""),
];

pub static rna_enum_brush_curve_preset_items: &[EnumPropertyItem] = &[
    item(BRUSH_CURVE_CUSTOM, "CUSTOM", ICON_RNDCURVE, "Custom", ""),
    item(BRUSH_CURVE_SMOOTH, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", ""),
    item(BRUSH_CURVE_SMOOTHER, "SMOOTHER", ICON_SMOOTHCURVE, "Smoother", ""),
    item(BRUSH_CURVE_SPHERE, "SPHERE", ICON_SPHERECURVE, "Sphere", ""),
    item(BRUSH_CURVE_ROOT, "ROOT", ICON_ROOTCURVE, "Root", ""),
    item(BRUSH_CURVE_SHARP, "SHARP", ICON_SHARPCURVE, "Sharp", ""),
    item(BRUSH_CURVE_LIN, "LIN", ICON_LINCURVE, "Linear", ""),
    item(BRUSH_CURVE_POW4, "POW4", ICON_SHARPCURVE, "Sharper", ""),
    item(BRUSH_CURVE_INVSQUARE, "INVSQUARE", ICON_INVERSESQUARECURVE, "Inverse Square", ""),
    item(BRUSH_CURVE_CONSTANT, "CONSTANT", ICON_NOCURVE, "Constant", ""),
];

pub static rna_enum_shared_automasking_flag_items: &[EnumPropertyItem] = &[
    item(BRUSH_AUTOMASKING_TOPOLOGY, "use_automasking_topology", 0, "Topology", "Affect only vertices connected to the active vertex under the brush"),
    item(BRUSH_AUTOMASKING_FACE_SETS, "use_automasking_face_sets", 0, "Face Sets", "Affect only vertices that share face sets with the active vertex"),
    item(BRUSH_AUTOMASKING_BOUNDARY_EDGES, "use_automasking_boundary_edges", 0, "Mesh Boundary Auto-Masking", "Do not affect non manifold boundary edges"),
    item(BRUSH_AUTOMASKING_BOUNDARY_FACE_SETS, "use_automasking_boundary_face_sets", 0, "Face Sets Boundary Automasking", "Do not affect vertices that belong to a face set boundary"),
    item(BRUSH_AUTOMASKING_CAVITY_NORMAL, "use_automasking_cavity", 0, "Cavity Mask", "Do not affect vertices on peaks, based on the surface curvature"),
    item(BRUSH_AUTOMASKING_CAVITY_INVERTED, "use_automasking_cavity_inverted", 0, "Inverted Cavity Mask", "Do not affect vertices within crevices, based on the surface curvature"),
    item(BRUSH_AUTOMASKING_CAVITY_USE_CURVE, "use_automasking_custom_cavity_curve", 0, "Custom Cavity Curve", "Use custom curve"),
    item(BRUSH_AUTOMASKING_BRUSH_NORMAL, "use_automasking_start_normal", 0, "Area Normal", "Affect only vertices with a similar normal to where the stroke starts"),
    item(BRUSH_AUTOMASKING_VIEW_NORMAL, "use_automasking_view_normal", 0, "View Normal", "Affect only vertices with a normal that faces the viewer"),
    item(BRUSH_AUTOMASKING_VIEW_OCCLUSION, "use_automasking_view_occlusion", 0, "Occlusion", "Only affect vertices that are not occluded by other faces (slower performance)"),
];

pub static rna_enum_brush_sculpt_brush_type_items: &[EnumPropertyItem] = &[
    item(SCULPT_BRUSH_TYPE_DRAW, "DRAW", 0, "Draw", ""),
    item(SCULPT_BRUSH_TYPE_DRAW_SHARP, "DRAW_SHARP", 0, "Draw Sharp", ""),
    item(SCULPT_BRUSH_TYPE_CLAY, "CLAY", 0, "Clay", ""),
    item(SCULPT_BRUSH_TYPE_CLAY_STRIPS, "CLAY_STRIPS", 0, "Clay Strips", ""),
    item(SCULPT_BRUSH_TYPE_CLAY_THUMB, "CLAY_THUMB", 0, "Clay Thumb", ""),
    item(SCULPT_BRUSH_TYPE_LAYER, "LAYER", 0, "Layer", ""),
    item(SCULPT_BRUSH_TYPE_INFLATE, "INFLATE", 0, "Inflate", ""),
    item(SCULPT_BRUSH_TYPE_BLOB, "BLOB", 0, "Blob", ""),
    item(SCULPT_BRUSH_TYPE_CREASE, "CREASE", 0, "Crease", ""),
    item_opt(0, "", 0, None, None),
    item(SCULPT_BRUSH_TYPE_SMOOTH, "SMOOTH", 0, "Smooth", ""),
    item(SCULPT_BRUSH_TYPE_PLANE, "PLANE", 0, "Plane", ""),
    item(SCULPT_BRUSH_TYPE_MULTIPLANE_SCRAPE, "MULTIPLANE_SCRAPE", 0, "Multi-plane Scrape", ""),
    item(SCULPT_BRUSH_TYPE_PINCH, "PINCH", 0, "Pinch", ""),
    item_opt(0, "", 0, None, None),
    item(SCULPT_BRUSH_TYPE_GRAB, "GRAB", 0, "Grab", ""),
    item(SCULPT_BRUSH_TYPE_ELASTIC_DEFORM, "ELASTIC_DEFORM", 0, "Elastic Deform", ""),
    item(SCULPT_BRUSH_TYPE_SNAKE_HOOK, "SNAKE_HOOK", 0, "Snake Hook", ""),
    item(SCULPT_BRUSH_TYPE_THUMB, "THUMB", 0, "Thumb", ""),
    item(SCULPT_BRUSH_TYPE_POSE, "POSE", 0, "Pose", ""),
    item(SCULPT_BRUSH_TYPE_NUDGE, "NUDGE", 0, "Nudge", ""),
    item(SCULPT_BRUSH_TYPE_ROTATE, "ROTATE", 0, "Rotate", ""),
    item(SCULPT_BRUSH_TYPE_SLIDE_RELAX, "TOPOLOGY", 0, "Slide Relax", ""),
    item(SCULPT_BRUSH_TYPE_BOUNDARY, "BOUNDARY", 0, "Boundary", ""),
    item(SCULPT_BRUSH_TYPE_SCENE_PROJECT, "SCENE_PROJECT", 0, "Scene Project", ""),
    item_opt(0, "", 0, None, None),
    item(SCULPT_BRUSH_TYPE_CLOTH, "CLOTH", 0, "Cloth", ""),
    item(SCULPT_BRUSH_TYPE_SIMPLIFY, "SIMPLIFY", 0, "Simplify", ""),
    item(SCULPT_BRUSH_TYPE_MASK, "MASK", 0, "Mask", ""),
    item(SCULPT_BRUSH_TYPE_DRAW_FACE_SETS, "DRAW_FACE_SETS", 0, "Draw Face Sets", ""),
    item(SCULPT_BRUSH_TYPE_DISPLACEMENT_ERASER, "DISPLACEMENT_ERASER", 0, "Multires Displacement Eraser", ""),
    item(SCULPT_BRUSH_TYPE_DISPLACEMENT_SMEAR, "DISPLACEMENT_SMEAR", 0, "Multires Displacement Smear", ""),
    item(SCULPT_BRUSH_TYPE_PAINT, "PAINT", 0, "Paint", ""),
    item(SCULPT_BRUSH_TYPE_SMEAR, "SMEAR", 0, "Smear", ""),
    item(SCULPT_BRUSH_TYPE_BLUR, "BLUR", 0, "Blur", ""),
];

pub static rna_enum_brush_vertex_brush_type_items: &[EnumPropertyItem] = &[
    item(VPAINT_BRUSH_TYPE_DRAW, "DRAW", 0, "Draw", ""),
    item(VPAINT_BRUSH_TYPE_BLUR, "BLUR", 0, "Blur", ""),
    item(VPAINT_BRUSH_TYPE_AVERAGE, "AVERAGE", 0, "Average", ""),
    item(VPAINT_BRUSH_TYPE_SMEAR, "SMEAR", 0, "Smear", ""),
];

pub static rna_enum_brush_weight_brush_type_items: &[EnumPropertyItem] = &[
    item(WPAINT_BRUSH_TYPE_DRAW, "DRAW", 0, "Draw", ""),
    item(WPAINT_BRUSH_TYPE_BLUR, "BLUR", 0, "Blur", ""),
    item(WPAINT_BRUSH_TYPE_AVERAGE, "AVERAGE", 0, "Average", ""),
    item(WPAINT_BRUSH_TYPE_SMEAR, "SMEAR", 0, "Smear", ""),
];

pub static rna_enum_brush_image_brush_type_items: &[EnumPropertyItem] = &[
    item(IMAGE_PAINT_BRUSH_TYPE_DRAW, "DRAW", 0, "Draw", ""),
    item(IMAGE_PAINT_BRUSH_TYPE_SOFTEN, "SOFTEN", 0, "Soften", ""),
    item(IMAGE_PAINT_BRUSH_TYPE_SMEAR, "SMEAR", 0, "Smear", ""),
    item(IMAGE_PAINT_BRUSH_TYPE_CLONE, "CLONE", 0, "Clone", ""),
    item(IMAGE_PAINT_BRUSH_TYPE_FILL, "FILL", 0, "Fill", ""),
    item(IMAGE_PAINT_BRUSH_TYPE_MASK, "MASK", 0, "Mask", ""),
];

pub static rna_enum_brush_gpencil_types_items: &[EnumPropertyItem] = &[
    item(GPAINT_BRUSH_TYPE_DRAW, "DRAW", ICON_STROKE, "Draw", "The brush is of type used for drawing strokes"),
    item(GPAINT_BRUSH_TYPE_FILL, "FILL", ICON_COLOR, "Fill", "The brush is of type used for filling areas"),
    item(GPAINT_BRUSH_TYPE_ERASE, "ERASE", ICON_PANEL_CLOSE, "Erase", "The brush is used for erasing strokes"),
    item(GPAINT_BRUSH_TYPE_TINT, "TINT", 0, "Tint", "The brush is of type used for tinting strokes"),
];

pub static rna_enum_brush_gpencil_vertex_types_items: &[EnumPropertyItem] = &[
    item(GPVERTEX_BRUSH_TYPE_DRAW, "DRAW", 0, "Draw", "Paint a color on stroke points"),
    item(GPVERTEX_BRUSH_TYPE_BLUR, "BLUR", 0, "Blur", "Smooth out the colors of adjacent stroke points"),
    item(GPVERTEX_BRUSH_TYPE_AVERAGE, "AVERAGE", 0, "Average", "Smooth out colors with the average color under the brush"),
    item(GPVERTEX_BRUSH_TYPE_SMEAR, "SMEAR", 0, "Smear", "Smudge colors by grabbing and dragging them"),
    item(GPVERTEX_BRUSH_TYPE_REPLACE, "REPLACE", 0, "Replace", "Replace the color of stroke points that already have a color applied"),
];

pub static rna_enum_brush_gpencil_sculpt_types_items: &[EnumPropertyItem] = &[
    item(GPSCULPT_BRUSH_TYPE_SMOOTH, "SMOOTH", 0, "Smooth", "Smooth stroke points"),
    item(GPSCULPT_BRUSH_TYPE_THICKNESS, "THICKNESS", 0, "Thickness", "Adjust thickness of strokes"),
    item(GPSCULPT_BRUSH_TYPE_STRENGTH, "STRENGTH", 0, "Strength", "Adjust color strength of strokes"),
    item(GPSCULPT_BRUSH_TYPE_RANDOMIZE, "RANDOMIZE", 0, "Randomize", "Introduce jitter/randomness into strokes"),
    item(GPSCULPT_BRUSH_TYPE_GRAB, "GRAB", 0, "Grab", "Translate the set of points initially within the brush circle"),
    item(GPSCULPT_BRUSH_TYPE_PUSH, "PUSH", 0, "Push", "Move points out of the way, as if combing them"),
    item(GPSCULPT_BRUSH_TYPE_TWIST, "TWIST", 0, "Twist", "Rotate points around the midpoint of the brush"),
    item(GPSCULPT_BRUSH_TYPE_PINCH, "PINCH", 0, "Pinch", "Pull points towards the midpoint of the brush"),
    item(GPSCULPT_BRUSH_TYPE_CLONE, "CLONE", 0, "Clone", "Paste copies of the strokes stored on the internal clipboard"),
];

pub static rna_enum_brush_gpencil_weight_types_items: &[EnumPropertyItem] = &[
    item(GPWEIGHT_BRUSH_TYPE_DRAW, "WEIGHT", 0, "Weight", "Paint weight in active vertex group"),
    item(GPWEIGHT_BRUSH_TYPE_BLUR, "BLUR", 0, "Blur", "Blur weight in active vertex group"),
    item(GPWEIGHT_BRUSH_TYPE_AVERAGE, "AVERAGE", 0, "Average", "Average weight in active vertex group"),
    item(GPWEIGHT_BRUSH_TYPE_SMEAR, "SMEAR", 0, "Smear", "Smear weight in active vertex group"),
];

pub static rna_enum_brush_curves_sculpt_brush_type_items: &[EnumPropertyItem] = &[
    item(CURVES_SCULPT_BRUSH_TYPE_SELECTION_PAINT, "SELECTION_PAINT", 0, "Paint Selection", ""),
    item_opt(0, "", 0, None, None),
    item(CURVES_SCULPT_BRUSH_TYPE_ADD, "ADD", 0, "Add", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_DELETE, "DELETE", 0, "Delete", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_DENSITY, "DENSITY", 0, "Density", ""),
    item_opt(0, "", 0, None, None),
    item(CURVES_SCULPT_BRUSH_TYPE_COMB, "COMB", 0, "Comb", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_SNAKE_HOOK, "SNAKE_HOOK", 0, "Snake Hook", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_GROW_SHRINK, "GROW_SHRINK", 0, "Grow / Shrink", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_CUT, "CUT", 0, "Cut", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_PINCH, "PINCH", 0, "Pinch", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_PUFF, "PUFF", 0, "Puff", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_SMOOTH, "SMOOTH", 0, "Smooth", ""),
    item(CURVES_SCULPT_BRUSH_TYPE_SLIDE, "SLIDE", 0, "Slide", ""),
];

pub(crate) static rna_enum_gpencil_brush_eraser_modes_items: &[EnumPropertyItem] = &[
    item(GP_BRUSH_ERASER_SOFT, "SOFT", 0, "Dissolve", "Erase strokes, fading their points strength and thickness"),
    item(GP_BRUSH_ERASER_HARD, "HARD", 0, "Point", "Erase stroke points"),
    item(GP_BRUSH_ERASER_STROKE, "STROKE", 0, "Stroke", "Erase entire strokes"),
];

pub(crate) static rna_enum_gpencil_fill_draw_modes_items: &[EnumPropertyItem] = &[
    item(GP_FILL_DMODE_BOTH, "BOTH", 0, "All", "Use both visible strokes and edit lines as fill boundary limits"),
    item(GP_FILL_DMODE_STROKE, "STROKE", 0, "Strokes", "Use visible strokes as fill boundary limits"),
    item(GP_FILL_DMODE_CONTROL, "CONTROL", 0, "Edit Lines", "Use edit lines as fill boundary limits"),
];

pub(crate) static rna_enum_gpencil_fill_extend_modes_items: &[EnumPropertyItem] = &[
    item(GP_FILL_EMODE_EXTEND, "EXTEND", 0, "Extend", "Extend strokes in straight lines"),
    item(GP_FILL_EMODE_RADIUS, "RADIUS", 0, "Radius", "Connect endpoints that are close together"),
];

pub(crate) static rna_enum_gpencil_fill_layers_modes_items: &[EnumPropertyItem] = &[
    item(GP_FILL_GPLMODE_VISIBLE, "VISIBLE", 0, "Visible", "Visible layers"),
    item(GP_FILL_GPLMODE_ACTIVE, "ACTIVE", 0, "Active", "Only active layer"),
    item(GP_FILL_GPLMODE_ABOVE, "ABOVE", 0, "Layer Above", "Layer above active"),
    item(GP_FILL_GPLMODE_BELOW, "BELOW", 0, "Layer Below", "Layer below active"),
    item(GP_FILL_GPLMODE_ALL_ABOVE, "ALL_ABOVE", 0, "All Above", "All layers above active"),
    item(GP_FILL_GPLMODE_ALL_BELOW, "ALL_BELOW", 0, "All Below", "All layers below active"),
];

pub(crate) static rna_enum_gpencil_fill_direction_items: &[EnumPropertyItem] = &[
    item(0, "NORMAL", ICON_ADD, "Normal", "Fill internal area"),
    item(BRUSH_DIR_IN, "INVERT", ICON_REMOVE, "Inverted", "Fill inverted area"),
];

pub(crate) static rna_enum_gpencil_fill_solver_items: &[EnumPropertyItem] = &[
    item(GP_FILL_SOLVER_DELAUNAY, "DELAUNAY", 0, "Delaunay", "Use the exact geometry to create fills"),
    item(GP_FILL_SOLVER_PIXEL, "PIXEL", 0, "Pixel", "Use pixel based flooding to create fills"),
];

pub(crate) static rna_enum_gpencil_brush_modes_items: &[EnumPropertyItem] = &[
    item(GP_BRUSH_MODE_ACTIVE, "ACTIVE", 0, "Active", "Use current mode"),
    item(GP_BRUSH_MODE_MATERIAL, "MATERIAL", 0, "Material", "Use always material mode"),
    item(GP_BRUSH_MODE_VERTEXCOLOR, "VERTEXCOLOR", 0, "Vertex Color", "Use always Vertex Color mode"),
];

fn rna_def_brush_texture_slot(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_mask_paint_map_mode_items: &[EnumPropertyItem] = &[
        item(MTEX_MAP_MODE_VIEW, "VIEW_PLANE", 0, "View Plane", ""),
        item(MTEX_MAP_MODE_TILED, "TILED", 0, "Tiled", ""),
        item(MTEX_MAP_MODE_RANDOM, "RANDOM", 0, "Random", ""),
        item(MTEX_MAP_MODE_STENCIL, "STENCIL", 0, "Stencil", ""),
    ];
    srna = brna.def_struct("BrushTextureSlot", Some("TextureSlot"));
    brna.def_struct_sdna(srna, "MTex");
    brna.def_struct_ui_text(srna, "Brush Texture Slot", "Texture slot for textures in a Brush data-block");
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rot"));
    brna.def_property_range(prop, 0.0, 6.283185307179586);
    brna.def_property_ui_text(prop, "Angle", "Brush texture rotation");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_brush_angle_update"));
    prop = brna.def_property(srna, "map_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("brush_map_mode"));
    brna.def_property_enum_items(prop, rna_enum_brush_texture_slot_map_all_mode_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_BrushTextureSlot_map_mode_itemf"));
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "mask_map_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("brush_map_mode"));
    brna.def_property_enum_items(prop, prop_mask_paint_map_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "use_rake", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("brush_angle_mode"), MTEX_ANGLE_RAKE as i64);
    brna.def_property_ui_text(prop, "Rake", "");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "use_random", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("brush_angle_mode"), MTEX_ANGLE_RANDOM as i64);
    brna.def_property_ui_text(prop, "Random", "");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "random_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 6.283185307179586);
    brna.def_property_ui_text(prop, "Random Angle", "Brush texture random angle");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_TextureSlot_update"));
    prop = brna.def_property(srna, "has_texture_angle_source", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextureCapabilities_has_texture_angle_source_get"), None);
    brna.def_property_ui_text(prop, "Has Texture Angle Source", "");
    prop = brna.def_property(srna, "has_random_texture_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextureCapabilities_has_random_texture_angle_get"), None);
    brna.def_property_ui_text(prop, "Has Random Texture Angle", "");
    prop = brna.def_property(srna, "has_texture_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_TextureCapabilities_has_texture_angle_get"), None);
    brna.def_property_ui_text(prop, "Has Texture Angle Source", "");
}

fn rna_def_sculpt_capabilities(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BrushCapabilitiesSculpt", None);
    brna.def_struct_sdna(srna, "Brush");
    brna.def_struct_nested(srna, "Brush");
    brna.def_struct_ui_text(srna, "Sculpt Capabilities", "Read-only indications of which brush operations are supported by the current sculpt tool");
    prop = brna.def_property(srna, "has_accumulate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_accumulate_get"), None);
    brna.def_property_ui_text(prop, "Has Accumulate", "");
    prop = brna.def_property(srna, "has_auto_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_auto_smooth_get"), None);
    brna.def_property_ui_text(prop, "Has Auto Smooth", "");
    prop = brna.def_property(srna, "has_normal_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_normal_radius_get"), None);
    brna.def_property_ui_text(prop, "Has Normal Radius", "");
    prop = brna.def_property(srna, "has_hardness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_hardness_get"), None);
    brna.def_property_ui_text(prop, "Has Hardness", "");
    prop = brna.def_property(srna, "has_tip_roundness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_tip_roundness_get"), None);
    brna.def_property_ui_text(prop, "Has Tip Roundness", "");
    prop = brna.def_property(srna, "has_topology_rake", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_topology_rake_get"), None);
    brna.def_property_ui_text(prop, "Has Topology Rake", "");
    prop = brna.def_property(srna, "has_height", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_height_get"), None);
    brna.def_property_ui_text(prop, "Has Height", "");
    prop = brna.def_property(srna, "has_plane_depth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_plane_depth_get"), None);
    brna.def_property_ui_text(prop, "Has Plane Depth", "");
    prop = brna.def_property(srna, "has_plane_height", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_plane_height_get"), None);
    brna.def_property_ui_text(prop, "Has Plane Height", "");
    prop = brna.def_property(srna, "has_jitter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_jitter_get"), None);
    brna.def_property_ui_text(prop, "Has Jitter", "");
    prop = brna.def_property(srna, "has_normal_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_normal_weight_get"), None);
    brna.def_property_ui_text(prop, "Has Crease/Pinch Factor", "");
    prop = brna.def_property(srna, "has_rake_factor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_rake_factor_get"), None);
    brna.def_property_ui_text(prop, "Has Rake Factor", "");
    prop = brna.def_property(srna, "has_persistence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_persistence_get"), None);
    brna.def_property_ui_text(prop, "Has Persistence", "");
    prop = brna.def_property(srna, "has_pinch_factor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_pinch_factor_get"), None);
    brna.def_property_ui_text(prop, "Has Pinch Factor", "");
    prop = brna.def_property(srna, "has_plane_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_plane_offset_get"), None);
    brna.def_property_ui_text(prop, "Has Plane Offset", "");
    prop = brna.def_property(srna, "has_random_texture_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_random_texture_angle_get"), None);
    brna.def_property_ui_text(prop, "Has Random Texture Angle", "");
    prop = brna.def_property(srna, "has_sculpt_plane", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_sculpt_plane_get"), None);
    brna.def_property_ui_text(prop, "Has Sculpt Plane", "");
    prop = brna.def_property(srna, "has_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_color_get"), None);
    brna.def_property_ui_text(prop, "Has Color", "");
    prop = brna.def_property(srna, "has_secondary_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_secondary_color_get"), None);
    brna.def_property_ui_text(prop, "Has Secondary Color", "");
    prop = brna.def_property(srna, "has_smooth_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_smooth_stroke_get"), None);
    brna.def_property_ui_text(prop, "Has Smooth Stroke", "");
    prop = brna.def_property(srna, "has_space_attenuation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_space_attenuation_get"), None);
    brna.def_property_ui_text(prop, "Has Space Attenuation", "");
    prop = brna.def_property(srna, "has_strength_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_strength_pressure_get"), None);
    brna.def_property_ui_text(prop, "Has Strength Pressure", "");
    prop = brna.def_property(srna, "has_size_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_size_pressure_get"), None);
    brna.def_property_ui_text(prop, "Has Size Pressure", "");
    prop = brna.def_property(srna, "has_auto_smooth_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_auto_smooth_pressure_get"), None);
    brna.def_property_ui_text(prop, "Has Auto-Smooth Pressure", "");
    prop = brna.def_property(srna, "has_hardness_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_hardness_pressure_get"), None);
    brna.def_property_ui_text(prop, "Has Hardness Pressure", "");
    prop = brna.def_property(srna, "has_direction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_direction_get"), None);
    brna.def_property_ui_text(prop, "Has Direction", "");
    prop = brna.def_property(srna, "has_gravity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_gravity_get"), None);
    brna.def_property_ui_text(prop, "Has Gravity", "");
    prop = brna.def_property(srna, "has_tilt", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_tilt_get"), None);
    brna.def_property_ui_text(prop, "Has Tilt", "");
    prop = brna.def_property(srna, "has_dyntopo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesSculpt_has_dyntopo_get"), None);
    brna.def_property_ui_text(prop, "Has Dyntopo", "");
}

fn rna_def_brush_capabilities(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BrushCapabilities", None);
    brna.def_struct_sdna(srna, "Brush");
    brna.def_struct_nested(srna, "Brush");
    brna.def_struct_ui_text(srna, "Brush Capabilities", "Read-only indications of supported operations");
    prop = brna.def_property(srna, "has_overlay", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilities_has_overlay_get"), None);
    brna.def_property_ui_text(prop, "Has Overlay", "");
    prop = brna.def_property(srna, "has_random_texture_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilities_has_random_texture_angle_get"), None);
    brna.def_property_ui_text(prop, "Has Random Texture Angle", "");
    prop = brna.def_property(srna, "has_spacing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilities_has_spacing_get"), None);
    brna.def_property_ui_text(prop, "Has Spacing", "");
    prop = brna.def_property(srna, "has_smooth_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilities_has_smooth_stroke_get"), None);
    brna.def_property_ui_text(prop, "Has Smooth Stroke", "");
}

fn rna_def_image_paint_capabilities(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BrushCapabilitiesImagePaint", None);
    brna.def_struct_sdna(srna, "Brush");
    brna.def_struct_nested(srna, "Brush");
    brna.def_struct_ui_text(srna, "Image Paint Capabilities", "Read-only indications of supported operations");
    prop = brna.def_property(srna, "has_accumulate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesImagePaint_has_accumulate_get"), None);
    brna.def_property_ui_text(prop, "Has Accumulate", "");
    prop = brna.def_property(srna, "has_space_attenuation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesImagePaint_has_space_attenuation_get"), None);
    brna.def_property_ui_text(prop, "Has Space Attenuation", "");
    prop = brna.def_property(srna, "has_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesImagePaint_has_radius_get"), None);
    brna.def_property_ui_text(prop, "Has Radius", "");
    prop = brna.def_property(srna, "has_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesImagePaint_has_color_get"), None);
    brna.def_property_ui_text(prop, "Has Color", "");
}

fn rna_def_vertex_paint_capabilities(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BrushCapabilitiesVertexPaint", None);
    brna.def_struct_sdna(srna, "Brush");
    brna.def_struct_nested(srna, "Brush");
    brna.def_struct_ui_text(srna, "Vertex Paint Capabilities", "Read-only indications of supported operations");
    prop = brna.def_property(srna, "has_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesVertexPaint_has_color_get"), None);
    brna.def_property_ui_text(prop, "Has Color", "");
}

fn rna_def_weight_paint_capabilities(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BrushCapabilitiesWeightPaint", None);
    brna.def_struct_sdna(srna, "Brush");
    brna.def_struct_nested(srna, "Brush");
    brna.def_struct_ui_text(srna, "Weight Paint Capabilities", "Read-only indications of supported operations");
    prop = brna.def_property(srna, "has_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_BrushCapabilitiesWeightPaint_has_weight_get"), None);
    brna.def_property_ui_text(prop, "Has Weight", "");
}

fn rna_def_gpencil_options(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static gppaint_mode_types_items: &[EnumPropertyItem] = &[
        item(GPPAINT_MODE_STROKE, "STROKE", ICON_GP_DRAW_STROKE, "Stroke", "Painting affects only strokes, not fills"),
        item(GPPAINT_MODE_FILL, "FILL", ICON_GP_DRAW_FILL, "Fill", "Painting affects only fills, not strokes"),
        item(GPPAINT_MODE_BOTH, "BOTH", ICON_GP_DRAW_BOTH, "Both", "Painting affects both strokes and fills"),
    ];
    static rna_enum_gpencil_brush_caps_types_items: &[EnumPropertyItem] = &[
        item(GP_STROKE_CAP_ROUND, "ROUND", ICON_GP_CAPS_ROUND, "Round", ""),
        item(GP_STROKE_CAP_FLAT, "FLAT", ICON_GP_CAPS_FLAT, "Flat", ""),
    ];
    static rna_enum_gpencil_brush_stroke_type_items: &[EnumPropertyItem] = &[
        item(GP_BRUSH_USE_STROKE, "STROKE", ICON_GP_DRAW_STROKE, "Stroke", ""),
        item(GP_BRUSH_USE_FILL, "FILL", ICON_GP_DRAW_FILL, "Fill", ""),
        item(GP_BRUSH_USE_FILL | GP_BRUSH_USE_STROKE, "BOTH", ICON_GP_DRAW_BOTH, "Both", ""),
    ];
    srna = brna.def_struct("BrushGpencilSettings", None);
    brna.def_struct_sdna(srna, "BrushGpencilSettings");
    brna.def_struct_path_func(srna, Some("rna_BrushGpencilSettings_path"));
    brna.def_struct_ui_text(srna, "Grease Pencil Brush Settings", "Settings for Grease Pencil brush");
    prop = brna.def_property(srna, "pen_strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("draw_strength"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Strength", "Color strength for new strokes (affect alpha factor of color)");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "pen_jitter", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("draw_jitter"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Jitter", "Jitter factor of brush radius for new strokes");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "random_pressure", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("draw_random_press"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Pressure Randomness", "Randomness factor for pressure in new strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "random_strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("draw_random_strength"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Strength Randomness", "Randomness factor strength in new strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("draw_angle"));
    brna.def_property_range(prop, -1.5707963267948966, M_PI_2);
    brna.def_property_ui_text(prop, "Angle", "Direction of the stroke at which brush gives maximal thickness (0° for horizontal)");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "angle_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("draw_angle_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Angle Factor", "Reduce brush thickness by this factor when stroke is perpendicular to 'Angle' direction");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "pen_smooth_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("draw_smoothfac"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Smooth", "Amount of smoothing to apply after finish newly created strokes, to reduce jitter/noise");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "pen_smooth_steps", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("draw_smoothlvl"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Iterations", "Number of times to smooth newly created strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "pen_subdivision_steps", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("draw_subdivide"));
    brna.def_property_range(prop, 0.0, 3.0);
    brna.def_property_ui_text(prop, "Subdivision Steps", "Number of times to subdivide newly created strokes, for less jagged strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "simplify_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("simplify_f"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Simplify", "Factor of Simplify using adaptive algorithm");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "simplify_pixel_threshold", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("simplify_px"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Simplify", "Threshold in screen space used for the simplify algorithm. Points within this threshold are treated as if they were in a straight line.");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_sensitivity", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_sensitivity"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Sensitivity", "Curve used for the sensitivity");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_strength", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_strength"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Strength", "Curve used for the strength");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_jitter", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_jitter"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Jitter", "Curve used for the jitter effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_random_pressure", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_pressure"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_random_strength", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_strength"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_random_uv", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_uv"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_random_hue", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_hue"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_random_saturation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_saturation"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_random_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_value"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fill_threshold"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Threshold", "Threshold to consider color transparent for filling");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("fill_factor"));
    brna.def_property_range(prop, GPENCIL_MIN_FILL_FAC as f64, GPENCIL_MAX_FILL_FAC as f64);
    brna.def_property_ui_text(prop, "Precision", "Factor for fill boundary accuracy, higher values are more accurate but slower");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_simplify_level", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("fill_simplylvl"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Simplify", "Number of simplify steps (large values reduce fill accuracy)");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "uv_random", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_random"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "UV Random", "Random factor for auto-generated UV rotation");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "hardness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("hardness"));
    brna.def_property_range(prop, 0.001, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Hardness", "Gradient from the center of Dot and Box strokes (set to 1 for a solid stroke)");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "aspect", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("aspect_ratio"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.01, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Aspect", "");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "input_samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("input_samples"));
    brna.def_property_range(prop, 0.0, GP_MAX_INPUT_SAMPLES as f64);
    brna.def_property_ui_text(prop, "Input Samples", "Generated intermediate points for very fast mouse movements (Set to 0 to disable)");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "active_smooth_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("active_smooth"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Active Smooth", "Amount of smoothing while drawing");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "eraser_strength_factor", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, None, Some("era_strength_f"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, 1);
    brna.def_property_ui_text(prop, "Affect Stroke Strength", "Amount of erasing for strength");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "eraser_thickness_factor", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, None, Some("era_thickness_f"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 10.0, 1);
    brna.def_property_ui_text(prop, "Affect Stroke Thickness", "Amount of erasing for thickness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "vertex_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("vertex_mode"));
    brna.def_property_enum_items(prop, gppaint_mode_types_items);
    brna.def_property_ui_text(prop, "Mode Type", "Defines how vertex color affect to the strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "vertex_color_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("vertex_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Vertex Color Factor", "Factor used to mix vertex color to get final color");
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "random_hue_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("random_hue"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_ui_text(prop, "Hue", "Random factor to modify original hue");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    prop = brna.def_property(srna, "random_saturation_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("random_saturation"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_ui_text(prop, "Saturation", "Random factor to modify original saturation");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "random_value_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("random_value"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_ui_text(prop, "Value", "Random factor to modify original value");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "extend_stroke_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("fill_extend_fac"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 0.1, 2);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_ui_text(prop, "Closure Size", "Strokes end extension for closing gaps, use zero to disable");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_extend_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_extend_mode"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_fill_extend_modes_items);
    brna.def_property_ui_text(prop, "Closure Mode", "Types of stroke extensions used for closing gaps");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "dilate", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("dilate_pixels"));
    brna.def_property_range(prop, -40.0, 40.0);
    brna.def_property_int_default(prop, 1);
    brna.def_property_ui_text(prop, "Dilate/Contract", "Number of pixels to expand or contract fill area");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "outline_thickness_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("outline_fac"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_ui_text(prop, "Thickness", "Thickness of the outline stroke relative to current brush thickness");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "conversion_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("conversion_threshold"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_float_default(prop, 0.001);
    brna.def_property_ui_text(prop, "Threshold", "Threshold distance between points for conversion");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_USE_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use tablet pressure");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_strength_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_USE_STRENGTH_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure Strength", "Use tablet pressure for color strength");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_jitter_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_USE_JITTER_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure Jitter", "Use tablet pressure for jitter");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_hue", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_deprecated(prop, "Deprecated, use brush.use_stroke_random_hue", 503, 600);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_UNUSED_2 as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_sat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_deprecated(prop, "Deprecated, use brush.use_stroke_random_sat", 503, 600);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_UNUSED_3 as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_val", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_deprecated(prop, "Deprecated, use brush.use_stroke_random_val", 503, 600);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_UNUSED_4 as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_USE_PRESS_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_USE_STRENGTH_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_stroke_random_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_USE_UV_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_random_press_hue", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_deprecated(prop, "Deprecated, use brush.use_random_press_hue", 503, 600);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_UNUSED_5 as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_random_press_sat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_deprecated(prop, "Deprecated, use brush.use_random_press_sat", 503, 600);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_UNUSED_6 as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_random_press_val", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_UNUSED_7 as i64);
    brna.def_property_deprecated(prop, "Deprecated, use brush.use_random_press_val", 503, 600);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_random_press_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_USE_PRESSURE_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_random_press_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_USE_STRENGTH_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_random_press_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), GP_BRUSH_USE_UV_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "stroke_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag2"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_brush_stroke_type_items);
    brna.def_property_ui_text(prop, "Stroke Mode", "Mode to use when creating strokes");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_settings_stabilizer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_STABILIZE_MOUSE as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Stabilizer", "Draw lines with a delay to allow smooth strokes (press Shift key to override while drawing)");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_cyclic_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_USE_CYCLIC_STROKE as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_icon(prop, ICON_GP_CYCLIC_STROKE, 0);
    brna.def_property_ui_text(prop, "Cyclic", "Create a cyclic stroke");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "eraser_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("eraser_mode"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_brush_eraser_modes_items);
    brna.def_property_ui_text(prop, "Mode", "Eraser Mode");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "caps_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("caps_type"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_brush_caps_types_items);
    brna.def_property_ui_text(prop, "Caps Type", "The shape of the start and end of the stroke");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_draw_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_draw_mode"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_fill_draw_modes_items);
    brna.def_property_ui_text(prop, "Mode", "Mode to draw boundary limits");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_layer_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_layer_mode"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_fill_layers_modes_items);
    brna.def_property_ui_text(prop, "Layer Mode", "Layers used as boundaries");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_direction"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_fill_direction_items);
    brna.def_property_ui_text(prop, "Direction", "Direction of the fill");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fill_solver"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_fill_solver_items);
    brna.def_property_ui_text(prop, "Fill Solver", "Method used for when filling");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_gap_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Gap Detection Factor", "The sensitivity of the gap detection. Higher values results in more gaps detected and as such can create smaller fills");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "pin_draw_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_GPencilBrush_pin_mode_get"), Some("rna_GPencilBrush_pin_mode_set"));
    brna.def_property_ui_icon(prop, ICON_UNPINNED, 1);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_GPencilBrush_pin_mode_update"));
    brna.def_property_ui_text(prop, "Pin Mode", "Pin the mode to the brush");
    prop = brna.def_property(srna, "brush_draw_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("brush_draw_mode"));
    brna.def_property_enum_items(prop, rna_enum_gpencil_brush_modes_items);
    brna.def_property_ui_text(prop, "Mode", "Preselected mode when using this brush");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_trim", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_TRIM_STROKE as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Trim Stroke Ends", "Trim intersecting stroke ends");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_settings_outline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_OUTLINE_STROKE as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Outline", "Convert stroke to outline");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_edit_position", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sculpt_mode_flag"), GP_SCULPT_FLAGMODE_APPLY_POSITION as i64);
    brna.def_property_ui_text(prop, "Affect Position", "The brush affects the position of the point");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_edit_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sculpt_mode_flag"), GP_SCULPT_FLAGMODE_APPLY_STRENGTH as i64);
    brna.def_property_ui_text(prop, "Affect Strength", "The brush affects the color strength of the point");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_edit_thickness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sculpt_mode_flag"), GP_SCULPT_FLAGMODE_APPLY_THICKNESS as i64);
    brna.def_property_ui_text(prop, "Affect Thickness", "The brush affects the thickness of the point");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_edit_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sculpt_mode_flag"), GP_SCULPT_FLAGMODE_APPLY_UV as i64);
    brna.def_property_ui_text(prop, "Affect UV", "The brush affects the UV rotation of the point");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "material", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_BrushGpencilSettings_material_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Material", "Material used for strokes drawn using this brush");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_Brush_material_update"));
    prop = brna.def_property(srna, "material_alt", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_BrushGpencilSettings_material_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Material", "Material used for secondary uses for this brush");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_Brush_material_update"));
    prop = brna.def_property(srna, "show_fill_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_SHOW_HELPLINES as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Show Lines", "Show help lines for filling to see boundaries");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "show_fill_extend", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_SHOW_EXTENDLINES as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Visual Aids", "Show help lines for stroke extension");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_collide_strokes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_STROKE_COLLIDE as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Strokes Collision", "Check if extend lines collide with strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "show_fill", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_HIDE as i64);
    brna.def_property_ui_text(prop, "Show Fill", "Show transparent lines to use as boundary for filling");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_auto_remove_fill_guides", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_AUTO_REMOVE_FILL_GUIDES as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Auto-Remove Fill Guides", "Automatically remove fill guide strokes after fill operation");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "fill_internal_gaps", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_INTERNAL_GAPS as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Internal Gaps", "Stop at internal gaps");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "curve_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_curves_type_items);
    brna.def_property_ui_text(prop, "Curve Type", "Type of curves");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_fill_limit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_FILL_FIT_DISABLE as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Limit to Viewport", "Fill only visible areas in viewport");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_settings_postprocess", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_GROUP_SETTINGS as i64);
    brna.def_property_ui_text(prop, "Use Post-Process Settings", "Additional post processing options for new strokes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_settings_random", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_GROUP_RANDOM as i64);
    brna.def_property_ui_text(prop, "Random Settings", "Random brush settings");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_material_pin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_MATERIAL_PINNED as i64);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_icon(prop, ICON_UNPINNED, 1);
    brna.def_property_ui_text(prop, "Pin Material", "Keep material assigned to brush");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_BrushGpencilSettings_use_material_pin_update"));
    prop = brna.def_property(srna, "show_lasso", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), GP_BRUSH_DISSABLE_LASSO as i64);
    brna.def_property_ui_text(prop, "Show Lasso", "Display fill color while drawing the stroke");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_occlude_eraser", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_OCCLUDE_ERASER as i64);
    brna.def_property_ui_text(prop, "Occlude Eraser", "Erase only strokes visible and not occluded");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_keep_caps_eraser", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_ERASER_KEEP_CAPS as i64);
    brna.def_property_ui_text(prop, "Keep Caps", "Keep the caps as they are and don't flatten them when erasing");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
    prop = brna.def_property(srna, "use_active_layer_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_BRUSH_ACTIVE_LAYER_ONLY as i64);
    brna.def_property_ui_text(prop, "Active Layer", "Only edit the active layer of the object");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_BrushGpencilSettings_update"));
}

fn rna_def_curves_sculpt_options(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static density_mode_items: &[EnumPropertyItem] = &[
        item(BRUSH_CURVES_SCULPT_DENSITY_MODE_AUTO, "AUTO", ICON_AUTO, "Auto", "Either add or remove curves depending on the minimum distance of the curves under the cursor"),
        item(BRUSH_CURVES_SCULPT_DENSITY_MODE_ADD, "ADD", ICON_ADD, "Add", "Add new curves between existing curves, taking the minimum distance into account"),
        item(BRUSH_CURVES_SCULPT_DENSITY_MODE_REMOVE, "REMOVE", ICON_REMOVE, "Remove", "Remove curves whose root points are too close"),
    ];
    srna = brna.def_struct("BrushCurvesSculptSettings", None);
    brna.def_struct_path_func(srna, Some("rna_BrushCurvesSculptSettings_path"));
    brna.def_struct_sdna(srna, "BrushCurvesSculptSettings");
    brna.def_struct_ui_text(srna, "Curves Sculpt Brush Settings", "");
    prop = brna.def_property(srna, "add_amount", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, INT32_MAX as f64);
    brna.def_property_ui_text(prop, "Count", "Number of curves added by the Add brush");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "points_per_curve", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 2.0, INT32_MAX as f64);
    brna.def_property_ui_text(prop, "Points per Curve", "Number of control points in a newly added curve");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "use_uniform_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_CURVES_SCULPT_FLAG_SCALE_UNIFORM as i64);
    brna.def_property_ui_text(prop, "Scale Uniform", "Grow or shrink curves by changing their size uniformly instead of using trimming or extrapolation");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "minimum_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Minimum Length", "Avoid shrinking curves shorter than this length");
    prop = brna.def_property(srna, "use_length_interpolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_LENGTH as i64);
    brna.def_property_ui_text(prop, "Interpolate Length", "Use length of the curves in close proximity");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "use_radius_interpolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Interpolate Radius", "Use radius of the curves in close proximity");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "use_point_count_interpolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_POINT_COUNT as i64);
    brna.def_property_ui_text(prop, "Interpolate Point Count", "Use the number of points from the curves in close proximity");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "use_shape_interpolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_SHAPE as i64);
    brna.def_property_ui_text(prop, "Interpolate Shape", "Use shape of the curves in close proximity");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "curve_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Curve Length", "Length of newly added curves when it is not interpolated from other curves");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "minimum_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 0.001, 2);
    brna.def_property_ui_text(prop, "Minimum Distance", "Goal distance between curve roots for the Density brush");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "curve_radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_float_default(prop, 0.01);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 0.001, 2);
    brna.def_property_ui_text(prop, "Curve Radius", "Radius of newly added curves when it is not interpolated from other curves");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "density_add_attempts", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, INT32_MAX as f64);
    brna.def_property_ui_text(prop, "Density Add Attempts", "How many times the Density brush tries to add a new curve");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "density_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, density_mode_items);
    brna.def_property_ui_text(prop, "Density Mode", "Determines whether the brush adds or removes curves");
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
    prop = brna.def_property(srna, "curve_parameter_falloff", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Parameter Falloff", "Falloff that is applied from the tip to the root of each curve");
    brna.def_property_update(prop, 0, Some("rna_BrushCurvesSculptSettings_update"));
}

fn rna_def_brush(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_blend_items: &[EnumPropertyItem] = &[
        item(IMB_BLEND_MIX, "MIX", 0, "Mix", "Use Mix blending mode while painting"),
        item_opt(0, "", 0, None, None),
        item(IMB_BLEND_DARKEN, "DARKEN", 0, "Darken", "Use Darken blending mode while painting"),
        item(IMB_BLEND_MUL, "MUL", 0, "Multiply", "Use Multiply blending mode while painting"),
        item(IMB_BLEND_COLORBURN, "COLORBURN", 0, "Color Burn", "Use Color Burn blending mode while painting"),
        item(IMB_BLEND_LINEARBURN, "LINEARBURN", 0, "Linear Burn", "Use Linear Burn blending mode while painting"),
        item_opt(0, "", 0, None, None),
        item(IMB_BLEND_LIGHTEN, "LIGHTEN", 0, "Lighten", "Use Lighten blending mode while painting"),
        item(IMB_BLEND_SCREEN, "SCREEN", 0, "Screen", "Use Screen blending mode while painting"),
        item(IMB_BLEND_COLORDODGE, "COLORDODGE", 0, "Color Dodge", "Use Color Dodge blending mode while painting"),
        item(IMB_BLEND_ADD, "ADD", 0, "Add", "Use Add blending mode while painting"),
        item_opt(0, "", 0, None, None),
        item(IMB_BLEND_OVERLAY, "OVERLAY", 0, "Overlay", "Use Overlay blending mode while painting"),
        item(IMB_BLEND_SOFTLIGHT, "SOFTLIGHT", 0, "Soft Light", "Use Soft Light blending mode while painting"),
        item(IMB_BLEND_HARDLIGHT, "HARDLIGHT", 0, "Hard Light", "Use Hard Light blending mode while painting"),
        item(IMB_BLEND_VIVIDLIGHT, "VIVIDLIGHT", 0, "Vivid Light", "Use Vivid Light blending mode while painting"),
        item(IMB_BLEND_LINEARLIGHT, "LINEARLIGHT", 0, "Linear Light", "Use Linear Light blending mode while painting"),
        item(IMB_BLEND_PINLIGHT, "PINLIGHT", 0, "Pin Light", "Use Pin Light blending mode while painting"),
        item_opt(0, "", 0, None, None),
        item(IMB_BLEND_DIFFERENCE, "DIFFERENCE", 0, "Difference", "Use Difference blending mode while painting"),
        item(IMB_BLEND_EXCLUSION, "EXCLUSION", 0, "Exclusion", "Use Exclusion blending mode while painting"),
        item(IMB_BLEND_SUB, "SUB", 0, "Subtract", "Use Subtract blending mode while painting"),
        item_opt(0, "", 0, None, None),
        item(IMB_BLEND_HUE, "HUE", 0, "Hue", "Use Hue blending mode while painting"),
        item(IMB_BLEND_SATURATION, "SATURATION", 0, "Saturation", "Use Saturation blending mode while painting"),
        item(IMB_BLEND_COLOR, "COLOR", 0, "Color", "Use Color blending mode while painting"),
        item(IMB_BLEND_LUMINOSITY, "LUMINOSITY", 0, "Value", "Use Value blending mode while painting"),
        item_opt(0, "", 0, None, None),
        item(IMB_BLEND_ERASE_ALPHA, "ERASE_ALPHA", 0, "Erase Alpha", "Erase alpha while painting"),
        item(IMB_BLEND_ADD_ALPHA, "ADD_ALPHA", 0, "Add Alpha", "Add alpha while painting"),
    ];
    static brush_sculpt_plane_items: &[EnumPropertyItem] = &[
        item(SCULPT_DISP_DIR_AREA, "AREA", 0, "Area Plane", ""),
        item(SCULPT_DISP_DIR_VIEW, "VIEW", 0, "View Plane", ""),
        item(SCULPT_DISP_DIR_X, "X", 0, "X Plane", ""),
        item(SCULPT_DISP_DIR_Y, "Y", 0, "Y Plane", ""),
        item(SCULPT_DISP_DIR_Z, "Z", 0, "Z Plane", ""),
    ];
    static brush_mask_tool_items: &[EnumPropertyItem] = &[
        item(BRUSH_MASK_DRAW, "DRAW", 0, "Draw", ""),
        item(BRUSH_MASK_SMOOTH, "SMOOTH", 0, "Smooth", ""),
    ];
    static brush_blur_mode_items: &[EnumPropertyItem] = &[
        item(KERNEL_BOX, "BOX", 0, "Box", ""),
        item(KERNEL_GAUSSIAN, "GAUSSIAN", 0, "Gaussian", ""),
    ];
    static brush_gradient_items: &[EnumPropertyItem] = &[
        item(BRUSH_GRADIENT_PRESSURE, "PRESSURE", 0, "Pressure", ""),
        item(BRUSH_GRADIENT_SPACING_REPEAT, "SPACING_REPEAT", 0, "Repeat", ""),
        item(BRUSH_GRADIENT_SPACING_CLAMP, "SPACING_CLAMP", 0, "Clamp", ""),
    ];
    static brush_gradient_fill_items: &[EnumPropertyItem] = &[
        item(BRUSH_GRADIENT_LINEAR, "LINEAR", 0, "Linear", ""),
        item(BRUSH_GRADIENT_RADIAL, "RADIAL", 0, "Radial", ""),
    ];
    static brush_mask_pressure_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "Off", ""),
        item(BRUSH_MASK_PRESSURE_RAMP, "RAMP", ICON_STYLUS_PRESSURE, "Ramp", ""),
        item(BRUSH_MASK_PRESSURE_CUTOFF, "CUTOFF", ICON_STYLUS_PRESSURE, "Cutoff", ""),
    ];
    static brush_size_unit_items: &[EnumPropertyItem] = &[
        item(0, "VIEW", 0, "View", "Measure brush size relative to the view"),
        item(BRUSH_LOCK_SIZE, "SCENE", 0, "Scene", "Measure brush size relative to the scene"),
    ];
    static color_gradient_items: &[EnumPropertyItem] = &[
        item(0, "COLOR", 0, "Color", "Paint with a single color"),
        item(BRUSH_USE_GRADIENT, "GRADIENT", 0, "Gradient", "Paint with a gradient"),
    ];
    static brush_spacing_unit_items: &[EnumPropertyItem] = &[
        item(0, "VIEW", 0, "View", "Calculate brush spacing relative to the view"),
        item(BRUSH_SCENE_SPACING, "SCENE", 0, "Scene", "Calculate brush spacing relative to the scene using the stroke location"),
    ];
    static brush_jitter_unit_items: &[EnumPropertyItem] = &[
        item(BRUSH_ABSOLUTE_JITTER, "VIEW", 0, "View", "Jittering happens in screen space, in pixels"),
        item(0, "BRUSH", 0, "Brush", "Jittering happens relative to the brush size"),
    ];
    static falloff_shape_unit_items: &[EnumPropertyItem] = &[
        item(0, "SPHERE", 0, "Sphere", "Apply brush influence in a Sphere, outwards from the center"),
        item(PAINT_FALLOFF_SHAPE_TUBE, "PROJECTED", 0, "Projected", "Apply brush influence in a 2D circle, projected from the view"),
    ];
    static brush_deformation_target_items: &[EnumPropertyItem] = &[
        item(BRUSH_DEFORM_TARGET_GEOMETRY, "GEOMETRY", 0, "Geometry", "Brush deformation displaces the vertices of the mesh"),
        item(BRUSH_DEFORM_TARGET_CLOTH_SIM, "CLOTH_SIM", 0, "Cloth Simulation", "Brush deforms the mesh by deforming the constraints of a cloth simulation"),
    ];
    static brush_elastic_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_ELASTIC_DEFORM_GRAB, "GRAB", 0, "Grab", ""),
        item(BRUSH_ELASTIC_DEFORM_GRAB_BISCALE, "GRAB_BISCALE", 0, "Bi-Scale Grab", ""),
        item(BRUSH_ELASTIC_DEFORM_GRAB_TRISCALE, "GRAB_TRISCALE", 0, "Tri-Scale Grab", ""),
        item(BRUSH_ELASTIC_DEFORM_SCALE, "SCALE", 0, "Scale", ""),
        item(BRUSH_ELASTIC_DEFORM_TWIST, "TWIST", 0, "Twist", ""),
    ];
    static brush_snake_hook_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_SNAKE_HOOK_DEFORM_FALLOFF, "FALLOFF", 0, "Radius Falloff", "Applies the brush falloff in the tip of the brush"),
        item(BRUSH_SNAKE_HOOK_DEFORM_ELASTIC, "ELASTIC", 0, "Elastic", "Modifies the entire mesh using elastic deform"),
    ];
    static brush_plane_inversion_mode_items: &[EnumPropertyItem] = &[
        item(BRUSH_PLANE_INVERT_DISPLACEMENT, "INVERT_DISPLACEMENT", 0, "Invert Displacement", "Displace the vertices away from the plane."),
        item(BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH, "SWAP_DEPTH_AND_HEIGHT", 0, "Swap Height and Depth", "Swap the roles of Height and Depth."),
    ];
    static brush_project_ray_direction_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_PROJECT_RAY_DIRECTION_VIEW_NORMAL, "VIEW_NORMAL", 0, "View Normal", "Project the vertices along the view normal."),
        item(BRUSH_PROJECT_RAY_DIRECTION_PLANE_NORMAL, "PLANE_NORMAL", 0, "Plane Normal", "Project the vertices along the plane normal."),
    ];
    static brush_cloth_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_CLOTH_DEFORM_DRAG, "DRAG", 0, "Drag", ""),
        item(BRUSH_CLOTH_DEFORM_PUSH, "PUSH", 0, "Push", ""),
        item(BRUSH_CLOTH_DEFORM_PINCH_POINT, "PINCH_POINT", 0, "Pinch Point", ""),
        item(BRUSH_CLOTH_DEFORM_PINCH_PERPENDICULAR, "PINCH_PERPENDICULAR", 0, "Pinch Perpendicular", ""),
        item(BRUSH_CLOTH_DEFORM_INFLATE, "INFLATE", 0, "Inflate", ""),
        item(BRUSH_CLOTH_DEFORM_GRAB, "GRAB", 0, "Grab", ""),
        item(BRUSH_CLOTH_DEFORM_EXPAND, "EXPAND", 0, "Expand", ""),
        item(BRUSH_CLOTH_DEFORM_SNAKE_HOOK, "SNAKE_HOOK", 0, "Snake Hook", ""),
    ];
    static brush_cloth_force_falloff_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_CLOTH_FORCE_FALLOFF_RADIAL, "RADIAL", 0, "Radial", ""),
        item(BRUSH_CLOTH_FORCE_FALLOFF_PLANE, "PLANE", 0, "Plane", ""),
    ];
    static brush_boundary_falloff_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_BOUNDARY_FALLOFF_CONSTANT, "CONSTANT", 0, "Constant", "Applies the same deformation in the entire boundary"),
        item(BRUSH_BOUNDARY_FALLOFF_RADIUS, "RADIUS", 0, "Brush Radius", "Applies the deformation in a localized area limited by the brush radius"),
        item(BRUSH_BOUNDARY_FALLOFF_LOOP, "LOOP", 0, "Loop", "Applies the brush falloff in a loop pattern"),
        item(BRUSH_BOUNDARY_FALLOFF_LOOP_INVERT, "LOOP_INVERT", 0, "Loop and Invert", "Applies the falloff radius in a loop pattern, inverting the displacement direction in each pattern repetition"),
    ];
    static brush_cloth_simulation_area_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_CLOTH_SIMULATION_AREA_LOCAL, "LOCAL", 0, "Local", "Simulates only a specific area around the brush limited by a fixed radius"),
        item(BRUSH_CLOTH_SIMULATION_AREA_GLOBAL, "GLOBAL", 0, "Global", "Simulates the entire mesh"),
        item(BRUSH_CLOTH_SIMULATION_AREA_DYNAMIC, "DYNAMIC", 0, "Dynamic", "The active simulation area moves with the brush"),
    ];
    static brush_smooth_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_SMOOTH_DEFORM_LAPLACIAN, "LAPLACIAN", 0, "Laplacian", "Smooths the surface and the volume"),
        item(BRUSH_SMOOTH_DEFORM_SURFACE, "SURFACE", 0, "Surface", "Smooths the surface of the mesh, preserving the volume"),
    ];
    static brush_pose_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_POSE_DEFORM_ROTATE_TWIST, "ROTATE_TWIST", 0, "Rotate/Twist", ""),
        item(BRUSH_POSE_DEFORM_SCALE_TRANSLATE, "SCALE_TRANSLATE", 0, "Scale/Translate", ""),
        item(BRUSH_POSE_DEFORM_SQUASH_STRETCH, "SQUASH_STRETCH", 0, "Squash & Stretch", ""),
    ];
    static brush_pose_origin_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_POSE_ORIGIN_TOPOLOGY, "TOPOLOGY", 0, "Topology", "Sets the rotation origin automatically using the topology and shape of the mesh as a guide"),
        item(BRUSH_POSE_ORIGIN_FACE_SETS, "FACE_SETS", 0, "Face Sets", "Creates a pose segment per face set, starting from the active face set"),
        item(BRUSH_POSE_ORIGIN_FACE_SETS_FK, "FACE_SETS_FK", 0, "Face Sets FK", "Simulates an FK deformation using the face set under the cursor as control"),
    ];
    static brush_smear_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_SMEAR_DEFORM_DRAG, "DRAG", 0, "Drag", ""),
        item(BRUSH_SMEAR_DEFORM_PINCH, "PINCH", 0, "Pinch", ""),
        item(BRUSH_SMEAR_DEFORM_EXPAND, "EXPAND", 0, "Expand", ""),
    ];
    static brush_slide_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_SLIDE_DEFORM_DRAG, "DRAG", 0, "Drag", ""),
        item(BRUSH_SLIDE_DEFORM_PINCH, "PINCH", 0, "Pinch", ""),
        item(BRUSH_SLIDE_DEFORM_EXPAND, "EXPAND", 0, "Expand", ""),
    ];
    static brush_boundary_deform_type_items: &[EnumPropertyItem] = &[
        item(BRUSH_BOUNDARY_DEFORM_BEND, "BEND", 0, "Bend", ""),
        item(BRUSH_BOUNDARY_DEFORM_EXPAND, "EXPAND", 0, "Expand", ""),
        item(BRUSH_BOUNDARY_DEFORM_INFLATE, "INFLATE", 0, "Inflate", ""),
        item(BRUSH_BOUNDARY_DEFORM_GRAB, "GRAB", 0, "Grab", ""),
        item(BRUSH_BOUNDARY_DEFORM_TWIST, "TWIST", 0, "Twist", ""),
        item(BRUSH_BOUNDARY_DEFORM_SMOOTH, "SMOOTH", 0, "Smooth", ""),
    ];
    srna = brna.def_struct("Brush", Some("ID"));
    brna.def_struct_ui_text(srna, "Brush", "Brush data-block for storing brush settings for painting and sculpting");
    brna.def_struct_ui_icon(srna, ICON_BRUSH_DATA);
    prop = brna.def_property(srna, "has_unsaved_changes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has unsaved changes", "Indicates that there are any user visible changes since the brush has been imported or read from the file");
    prop = brna.def_property(srna, "blend", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_blend_items);
    brna.def_property_ui_text(prop, "Blending Mode", "Brush blending mode");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "sculpt_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("sculpt_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_sculpt_brush_type_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "vertex_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("vertex_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_vertex_brush_type_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "weight_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("weight_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_weight_brush_type_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "image_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("image_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_image_brush_type_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gpencil_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpencil_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_gpencil_types_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gpencil_vertex_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpencil_vertex_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_gpencil_vertex_types_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gpencil_sculpt_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpencil_sculpt_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_gpencil_sculpt_types_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gpencil_weight_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpencil_weight_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_gpencil_weight_types_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curves_sculpt_brush_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("curves_sculpt_brush_type"));
    brna.def_property_enum_items(prop, rna_enum_brush_curves_sculpt_brush_type_items);
    brna.def_property_ui_text(prop, "Brush Type", "");
    brna.def_property_translation_context(prop, Some("Curves"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_direction_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Brush_direction_itemf"));
    brna.def_property_ui_text(prop, "Direction", "");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "stroke_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, sculpt_stroke_method_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Brush_stroke_itemf"));
    brna.def_property_ui_text(prop, "Stroke Method", "");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, 0, Some("rna_Brush_stroke_update"));
    prop = brna.def_property(srna, "sculpt_plane", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_sculpt_plane_items);
    brna.def_property_ui_text(prop, "Sculpt Plane", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "mask_tool", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_mask_tool_items);
    brna.def_property_ui_text(prop, "Mask Tool", "");
    brna.def_property_translation_context(prop, Some("Mask"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_distance_falloff_preset", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_brush_curve_preset_items);
    brna.def_property_ui_text(prop, "Falloff Curve Preset", "");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "deform_target", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_deformation_target_items);
    brna.def_property_ui_text(prop, "Deformation Target", "How the deformation of the brush will affect the object");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "elastic_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_elastic_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "snake_hook_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_snake_hook_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "plane_inversion_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_plane_inversion_mode_items);
    brna.def_property_ui_text(prop, "Inversion Mode", "Inversion Mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "project_ray_direction_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_project_ray_direction_type_items);
    brna.def_property_ui_text(prop, "Ray Direction", "Ray Direction");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "minimum_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("minimum_distance"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Minimum Distance", "Minimum distance to other scene objects after projecting onto them");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_cloth_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_force_falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_cloth_force_falloff_type_items);
    brna.def_property_ui_text(prop, "Force Falloff", "Shape used in the brush to apply force to the cloth");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_simulation_area_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_cloth_simulation_area_type_items);
    brna.def_property_ui_text(prop, "Simulation Area", "Part of the mesh that is going to be simulated when the stroke is active");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "boundary_falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_boundary_falloff_type_items);
    brna.def_property_ui_text(prop, "Boundary Falloff", "How the brush falloff is applied across the boundary");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "smooth_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_smooth_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "smear_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_smear_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "slide_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_slide_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "boundary_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_boundary_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "pose_deform_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_pose_deform_type_items);
    brna.def_property_ui_text(prop, "Deformation", "Deformation type that is used in the brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "pose_origin_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_pose_origin_type_items);
    brna.def_property_ui_text(prop, "Rotation Origins", "Method to set the rotation origins for the segments of the brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "jitter_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, brush_jitter_unit_items);
    brna.def_property_ui_text(prop, "Jitter Unit", "Jitter in screen space or relative to brush size");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "falloff_shape", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("falloff_shape"));
    brna.def_property_enum_items(prop, falloff_shape_unit_items);
    brna.def_property_ui_text(prop, "Falloff Shape", "Use projected or spherical falloff");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "size", PROP_INT, PROP_PIXEL_DIAMETER);
    brna.def_property_int_funcs(prop, None, Some("rna_Brush_set_size"), None);
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, MAX_BRUSH_PIXEL_DIAMETER as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Size", "Diameter of the brush in pixels");
    brna.def_property_update(prop, 0, Some("rna_Brush_size_update"));
    prop = brna.def_property(srna, "unprojected_size", PROP_FLOAT, PROP_DISTANCE_DIAMETER);
    brna.def_property_float_funcs(prop, None, Some("rna_Brush_set_unprojected_size"), None);
    brna.def_property_range(prop, 0.001, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Unprojected Size", "Diameter of brush in Blender units");
    brna.def_property_update(prop, 0, Some("rna_Brush_size_update"));
    prop = brna.def_property(srna, "input_samples", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("input_samples"));
    brna.def_property_range(prop, 1.0, PAINT_MAX_INPUT_SAMPLES as f64);
    brna.def_property_ui_range(prop, 1.0, PAINT_MAX_INPUT_SAMPLES as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Input Samples", "Number of input samples to average together to smooth the brush stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("jitter"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Jitter", "Jitter the position of the brush while painting");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "jitter_absolute", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("jitter_absolute"));
    brna.def_property_range(prop, 0.0, 1000000.0);
    brna.def_property_ui_text(prop, "Jitter", "Jitter the position of the brush in pixels while painting");
    brna.def_property_translation_context(prop, Some("Brush"));
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "spacing", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("spacing"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_range(prop, 1.0, 500.0, 5.0, -1);
    brna.def_property_ui_text(prop, "Spacing", "Spacing between brush daubs as a percentage of brush diameter");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "grad_spacing", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gradient_spacing"));
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 10000.0, 5.0, -1);
    brna.def_property_ui_text(prop, "Gradient Spacing", "Spacing before brush gradient goes full circle");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_color_jitter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_JITTER_COLOR as i64);
    brna.def_property_ui_text(prop, "Use Color Jitter", "Jitter brush color");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "hue_jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hsv_jitter[0]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Hue Jitter", "Color jitter effect on hue");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "saturation_jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hsv_jitter[1]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Saturation Jitter", "Color jitter effect on saturation");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "value_jitter", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hsv_jitter[2]"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Value Jitter", "Color jitter effect on value");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_stroke_random_hue", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_stroke_random_sat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_stroke_random_val", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE as i64);
    brna.def_property_ui_icon(prop, ICON_GP_SELECT_STROKES, 0);
    brna.def_property_ui_text(prop, "Stroke Random", "Use randomness at stroke level");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_random_press_hue", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_random_press_sat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_random_press_val", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("color_jitter_flag"), BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure", "Use pressure to modulate randomness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "curve_random_hue", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_hue"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_random_saturation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_saturation"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_random_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_rand_value"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Random Curve", "Curve used for modulating effect");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_size", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_size"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Pressure Size Mapping", "Curve used to map pressure to brush size");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_strength", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_strength"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Pressure Strength Mapping", "Curve used to map pressure to brush strength");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_jitter", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_jitter"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Pressure Jitter Mapping", "Curve used to map pressure to brush jitter");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_hardness", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_hardness"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Pressure Hardness Mapping", "Curve used to map pressure to brush hardness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_auto_smooth", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_auto_smooth"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Pressure Auto-Smooth Mapping", "Curve used to map pressure to brush auto-smooth");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_spacing", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_spacing"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Pressure Spacing Mapping", "Curve used to map pressure to brush spacing");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "smooth_stroke_radius", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 10.0, 200.0);
    brna.def_property_ui_text(prop, "Smooth Stroke Radius", "Minimum distance from last point before stroke continues");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "smooth_stroke_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.5, 0.99);
    brna.def_property_ui_text(prop, "Smooth Stroke Factor", "Higher values give a smoother stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "rate", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rate"));
    brna.def_property_range(prop, 0.0001, 10000.0);
    brna.def_property_ui_range(prop, 0.01, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Rate", "Interval between paints for Airbrush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_ui_text(prop, "Color", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_color_update"));
    prop = brna.def_property(srna, "secondary_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_float_sdna(prop, None, Some("secondary_color"));
    brna.def_property_ui_text(prop, "Secondary Color", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_color_update"));
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Weight", "Vertex weight when brush is applied");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("alpha"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Strength", "How powerful the effect of the brush is when applied");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "flow", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("flow"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Flow", "Amount of paint that is applied per stroke sample");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "wet_mix", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("wet_mix"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Wet Mix", "Amount of paint that is picked from the surface into the brush color");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "wet_persistence", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("wet_persistence"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Wet Persistence", "Amount of wet paint that stays in the brush after applying paint to the surface");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "density", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("density"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Density", "Amount of random elements that are going to be affected by the brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "tip_scale_x", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("tip_scale_x"));
    brna.def_property_range(prop, 0.0001, 1.0);
    brna.def_property_ui_range(prop, 0.0001, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Tip Scale X", "Scale of the brush tip in the X axis");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_hardness_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_HARDNESS_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure for Hardness", "Use pressure to modulate hardness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "invert_hardness_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_UNUSED_2 as i64);
    brna.def_property_ui_icon(prop, ICON_ARROW_LEFTRIGHT, 0);
    brna.def_property_ui_text(prop, "Invert Pressure for Hardness", "Invert the modulation of pressure in hardness");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    brna.def_property_deprecated(prop, "Replaced by pressure curves.", 503, 600);
    prop = brna.def_property(srna, "use_flow_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_FLOW_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure for Flow", "Use pressure to modulate flow");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "invert_flow_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_FLOW_PRESSURE_INVERT as i64);
    brna.def_property_ui_icon(prop, ICON_ARROW_LEFTRIGHT, 0);
    brna.def_property_ui_text(prop, "Invert Pressure for Flow", "Invert the modulation of pressure in flow");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_wet_mix_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_WET_MIX_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure for Wet Mix", "Use pressure to modulate wet mix");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "invert_wet_mix_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_WET_MIX_PRESSURE_INVERT as i64);
    brna.def_property_ui_icon(prop, ICON_ARROW_LEFTRIGHT, 0);
    brna.def_property_ui_text(prop, "Invert Pressure for Wet Mix", "Invert the modulation of pressure in wet mix");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_wet_persistence_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_WET_PERSISTENCE_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure for Wet Persistence", "Use pressure to modulate wet persistence");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "invert_wet_persistence_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_WET_PERSISTENCE_PRESSURE_INVERT as i64);
    brna.def_property_ui_icon(prop, ICON_ARROW_LEFTRIGHT, 0);
    brna.def_property_ui_text(prop, "Invert Pressure for Wet Persistence", "Invert the modulation of pressure in wet persistence");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_density_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_DENSITY_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Use Pressure for Density", "Use pressure to modulate density");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "invert_density_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("paint_flags"), BRUSH_PAINT_DENSITY_PRESSURE_INVERT as i64);
    brna.def_property_ui_icon(prop, ICON_ARROW_LEFTRIGHT, 0);
    brna.def_property_ui_text(prop, "Invert Pressure for Density", "Invert the modulation of pressure in density");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "dash_ratio", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("dash_ratio"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Dash Ratio", "Ratio of samples in a cycle that the brush is enabled");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "dash_samples", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("dash_samples"));
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 10000.0, 5.0, -1);
    brna.def_property_ui_text(prop, "Dash Length", "Length of a dash cycle measured in stroke samples");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "plane_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("plane_offset"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -2.0, 2.0);
    brna.def_property_ui_range(prop, -0.5, 0.5, 0.001, 3);
    brna.def_property_ui_text(prop, "Plane Offset", "Adjust plane on which the brush acts towards or away from the object surface");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "plane_trim", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("plane_trim"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Plane Trim", "If a vertex is further away from offset plane than this, then it is not affected");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "height", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("height"));
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 0.2, 1.0, 3);
    brna.def_property_ui_text(prop, "Brush Height", "Affectable height of brush (i.e. the layer height for the layer tool)");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "plane_depth", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("plane_depth"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Depth", "The maximum distance below the plane for affected vertices. Increasing the depth affects vertices farther below the plane.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "plane_height", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("plane_height"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Height", "The maximum distance above the plane for affected vertices. Increasing the height affects vertices farther above the plane.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "stabilize_normal", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("stabilize_normal"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Stabilize Normal", "How stable the plane normal is over the course of the stroke. A value of 0 corresponds to using the current normal, and a value of 1 corresponds to using the initial normal.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "stabilize_plane", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("stabilize_plane"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Stabilize Center", "How stable the plane center is over the course of the stroke. A value of 0 corresponds to using the current center, and a value of 1 corresponds to using the initial center.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "texture_sample_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("texture_sample_bias"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_text(prop, "Texture Sample Bias", "Value added to texture samples");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_color_as_displacement", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_USE_COLOR_AS_DISPLACEMENT as i64);
    brna.def_property_ui_text(prop, "Vector Displacement", "Handle each pixel color as individual vector for displacement (area plane mapping only)");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "normal_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("normal_weight"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Normal Weight", "How much grab will pull vertices out of surface during a grab");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "elastic_deform_volume_preservation", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("elastic_deform_volume_preservation"));
    brna.def_property_range(prop, 0.0, 0.9);
    brna.def_property_ui_range(prop, 0.0, 0.9, 0.01, 3);
    brna.def_property_ui_text(prop, "Volume Preservation", "Poisson ratio for elastic deformation. Higher values preserve volume more, but also lead to more bulging.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "rake_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("rake_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Rake", "How much grab will follow cursor rotation");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "crease_pinch_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("crease_pinch_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Crease Brush Pinch Factor", "How much the crease brush pinches");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "pose_offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("pose_offset"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_text(prop, "Pose Origin Offset", "Offset of the pose origin in relation to the brush radius");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "disconnected_distance_max", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("disconnected_distance_max"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Max Element Distance", "Maximum distance to search for disconnected loose parts in the mesh");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "boundary_offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("boundary_offset"));
    brna.def_property_range(prop, 0.0, 30.0);
    brna.def_property_ui_text(prop, "Boundary Origin Offset", "Offset of the boundary origin in relation to the brush radius");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "surface_smooth_shape_preservation", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("surface_smooth_shape_preservation"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Shape Preservation", "How much of the original shape is preserved when smoothing");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "surface_smooth_current_vertex", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("surface_smooth_current_vertex"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Per Vertex Displacement", "How much the position of each individual vertex influences the final result");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "surface_smooth_iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("surface_smooth_iterations"));
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_range(prop, 1.0, 10.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Iterations", "Number of smoothing iterations per brush step");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "multiplane_scrape_angle", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("multiplane_scrape_angle"));
    brna.def_property_range(prop, 0.0, 160.0);
    brna.def_property_ui_text(prop, "Plane Angle", "Angle between the planes of the crease");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "pose_smooth_iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("pose_smooth_iterations"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Smooth Iterations", "Smooth iterations applied after calculating the pose factor of each vertex");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "pose_ik_segments", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("pose_ik_segments"));
    brna.def_property_range(prop, 1.0, 20.0);
    brna.def_property_ui_range(prop, 1.0, 20.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Pose IK Segments", "Number of segments of the inverse kinematics chain that will deform the mesh");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "tip_roundness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("tip_roundness"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Tip Roundness", "Roundness of the brush tip");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_mass", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cloth_mass"));
    brna.def_property_range(prop, 0.01, 2.0);
    brna.def_property_ui_text(prop, "Cloth Mass", "Mass of each simulation particle");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_damping", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cloth_damping"));
    brna.def_property_range(prop, 0.01, 1.0);
    brna.def_property_ui_text(prop, "Cloth Damping", "How much the applied forces are propagated through the cloth");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_sim_limit", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cloth_sim_limit"));
    brna.def_property_range(prop, 0.1, 10.0);
    brna.def_property_ui_text(prop, "Simulation Limit", "Factor added relative to the size of the radius to limit the cloth simulation effects");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_sim_falloff", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cloth_sim_falloff"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Simulation Falloff", "Area to apply deformation falloff to the effects of the simulation");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cloth_constraint_softbody_strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cloth_constraint_softbody_strength"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Soft Body Plasticity", "How much the cloth preserves the original shape, acting as a soft body");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "hardness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("hardness"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Hardness", "How close the brush falloff starts from the edge of the brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "auto_smooth_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("autosmooth_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Auto-Smooth", "Amount of smoothing to automatically apply to each stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "topology_rake_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("topology_rake_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Topology Rake", "Automatically align edges to the brush direction to generate cleaner topology and define sharp features. Best used on low-poly meshes as it has a performance impact.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "tilt_strength_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("tilt_strength_factor"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Tilt Strength", "How much the tilt of the pen will affect the brush. Negative values indicate inverting the tilt directions.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "normal_radius_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("normal_radius_factor"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Normal Radius", "Ratio between the brush radius and the radius that is going to be used to sample the normal");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "area_radius_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("area_radius_factor"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Area Radius", "Ratio between the brush radius and the radius that is going to be used to sample the area center");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "wet_paint_radius_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("wet_paint_radius_factor"));
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.001, 3);
    brna.def_property_ui_text(prop, "Wet Paint Radius", "Ratio between the brush radius and the radius that is going to be used to sample the color to blend in wet paint");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "stencil_pos", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("stencil_pos"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Stencil Position", "Position of stencil in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "stencil_dimension", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("stencil_dimension"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Stencil Dimensions", "Dimensions of stencil in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "mask_stencil_pos", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("mask_stencil_pos"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Mask Stencil Position", "Position of mask stencil in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "mask_stencil_dimension", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("mask_stencil_dimension"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Mask Stencil Dimensions", "Dimensions of mask stencil in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "sharp_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_float_sdna(prop, None, Some("sharp_threshold"));
    brna.def_property_ui_text(prop, "Sharp Threshold", "Threshold below which, no sharpening is done");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "fill_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_float_sdna(prop, None, Some("fill_threshold"));
    brna.def_property_ui_text(prop, "Fill Threshold", "Threshold above which filling is not propagated");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "blur_kernel_radius", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("blur_kernel_radius"));
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 50.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Kernel Radius", "Radius of kernel used for soften and sharpen in pixels");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "blur_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_blur_mode_items);
    brna.def_property_ui_text(prop, "Blur Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "falloff_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_deprecated(prop, "Automasking 'View Normal' should be used instead", 503, 600);
    brna.def_property_float_sdna(prop, None, Some("falloff_angle_legacy"));
    brna.def_property_range(prop, 0.0, M_PI_2);
    brna.def_property_ui_text(prop, "Falloff Angle", "Paint most on faces pointing towards the view according to this angle");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_original_normal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_ORIGINAL_NORMAL as i64);
    brna.def_property_ui_text(prop, "Original Normal", "When locked keep using normal of surface where stroke was initiated");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_original_plane", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_ORIGINAL_PLANE as i64);
    brna.def_property_ui_text(prop, "Original Plane", "When locked keep using the plane origin of surface where stroke was initiated");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_scene_spacing", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, brush_spacing_unit_items);
    brna.def_property_ui_text(prop, "Spacing Distance", "Calculate the brush spacing using view or scene distance");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_grab_active_vertex", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_GRAB_ACTIVE_VERTEX as i64);
    brna.def_property_ui_text(prop, "Grab Active Vertex", "Apply the maximum grab strength to the active vertex instead of the cursor location");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_grab_silhouette", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_GRAB_SILHOUETTE as i64);
    brna.def_property_ui_text(prop, "Grab Silhouette", "Grabs trying to automask the silhouette of the object");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_antialiasing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sampling_flag"), BRUSH_PAINT_ANTIALIASING as i64);
    brna.def_property_ui_text(prop, "Anti-Aliasing", "Smooths the edges of the strokes");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_multiplane_scrape_dynamic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_MULTIPLANE_SCRAPE_DYNAMIC as i64);
    brna.def_property_ui_text(prop, "Dynamic Mode", "The angle between the planes changes during the stroke to fit the surface under the cursor");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "show_multiplane_scrape_planes_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_MULTIPLANE_SCRAPE_PLANES_PREVIEW as i64);
    brna.def_property_ui_text(prop, "Show Cursor Preview", "Preview the scrape planes in the cursor during the stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pose_ik_anchored", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_POSE_IK_ANCHORED as i64);
    brna.def_property_ui_text(prop, "Keep Anchor Point", "Keep the position of the last segment in the IK chain fixed");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pose_lock_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_POSE_USE_LOCK_ROTATION as i64);
    brna.def_property_ui_text(prop, "Lock Rotation When Scaling", "Do not rotate the segment when using the scale deform mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_connected_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_USE_CONNECTED_ONLY as i64);
    brna.def_property_ui_text(prop, "Connected Only", "Affect only topologically connected elements");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_cloth_pin_simulation_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_CLOTH_PIN_SIMULATION_BOUNDARY as i64);
    brna.def_property_ui_text(prop, "Pin Simulation Boundary", "Lock the position of the vertices in the simulation falloff area to avoid artifacts and create a softer transition with unaffected areas");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_cloth_collision", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_CLOTH_USE_COLLISION as i64);
    brna.def_property_ui_text(prop, "Enable Collision", "Collide with objects during the simulation");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "invert_to_scrape_fill", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_INVERT_TO_SCRAPE_FILL as i64);
    brna.def_property_ui_text(prop, "Invert to Scrape or Fill", "Use Scrape or Fill brush when inverting this brush instead of inverting its displacement direction");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pressure_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_ALPHA_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Strength Pressure", "Enable tablet pressure sensitivity for strength");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_offset_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_OFFSET_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Plane Offset Pressure", "Enable tablet pressure sensitivity for offset");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pressure_area_radius", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_AREA_RADIUS_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Area Radius Pressure", "Enable tablet pressure sensitivity for area radius");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pressure_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_SIZE_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Size Pressure", "Enable tablet pressure sensitivity for size");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pressure_jitter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_JITTER_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Jitter Pressure", "Enable tablet pressure sensitivity for jitter");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pressure_spacing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_SPACING_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Spacing Pressure", "Enable tablet pressure sensitivity for spacing");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_pressure_masking", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mask_pressure"));
    brna.def_property_enum_items(prop, brush_mask_pressure_items);
    brna.def_property_ui_text(prop, "Mask Pressure Mode", "Pen pressure makes texture influence smaller");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_smooth_pressure", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_SMOOTH_PRESSURE as i64);
    brna.def_property_ui_icon(prop, ICON_STYLUS_PRESSURE, 0);
    brna.def_property_ui_text(prop, "Smooth Pressure", "Use pressure to modulate auto-smoothing.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_plane_trim", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_PLANE_TRIM as i64);
    brna.def_property_ui_text(prop, "Use Plane Trim", "Limit the distance from the offset plane that a vertex can be affected");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_frontface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_FRONTFACE as i64);
    brna.def_property_ui_text(prop, "Use Front-Face", "Brush only affects vertices that face the viewer");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_frontface_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_deprecated(prop, "Automasking 'View Normal' should be used instead", 503, 600);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_UNUSED_7 as i64);
    brna.def_property_ui_text(prop, "Use Front-Face Falloff", "Blend brush influence by how much they face the front");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_smooth_stroke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_SMOOTH_STROKE as i64);
    brna.def_property_ui_text(prop, "Smooth Stroke", "Brush lags behind mouse and follows a smoother path");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_persistent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_PERSISTENT as i64);
    brna.def_property_ui_text(prop, "Persistent", "Sculpt on a persistent layer of the mesh");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_bidirectional", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), BRUSH_PROJECT_USE_BIDIRECTIONAL as i64);
    brna.def_property_ui_text(prop, "Bidirectional", "Project vertices both along the projection direction and its inverse, choosing the closest intersection.");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_accumulate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_ACCUMULATE as i64);
    brna.def_property_ui_text(prop, "Accumulate", "Accumulate stroke daubs on top of each other");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_space_attenuation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_SPACE_ATTEN as i64);
    brna.def_property_ui_text(prop, "Adjust Strength for Spacing", "Automatically adjust strength to give consistent results for different spacings");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_adaptive_space", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_ADAPTIVE_SPACE as i64);
    brna.def_property_ui_text(prop, "Adaptive Spacing", "Space daubs according to surface orientation instead of screen space");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_locked_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, brush_size_unit_items);
    brna.def_property_ui_text(prop, "Size Unit", "Measure brush size relative to the view or the scene");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "color_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, color_gradient_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Brush_use_gradient_set"), None);
    brna.def_property_ui_text(prop, "Color Type", "Use single color or gradient when painting");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_edge_to_edge", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BRUSH_EDGE_TO_EDGE as i64);
    brna.def_property_ui_text(prop, "Edge-to-Edge", "Drag anchor brush from edge-to-edge");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), BRUSH_LOCK_ALPHA as i64);
    brna.def_property_ui_text(prop, "Affect Alpha", "When this is disabled, lock alpha while painting");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "curve_distance_falloff", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Falloff Curve", "Editable falloff curve");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "paint_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Paint Curve", "Active paint curve");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gradient", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_pointer_sdna(prop, None, Some("gradient"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Gradient", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gradient_stroke_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_gradient_items);
    brna.def_property_ui_text(prop, "Gradient Stroke Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "gradient_fill_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, brush_gradient_fill_items);
    brna.def_property_ui_text(prop, "Gradient Fill Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_primary_overlay", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_flags"), BRUSH_OVERLAY_PRIMARY as i64);
    brna.def_property_ui_text(prop, "Use Texture Overlay", "Show texture in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_secondary_overlay", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_flags"), BRUSH_OVERLAY_SECONDARY as i64);
    brna.def_property_ui_text(prop, "Use Texture Overlay", "Show texture in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_cursor_overlay", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_flags"), BRUSH_OVERLAY_CURSOR as i64);
    brna.def_property_ui_text(prop, "Use Cursor Overlay", "Show cursor in viewport");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_cursor_overlay_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_flags"), BRUSH_OVERLAY_CURSOR_OVERRIDE_ON_STROKE as i64);
    brna.def_property_ui_text(prop, "Override Overlay", "Don't show overlay during a stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_primary_overlay_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_flags"), BRUSH_OVERLAY_PRIMARY_OVERRIDE_ON_STROKE as i64);
    brna.def_property_ui_text(prop, "Override Overlay", "Don't show overlay during a stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_secondary_overlay_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_flags"), BRUSH_OVERLAY_SECONDARY_OVERRIDE_ON_STROKE as i64);
    brna.def_property_ui_text(prop, "Override Overlay", "Don't show overlay during a stroke");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_sculpt", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_SCULPT as i64);
    brna.def_property_ui_text(prop, "Use Sculpt", "Use this brush in sculpt mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_uv_sculpt", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_EDIT as i64);
    brna.def_property_ui_text(prop, "Use UV Sculpt", "Use this brush in UV sculpt mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_vertex", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_VERTEX_PAINT as i64);
    brna.def_property_ui_text(prop, "Use Vertex", "Use this brush in vertex paint mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_WEIGHT_PAINT as i64);
    brna.def_property_ui_text(prop, "Use Weight", "Use this brush in weight paint mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_image", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_TEXTURE_PAINT as i64);
    brna.def_property_ui_text(prop, "Use Texture", "Use this brush in texture paint mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_PAINT_GREASE_PENCIL as i64);
    brna.def_property_ui_text(prop, "Use Paint", "Use this brush in Grease Pencil drawing mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_vertex_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_VERTEX_GREASE_PENCIL as i64);
    brna.def_property_ui_text(prop, "Use Vertex", "Use this brush in Grease Pencil vertex color mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_paint_sculpt_curves", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_mode"), OB_MODE_SCULPT_CURVES as i64);
    brna.def_property_ui_text(prop, "Use Sculpt", "Use this brush in sculpt curves mode");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "texture_slot", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BrushTextureSlot");
    brna.def_property_pointer_sdna(prop, None, Some("mtex"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Texture Slot", "");
    prop = brna.def_property(srna, "texture", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mtex.tex"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Texture", "");
    brna.def_property_update(prop, NC_TEXTURE, Some("rna_Brush_main_tex_update"));
    prop = brna.def_property(srna, "mask_texture_slot", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BrushTextureSlot");
    brna.def_property_pointer_sdna(prop, None, Some("mask_mtex"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mask Texture Slot", "");
    prop = brna.def_property(srna, "mask_texture", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mask_mtex.tex"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Mask Texture", "");
    brna.def_property_update(prop, NC_TEXTURE, Some("rna_Brush_secondary_tex_update"));
    prop = brna.def_property(srna, "texture_overlay_alpha", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("texture_overlay_alpha"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Texture Overlay Alpha", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "mask_overlay_alpha", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("mask_overlay_alpha"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Mask Texture Overlay Alpha", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cursor_overlay_alpha", PROP_INT, PROP_PERCENTAGE);
    brna.def_property_int_sdna(prop, None, Some("cursor_overlay_alpha"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Mask Texture Overlay Alpha", "");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cursor_color_add", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("add_col"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Add Color", "Color of cursor when adding");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "cursor_color_subtract", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("sub_col"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Subtract Color", "Color of cursor when subtracting");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "brush_capabilities", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "BrushCapabilities");
    brna.def_property_pointer_funcs(prop, Some("rna_Brush_capabilities_get"), None, None, None);
    brna.def_property_ui_text(prop, "Brush Capabilities", "Brush's capabilities");
    prop = brna.def_property(srna, "sculpt_capabilities", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "BrushCapabilitiesSculpt");
    brna.def_property_pointer_funcs(prop, Some("rna_Sculpt_brush_capabilities_get"), None, None, None);
    brna.def_property_ui_text(prop, "Sculpt Capabilities", "");
    prop = brna.def_property(srna, "image_paint_capabilities", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "BrushCapabilitiesImagePaint");
    brna.def_property_pointer_funcs(prop, Some("rna_Imapaint_brush_capabilities_get"), None, None, None);
    brna.def_property_ui_text(prop, "Image Paint Capabilities", "");
    prop = brna.def_property(srna, "vertex_paint_capabilities", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "BrushCapabilitiesVertexPaint");
    brna.def_property_pointer_funcs(prop, Some("rna_Vertexpaint_brush_capabilities_get"), None, None, None);
    brna.def_property_ui_text(prop, "Vertex Paint Capabilities", "");
    prop = brna.def_property(srna, "weight_paint_capabilities", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "BrushCapabilitiesWeightPaint");
    brna.def_property_pointer_funcs(prop, Some("rna_Weightpaint_brush_capabilities_get"), None, None, None);
    brna.def_property_ui_text(prop, "Weight Paint Capabilities", "");
    prop = brna.def_property(srna, "gpencil_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BrushGpencilSettings");
    brna.def_property_pointer_sdna(prop, None, Some("gpencil_settings"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Gpencil Settings", "");
    prop = brna.def_property(srna, "curves_sculpt_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BrushCurvesSculptSettings");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Curves Sculpt Settings", "");
    prop = brna.def_property(srna, "mesh_automasking_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MeshAutomaskingSettings");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mesh Automasking Settings", "");
    prop = brna.def_property(srna, "use_unified_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("unified_paint_flags"), BRUSH_USE_UNIFIED_PAINT_SIZE as i64);
    brna.def_property_ui_text(prop, "Use Unified Size", "Use shared size for this brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_unified_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("unified_paint_flags"), BRUSH_USE_UNIFIED_PAINT_ALPHA as i64);
    brna.def_property_ui_text(prop, "Use Unified Strength", "Use shared strength for this brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_unified_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("unified_paint_flags"), BRUSH_USE_UNIFIED_PAINT_WEIGHT as i64);
    brna.def_property_ui_text(prop, "Use Unified Weight", "Use shared weight for this brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_unified_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("unified_paint_flags"), BRUSH_USE_UNIFIED_PAINT_COLOR as i64);
    brna.def_property_ui_text(prop, "Use Unified Color", "Use shared color for this brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
    prop = brna.def_property(srna, "use_unified_input_samples", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("unified_paint_flags"), BRUSH_USE_UNIFIED_PAINT_INPUT_SAMPLES as i64);
    brna.def_property_ui_text(prop, "Use Unified Input Samples", "Use shared input samples for this brush");
    brna.def_property_update(prop, 0, Some("rna_Brush_update"));
}

fn rna_def_operator_stroke_element(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("OperatorStrokeElement", Some("PropertyGroup"));
    brna.def_struct_ui_text(srna, "Operator Stroke Element", "");
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Location", "");
    prop = brna.def_property(srna, "mouse", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Mouse", "");
    prop = brna.def_property(srna, "mouse_event", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Mouse Event", "");
    prop = brna.def_property(srna, "pressure", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Pressure", "Tablet pressure");
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Brush Size", "Brush size in screen space");
    prop = brna.def_property(srna, "x_tilt", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_text(prop, "Tilt X", "Pen tilt from left (-1.0) to right (+1.0)");
    prop = brna.def_property(srna, "y_tilt", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_text(prop, "Tilt Y", "Pen tilt from backward (-1.0) to forward (+1.0)");
    prop = brna.def_property(srna, "time", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_ui_text(prop, "Time", "");
    prop = brna.def_property(srna, "is_start", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_ui_text(prop, "Is Stroke Start", "");
}

pub fn def_brush(brna: &mut BlenderRna) {
    rna_def_brush(brna);
    rna_def_brush_capabilities(brna);
    rna_def_sculpt_capabilities(brna);
    rna_def_image_paint_capabilities(brna);
    rna_def_vertex_paint_capabilities(brna);
    rna_def_weight_paint_capabilities(brna);
    rna_def_gpencil_options(brna);
    rna_def_curves_sculpt_options(brna);
    rna_def_brush_texture_slot(brna);
    rna_def_operator_stroke_element(brna);
}
