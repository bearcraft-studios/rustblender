// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_space.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_geometry_component_type_items: &[EnumPropertyItem] = &[
    item(bke::GeometryComponent::Type::Mesh, "MESH", ICON_MESH_DATA, "Mesh", "Mesh component containing point, corner, edge and face data"),
    item(bke::GeometryComponent::Type::PointCloud, "POINTCLOUD", ICON_POINTCLOUD_DATA, "Point Cloud", "Point cloud component containing only point data"),
    item(bke::GeometryComponent::Type::Curve, "CURVE", ICON_CURVE_DATA, "Curve", "Curve component containing spline and control point data"),
    item(bke::GeometryComponent::Type::Instance, "INSTANCES", ICON_EMPTY_AXIS, "Instances", "Instances of objects or collections"),
    item(bke::GeometryComponent::Type::GreasePencil, "GREASEPENCIL", ICON_GREASEPENCIL, "Grease Pencil", "Grease Pencil component containing layers and curves data"),
    item(bke::GeometryComponent::Type::Volume, "VOLUME", ICON_VOLUME_DATA, "Volume", "Volume component containing volume grids"),
];

pub static rna_enum_geometry_item_type_items: &[EnumPropertyItem] = &[
    item(SPREADSHEET_GEOMETRY_ITEM_TYPE_DOMAIN, "DOMAIN", ICON_NONE, "Domain", "Domain data"),
    item(SPREADSHEET_GEOMETRY_ITEM_TYPE_BUNDLE, "BUNDLE", ICON_NONE, "Bundle", "Bundle data"),
];

pub static rna_enum_space_type_items: &[EnumPropertyItem] = &[
    item(SPACE_EMPTY, "EMPTY", ICON_NONE, "Empty", ""),
    item_opt(0, "", 0, Some("General"), None),
    item(SPACE_VIEW3D, "VIEW_3D", ICON_VIEW3D, "3D Viewport", "Manipulate objects in a 3D environment"),
    item(SPACE_IMAGE, "IMAGE_EDITOR", ICON_IMAGE, "UV/Image Editor", "View and edit images and UV Maps"),
    item(SPACE_NODE, "NODE_EDITOR", ICON_NODETREE, "Node Editor", "Editor for node-based shading and compositing tools"),
    item(SPACE_SEQ, "SEQUENCE_EDITOR", ICON_SEQUENCE, "Video Sequencer", "Non-linear editor for arranging and mixing scenes, video, audio, and effects"),
    item(SPACE_CLIP, "CLIP_EDITOR", ICON_TRACKER, "Movie Clip Editor", "Motion tracking tools"),
    item_opt(0, "", 0, Some("Animation"), None),
    item(SPACE_ACTION, "DOPESHEET_EDITOR", ICON_ACTION, "Dope Sheet", "Adjust timing of keyframes"),
    item(SPACE_GRAPH, "GRAPH_EDITOR", ICON_GRAPH, "Graph Editor", "Edit drivers and keyframe interpolation"),
    item(SPACE_NLA, "NLA_EDITOR", ICON_NLA, "Nonlinear Animation", "Combine and layer Actions"),
    item_opt(0, "", 0, Some("Scripting"), None),
    item(SPACE_TEXT, "TEXT_EDITOR", ICON_TEXT, "Text Editor", "Edit scripts and in-file documentation"),
    item(SPACE_CONSOLE, "CONSOLE", ICON_CONSOLE, "Python Console", "Interactive programmatic console for advanced editing and script development"),
    item(SPACE_INFO, "INFO", ICON_INFO, "Info", "Log of operations, warnings and error messages"),
    item(SPACE_TOPBAR, "TOPBAR", ICON_NONE, "Top Bar", "Global bar at the top of the screen for global per-window settings"),
    item(SPACE_STATUSBAR, "STATUSBAR", ICON_NONE, "Status Bar", "Global bar at the bottom of the screen for general status information"),
    item_opt(0, "", 0, Some("Data"), None),
    item(SPACE_OUTLINER, "OUTLINER", ICON_OUTLINER, "Outliner", "Overview of scene graph and all available data-blocks"),
    item(SPACE_PROPERTIES, "PROPERTIES", ICON_PROPERTIES, "Properties", "Edit properties of active object and related data-blocks"),
    item(SPACE_FILE, "FILE_BROWSER", ICON_FILEBROWSER, "File Browser", "Browse for files and assets"),
    item(SPACE_SPREADSHEET, "SPREADSHEET", ICON_SPREADSHEET, "Spreadsheet", "Explore geometry data in a table"),
    item(SPACE_USERPREF, "PREFERENCES", ICON_PREFERENCES, "Preferences", "Edit persistent configuration settings"),
    item(SPACE_PROJECT, "PROJECT", ICON_PROJECT, "Project Settings", "Manage the current Blender project"),
];

pub static rna_enum_space_graph_mode_items: &[EnumPropertyItem] = &[
    item(SIPO_MODE_ANIMATION, "FCURVES", ICON_GRAPH, "Graph Editor", "Edit animation/keyframes displayed as 2D curves"),
    item(SIPO_MODE_DRIVERS, "DRIVERS", ICON_DRIVER, "Drivers", "Define and edit drivers that link properties to custom functions or other data"),
];

pub static rna_enum_space_sequencer_view_type_items: &[EnumPropertyItem] = &[
    item(SEQ_VIEW_SEQUENCE, "SEQUENCER", ICON_SEQ_SEQUENCER, "Sequencer", ""),
    item(SEQ_VIEW_PREVIEW, "PREVIEW", ICON_SEQ_PREVIEW, "Preview", ""),
    item(SEQ_VIEW_SEQUENCE_PREVIEW, "SEQUENCER_PREVIEW", ICON_SEQ_SPLITVIEW, "Sequencer & Preview", ""),
];

pub static rna_enum_space_file_browse_mode_items: &[EnumPropertyItem] = &[
    item(FILE_BROWSE_MODE_FILES, "FILES", ICON_FILEBROWSER, "File Browser", "Built-in file manager for opening, saving, and linking data"),
    item(FILE_BROWSE_MODE_ASSETS, "ASSETS", ICON_ASSET_MANAGER, "Asset Browser", "Manage assets in the current file and access linked asset libraries"),
];

pub(crate) static rna_enum_space_action_mode_all_items: &[EnumPropertyItem] = &[
    item(SACTCONT_DOPESHEET, "DOPESHEET", ICON_ACTION, "Dope Sheet", "Edit all keyframes in scene"),
    item(SACTCONT_ACTION, "ACTION", ICON_OBJECT_DATA, "Action Editor", "Edit keyframes in active object's Object-level action"),
    item(SACTCONT_SHAPEKEY, "SHAPEKEY", ICON_SHAPEKEY_DATA, "Shape Key Editor", "Edit keyframes in active object's Shape Keys action"),
    item(SACTCONT_GPENCIL, "GPENCIL", ICON_OUTLINER_OB_GREASEPENCIL, "Grease Pencil", "Edit timings for all Grease Pencil sketches in file"),
    item(SACTCONT_MASK, "MASK", ICON_MOD_MASK, "Mask", "Edit timings for Mask Editor splines"),
    item(SACTCONT_CACHEFILE, "CACHEFILE", ICON_FILE, "Cache File", "Edit timings for Cache File data-blocks"),
    item(SACTCONT_TIMELINE, "TIMELINE", ICON_TIME, "Timeline", "Simple timeline view with playback controls in the header, without channel list, side-panel, or footer"),
];

pub(crate) static rna_enum_space_action_ui_mode_items: &[EnumPropertyItem] = &[
    item(SACTCONT_DOPESHEET, "DOPESHEET", ICON_ACTION, "Dope Sheet", "Edit all keyframes in scene"),
    item(SACTCONT_ACTION, "ACTION", ICON_OBJECT_DATA, "Action Editor", "Edit keyframes in active object's Object-level action"),
    item(SACTCONT_SHAPEKEY, "SHAPEKEY", ICON_SHAPEKEY_DATA, "Shape Key Editor", "Edit keyframes in active object's Shape Keys action"),
    item(SACTCONT_GPENCIL, "GPENCIL", ICON_OUTLINER_OB_GREASEPENCIL, "Grease Pencil", "Edit timings for all Grease Pencil sketches in file"),
    item(SACTCONT_MASK, "MASK", ICON_MOD_MASK, "Mask", "Edit timings for Mask Editor splines"),
    item(SACTCONT_CACHEFILE, "CACHEFILE", ICON_FILE, "Cache File", "Edit timings for Cache File data-blocks"),
];

pub static rna_enum_space_action_mode_items: &[EnumPropertyItem] = &[
    item(SACTCONT_DOPESHEET, "DOPESHEET", ICON_ACTION, "Dope Sheet", "Edit all keyframes in scene"),
    item(SACTCONT_TIMELINE, "TIMELINE", ICON_TIME, "Timeline", "Simple timeline view with playback controls in the header, without channel list, side-panel, or footer"),
];

pub static rna_enum_space_image_mode_all_items: &[EnumPropertyItem] = &[
    item(SI_MODE_VIEW, "VIEW", ICON_FILE_IMAGE, "View", "Inspect images or render results"),
    item(SI_MODE_UV, "UV", ICON_UV, "UV Editor", "View and edit UVs"),
    item(SI_MODE_PAINT, "PAINT", ICON_TPAINT_HLT, "Paint", "Paint images in 2D"),
    item(SI_MODE_MASK, "MASK", ICON_MOD_MASK, "Mask", "View and edit masks"),
];

pub(crate) static rna_enum_space_image_mode_ui_items: &[EnumPropertyItem] = &[
    item(SI_MODE_VIEW, "VIEW", ICON_FILE_IMAGE, "View", "Inspect images or render results"),
    item(SI_MODE_PAINT, "PAINT", ICON_TPAINT_HLT, "Paint", "Paint images in 2D"),
    item(SI_MODE_MASK, "MASK", ICON_MOD_MASK, "Mask", "View and edit masks"),
];

pub static rna_enum_space_image_mode_items: &[EnumPropertyItem] = &[
    item(SI_MODE_VIEW, "IMAGE_EDITOR", ICON_IMAGE, "Image Editor", "Inspect images or render results"),
    item(SI_MODE_UV, "UV", ICON_UV, "UV Editor", "View and edit UVs"),
];

pub(crate) static stereo3d_camera_items: &[EnumPropertyItem] = &[
    item(STEREO_LEFT_ID, "LEFT", ICON_RESTRICT_RENDER_OFF, "Left", ""),
    item(STEREO_RIGHT_ID, "RIGHT", ICON_RESTRICT_RENDER_OFF, "Right", ""),
    item(STEREO_3D_ID, "S3D", ICON_CAMERA_STEREO, "3D", ""),
];

pub static rna_enum_fileselect_params_sort_items: &[EnumPropertyItem] = &[
    item(FILE_SORT_ALPHA, "FILE_SORT_ALPHA", ICON_NONE, "Name", "Sort the file list alphabetically"),
    item(FILE_SORT_EXTENSION, "FILE_SORT_EXTENSION", ICON_NONE, "Extension", "Sort the file list by extension/type"),
    item(FILE_SORT_TIME, "FILE_SORT_TIME", ICON_NONE, "Modified Date", "Sort files by modification time"),
    item(FILE_SORT_SIZE, "FILE_SORT_SIZE", ICON_NONE, "Size", "Sort files by size"),
    item(FILE_SORT_ASSET_CATALOG, "ASSET_CATALOG", 0, "Asset Catalog", "Sort the asset list so that assets in the same catalog are kept together. Within a single catalog, assets are ordered by name. The catalogs are in order of the flattened catalog hierarchy."),
];

pub(crate) static rna_enum_asset_catalog_visibility_items: &[EnumPropertyItem] = &[
    item(FILE_SHOW_ASSETS_ALL_CATALOGS, "ALL", ICON_NONE, "All", "Show assets from all catalogs"),
    item(FILE_SHOW_ASSETS_FROM_CATALOG, "CATALOG", ICON_NONE, "Catalog", "Show assets from the active catalog only"),
    item(FILE_SHOW_ASSETS_WITHOUT_CATALOG, "UNASSIGNED", ICON_NONE, "Unassigned", "Show assets not assigned to any catalog"),
];

pub(crate) static rna_enum_fileselect_params_asset_import_method_items: &[EnumPropertyItem] = &[
    item(FILE_ASSET_IMPORT_FOLLOW_PREFS, "FOLLOW_PREFS", 0, "Follow Asset or Preferences", "Use the import method set in the Preferences for this asset library, don't override it for this Asset Browser"),
    item(FILE_ASSET_IMPORT_LINK, "LINK", ICON_LINK_BLEND, "Link", "Import the assets as linked data-block"),
    item(FILE_ASSET_IMPORT_APPEND, "APPEND", ICON_APPEND_BLEND, "Append", "Import the asset as copied data-block, with no link to the original asset data-block"),
    item(FILE_ASSET_IMPORT_APPEND_REUSE, "APPEND_REUSE", ICON_APPEND_BLEND, "Append (Reuse Data)", "Import the asset as copied data-block while avoiding multiple copies of nested, typically heavy data. For example the textures of a material asset, or the mesh of an object asset, don't have to be copied every time this asset is imported. The instances of the asset share the data instead"),
    item(FILE_ASSET_IMPORT_PACK, "PACK", ICON_PACKAGE, "Pack", "Import the asset as linked data-block, and pack it in the current file (ensures that it remains unchanged in case the library data is modified, is not available anymore, etc.)"),
];

pub static rna_enum_asset_access_items: &[EnumPropertyItem] = &[
    item(AssetAccess::OnlineAndOffline, "ALL", 0, "Online and Offline", "Show assets that are both hosted online (need downloading) and available on disk already"),
    item(AssetAccess::OnlyOnline, "ONLY_ONLINE", 0, "Online Only", "Show only assets that need downloading (requires internet access)"),
    item(AssetAccess::OnlyOffline, "ONLY_OFFLINE", 0, "Offline Only", "Show only assets that are available on disk already (no internet access needed)"),
];

pub(crate) static stereo3d_eye_items: &[EnumPropertyItem] = &[
    item_opt(STEREO_LEFT_ID, "LEFT_EYE", ICON_NONE, Some("Left Eye"), None),
    item_opt(STEREO_RIGHT_ID, "RIGHT_EYE", ICON_NONE, Some("Right Eye"), None),
];

pub(crate) static display_channels_items: &[EnumPropertyItem] = &[
    item(SI_USE_ALPHA, "COLOR_ALPHA", ICON_IMAGE_RGB_ALPHA, "Color & Alpha", "Display image with RGB colors and alpha transparency"),
    item(0, "COLOR", ICON_IMAGE_RGB, "Color", "Display image with RGB colors"),
    item(SI_SHOW_ALPHA, "ALPHA", ICON_IMAGE_ALPHA, "Alpha", "Display alpha transparency channel"),
    item(SI_SHOW_ZBUF, "Z_BUFFER", ICON_IMAGE_ZDEPTH, "Z-Buffer", "Display Z-buffer associated with image (mapped from camera clip start to end)"),
    item(SI_SHOW_R, "RED", ICON_RGB_RED, "Red", ""),
    item(SI_SHOW_G, "GREEN", ICON_RGB_GREEN, "Green", ""),
    item(SI_SHOW_B, "BLUE", ICON_RGB_BLUE, "Blue", ""),
];

pub static rna_enum_shading_type_items: &[EnumPropertyItem] = &[
    item(OB_WIRE, "WIREFRAME", ICON_SHADING_WIRE, "Wireframe", "Display only edges of geometry without surface shading"),
    item(OB_SOLID, "SOLID", ICON_SHADING_SOLID, "Solid", "Display objects with flat lighting and basic surface shading"),
    item(OB_MATERIAL, "MATERIAL", ICON_SHADING_TEXTURE, "Material Preview", "Preview materials using predefined environment lights"),
    item(OB_RENDER, "RENDERED", ICON_SHADING_RENDERED, "Rendered", "Preview the final scene using the active render engine"),
];

pub(crate) static rna_enum_viewport_lighting_items: &[EnumPropertyItem] = &[
    item(V3D_LIGHTING_STUDIO, "STUDIO", 0, "Studio", "Display using studio lighting"),
    item(V3D_LIGHTING_MATCAP, "MATCAP", 0, "MatCap", "Display using matcap material and lighting"),
    item(V3D_LIGHTING_FLAT, "FLAT", 0, "Flat", "Display using flat lighting"),
];

pub(crate) static rna_enum_shading_color_type_items: &[EnumPropertyItem] = &[
    item(V3D_SHADING_MATERIAL_COLOR, "MATERIAL", 0, "Material", "Show material color"),
    item(V3D_SHADING_OBJECT_COLOR, "OBJECT", 0, "Object", "Show object color"),
    item(V3D_SHADING_RANDOM_COLOR, "RANDOM", 0, "Random", "Show random object color"),
    item(V3D_SHADING_VERTEX_COLOR, "VERTEX", 0, "Attribute", "Show active color attribute"),
    item(V3D_SHADING_TEXTURE_COLOR, "TEXTURE", 0, "Texture", "Show the texture from the active image texture node using the active UV map coordinates"),
    item(V3D_SHADING_SINGLE_COLOR, "SINGLE", 0, "Custom", "Show scene in a single custom color"),
];

pub(crate) static rna_enum_shading_wire_color_type_items: &[EnumPropertyItem] = &[
    item(V3D_SHADING_SINGLE_COLOR, "THEME", 0, "Theme", "Show scene wireframes with the theme's wire color"),
    item(V3D_SHADING_OBJECT_COLOR, "OBJECT", 0, "Object", "Show object color on wireframe"),
    item(V3D_SHADING_RANDOM_COLOR, "RANDOM", 0, "Random", "Show random object color on wireframe"),
];

pub(crate) static rna_enum_studio_light_items: &[EnumPropertyItem] = &[
    item(0, "DEFAULT", 0, "Default", ""),
];

pub(crate) static rna_enum_view3dshading_render_pass_type_items: &[EnumPropertyItem] = &[
    item_opt(0, "", 0, Some("General"), None),
    item(EEVEE_RENDER_PASS_COMBINED, "COMBINED", 0, "Combined", ""),
    item(EEVEE_RENDER_PASS_EMIT, "EMISSION", 0, "Emission", ""),
    item(EEVEE_RENDER_PASS_ENVIRONMENT, "ENVIRONMENT", 0, "Environment", ""),
    item(EEVEE_RENDER_PASS_AO, "AO", 0, "Ambient Occlusion", ""),
    item(EEVEE_RENDER_PASS_SHADOW, "SHADOW", 0, "Shadow", ""),
    item(EEVEE_RENDER_PASS_TRANSPARENT, "TRANSPARENT", 0, "Transparent", ""),
    item_opt(0, "", 0, Some("Light"), None),
    item(EEVEE_RENDER_PASS_DIFFUSE_LIGHT, "DIFFUSE_LIGHT", 0, "Diffuse Light", ""),
    item(EEVEE_RENDER_PASS_DIFFUSE_COLOR, "DIFFUSE_COLOR", 0, "Diffuse Color", ""),
    item(EEVEE_RENDER_PASS_SPECULAR_LIGHT, "SPECULAR_LIGHT", 0, "Specular Light", ""),
    item(EEVEE_RENDER_PASS_SPECULAR_COLOR, "SPECULAR_COLOR", 0, "Specular Color", ""),
    item(EEVEE_RENDER_PASS_VOLUME_LIGHT, "VOLUME_LIGHT", 0, "Volume Light", ""),
    item_opt(0, "", 0, Some("Data"), None),
    item(EEVEE_RENDER_PASS_POSITION, "POSITION", 0, "Position", ""),
    item(EEVEE_RENDER_PASS_NORMAL, "NORMAL", 0, "Normal", ""),
    item(EEVEE_RENDER_PASS_MIST, "MIST", 0, "Mist", ""),
    item(EEVEE_RENDER_PASS_CRYPTOMATTE_OBJECT, "CryptoObject", 0, "CryptoObject", ""),
    item(EEVEE_RENDER_PASS_CRYPTOMATTE_ASSET, "CryptoAsset", 0, "CryptoAsset", ""),
    item(EEVEE_RENDER_PASS_CRYPTOMATTE_MATERIAL, "CryptoMaterial", 0, "CryptoMaterial", ""),
    item_opt(0, "", 0, Some("Denoising Data"), None),
    item(EEVEE_RENDER_PASS_DENOISING_DEPTH, "DENOISING_DEPTH", 0, "Denoising Depth", ""),
    item(EEVEE_RENDER_PASS_DENOISING_NORMAL, "DENOISING_NORMAL", 0, "Denoising Normal", ""),
    item(EEVEE_RENDER_PASS_DENOISING_ROUGHNESS, "DENOISING_ROUGHNESS", 0, "Denoising Roughness", ""),
    item(EEVEE_RENDER_PASS_DENOISING_DIFFUSE_ALBEDO, "DIFFUSE_ALBEDO", 0, "Denoising Diffuse Albedo", ""),
    item(EEVEE_RENDER_PASS_DENOISING_SPECULAR_ALBEDO, "SPECULAR_ALBEDO", 0, "Denoising Specular Albedo", ""),
    item_opt(0, "", 0, Some("Shader AOV"), None),
    item(EEVEE_RENDER_PASS_AOV, "AOV", 0, "AOV", ""),
];

pub static rna_enum_clip_editor_mode_items: &[EnumPropertyItem] = &[
    item(SC_MODE_TRACKING, "TRACKING", ICON_ANIM_DATA, "Tracking", "Show tracking and solving tools"),
    item(SC_MODE_MASKEDIT, "MASK", ICON_MOD_MASK, "Mask", "Show mask editing tools"),
];

pub static buttons_context_items: &[EnumPropertyItem] = &[
    item(BCONTEXT_TOOL, "TOOL", ICON_TOOL_SETTINGS, "Tool", "Active Tool and Workspace settings"),
    item(BCONTEXT_RENDER, "RENDER", ICON_SCENE, "Render", "Render Properties"),
    item(BCONTEXT_OUTPUT, "OUTPUT", ICON_OUTPUT, "Output", "Output Properties"),
    item(BCONTEXT_SCENE, "SCENE", ICON_SCENE_DATA, "Scene", "Scene Properties"),
    item(BCONTEXT_VIEW_LAYER, "VIEW_LAYER", ICON_RENDER_RESULT, "View Layer", "View Layer Properties"),
    item(BCONTEXT_COMPOSITOR, "COMPOSITOR", ICON_NODE_COMPOSITING, "Compositor & Effects", "Procedural scene post-processing"),
    item(BCONTEXT_WORLD, "WORLD", ICON_WORLD, "World", "World Properties"),
    item(BCONTEXT_COLLECTION, "COLLECTION", ICON_GROUP, "Collection", "Collection Properties"),
    item(BCONTEXT_OBJECT, "OBJECT", ICON_OBJECT_DATA, "Object", "Object Properties"),
    item(BCONTEXT_CONSTRAINT, "CONSTRAINT", ICON_CONSTRAINT, "Constraints", "Object Constraint Properties"),
    item(BCONTEXT_MODIFIER, "MODIFIER", ICON_MODIFIER, "Modifiers", "Modifier Properties"),
    item(BCONTEXT_DATA, "DATA", ICON_NONE, "Data", "Object Data Properties"),
    item(BCONTEXT_BONE, "BONE", ICON_BONE_DATA, "Bone", "Bone Properties"),
    item(BCONTEXT_BONE_CONSTRAINT, "BONE_CONSTRAINT", ICON_CONSTRAINT_BONE, "Bone Constraints", "Bone Constraint Properties"),
    item(BCONTEXT_MATERIAL, "MATERIAL", ICON_MATERIAL, "Material", "Material Properties"),
    item(BCONTEXT_TEXTURE, "TEXTURE", ICON_TEXTURE, "Texture", "Texture Properties"),
    item(BCONTEXT_PARTICLE, "PARTICLES", ICON_PARTICLES, "Particles", "Particle Properties"),
    item(BCONTEXT_PHYSICS, "PHYSICS", ICON_PHYSICS, "Physics", "Physics Properties"),
    item(BCONTEXT_SHADERFX, "SHADERFX", ICON_SHADERFX, "Effects", "Visual Effects Properties"),
    item(BCONTEXT_STRIP, "STRIP", ICON_SEQ_STRIP, "Strip", "Strip Properties"),
    item(BCONTEXT_STRIP_MODIFIER, "STRIP_MODIFIER", ICON_SEQ_STRIP_MODIFIER, "Strip Modifiers", "Strip Modifier Properties"),
];

pub(crate) static fileselectparams_recursion_level_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "None", "Only list current directory's content, with no recursion"),
    item(1, "BLEND", 0, "Blend File", "List .blend files' content"),
    item(2, "ALL_1", 0, "One Level", "List all sub-directories' content, one level of recursion"),
    item(3, "ALL_2", 0, "Two Levels", "List all sub-directories' content, two levels of recursion"),
    item(4, "ALL_3", 0, "Three Levels", "List all sub-directories' content, three levels of recursion"),
];

pub(crate) static fileselectparams_display_type_items: &[EnumPropertyItem] = &[
    item(FILE_VERTICALDISPLAY, "LIST_VERTICAL", ICON_LONGDISPLAY, "Vertical List", "Display files as a vertical list"),
    item(FILE_HORIZONTALDISPLAY, "LIST_HORIZONTAL", ICON_SHORTDISPLAY, "Horizontal List", "Display files as a horizontal list"),
    item(FILE_IMGDISPLAY, "THUMBNAIL", ICON_IMGDISPLAY, "Thumbnails", "Display files as thumbnails"),
];

pub(crate) static rna_enum_curve_display_handle_items: &[EnumPropertyItem] = &[
    item(CURVE_HANDLE_NONE, "NONE", 0, "None", ""),
    item(CURVE_HANDLE_SELECTED, "SELECTED", 0, "Selected", ""),
    item(CURVE_HANDLE_ALL, "ALL", 0, "All", ""),
];

pub(crate) static spreadsheet_object_eval_state_items: &[EnumPropertyItem] = &[
    item(SPREADSHEET_OBJECT_EVAL_STATE_EVALUATED, "EVALUATED", ICON_NONE, "Evaluated", "Use data from fully or partially evaluated object"),
    item(SPREADSHEET_OBJECT_EVAL_STATE_ORIGINAL, "ORIGINAL", ICON_NONE, "Original", "Use data from original object without any modifiers applied"),
    item(SPREADSHEET_OBJECT_EVAL_STATE_VIEWER_NODE, "VIEWER_NODE", ICON_NONE, "Viewer Node", "Use intermediate data from viewer node"),
];

pub(crate) static spreadsheet_table_id_type_items: &[EnumPropertyItem] = &[
    item(SPREADSHEET_TABLE_ID_TYPE_GEOMETRY, "GEOMETRY", ICON_NONE, "Geometry", "Table contains geometry data"),
];

pub(crate) static dt_uv_items: &[EnumPropertyItem] = &[
    item(SI_UVDT_OUTLINE, "OUTLINE", 0, "Outline", "Display white edges with black outline"),
    item(SI_UVDT_DASH, "DASH", 0, "Dash", "Display dashed black-white edges"),
    item(SI_UVDT_BLACK, "BLACK", 0, "Black", "Display black edges"),
    item(SI_UVDT_WHITE, "WHITE", 0, "White", "Display white edges"),
];

pub(crate) static rna_enum_space_file_id_filter_categories: &[IDFilterEnumPropertyItem] = &[
    IDFilterEnumPropertyItem { flag: FILTER_ID_SCE as i64, identifier: "category_scene", icon: ICON_SCENE_DATA, name: "Scenes", description: "Show scenes" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_AC as i64, identifier: "category_animation", icon: ICON_ANIM_DATA, name: "Animations", description: "Show animation data" },
    IDFilterEnumPropertyItem { flag: (FILTER_ID_OB as i64) | (FILTER_ID_GR as i64), identifier: "category_object", icon: ICON_GROUP, name: "Objects & Collections", description: "Show objects and collections" },
    IDFilterEnumPropertyItem { flag: (FILTER_ID_AR as i64) | (FILTER_ID_CU_LEGACY as i64) | (FILTER_ID_LT as i64) | (FILTER_ID_MB as i64) | (FILTER_ID_ME as i64) | FILTER_ID_CV | FILTER_ID_PT | FILTER_ID_VO, identifier: "category_geometry", icon: ICON_GEOMETRY_NODES, name: "Geometry", description: "Show meshes, curves, lattice, armatures and metaballs data" },
    IDFilterEnumPropertyItem { flag: (FILTER_ID_LS as i64) | (FILTER_ID_MA as i64) | (FILTER_ID_NT as i64) | (FILTER_ID_TE as i64), identifier: "category_shading", icon: ICON_MATERIAL_DATA, name: "Shading", description: "Show materials, node-trees, textures and Freestyle's line-styles" },
    IDFilterEnumPropertyItem { flag: (FILTER_ID_IM as i64) | (FILTER_ID_MC as i64) | (FILTER_ID_MSK as i64) | (FILTER_ID_SO as i64), identifier: "category_image", icon: ICON_IMAGE_DATA, name: "Images & Sounds", description: "Show images, movie clips, sounds and masks" },
    IDFilterEnumPropertyItem { flag: (FILTER_ID_CA as i64) | (FILTER_ID_LA as i64) | FILTER_ID_LP | (FILTER_ID_SPK as i64) | (FILTER_ID_WO as i64), identifier: "category_environment", icon: ICON_WORLD_DATA, name: "Environment", description: "Show worlds, lights, cameras and speakers" },
    IDFilterEnumPropertyItem { flag: (FILTER_ID_BR as i64) | (FILTER_ID_GD_LEGACY as i64) | (FILTER_ID_PA as i64) | (FILTER_ID_PAL as i64) | (FILTER_ID_PC as i64) | (FILTER_ID_TXT as i64) | (FILTER_ID_VF as i64) | (FILTER_ID_CF as i64) | (FILTER_ID_WS as i64), identifier: "category_misc", icon: ICON_GREASEPENCIL, name: "Miscellaneous", description: "Show other data types" },
];

fn rna_def_space_generic_show_region_toggles(brna: &mut BlenderRna, srna: StructId, mut region_type_mask: i32) {
    let mut prop: PropId;
    if region_type_mask & (1 << RGN_TYPE_TOOL_HEADER) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_TOOL_HEADER);
        {
            prop = brna.def_property(srna, "show_region_tool_header", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_tool_header_get"), Some("rna_Space_show_region_tool_header_set"));
            brna.def_property_ui_text(prop, "Tool Settings", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_tool_header_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_HEADER) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_HEADER);
        {
            prop = brna.def_property(srna, "show_region_header", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_header_get"), Some("rna_Space_show_region_header_set"));
            brna.def_property_ui_text(prop, "Header", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_header_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_FOOTER) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_FOOTER);
        {
            prop = brna.def_property(srna, "show_region_footer", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_footer_get"), Some("rna_Space_show_region_footer_set"));
            brna.def_property_ui_text(prop, "Footer", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_footer_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_TOOLS) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_TOOLS);
        {
            prop = brna.def_property(srna, "show_region_toolbar", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_toolbar_get"), Some("rna_Space_show_region_toolbar_set"));
            brna.def_property_ui_text(prop, "Toolbar", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_toolbar_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_TOOL_PROPS) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_TOOL_PROPS);
        {
            prop = brna.def_property(srna, "show_region_tool_props", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_tool_props_get"), Some("rna_Space_show_region_tool_props_set"));
            brna.def_property_ui_text(prop, "Toolbar", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_tool_props_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_CHANNELS) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_CHANNELS);
        {
            prop = brna.def_property(srna, "show_region_channels", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_channels_get"), Some("rna_Space_show_region_channels_set"));
            brna.def_property_ui_text(prop, "Channels", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_channels_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_UI) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_UI);
        {
            prop = brna.def_property(srna, "show_region_ui", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_ui_get"), Some("rna_Space_show_region_ui_set"));
            brna.def_property_ui_text(prop, "Sidebar", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_ui_update"));
        }
    }
    if region_type_mask & (1 << RGN_TYPE_HUD) != 0 {
        region_type_mask &= !(1 << RGN_TYPE_HUD);
        {
            prop = brna.def_property(srna, "show_region_hud", PROP_BOOLEAN, PROP_NONE);
            brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
            brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_hud_get"), Some("rna_Space_show_region_hud_set"));
            brna.def_property_ui_text(prop, "Adjust Last Operation", "");
            brna.def_property_update(prop, 0, Some("rna_Space_show_region_hud_update"));
        }
    }
    if region_type_mask & ((1 << RGN_TYPE_ASSET_SHELF) | (1 << RGN_TYPE_ASSET_SHELF_HEADER)) != 0 {
        region_type_mask &= !((1 << RGN_TYPE_ASSET_SHELF) | (1 << RGN_TYPE_ASSET_SHELF_HEADER));
        prop = brna.def_property(srna, "show_region_asset_shelf", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
        brna.def_property_boolean_funcs(prop, Some("rna_Space_show_region_asset_shelf_get"), Some("rna_Space_show_region_asset_shelf_set"));
        brna.def_property_editable_func(prop, Some("rna_Space_show_region_asset_shelf_editable"));
        brna.def_property_ui_text(prop, "Asset Shelf", "Display a region with assets that may currently be relevant (such as brushes in paint modes, or poses in Pose Mode)");
        brna.def_property_update(prop, 0, Some("rna_Space_show_region_asset_shelf_update"));
    }
}

fn rna_def_space(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Space", None);
    brna.def_struct_sdna(srna, "SpaceLink");
    brna.def_struct_ui_text(srna, "Space", "Space data for a screen area");
    brna.def_struct_path_func(srna, Some("BKE_screen_path_to_space"));
    brna.def_struct_refine_func(srna, Some("rna_Space_refine"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("spacetype"));
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Type", "Space data type");
    prop = brna.def_property(srna, "show_locked_time", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Space_view2d_sync_get"), Some("rna_Space_view2d_sync_set"));
    brna.def_property_ui_text(prop, "Sync Visible Range", "Synchronize the visible timeline range with other time-based editors");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Space_view2d_sync_update"));
    rna_def_space_generic_show_region_toggles(brna, srna, 1 << RGN_TYPE_HEADER);
}

fn rna_def_space_mask_info(brna: &mut BlenderRna, srna: StructId, noteflag: i32, mask_set_func: &'static str) {
    let mut prop: PropId;
    static overlay_mode_items: &[EnumPropertyItem] = &[
        item(MASK_OVERLAY_ALPHACHANNEL, "ALPHACHANNEL", ICON_NONE, "Alpha Channel", "Show alpha channel of the mask"),
        item(MASK_OVERLAY_COMBINED, "COMBINED", ICON_NONE, "Combined", "Combine space background image with the mask"),
    ];
    prop = brna.def_property(srna, "mask", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mask_info.mask"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Mask", "Mask displayed and edited in this space");
    brna.def_property_pointer_funcs(prop, None, Some(mask_set_func), None, None);
    brna.def_property_update(prop, noteflag, None);
    prop = brna.def_property(srna, "mask_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mask_info.draw_type"));
    brna.def_property_enum_items(prop, dt_uv_items);
    brna.def_property_ui_text(prop, "Edge Display Type", "Display type for mask splines");
    brna.def_property_update(prop, noteflag, None);
    prop = brna.def_property(srna, "show_mask_spline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mask_info.draw_flag"), MASK_DRAWFLAG_SPLINE as i64);
    brna.def_property_ui_text(prop, "Show Mask Spline", "");
    brna.def_property_update(prop, noteflag, None);
    prop = brna.def_property(srna, "show_mask_overlay", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mask_info.draw_flag"), MASK_DRAWFLAG_OVERLAY as i64);
    brna.def_property_ui_text(prop, "Show Mask Overlay", "");
    brna.def_property_update(prop, noteflag, None);
    prop = brna.def_property(srna, "mask_overlay_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mask_info.overlay_mode"));
    brna.def_property_enum_items(prop, overlay_mode_items);
    brna.def_property_ui_text(prop, "Overlay Mode", "Overlay mode of rasterized mask");
    brna.def_property_update(prop, noteflag, None);
    prop = brna.def_property(srna, "blend_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("mask_info.blend_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 1);
    brna.def_property_ui_text(prop, "Blending Factor", "Overlay blending factor of rasterized mask");
    brna.def_property_update(prop, noteflag, None);
}

fn rna_def_space_image_uv(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static dt_uvstretch_items: &[EnumPropertyItem] = &[
        item(SI_UVDT_STRETCH_ANGLE, "ANGLE", 0, "Angle", "Angular distortion between UV and 3D angles"),
        item(SI_UVDT_STRETCH_AREA, "AREA", 0, "Area", "Area distortion between UV and 3D faces"),
    ];
    static pixel_round_mode_items: &[EnumPropertyItem] = &[
        item(SI_PIXEL_ROUND_DISABLED, "DISABLED", 0, "Disabled", "Don't round to pixels"),
        item(SI_PIXEL_ROUND_CORNER, "CORNER", 0, "Corner", "Round to pixel corners"),
        item(SI_PIXEL_ROUND_CENTER, "CENTER", 0, "Center", "Round to pixel centers"),
    ];
    static grid_shape_source_items: &[EnumPropertyItem] = &[
        item(SI_GRID_SHAPE_DYNAMIC, "DYNAMIC", 0, "Dynamic", "Dynamic grid"),
        item(SI_GRID_SHAPE_FIXED, "FIXED", 0, "Fixed", "Manually set grid divisions"),
        item(SI_GRID_SHAPE_PIXEL, "PIXEL", 0, "Pixel", "Grid aligns with pixels from image"),
    ];
    srna = brna.def_struct("SpaceUVEditor", None);
    brna.def_struct_sdna(srna, "SpaceImage");
    brna.def_struct_nested(srna, "SpaceImageEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceUVEditor_path"));
    brna.def_struct_ui_text(srna, "Space UV Editor", "UV editor data for the image editor space");
    prop = brna.def_property(srna, "edge_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("dt_uv"));
    brna.def_property_enum_items(prop, dt_uv_items);
    brna.def_property_ui_text(prop, "Display As", "Display style for UV edges");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_stretch", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_DRAW_STRETCH as i64);
    brna.def_property_ui_text(prop, "Display Stretch", "Display faces colored according to the difference in shape between UVs and their 3D coordinates (blue for low distortion, red for high distortion)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "display_stretch_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("dt_uvstretch"));
    brna.def_property_enum_items(prop, dt_uvstretch_items);
    brna.def_property_ui_text(prop, "Display Stretch Type", "Type of stretch to display");
    brna.def_property_translation_context(prop, Some("Mesh"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_modified_edges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_DRAWSHADOW as i64);
    brna.def_property_ui_text(prop, "Display Modified Edges", "Display edges after modifiers are applied");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_metadata", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_DRAW_METADATA as i64);
    brna.def_property_ui_text(prop, "Show Metadata", "Display metadata properties of the image");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), -2147483648);
    brna.def_property_ui_text(prop, "Display UVs", "Display overlay of UV layer");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_pixel_coords", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SI_COORDFLOATS as i64);
    brna.def_property_ui_text(prop, "Pixel Coordinates", "Display UV coordinates in pixels rather than from 0.0 to 1.0");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_faces", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SI_NO_DRAWFACES as i64);
    brna.def_property_ui_text(prop, "Display Faces", "Display faces over the image");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "tile_grid_shape", PROP_INT, PROP_XYZ);
    brna.def_property_int_sdna(prop, None, Some("tile_grid_shape"));
    brna.def_property_array(prop, 2);
    brna.def_property_int_default(prop, 1);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_int_funcs(prop, None, Some("rna_SpaceUVEditor_tile_grid_shape_set"), None);
    brna.def_property_ui_text(prop, "Tile Grid Shape", "How many tiles will be shown in the background");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_grid_over_image", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_GRID_OVER_IMAGE as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Grid Over Image", "Show the grid over the image");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "grid_shape_source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, grid_shape_source_items);
    brna.def_property_ui_text(prop, "Grid Shape Source", "Specify source for the grid shape");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "custom_grid_subdivisions", PROP_INT, PROP_XYZ);
    brna.def_property_int_sdna(prop, None, Some("custom_grid_subdiv"));
    brna.def_property_array(prop, 2);
    brna.def_property_int_default(prop, 10);
    brna.def_property_range(prop, 1.0, 5000.0);
    brna.def_property_int_funcs(prop, None, Some("rna_SpaceUVEditor_custom_grid_subdiv_set"), None);
    brna.def_property_ui_text(prop, "Dynamic Grid Size", "Number of grid units in UV space that make one UV Unit");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "uv_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "UV Opacity", "Opacity of UV overlays");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "uv_face_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_face_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "UV Face Opacity", "Opacity of faces in UV overlays");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "uv_edge_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_edge_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "UV Edge Opacity", "Opacity of edges in UV overlays");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "stretch_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("stretch_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Stretch Opacity", "Opacity of the UV Stretch overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "pixel_round_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, pixel_round_mode_items);
    brna.def_property_ui_text(prop, "Round to Pixels", "Round UVs to pixels while editing");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "lock_bounds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_CLIP_UV as i64);
    brna.def_property_ui_text(prop, "Constrain to Image Bounds", "Constraint to stay within the image bounds while editing");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "use_live_unwrap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_LIVE_UNWRAP as i64);
    brna.def_property_ui_text(prop, "Live Unwrap", "Continuously unwrap the selected UV island while transforming pinned vertices");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
}

fn rna_def_space_outliner(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static display_mode_items: &[EnumPropertyItem] = &[
        item(SO_SCENES, "SCENES", ICON_SCENE_DATA, "Scenes", "Display scenes and their view layers, collections and objects"),
        item(SO_VIEW_LAYER, "VIEW_LAYER", ICON_RENDER_RESULT, "View Layer", "Display collections and objects in the view layer"),
        item(SO_SEQUENCE, "SEQUENCE", ICON_SEQUENCE, "Video Sequencer", "Display data belonging to the Video Sequencer"),
        item(SO_LIBRARIES, "LIBRARIES", ICON_FILE_BLEND, "Blender File", "Display data of current file and linked libraries"),
        item(SO_DATA_API, "DATA_API", ICON_RNA, "Data API", "Display low level Blender data and its properties"),
        item(SO_OVERRIDES_LIBRARY, "LIBRARY_OVERRIDES", ICON_LIBRARY_DATA_OVERRIDE, "Library Overrides", "Display data-blocks with library overrides and list their overridden properties"),
        item(SO_ID_ORPHANS, "ORPHAN_DATA", ICON_ORPHAN_DATA, "Unused Data", "Display data that is unused and/or will be lost when the file is reloaded"),
    ];
    static rna_enum_space_outliner_sort_method_items: &[EnumPropertyItem] = &[
        item(SO_SORT_ALPHA, "ALPHA", 0, "Alphabetical", "Order items alphabetically"),
        item(SO_SORT_CUSTOM, "CUSTOM", 0, "Custom", "Order items manually"),
        item(SO_SORT_NONE, "NONE", 0, "No Sorting", "Order items according to the actual internal data (matches the order in which operators will typically process them when working on collections/objects hierarchies)"),
    ];
    static lib_override_view_mode: &[EnumPropertyItem] = &[
        item(SO_LIB_OVERRIDE_VIEW_PROPERTIES, "PROPERTIES", ICON_NONE, "Properties", "Display all local override data-blocks with their overridden properties and buttons to edit them"),
        item(SO_LIB_OVERRIDE_VIEW_HIERARCHIES, "HIERARCHIES", ICON_NONE, "Hierarchies", "Display library override relationships"),
    ];
    static filter_state_items: &[EnumPropertyItem] = &[
        item(SO_FILTER_OB_ALL, "ALL", 0, "All", "Show all objects in the view layer"),
        item(SO_FILTER_OB_VISIBLE, "VISIBLE", 0, "Visible", "Show visible objects"),
        item(SO_FILTER_OB_SELECTED, "SELECTED", 0, "Selected", "Show selected objects"),
        item(SO_FILTER_OB_ACTIVE, "ACTIVE", 0, "Active", "Show only the active object"),
        item(SO_FILTER_OB_SELECTABLE, "SELECTABLE", 0, "Selectable", "Show only selectable objects"),
    ];
    srna = brna.def_struct("SpaceOutliner", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceOutliner");
    brna.def_struct_ui_text(srna, "Space Outliner", "Outliner space data");
    prop = brna.def_property(srna, "display_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("outlinevis"));
    brna.def_property_enum_items(prop, display_mode_items);
    brna.def_property_ui_text(prop, "Display Mode", "Type of information to display");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "lib_override_view_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, lib_override_view_mode);
    brna.def_property_ui_text(prop, "Library Override View Mode", "Choose different visualizations of library override data");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "filter_text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("search_string"));
    brna.def_property_ui_text(prop, "Display Filter", "Live search filtering string");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_case_sensitive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("search_flags"), SO_FIND_CASE_SENSITIVE as i64);
    brna.def_property_ui_text(prop, "Case Sensitive Matches Only", "Only use case sensitive matches of search string");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_complete", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("search_flags"), SO_FIND_COMPLETE as i64);
    brna.def_property_ui_text(prop, "Complete Matches Only", "Only use complete matches of search string");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "sort_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_space_outliner_sort_method_items);
    brna.def_property_ui_text(prop, "Sort Method", "Sorting method for Outliner elements");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_sync_select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SO_SYNC_SELECT as i64);
    brna.def_property_ui_text(prop, "Sync Outliner Selection", "Sync outliner selection with other editors");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_mode_column", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SO_MODE_COLUMN as i64);
    brna.def_property_ui_text(prop, "Show Mode Column", "Show the mode column for mode toggle and activation");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "scroll_to_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SO_SCROLL_TO_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Scroll to Active", "Scroll the active item into view when it changes outside of the outliner");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "expand_on_focus", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SO_EXPAND_ON_FOCUS as i64);
    brna.def_property_ui_text(prop, "Expand on Focus", "Uncollapse the active item when scrolling it into view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_users_column", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SO_USERS_COLUMN as i64);
    brna.def_property_ui_text(prop, "Show Users Column", "Display a column showing the number of users for each data-block");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_enable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_ENABLE as i64);
    brna.def_property_ui_text(prop, "Exclude from View Layer", "Exclude from view layer");
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_HLT, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_SELECT as i64);
    brna.def_property_ui_text(prop, "Selectable", "Selectable");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_HIDE as i64);
    brna.def_property_ui_text(prop, "Hide in Viewport", "Temporarily hide in viewport");
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_VIEWPORT as i64);
    brna.def_property_ui_text(prop, "Disable in Viewports", "Globally disable in viewports");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_RENDER as i64);
    brna.def_property_ui_text(prop, "Disable in Renders", "Globally disable in renders");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_OFF, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_holdout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_HOLDOUT as i64);
    brna.def_property_ui_text(prop, "Holdout", "Holdout");
    brna.def_property_ui_icon(prop, ICON_HOLDOUT_ON, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "show_restrict_column_indirect_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_restrict_flags"), SO_RESTRICT_INDIRECT_ONLY as i64);
    brna.def_property_ui_text(prop, "Indirect Only", "Indirect only");
    brna.def_property_ui_icon(prop, ICON_INDIRECT_ONLY_ON, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OBJECT as i64);
    brna.def_property_ui_text(prop, "Filter Objects", "Show objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_content", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_CONTENT as i64);
    brna.def_property_ui_text(prop, "Show Object Contents", "Show what is inside the objects elements");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_children", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_CHILDREN as i64);
    brna.def_property_ui_text(prop, "Show Object Children", "Show children");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_collection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_COLLECTION as i64);
    brna.def_property_ui_text(prop, "Show Collections", "Show collections");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_view_layers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_VIEW_LAYERS as i64);
    brna.def_property_ui_text(prop, "Show All View Layers", "Show all the view layers");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "filter_state", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("filter_state"));
    brna.def_property_enum_items(prop, filter_state_items);
    brna.def_property_ui_text(prop, "Object State Filter", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "filter_invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), SO_FILTER_OB_STATE_INVERSE as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert the object state filter");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_mesh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_MESH as i64);
    brna.def_property_ui_text(prop, "Show Meshes", "Show mesh objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_armature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_ARMATURE as i64);
    brna.def_property_ui_text(prop, "Show Armatures", "Show armature objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_empty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_EMPTY as i64);
    brna.def_property_ui_text(prop, "Show Empties", "Show empty objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_light", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_LAMP as i64);
    brna.def_property_ui_text(prop, "Show Lights", "Show light objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_CAMERA as i64);
    brna.def_property_ui_text(prop, "Show Cameras", "Show camera objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_GREASE_PENCIL as i64);
    brna.def_property_ui_text(prop, "Show Grease Pencil", "Show Grease Pencil objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_others", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_OTHERS as i64);
    brna.def_property_ui_text(prop, "Show Other Objects", "Show curves, lattices, light probes, fonts, ...");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_id_type", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), SO_FILTER_ID_TYPE as i64);
    brna.def_property_ui_text(prop, "Filter by Type", "Show only data-blocks of one type");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "filter_id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("filter_id_type"));
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_ui_text(prop, "Filter by Type", "Data-block type to show");
    brna.def_property_translation_context(prop, Some("ID"));
    prop = brna.def_property(srna, "use_filter_lib_override_system", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), SO_FILTER_SHOW_SYSTEM_OVERRIDES as i64);
    brna.def_property_ui_text(prop, "Show System Overrides", "For libraries with overrides created, show the overridden values that are defined/controlled automatically (e.g. to make users of an overridden data-block point to the override data, not the original linked data)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_DATA as i64);
    brna.def_property_ui_text(prop, "Show Object Data", "Show object data");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_animation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_ANIMATION as i64);
    brna.def_property_ui_text(prop, "Show Animation Data", "Show animation data");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_constraints", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_CONSTRAINTS as i64);
    brna.def_property_ui_text(prop, "Show Object Constraints", "Show object constraints");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_shape_keys", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_SHAPE_KEYS as i64);
    brna.def_property_ui_text(prop, "Show Object Shape Keys", "Show object shape keys");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_materials", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_MATERIAL as i64);
    brna.def_property_ui_text(prop, "Show Object Materials", "Show object materials");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_vertex_groups", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_DEFGROUP as i64);
    brna.def_property_ui_text(prop, "Show Object Vertex Groups", "Show object vertex groups");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_object_modifiers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_OB_MODIFIERS as i64);
    brna.def_property_ui_text(prop, "Show Object Modifiers", "Show object modifiers");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_bone_collections", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_ARMATURE_BONE_COLLECTION as i64);
    brna.def_property_ui_text(prop, "Show Bone Collections", "Show armature bone collections");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_grease_pencil_effects", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_GREASE_PENCIL_EFFECTS as i64);
    brna.def_property_ui_text(prop, "Show Grease Pencil Effects", "Show grease pencil effects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
    prop = brna.def_property(srna, "use_filter_pose_bones", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("filter"), SO_FILTER_NO_POSE_BONES as i64);
    brna.def_property_ui_text(prop, "Show Pose Bones", "Show pose bones of armatures");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_OUTLINER, None);
}

fn rna_def_space_view3d_shading(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static background_type_items: &[EnumPropertyItem] = &[
        item(V3D_SHADING_BACKGROUND_THEME, "THEME", 0, "Theme", "Use the theme for background color"),
        item(V3D_SHADING_BACKGROUND_WORLD, "WORLD", 0, "World", "Use the world for background color"),
        item(V3D_SHADING_BACKGROUND_VIEWPORT, "VIEWPORT", 0, "Custom", "Use a custom color limited to this viewport only"),
    ];
    static cavity_type_items: &[EnumPropertyItem] = &[
        item(V3D_SHADING_CAVITY_SSAO, "WORLD", 0, "World", "Cavity shading computed in world space, useful for larger-scale occlusion"),
        item(V3D_SHADING_CAVITY_CURVATURE, "SCREEN", 0, "Screen", "Curvature-based shading, useful for making fine details more visible"),
        item(V3D_SHADING_CAVITY_BOTH, "BOTH", 0, "Both", "Use both effects simultaneously"),
    ];
    static use_compositor_items: &[EnumPropertyItem] = &[
        item(V3D_SHADING_USE_COMPOSITOR_DISABLED, "DISABLED", 0, "Disabled", "The compositor is disabled"),
        item(V3D_SHADING_USE_COMPOSITOR_CAMERA, "CAMERA", 0, "Camera", "The compositor is enabled only in camera view"),
        item(V3D_SHADING_USE_COMPOSITOR_ALWAYS, "ALWAYS", 0, "Always", "The compositor is always enabled regardless of the view"),
    ];
    srna = brna.def_struct("View3DShading", None);
    brna.def_struct_path_func(srna, Some("rna_View3DShading_path"));
    brna.def_struct_ui_text(srna, "3D View Shading Settings", "Settings for shading in the 3D viewport");
    brna.def_struct_system_idprops_func(srna, Some("rna_View3DShading_idprops"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_shading_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_3DViewShading_type_get"), Some("rna_3DViewShading_type_set"), Some("rna_3DViewShading_type_itemf"));
    brna.def_property_ui_text(prop, "Viewport Shading", "Method to display/shade objects in the 3D View");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, Some("rna_3DViewShading_type_update"));
    prop = brna.def_property(srna, "light", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("light"));
    brna.def_property_enum_items(prop, rna_enum_viewport_lighting_items);
    brna.def_property_ui_text(prop, "Lighting", "Lighting Method for Solid/Texture Viewport Shading");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_object_outline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_OBJECT_OUTLINE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Outline", "Show Object Outline");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "studio_light", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_studio_light_items);
    brna.def_property_enum_default(prop, 0);
    brna.def_property_enum_funcs(prop, Some("rna_View3DShading_studio_light_get"), Some("rna_View3DShading_studio_light_set"), Some("rna_View3DShading_studio_light_itemf"));
    brna.def_property_ui_text(prop, "Studiolight", "Studio lighting setup");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_world_space_lighting", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_WORLD_ORIENTATION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "World Space Lighting", "Make the lighting fixed and not follow the camera");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_backface_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_BACKFACE_CULLING as i64);
    brna.def_property_ui_text(prop, "Backface Culling", "Use back face culling to hide the back side of faces");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_cavity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_CAVITY as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Cavity", "Show Cavity");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "cavity_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, cavity_type_items);
    brna.def_property_ui_text(prop, "Cavity Type", "Way to display the cavity shading");
    brna.def_property_translation_context(prop, Some("View3D"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "curvature_ridge_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("curvature_ridge_factor"));
    brna.def_property_ui_text(prop, "Curvature Ridge", "Factor for the curvature ridges");
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "curvature_valley_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("curvature_valley_factor"));
    brna.def_property_ui_text(prop, "Curvature Valley", "Factor for the curvature valleys");
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "cavity_ridge_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cavity_ridge_factor"));
    brna.def_property_ui_text(prop, "Cavity Ridge", "Factor for the cavity ridges");
    brna.def_property_range(prop, 0.0, 250.0);
    brna.def_property_ui_range(prop, 0.0, 2.5, 1.0, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "cavity_valley_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("cavity_valley_factor"));
    brna.def_property_ui_text(prop, "Cavity Valley", "Factor for the cavity valleys");
    brna.def_property_range(prop, 0.0, 250.0);
    brna.def_property_ui_range(prop, 0.0, 2.5, 1.0, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "selected_studio_light", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "StudioLight");
    brna.define_verify_sdna(false);
    brna.def_property_ui_text(prop, "Studio Light", "Selected StudioLight");
    brna.def_property_pointer_funcs(prop, Some("rna_View3DShading_selected_studio_light_get"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE | PROP_EDITABLE);
    brna.define_verify_sdna(true);
    prop = brna.def_property(srna, "studiolight_rotate_z", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("studiolight_rot_z"));
    brna.def_property_ui_text(prop, "Studiolight Rotation", "Rotation of the studiolight around the Z-Axis");
    brna.def_property_range(prop, -3.141592653589793, M_PI);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "studiolight_intensity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("studiolight_intensity"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Strength", "Strength of the studiolight");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 1.0, 3);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "studiolight_background_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("studiolight_background"));
    brna.def_property_ui_text(prop, "World Opacity", "Show the studiolight in the background");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "studiolight_background_blur", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("studiolight_blur"));
    brna.def_property_ui_text(prop, "Blur", "Blur the studiolight in the background");
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_studiolight_view_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), V3D_SHADING_STUDIOLIGHT_VIEW_ROTATION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "World Space Lighting", "Make the HDR rotation fixed and not follow the camera");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "color_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("color_type"));
    brna.def_property_enum_items(prop, rna_enum_shading_color_type_items);
    brna.def_property_ui_text(prop, "Color", "Color Type");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "wireframe_color_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("wire_color_type"));
    brna.def_property_enum_items(prop, rna_enum_shading_wire_color_type_items);
    brna.def_property_ui_text(prop, "Wire Color", "Wire Color Type");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "single_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("single_color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "Color for single color mode");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "background_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, background_type_items);
    brna.def_property_ui_text(prop, "Background", "Way to display the background");
    brna.def_property_translation_context(prop, Some("View3D"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "background_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Background Color", "Color for custom background color");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_shadows", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_SHADOW as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Shadow", "Show Shadow");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_xray", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_XRAY as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Show X-Ray", "Show whole scene transparent");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_xray_wireframe", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_XRAY_WIREFRAME as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Show X-Ray", "Show whole scene transparent");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "xray_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("xray_alpha"));
    brna.def_property_ui_text(prop, "X-Ray Opacity", "Amount of opacity to use");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "xray_alpha_wireframe", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("xray_alpha_wire"));
    brna.def_property_ui_text(prop, "X-Ray Opacity", "Amount of opacity to use");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_dof", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_DEPTH_OF_FIELD as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Depth Of Field", "Use depth of field on viewport using the values from the active camera");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_scene_lights", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_SCENE_LIGHTS as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Scene Lights", "Render lights and light probes of the scene");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_scene_world", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_SCENE_WORLD as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Scene World", "Use scene world for lighting");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_scene_lights_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_SCENE_LIGHTS_RENDER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Scene Lights", "Render lights and light probes of the scene");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "use_scene_world_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_SCENE_WORLD_RENDER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Scene World", "Use scene world for lighting");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_specular_highlight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SHADING_SPECULAR_HIGHLIGHT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Specular Highlights", "Render specular highlights");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "object_outline_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("object_outline_color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Outline Color", "Color for object outline");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "shadow_intensity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("shadow_intensity"));
    brna.def_property_ui_text(prop, "Shadow Intensity", "Darkness of shadows");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "render_pass", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("render_pass"));
    brna.def_property_enum_items(prop, rna_enum_view3dshading_render_pass_type_items);
    brna.def_property_ui_text(prop, "Render Pass", "Render Pass to show in the viewport");
    brna.def_property_translation_context(prop, Some("Render Layer"));
    brna.def_property_enum_funcs(prop, Some("rna_3DViewShading_render_pass_get"), Some("rna_3DViewShading_render_pass_set"), Some("rna_3DViewShading_render_pass_itemf"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "aov_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("aov_name"));
    brna.def_property_ui_text(prop, "Shader AOV Name", "Name of the active Shader AOV");
    brna.def_property_flag(prop, PROP_HIDDEN);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_compositor", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("use_compositor"));
    brna.def_property_enum_items(prop, use_compositor_items);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Compositor", "When to preview the compositor output inside the viewport");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, Some("rna_SpaceView3D_shading_use_compositor_update"));
}

fn rna_def_space_view3d_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("View3DOverlay", None);
    brna.def_struct_sdna(srna, "View3D");
    brna.def_struct_nested(srna, "SpaceView3D");
    brna.def_struct_path_func(srna, Some("rna_View3DOverlay_path"));
    brna.def_struct_ui_text(srna, "3D View Overlay Settings", "Settings for display of overlays in the 3D viewport");
    prop = brna.def_property(srna, "show_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag2"), V3D_HIDE_OVERLAYS as i64);
    brna.def_property_ui_text(prop, "Show Overlays", "Display overlays like gizmos and outlines");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_SpaceView3D_show_overlay_update"));
    prop = brna.def_property(srna, "show_ortho_grid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gridflag"), V3D_SHOW_ORTHO_GRID as i64);
    brna.def_property_ui_text(prop, "Display Grid", "Show grid in orthographic side view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_floor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gridflag"), V3D_SHOW_FLOOR as i64);
    brna.def_property_ui_text(prop, "Display Grid Floor", "Show the ground plane grid");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_axis_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gridflag"), V3D_SHOW_X as i64);
    brna.def_property_ui_text(prop, "Display X Axis", "Show the X axis line");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_axis_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gridflag"), V3D_SHOW_Y as i64);
    brna.def_property_ui_text(prop, "Display Y Axis", "Show the Y axis line");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_axis_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gridflag"), V3D_SHOW_Z as i64);
    brna.def_property_ui_text(prop, "Display Z Axis", "Show the Z axis line");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "grid_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("grid"));
    brna.def_property_ui_text(prop, "Grid Scale", "Multiplier for the distance between 3D View grid lines");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 1000.0, 0.1, 3);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "grid_lines", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("gridlines"));
    brna.def_property_ui_text(prop, "Grid Lines", "Number of grid lines to display in perspective view");
    brna.def_property_range(prop, 0.0, 1024.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "grid_subdivisions", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("gridsubdiv"));
    brna.def_property_ui_text(prop, "Grid Subdivisions", "Number of subdivisions between grid lines");
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "grid_scale_unit", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_View3DOverlay_GridScaleUnit_get"), None, None);
    brna.def_property_ui_text(prop, "Grid Scale Unit", "Grid cell size scaled by scene unit system settings");
    prop = brna.def_property(srna, "show_outline_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_SELECT_OUTLINE as i64);
    brna.def_property_ui_text(prop, "Outline Selected", "Show an outline highlight around selected objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_object_origins", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_HIDE_OBJECT_ORIGINS as i64);
    brna.def_property_ui_text(prop, "Object Origins", "Show object center dots");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_object_origins_all", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), -32768);
    brna.def_property_ui_text(prop, "All Object Origins", "Show the object origin center dot for all (selected and unselected) objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_relationship_lines", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), V3D_HIDE_HELPLINES as i64);
    brna.def_property_ui_text(prop, "Relationship Lines", "Show dashed lines indicating parent or constraint relationships");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_HIDE_CURSOR as i64);
    brna.def_property_ui_text(prop, "Show 3D Cursor", "Display 3D Cursor Overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_text", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_HIDE_TEXT as i64);
    brna.def_property_ui_text(prop, "Show Text", "Display overlay text");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_stats", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_STATS as i64);
    brna.def_property_ui_text(prop, "Show Statistics", "Display scene statistics overlay text");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_performance", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_PERFORMANCE as i64);
    brna.def_property_ui_text(prop, "Show Performance", "Display viewport performance timings:\n • Evaluation: Time to evaluate the dependency graph.\n • Synchronization: Time to build the GPU buffers.");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_camera_guides", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_CAMERA_GUIDES as i64);
    brna.def_property_ui_text(prop, "Show Camera Guides", "Show camera composition guides");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_camera_passepartout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_CAMERA_PASSEPARTOUT as i64);
    brna.def_property_ui_text(prop, "Show Passepartout", "Show camera passepartout");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_extras", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_HIDE_OBJECT_XTRAS as i64);
    brna.def_property_ui_text(prop, "Extras", "Object details, including empty wire, cameras and other visual guides");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_light_colors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_SHOW_LIGHT_COLORS as i64);
    brna.def_property_ui_text(prop, "Light Colors", "Show light colors");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_bones", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_HIDE_BONES as i64);
    brna.def_property_ui_text(prop, "Show Bones", "Display bones (disable to show motion paths only)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_face_orientation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_FACE_ORIENTATION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Face Orientation", "Show the Face Orientation Overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_fade_inactive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_FADE_INACTIVE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Fade Inactive Objects", "Fade inactive geometry using the viewport background color");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "fade_inactive_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.fade_alpha"));
    brna.def_property_ui_text(prop, "Opacity", "Strength of the fade effect");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_xray_bone", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_BONE_SELECT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Show Bone X-Ray", "Show the bone selection overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "xray_alpha_bone", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.xray_alpha_bone"));
    brna.def_property_ui_text(prop, "Opacity", "Opacity to use for bone selection");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "bone_wire_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.bone_wire_alpha"));
    brna.def_property_ui_text(prop, "Bone Wireframe Opacity", "Maximum opacity of bones in wireframe display mode");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_motion_paths", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_HIDE_MOTION_PATHS as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Motion Paths", "Show the Motion Paths Overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_onion_skins", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_ONION_SKINS as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Onion Skins", "Show the Onion Skinning Overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_look_dev", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_LOOK_DEV as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Reference Spheres", "Show reference spheres with neutral shading that react to lighting to assist in look development");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "show_wireframes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_WIREFRAMES as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Wireframe", "Show face edges wires");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "wireframe_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.wireframe_threshold"));
    brna.def_property_ui_text(prop, "Wireframe Threshold", "Adjust the angle threshold for displaying edges (1.0 for all)");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "wireframe_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.wireframe_opacity"));
    brna.def_property_ui_text(prop, "Wireframe Opacity", "Opacity of the displayed edges (1.0 for opaque)");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_viewer_attribute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_VIEWER_ATTRIBUTE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Viewer Node", "Show attribute overlay for active viewer node");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "viewer_attribute_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.viewer_attribute_opacity"));
    brna.def_property_ui_text(prop, "Viewer Attribute Opacity", "Opacity of the attribute that is currently visualized");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_viewer_text", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_VIEWER_ATTRIBUTE_TEXT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "View Attribute Text", "Show attribute values as text in viewport");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_paint_wire", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.paint_flag"), V3D_OVERLAY_PAINT_WIRE as i64);
    brna.def_property_ui_text(prop, "Show Wire", "Use wireframe display in painting modes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_wpaint_contours", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.wpaint_flag"), V3D_OVERLAY_WPAINT_CONTOURS as i64);
    brna.def_property_ui_text(prop, "Show Weight Contours", "Show contour lines formed by points with the same interpolated weight");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_WEIGHT as i64);
    brna.def_property_ui_text(prop, "Show Weights", "Display weights in editmode");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_retopology", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_RETOPOLOGY as i64);
    brna.def_property_ui_text(prop, "Retopology", "Hide the solid mesh and offset the overlay towards the view. Selection is occluded by inactive geometry, unless X-Ray is enabled");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, Some("rna_SpaceView3D_retopology_update"));
    prop = brna.def_property(srna, "retopology_offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("overlay.retopology_offset"));
    brna.def_property_ui_text(prop, "Retopology Offset", "Offset used to draw edit mesh in front of other geometry");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 0.1, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_face_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FACE_NORMALS as i64);
    brna.def_property_ui_text(prop, "Display Normals", "Display face normals as lines");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_vertex_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_VERT_NORMALS as i64);
    brna.def_property_ui_text(prop, "Display Vertex Normals", "Display vertex normals as lines");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_split_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_LOOP_NORMALS as i64);
    brna.def_property_ui_text(prop, "Display Custom Normals", "Display vertex-per-face normals as lines");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_faces", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FACES as i64);
    brna.def_property_ui_text(prop, "Display Faces", "Display a face selection overlay");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_face_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FACE_DOT as i64);
    brna.def_property_ui_text(prop, "Display Face Center", "Display face center when face selection is enabled in solid shading modes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_edge_crease", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_CREASES as i64);
    brna.def_property_ui_text(prop, "Display Creases", "Display creases created for Subdivision Surface modifier");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_edge_bevel_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_BWEIGHTS as i64);
    brna.def_property_ui_text(prop, "Display Bevel Weights", "Display weights created for the Bevel modifier");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_edge_seams", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_SEAMS as i64);
    brna.def_property_ui_text(prop, "Display Seams", "Display UV unwrapping seams");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_edge_sharp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_SHARP as i64);
    brna.def_property_ui_text(prop, "Display Sharp", "Display sharp edges, used with the Edge Split modifier");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_freestyle_edge_marks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FREESTYLE_EDGE as i64);
    brna.def_property_ui_text(prop, "Display Freestyle Edge Marks", "Display Freestyle edge marks, used with the Freestyle renderer");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_freestyle_face_marks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FREESTYLE_FACE as i64);
    brna.def_property_ui_text(prop, "Display Freestyle Face Marks", "Display Freestyle face marks, used with the Freestyle renderer");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_statvis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_STATVIS as i64);
    brna.def_property_ui_text(prop, "Mesh Analysis", "Display statistical information about the mesh");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_extra_edge_length", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_EDGE_LEN as i64);
    brna.def_property_ui_text(prop, "Edge Length", "Display selected edge lengths, using global values when set in the transform panel");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_extra_edge_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_EDGE_ANG as i64);
    brna.def_property_ui_text(prop, "Edge Angle", "Display selected edge angle, using global values when set in the transform panel");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_extra_face_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FACE_ANG as i64);
    brna.def_property_ui_text(prop, "Face Angles", "Display the angles in the selected edges, using global values when set in the transform panel");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_extra_face_area", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_FACE_AREA as i64);
    brna.def_property_ui_text(prop, "Face Area", "Display the area of selected faces, using global values when set in the transform panel");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_extra_indices", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_INDICES as i64);
    brna.def_property_ui_text(prop, "Indices", "Display the index numbers of selected vertices, edges, and faces");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "display_handle", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("overlay.handle_display"));
    brna.def_property_enum_items(prop, rna_enum_curve_display_handle_items);
    brna.def_property_ui_text(prop, "Display Handles", "Limit the display of curve handles in Edit Mode");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_curve_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_CU_NORMALS as i64);
    brna.def_property_ui_text(prop, "Draw Normals", "Display 3D curve normals in Edit Mode");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "normals_length", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.normals_length"));
    brna.def_property_ui_text(prop, "Normal Size", "Display size for normals in the 3D view");
    brna.def_property_range(prop, 1e-05, 100000.0);
    brna.def_property_ui_range(prop, 0.01, 2.0, 1.0, 2);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "normals_constant_screen_size", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("overlay.normals_constant_screen_size"));
    brna.def_property_ui_text(prop, "Normal Screen Size", "Screen size for normals in the 3D view");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 50.0, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_normals_constant_screen_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.edit_flag"), V3D_OVERLAY_EDIT_CONSTANT_SCREEN_SIZE_NORMALS as i64);
    brna.def_property_ui_text(prop, "Constant Screen Size Normals", "Keep size of normals constant in relation to 3D view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "texture_paint_mode_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.texture_paint_mode_opacity"));
    brna.def_property_ui_text(prop, "Stencil Mask Opacity", "Opacity of the texture paint mode stencil mask overlay");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "vertex_paint_mode_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.vertex_paint_mode_opacity"));
    brna.def_property_ui_text(prop, "Stencil Mask Opacity", "Opacity of the texture paint mode stencil mask overlay");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "weight_paint_mode_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.weight_paint_mode_opacity"));
    brna.def_property_ui_text(prop, "Weight Paint Opacity", "Opacity of the weight paint mode overlay");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "sculpt_mode_mask_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.sculpt_mode_mask_opacity"));
    brna.def_property_ui_text(prop, "Sculpt Mask Opacity", "");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_sculpt_curves_cage", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_SCULPT_CURVES_CAGE as i64);
    brna.def_property_ui_text(prop, "Sculpt Curves Cage", "Show original curves that are currently being edited");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "sculpt_curves_cage_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.sculpt_curves_cage_opacity"));
    brna.def_property_ui_text(prop, "Curves Sculpt Cage Opacity", "Opacity of the cage overlay in curves sculpt mode");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "sculpt_mode_face_sets_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.sculpt_mode_face_sets_opacity"));
    brna.def_property_ui_text(prop, "Sculpt Face Sets Opacity", "");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_sculpt_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_SCULPT_SHOW_MASK as i64);
    brna.def_property_ui_text(prop, "Sculpt Show Mask", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_sculpt_face_sets", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), V3D_OVERLAY_SCULPT_SHOW_FACE_SETS as i64);
    brna.def_property_ui_text(prop, "Sculpt Show Face Sets", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_annotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_ANNOTATION as i64);
    brna.def_property_ui_text(prop, "Show Annotation", "Show annotations for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_fade_objects", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_FADE_OBJECTS as i64);
    brna.def_property_ui_text(prop, "Fade Objects", "Fade all viewport objects with a full color layer to improve visibility");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_grid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_GRID as i64);
    brna.def_property_ui_text(prop, "Use Grid", "Display a grid over Grease Pencil paper");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_fade_layers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_FADE_NOACTIVE_LAYERS as i64);
    brna.def_property_ui_text(prop, "Fade Layers", "Toggle fading of Grease Pencil layers except the active one");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_fade_gp_objects", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_FADE_NOACTIVE_GPENCIL as i64);
    brna.def_property_ui_text(prop, "Fade Grease Pencil Objects", "Fade Grease Pencil Objects, except the active one");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_canvas_xray", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_GRID_XRAY as i64);
    brna.def_property_ui_text(prop, "Canvas X-Ray", "Show Canvas grid in front");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_show_directions", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_STROKE_DIRECTION as i64);
    brna.def_property_ui_text(prop, "Stroke Direction", "Show stroke drawing direction with a bigger green dot (start) and smaller red dot (end) points");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_show_material_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_MATERIAL_NAME as i64);
    brna.def_property_ui_text(prop, "Stroke Material Name", "Show material name assigned to each stroke");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_grid_opacity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_grid_opacity"));
    brna.def_property_range(prop, 0.1, 1.0);
    brna.def_property_ui_text(prop, "Opacity", "Canvas grid opacity");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_grid_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_grid_color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grid Color", "Canvas grid color");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_grid_scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_grid_scale"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Scale", "Canvas grid scale");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_grid_offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_grid_offset"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Offset", "Canvas grid offset");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_grid_subdivisions", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("overlay.gpencil_grid_subdivisions"));
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Subdivisions", "Canvas grid subdivisions");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_fade_objects", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_paper_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Opacity", "Fade factor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "gpencil_fade_layer", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_fade_layer"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_ui_text(prop, "Opacity", "Fade layer opacity for Grease Pencil layers except the active one");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_edit_lines", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_EDIT_LINES as i64);
    brna.def_property_ui_text(prop, "Show Edit Lines", "Show Edit Lines when editing strokes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_multiedit_line_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_MULTIEDIT_LINES as i64);
    brna.def_property_ui_text(prop, "Lines Only", "Show Edit Lines only in multiframe");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_onion_skin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_SHOW_ONION_SKIN as i64);
    brna.def_property_ui_text(prop, "Onion Skins", "Show ghosts of the keyframes before and after the current frame");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_gpencil_onion_skin_active_object", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gp_flag"), V3D_GP_ONION_SKIN_ACTIVE_OBJECT as i64);
    brna.def_property_ui_text(prop, "Active Object Only", "Show only the onion skins of the active object");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "vertex_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("vertex_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Vertex Opacity", "Opacity for edit vertices");
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "gpencil_vertex_paint_opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.gpencil_vertex_paint_opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Opacity", "Vertex Paint mix factor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_debug_freeze_view_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("debug_flag"), V3D_DEBUG_FREEZE_CULLING as i64);
    brna.def_property_ui_text(prop, "Freeze Culling", "Freeze view culling bounds");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
}

fn rna_def_space_view3d(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static rv3d_persp_items: &[EnumPropertyItem] = &[
        item(RV3D_PERSP, "PERSP", 0, "Perspective", ""),
        item(RV3D_ORTHO, "ORTHO", 0, "Orthographic", ""),
        item(RV3D_CAMOB, "CAMERA", 0, "Camera", ""),
    ];
    static bundle_drawtype_items: &[EnumPropertyItem] = &[
        item(OB_PLAINAXES, "PLAIN_AXES", 0, "Plain Axes", ""),
        item(OB_ARROWS, "ARROWS", 0, "Arrows", ""),
        item(OB_SINGLE_ARROW, "SINGLE_ARROW", 0, "Single Arrow", ""),
        item(OB_CIRCLE, "CIRCLE", 0, "Circle", ""),
        item(OB_CUBE, "CUBE", 0, "Cube", ""),
        item(OB_EMPTY_SPHERE, "SPHERE", 0, "Sphere", ""),
        item(OB_EMPTY_CONE, "CONE", 0, "Cone", ""),
    ];
    srna = brna.def_struct("SpaceView3D", Some("Space"));
    brna.def_struct_sdna(srna, "View3D");
    brna.def_struct_ui_text(srna, "3D View Space", "3D View space data");
    rna_def_space_generic_show_region_toggles(brna, srna, ((((1 << RGN_TYPE_TOOL_HEADER) | (1 << RGN_TYPE_TOOLS)) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_ASSET_SHELF));
    prop = brna.def_property(srna, "camera", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_sdna(prop, None, Some("camera"));
    brna.def_property_ui_text(prop, "Camera", "Active camera used in this view (when unlocked from the scene's active camera)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_SpaceView3D_camera_update"));
    prop = brna.def_property(srna, "use_render_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_RENDER_BORDER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Render Region", "Use a region within the frame size for rendered viewport (when not viewing through the camera)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "render_border_min_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("render_border.xmin"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Region Minimum X", "Minimum X value for the render region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "render_border_min_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("render_border.ymin"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Region Minimum Y", "Minimum Y value for the render region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "render_border_max_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("render_border.xmax"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Region Maximum X", "Maximum X value for the render region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "render_border_max_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("render_border.ymax"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Region Maximum Y", "Maximum Y value for the render region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "lock_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_sdna(prop, None, Some("ob_center"));
    brna.def_property_ui_text(prop, "Lock to Object", "3D View center is locked to this object's position");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "lock_bone", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("ob_center_bone"));
    brna.def_property_ui_text(prop, "Lock to Bone", "3D View center is locked to this bone's position");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "lock_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ob_center_cursor"), 1);
    brna.def_property_ui_text(prop, "Lock to Cursor", "3D View center is locked to the cursor's position");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "local_view", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("localvd"));
    brna.def_property_ui_text(prop, "Local View", "Display an isolated subset of objects, apart from the scene visibility");
    prop = brna.def_property(srna, "lens", PROP_FLOAT, PROP_UNIT_CAMERA);
    brna.def_property_float_sdna(prop, None, Some("lens"));
    brna.def_property_ui_text(prop, "Lens", "Viewport lens angle");
    brna.def_property_range(prop, 1.0, 250.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "clip_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip Start", "3D View near clipping distance (perspective view only)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "clip_end", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip End", "3D View far clipping distance");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "lock_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_LOCK_CAMERA as i64);
    brna.def_property_ui_text(prop, "Lock Camera to View", "Enable view navigation within the camera view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), V3D_GIZMO_HIDE as i64);
    brna.def_property_ui_text(prop, "Show Gizmo", "Show gizmos of all types");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_navigate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), V3D_GIZMO_HIDE_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Navigate Gizmo", "Viewport navigation gizmo");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_context", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), V3D_GIZMO_HIDE_CONTEXT as i64);
    brna.def_property_ui_text(prop, "Context Gizmo", "Context sensitive gizmos for the active item");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_modifier", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), V3D_GIZMO_HIDE_MODIFIER as i64);
    brna.def_property_ui_text(prop, "Modifier Gizmo", "Gizmos for the active modifier");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_tool", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), V3D_GIZMO_HIDE_TOOL as i64);
    brna.def_property_ui_text(prop, "Tool Gizmo", "Active tool gizmo");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_object_translate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_object"), V3D_GIZMO_SHOW_OBJECT_TRANSLATE as i64);
    brna.def_property_ui_text(prop, "Show Object Location", "Gizmo to adjust location");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_object_rotate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_object"), V3D_GIZMO_SHOW_OBJECT_ROTATE as i64);
    brna.def_property_ui_text(prop, "Show Object Rotation", "Gizmo to adjust rotation");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_object_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_object"), V3D_GIZMO_SHOW_OBJECT_SCALE as i64);
    brna.def_property_ui_text(prop, "Show Object Scale", "Gizmo to adjust scale");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_empty_image", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_empty"), V3D_GIZMO_SHOW_EMPTY_IMAGE as i64);
    brna.def_property_ui_text(prop, "Show Empty Image", "Gizmo to adjust image size and position");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_empty_force_field", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_empty"), V3D_GIZMO_SHOW_EMPTY_FORCE_FIELD as i64);
    brna.def_property_ui_text(prop, "Show Empty Force Field", "Gizmo to adjust the force field");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_light_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_light"), V3D_GIZMO_SHOW_LIGHT_SIZE as i64);
    brna.def_property_ui_text(prop, "Show Light Size", "Gizmo to adjust spot and area size");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_light_look_at", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_light"), V3D_GIZMO_SHOW_LIGHT_LOOK_AT as i64);
    brna.def_property_ui_text(prop, "Show Light Look-At", "Gizmo to adjust the direction of the light");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_camera_lens", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_camera"), V3D_GIZMO_SHOW_CAMERA_LENS as i64);
    brna.def_property_ui_text(prop, "Show Camera Lens", "Gizmo to adjust camera focal length or orthographic scale");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_gizmo_camera_dof_distance", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_show_camera"), V3D_GIZMO_SHOW_CAMERA_DOF_DIST as i64);
    brna.def_property_ui_text(prop, "Show Camera Focus Distance", "Gizmo to adjust camera focus distance (depends on limits display)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_local_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("scenelock"), 1);
    brna.def_property_boolean_funcs(prop, None, Some("rna_SpaceView3D_use_local_camera_set"));
    brna.def_property_ui_text(prop, "Use Local Camera", "Use a local camera in this view, rather than scene's active camera");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "region_3d", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RegionView3D");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceView3D_region_3d_get"), None, None, None);
    brna.def_property_ui_text(prop, "3D Region", "3D region for this space. When the space is in quad view, the camera region");
    prop = brna.def_property(srna, "region_quadviews", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "RegionView3D");
    brna.def_property_collection_funcs(prop, Some("rna_SpaceView3D_region_quadviews_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_SpaceView3D_region_quadviews_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Quad View Regions", "3D regions (the third one defines quad view settings, the fourth one is same as 'region_3d')");
    prop = brna.def_property(srna, "show_reconstruction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_RECONSTRUCTION as i64);
    brna.def_property_ui_text(prop, "Show Reconstruction", "Display reconstruction data from active movie clip");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "tracks_display_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 3);
    brna.def_property_float_sdna(prop, None, Some("bundle_size"));
    brna.def_property_ui_text(prop, "Tracks Size", "Display size of tracks from reconstructed data");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "tracks_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bundle_drawtype"));
    brna.def_property_enum_items(prop, bundle_drawtype_items);
    brna.def_property_ui_text(prop, "Tracks Display Type", "Viewport display style for tracks");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_camera_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_CAMERAPATH as i64);
    brna.def_property_ui_text(prop, "Show Camera Path", "Show reconstructed camera path");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_bundle_names", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_BUNDLENAME as i64);
    brna.def_property_ui_text(prop, "Show 3D Marker Names", "Show names for reconstructed tracks objects");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "use_local_collections", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_LOCAL_COLLECTIONS as i64);
    brna.def_property_ui_text(prop, "Local Collections", "Display a different set of collections in this viewport");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_SpaceView3D_use_local_collections_update"));
    prop = brna.def_property(srna, "stereo_3d_eye", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("multiview_eye"));
    brna.def_property_enum_items(prop, stereo3d_eye_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_SpaceView3D_stereo3d_camera_itemf"));
    brna.def_property_ui_text(prop, "Stereo Eye", "Current stereo eye being displayed");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "stereo_3d_camera", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("stereo3d_camera"));
    brna.def_property_enum_items(prop, stereo3d_camera_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_SpaceView3D_stereo3d_camera_itemf"));
    brna.def_property_ui_text(prop, "Camera", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_stereo_3d_cameras", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stereo3d_flag"), V3D_S3D_DISPCAMERAS as i64);
    brna.def_property_ui_text(prop, "Cameras", "Show the left and right cameras");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_stereo_3d_convergence_plane", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stereo3d_flag"), V3D_S3D_DISPPLANE as i64);
    brna.def_property_ui_text(prop, "Plane", "Show the stereo 3D convergence plane");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "stereo_3d_convergence_plane_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("stereo3d_convergence_alpha"));
    brna.def_property_ui_text(prop, "Plane Alpha", "Opacity (alpha) of the convergence plane");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "show_stereo_3d_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("stereo3d_flag"), V3D_S3D_DISPVOLUME as i64);
    brna.def_property_ui_text(prop, "Volume", "Show the stereo 3D frustum volume");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "stereo_3d_volume_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("stereo3d_volume_alpha"));
    brna.def_property_ui_text(prop, "Volume Alpha", "Opacity (alpha) of the cameras' frustum volume");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "mirror_xr_session", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), V3D_XR_SESSION_MIRROR as i64);
    brna.def_property_ui_text(prop, "Mirror VR Session", "Synchronize the viewer perspective of virtual reality sessions with this 3D viewport");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_SpaceView3D_mirror_xr_session_update"));
    rna_def_object_type_visibility_flags_common(brna, srna, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, Some("rna_SpaceView3D_object_type_visibility_update"));
    prop = brna.def_property(srna, "icon_from_show_object_viewport", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_SpaceView3D_icon_from_show_object_viewport_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Visibility Icon", "");
    prop = brna.def_property(srna, "show_viewer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag2"), V3D_SHOW_VIEWER as i64);
    brna.def_property_ui_text(prop, "Show Viewer", "Display non-final geometry from viewer nodes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D | NS_VIEW3D_SHADING, None);
    prop = brna.def_property(srna, "shading", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "View3DShading");
    brna.def_property_ui_text(prop, "Shading Settings", "Settings for shading in the 3D viewport");
    prop = brna.def_property(srna, "overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "View3DOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceView3D_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Overlay Settings", "Settings for display of overlays in the 3D viewport");
    rna_def_space_view3d_shading(brna);
    rna_def_space_view3d_overlay(brna);
    brna.define_animate_sdna(true);
    srna = brna.def_struct("RegionView3D", None);
    brna.def_struct_sdna(srna, "RegionView3D");
    brna.def_struct_ui_text(srna, "3D View Region", "3D View region data");
    prop = brna.def_property(srna, "lock_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("viewlock"), RV3D_LOCK_ROTATION as i64);
    brna.def_property_ui_text(prop, "Lock Rotation", "Lock view rotation of side views to Top/Front/Right");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_RegionView3D_quadview_update"));
    prop = brna.def_property(srna, "show_sync_view", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("viewlock"), RV3D_BOXVIEW as i64);
    brna.def_property_ui_text(prop, "Sync Zoom/Pan", "Sync view position between side views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_RegionView3D_quadview_update"));
    prop = brna.def_property(srna, "use_box_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("viewlock"), RV3D_BOXCLIP as i64);
    brna.def_property_ui_text(prop, "Clip Contents", "Clip view contents based on what is visible in other side views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_RegionView3D_quadview_clip_update"));
    prop = brna.def_property(srna, "perspective_matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("persmat"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Perspective Matrix", "Current perspective matrix (``window_matrix * view_matrix``)");
    prop = brna.def_property(srna, "window_matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("winmat"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Window Matrix", "Current window matrix");
    prop = brna.def_property(srna, "view_matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("viewmat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_float_funcs(prop, None, Some("rna_RegionView3D_view_matrix_set"), None);
    brna.def_property_ui_text(prop, "View Matrix", "Current view matrix");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "view_perspective", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("persp"));
    brna.def_property_enum_items(prop, rv3d_persp_items);
    brna.def_property_ui_text(prop, "Perspective", "View Perspective");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "is_perspective", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("is_persp"), 1);
    brna.def_property_ui_text(prop, "Is Perspective", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_orthographic_side_view", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("view"), 0);
    brna.def_property_boolean_funcs(prop, Some("rna_RegionView3D_is_orthographic_side_view_get"), Some("rna_RegionView3D_is_orthographic_side_view_set"));
    brna.def_property_ui_text(prop, "Is Axis Aligned", "Whether the current view is aligned to an axis (does not check whether the view is orthographic, use \"is_perspective\" for that). Setting this will rotate the view to the closest axis");
    prop = brna.def_property(srna, "use_clip_planes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rflag"), RV3D_CLIPPING as i64);
    brna.def_property_ui_text(prop, "Use Clip Planes", "");
    prop = brna.def_property(srna, "use_view_flip_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rflag"), RV3D_FLIP_X as i64);
    brna.def_property_ui_text(prop, "Flip", "Flip view horizontally");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    static default_value: &[i32] = &[6, 4];
    prop = brna.def_property(srna, "clip_planes", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("clip"));
    brna.def_property_multi_array(prop, 2, default_value);
    brna.def_property_ui_text(prop, "Clip Planes", "");
    prop = brna.def_property(srna, "view_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_RegionView3D_view_location_get"), Some("rna_RegionView3D_view_location_set"), None);
    brna.def_property_ui_text(prop, "View Location", "View pivot location");
    brna.def_property_ui_range(prop, -10000.0, 10000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "view_rotation", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_RegionView3D_view_rotation_get"), Some("rna_RegionView3D_view_rotation_set"), None);
    brna.def_property_ui_text(prop, "View Rotation", "Rotation in quaternions (keep normalized)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "view_distance", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("dist"));
    brna.def_property_ui_text(prop, "Distance", "Distance to the view location");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "view_camera_zoom", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("camzoom"));
    brna.def_property_ui_text(prop, "Camera Zoom", "Zoom factor in camera view");
    brna.def_property_range(prop, RV3D_CAMZOOM_MIN as f64, RV3D_CAMZOOM_MAX as f64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "view_camera_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("camdx"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Camera Offset", "View shift in camera view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "view_camera_roll", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("camroll"));
    brna.def_property_ui_text(prop, "Camera Roll", "Roll angle in camera view");
    brna.def_property_range(prop, -3.141592653589793, M_PI);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, None);
    prop = brna.def_property(srna, "pause_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_RegionView3D_pause_render_get"), Some("rna_RegionView3D_pause_render_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Pause Render", "Pause the rendered viewport");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_VIEW3D, Some("rna_RegionView3D_pause_render_update"));
    prop = brna.def_property(srna, "support_pause_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Support Pause Render", "The render engine currently rendering this viewport can be paused and resumed");
    brna.def_property_boolean_funcs(prop, Some("rna_RegionView3D_support_pause_render_get"), None);
    api_region_view3d(brna, srna);
}

fn rna_def_space_properties_filter(brna: &mut BlenderRna, srna: StructId) {
    rna_def_visible_tabs(brna, srna);
}

fn rna_def_space_properties(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static tab_sync_items: &[EnumPropertyItem] = &[
        item(PROPERTIES_SYNC_ALWAYS, "ALWAYS", 0, "Always", "Always change tabs when clicking an icon in an outliner"),
        item(PROPERTIES_SYNC_NEVER, "NEVER", 0, "Never", "Never change tabs when clicking an icon in an outliner"),
        item(PROPERTIES_SYNC_AUTO, "AUTO", 0, "Auto", "Change tabs only when this editor shares a border with an outliner"),
    ];
    srna = brna.def_struct("SpaceProperties", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceProperties");
    brna.def_struct_ui_text(srna, "Properties Space", "Properties space data");
    prop = brna.def_property(srna, "context", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mainb"));
    brna.def_property_enum_items(prop, buttons_context_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_SpaceProperties_context_set"), Some("rna_SpaceProperties_context_itemf"));
    brna.def_property_ui_text(prop, "", "");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, Some("rna_SpaceProperties_context_update"));
    rna_def_space_properties_filter(brna, srna);
    prop = brna.def_property(srna, "pin_id", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("pinid"));
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_pointer_funcs(prop, None, None, Some("rna_SpaceProperties_pin_id_typef"), None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, Some("rna_SpaceProperties_pin_id_update"));
    prop = brna.def_property(srna, "use_pin_id", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SB_PIN_CONTEXT as i64);
    brna.def_property_ui_text(prop, "Pin ID", "Use the pinned context");
    prop = brna.def_property(srna, "tab_search_results", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_array(prop, 0);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceProperties_tab_search_results_get"), None);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_SpaceProperties_tab_search_results_getlength"));
    brna.def_property_ui_text(prop, "Tab Search Results", "Whether or not each visible tab has a search result");
    prop = brna.def_property(srna, "search_filter", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_SpaceProperties_search_filter_get"), Some("rna_SpaceProperties_search_filter_length"), Some("rna_SpaceProperties_search_filter_set"));
    brna.def_property_ui_text(prop, "Display Filter", "Live search filtering string");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, Some("rna_SpaceProperties_search_filter_update"));
    prop = brna.def_property(srna, "outliner_sync", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("outliner_sync"));
    brna.def_property_enum_items(prop, tab_sync_items);
    brna.def_property_ui_text(prop, "Outliner Sync", "Change to the corresponding tab when outliner data icons are clicked");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
}

fn rna_def_space_image_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceImageOverlay", None);
    brna.def_struct_sdna(srna, "SpaceImage");
    brna.def_struct_nested(srna, "SpaceImageEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceImageOverlay_path"));
    brna.def_struct_ui_text(srna, "Overlay Settings", "Settings for display of overlays in the UV/Image editor");
    prop = brna.def_property(srna, "show_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SI_OVERLAY_SHOW_OVERLAYS as i64);
    brna.def_property_ui_text(prop, "Show Overlays", "Display overlays like UV Maps and Metadata");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_grid_background", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SI_OVERLAY_SHOW_GRID_BACKGROUND as i64);
    brna.def_property_ui_text(prop, "Display Background", "Show the grid background and borders");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_render_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SI_OVERLAY_DRAW_RENDER_REGION as i64);
    brna.def_property_ui_text(prop, "Render Region", "Display the region of the final render");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_text_info", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SI_OVERLAY_DRAW_TEXT_INFO as i64);
    brna.def_property_ui_text(prop, "Text Info", "Display overlay text");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "passepartout_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.passepartout_alpha"));
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_ui_text(prop, "Passepartout Alpha", "Opacity of the darkened overlay outside the render region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
}

fn rna_def_space_image(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceImageEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceImage");
    brna.def_struct_ui_text(srna, "Space Image Editor", "Image and UV editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, ((((1 << RGN_TYPE_TOOL_HEADER) | (1 << RGN_TYPE_TOOLS)) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_ASSET_SHELF));
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_SpaceImageEditor_image_set"), None, None);
    brna.def_property_ui_text(prop, "Image", "Image displayed and edited in this space");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_update(prop, NC_GEOM | ND_DATA, Some("rna_SpaceImageEditor_image_update"));
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("iuser"));
    brna.def_property_ui_text(prop, "Image User", "Parameters defining which layer, pass and frame of the image is displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "scopes", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("scopes"));
    brna.def_property_struct_type(prop, "Scopes");
    brna.def_property_ui_text(prop, "Scopes", "Scopes to visualize image statistics");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_SpaceImageEditor_scopes_update"));
    prop = brna.def_property(srna, "use_image_pin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pin"), 0);
    brna.def_property_ui_text(prop, "Image Pin", "Display current image regardless of object selection");
    brna.def_property_ui_icon(prop, ICON_UNPINNED, 1);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "sample_histogram", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("sample_line_hist"));
    brna.def_property_struct_type(prop, "Histogram");
    brna.def_property_ui_text(prop, "Line Sample", "Sampled colors along line");
    prop = brna.def_property(srna, "zoom", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 2);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_SpaceImageEditor_zoom_get"), None, None);
    brna.def_property_ui_text(prop, "Zoom", "Zoom factor");
    prop = brna.def_property(srna, "zoom_percentage", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_funcs(prop, Some("rna_SpaceImageEditor_zoom_percentage_get"), Some("rna_SpaceImageEditor_zoom_percentage_set"), None);
    brna.def_property_float_default(prop, 100.0);
    brna.def_property_range(prop, 0.4, 80000.0);
    brna.def_property_ui_range(prop, 25.0, 400.0, 100.0, 0);
    brna.def_property_ui_text(prop, "Zoom", "Zoom percentage");
    prop = brna.def_property(srna, "show_repeat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_DRAW_TILE as i64);
    brna.def_property_ui_text(prop, "Display Repeated", "Display the image repeated outside of the main view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_annotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SI_SHOW_GPENCIL as i64);
    brna.def_property_ui_text(prop, "Show Annotation", "Show annotations for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "display_channels", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, display_channels_items);
    brna.def_property_enum_funcs(prop, Some("rna_SpaceImageEditor_display_channels_get"), None, Some("rna_SpaceImageEditor_display_channels_itemf"));
    brna.def_property_ui_text(prop, "Display Channels", "Channels of the image to display");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_stereo_3d", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceImageEditor_show_stereo_get"), Some("rna_SpaceImageEditor_show_stereo_set"));
    brna.def_property_ui_text(prop, "Show Stereo", "Display the image in Stereo 3D");
    brna.def_property_ui_icon(prop, ICON_CAMERA_STEREO, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_SpaceImageEditor_show_stereo_update"));
    prop = brna.def_property(srna, "show_sequencer_scene", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceImageEditor_show_sequencer_scene_get"), Some("rna_SpaceImageEditor_show_sequencer_scene_set"));
    brna.def_property_ui_text(prop, "Show Sequencer Scene", "Display the render result for the sequencer scene instead of the active scene");
    brna.def_property_ui_icon(prop, ICON_SEQ_SEQUENCER, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "uv_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SpaceUVEditor");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceImageEditor_uvedit_get"), None, None, None);
    brna.def_property_ui_text(prop, "UV Editor", "UV editor settings");
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_space_image_mode_all_items);
    brna.def_property_ui_text(prop, "Mode", "Editing context being displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_SpaceImageEditor_mode_update"));
    prop = brna.def_property(srna, "ui_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_space_image_mode_ui_items);
    brna.def_property_ui_text(prop, "Mode", "Editing context being displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, Some("rna_SpaceImageEditor_mode_update"));
    prop = brna.def_property(srna, "cursor_location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_SpaceImageEditor_cursor_location_get"), Some("rna_SpaceImageEditor_cursor_location_set"), None);
    brna.def_property_ui_text(prop, "2D Cursor Location", "2D cursor location for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "pivot_point", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("around"));
    brna.def_property_enum_items(prop, rna_enum_transform_pivot_full_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_SpaceImageEditor_pivot_itemf"));
    brna.def_property_ui_text(prop, "Pivot", "Rotation/Scaling Pivot");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "annotation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gpd"));
    brna.def_property_struct_type(prop, "Annotation");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_GPencil_datablocks_annotations_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Annotation", "Annotation data for this space");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "use_realtime_update", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("lock"), 0);
    brna.def_property_ui_text(prop, "Update Automatically", "Update other affected window spaces automatically to reflect changes during interactive operations such as transform");
    prop = brna.def_property(srna, "show_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceImageEditor_show_render_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Show Render", "Show render related properties");
    prop = brna.def_property(srna, "show_paint", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceImageEditor_show_paint_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Show Paint", "Show paint related properties");
    prop = brna.def_property(srna, "show_uvedit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceImageEditor_show_uvedit_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Show UV Editor", "Show UV editing related properties");
    prop = brna.def_property(srna, "show_maskedit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceImageEditor_show_maskedit_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Show Mask Editor", "Show Mask editing related properties");
    prop = brna.def_property(srna, "show_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SI_GIZMO_HIDE as i64);
    brna.def_property_ui_text(prop, "Show Gizmo", "Show gizmos of all types");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_gizmo_navigate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SI_GIZMO_HIDE_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Navigate Gizmo", "Viewport navigation gizmo");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "show_gizmo_active_node", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SI_GIZMO_HIDE_ACTIVE_NODE as i64);
    brna.def_property_ui_text(prop, "Active Node", "Context sensitive gizmo for the active node");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_IMAGE, None);
    prop = brna.def_property(srna, "overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SpaceImageOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceImage_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Overlay Settings", "Settings for display of overlays in the UV/Image editor");
    rna_def_space_image_uv(brna);
    rna_def_space_image_overlay(brna);
    rna_def_space_mask_info(brna, srna, NC_SPACE | ND_SPACE_IMAGE, "rna_SpaceImageEditor_mask_set");
}

fn rna_def_space_sequencer_preview_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SequencerPreviewOverlay", None);
    brna.def_struct_sdna(srna, "SpaceSeq");
    brna.def_struct_nested(srna, "SpaceSequenceEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceSequencerPreviewOverlay_path"));
    brna.def_struct_ui_text(srna, "Preview Overlay Settings", "");
    prop = brna.def_property(srna, "show_safe_areas", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_SAFE_MARGINS as i64);
    brna.def_property_ui_text(prop, "Safe Areas", "Show TV title safe and action safe areas in preview");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_safe_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_SAFE_CENTER as i64);
    brna.def_property_ui_text(prop, "Center-Cut Safe Areas", "Show safe areas to fit content in a different aspect ratio");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_CENTER as i64);
    brna.def_property_ui_text(prop, "Center", "Display center composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_center_diagonal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_CENTER_DIAG as i64);
    brna.def_property_ui_text(prop, "Center Diagonal", "Display diagonal center composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_thirds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_THIRDS as i64);
    brna.def_property_ui_text(prop, "Thirds", "Display rule of thirds composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_golden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_GOLDEN as i64);
    brna.def_property_ui_text(prop, "Golden Ratio", "Display golden ratio composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_golden_tria_a", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_GOLDEN_TRI_A as i64);
    brna.def_property_ui_text(prop, "Golden Triangle A", "Display golden triangle A composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_golden_tria_b", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_GOLDEN_TRI_B as i64);
    brna.def_property_ui_text(prop, "Golden Triangle B", "Display golden triangle B composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_harmony_tri_a", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_HARMONY_TRI_A as i64);
    brna.def_property_ui_text(prop, "Harmonious Triangle A", "Display harmony A composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_harmony_tri_b", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.composition_guide_flags"), COMPOSITION_GUIDES_HARMONY_TRI_B as i64);
    brna.def_property_ui_text(prop, "Harmonious Triangle B", "Display harmony B composition guide");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "composition_guide_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("preview_overlay.composition_guide_color"));
    brna.def_property_ui_text(prop, "Composition Guide Color", "Color and alpha for compositional guide overlays");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_metadata", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_METADATA as i64);
    brna.def_property_ui_text(prop, "Show Metadata", "Show metadata of first visible strip");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_annotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_GPENCIL as i64);
    brna.def_property_ui_text(prop, "Show Annotation", "Show annotations for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_image_outline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_OUTLINE_SELECTED as i64);
    brna.def_property_ui_text(prop, "Image Outline", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_2D_CURSOR as i64);
    brna.def_property_ui_text(prop, "2D Cursor", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_composition_guides", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preview_overlay.flag"), SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES as i64);
    brna.def_property_ui_text(prop, "Composition Guides", "Display composition guides over the preview");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
}

fn rna_def_space_sequencer_timeline_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SequencerTimelineOverlay", None);
    brna.def_struct_sdna(srna, "SpaceSeq");
    brna.def_struct_nested(srna, "SpaceSequenceEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceSequencerTimelineOverlay_path"));
    brna.def_struct_ui_text(srna, "Timeline Overlay Settings", "");
    static waveform_type_display_items: &[EnumPropertyItem] = &[
        item(SEQ_TIMELINE_ALL_WAVEFORMS, "ALL_WAVEFORMS", 0, "On", "Display waveforms for all sound strips"),
        item(0, "DEFAULT_WAVEFORMS", 0, "Strip", "Display waveforms depending on strip setting"),
        item(SEQ_TIMELINE_NO_WAVEFORMS, "NO_WAVEFORMS", 0, "Off", "Don't display waveforms for any sound strips"),
    ];
    prop = brna.def_property(srna, "waveform_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("timeline_overlay.flag"));
    brna.def_property_enum_items(prop, waveform_type_display_items);
    brna.def_property_ui_text(prop, "Waveform Display", "How Waveforms are displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    static waveform_style_display_items: &[EnumPropertyItem] = &[
        item(0, "FULL_WAVEFORMS", 0, "Full", "Display full waveform"),
        item(SEQ_TIMELINE_WAVEFORMS_HALF, "HALF_WAVEFORMS", 0, "Half", "Display upper half of the absolute value waveform"),
    ];
    prop = brna.def_property(srna, "waveform_display_style", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("timeline_overlay.flag"));
    brna.def_property_enum_items(prop, waveform_style_display_items);
    brna.def_property_ui_text(prop, "Waveform Style", "How Waveforms are displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    static thumbnail_style_items: &[EnumPropertyItem] = &[
        item(SEQ_TIMELINE_MIDDLE_THUMBNAILS, "MIDDLE", 0, "Middle", "Show single thumbnail in the middle of each strip"),
        item(SEQ_TIMELINE_STRIP_END_THUMBNAILS, "STRIP_ENDS", 0, "Strip Ends", "Show thumbnails only at the beginning and end of the strip"),
        item(SEQ_TIMELINE_CONTINUOUS_THUMBNAILS, "CONTINUOUS", 0, "Continuous", "Display thumbnails as a filmstrip"),
    ];
    prop = brna.def_property(srna, "show_thumbnails", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_THUMBNAILS as i64);
    brna.def_property_ui_text(prop, "Show Thumbnails", "Display strip thumbnails");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "thumbnail_display_style", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("timeline_overlay.flag"));
    brna.def_property_enum_items(prop, thumbnail_style_items);
    brna.def_property_ui_text(prop, "Thumbnail style", "How thumbnails are displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_fcurves", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_FCURVES as i64);
    brna.def_property_ui_text(prop, "Show F-Curves", "Display strip opacity/volume curve");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_strip_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_STRIP_NAME as i64);
    brna.def_property_ui_text(prop, "Show Name", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_strip_source", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_STRIP_SOURCE as i64);
    brna.def_property_ui_text(prop, "Show Source", "Display path to source file, or name of source data-block");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_strip_duration", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_STRIP_DURATION as i64);
    brna.def_property_ui_text(prop, "Show Duration", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_grid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_GRID as i64);
    brna.def_property_ui_text(prop, "Show Grid", "Show vertical grid lines");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_strip_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_STRIP_OFFSETS as i64);
    brna.def_property_ui_text(prop, "Show Offsets", "Display strip in/out offsets");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_strip_tag_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG as i64);
    brna.def_property_ui_text(prop, "Show Color Tags", "Display the strip color tags in the sequencer");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_strip_retiming", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("timeline_overlay.flag"), SEQ_TIMELINE_SHOW_STRIP_RETIMING as i64);
    brna.def_property_ui_text(prop, "Show Retiming Keys", "Display retiming keys on top of strips");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
}

fn rna_def_space_sequencer_cache_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SequencerCacheOverlay", None);
    brna.def_struct_sdna(srna, "SpaceSeq");
    brna.def_struct_nested(srna, "SpaceSequenceEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceSequencerCacheOverlay_path"));
    brna.def_struct_ui_text(srna, "Cache Overlay Settings", "");
    prop = brna.def_property(srna, "show_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_overlay.flag"), SEQ_CACHE_SHOW as i64);
    brna.def_property_ui_text(prop, "Show Cache", "Visualize cached images on the timeline");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_cache_final_out", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_overlay.flag"), SEQ_CACHE_SHOW_FINAL_OUT as i64);
    brna.def_property_ui_text(prop, "Final Images", "Visualize cached complete frames");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "show_cache_raw", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_overlay.flag"), SEQ_CACHE_SHOW_RAW as i64);
    brna.def_property_ui_text(prop, "Raw Images", "Visualize cached raw images");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
}

fn rna_def_space_sequencer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static display_mode_items: &[EnumPropertyItem] = &[
        item(SEQ_DRAW_IMG_IMBUF, "IMAGE", ICON_SEQ_PREVIEW, "Image Preview", ""),
        item(SEQ_DRAW_IMG_WAVEFORM, "WAVEFORM", ICON_SEQ_LUMA_WAVEFORM, "Luma Waveform", ""),
        item(SEQ_DRAW_IMG_RGBPARADE, "RGB_PARADE", ICON_RENDERLAYERS, "RGB Parade", ""),
        item(SEQ_DRAW_IMG_VECTORSCOPE, "VECTOR_SCOPE", ICON_SEQ_CHROMA_SCOPE, "Chroma Vectorscope", ""),
        item(SEQ_DRAW_IMG_HISTOGRAM, "HISTOGRAM", ICON_SEQ_HISTOGRAM, "Histogram", ""),
    ];
    static proxy_render_size_items: &[EnumPropertyItem] = &[
        item(SEQ_RENDER_SIZE_NONE, "NONE", 0, "No display", ""),
        item(SEQ_RENDER_SIZE_SCENE, "SCENE", 0, "Scene size", ""),
        item(SEQ_RENDER_SIZE_PROXY_25, "PROXY_25", 0, "25%", ""),
        item(SEQ_RENDER_SIZE_PROXY_50, "PROXY_50", 0, "50%", ""),
        item(SEQ_RENDER_SIZE_PROXY_75, "PROXY_75", 0, "75%", ""),
        item(SEQ_RENDER_SIZE_PROXY_100, "PROXY_100", 0, "100%", ""),
    ];
    static overlay_frame_type_items: &[EnumPropertyItem] = &[
        item(SEQ_OVERLAY_FRAME_TYPE_RECT, "RECTANGLE", 0, "Rectangle", "Show rectangle area overlay"),
        item(SEQ_OVERLAY_FRAME_TYPE_REFERENCE, "REFERENCE", 0, "Reference", "Show reference frame only"),
        item(SEQ_OVERLAY_FRAME_TYPE_CURRENT, "CURRENT", 0, "Current", "Show current frame only"),
    ];
    static preview_channels_items: &[EnumPropertyItem] = &[
        item(SEQ_USE_ALPHA, "COLOR_ALPHA", ICON_IMAGE_RGB_ALPHA, "Color & Alpha", "Display image with RGB colors and alpha transparency"),
        item(0, "COLOR", ICON_IMAGE_RGB, "Color", "Display image with RGB colors"),
    ];
    srna = brna.def_struct("SpaceSequenceEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceSeq");
    brna.def_struct_ui_text(srna, "Space Sequence Editor", "Sequence editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (((((1 << RGN_TYPE_TOOL_HEADER) | (1 << RGN_TYPE_FOOTER)) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_TOOLS)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_CHANNELS));
    prop = brna.def_property(srna, "view_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("view"));
    brna.def_property_enum_items(prop, rna_enum_space_sequencer_view_type_items);
    brna.def_property_ui_text(prop, "View Type", "Type of the Sequencer view (sequencer, preview or both)");
    brna.def_property_update(prop, 0, Some("rna_Sequencer_view_type_update"));
    prop = brna.def_property(srna, "display_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mainb"));
    brna.def_property_enum_items(prop, display_mode_items);
    brna.def_property_ui_text(prop, "Display Mode", "View mode to use for displaying sequencer output");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_frames", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_DRAWFRAMES as i64);
    brna.def_property_ui_text(prop, "Display Frames", "Display frames rather than seconds");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "use_marker_sync", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_MARKER_TRANS as i64);
    brna.def_property_ui_text(prop, "Sync Markers", "Transform markers as well as strips");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_seconds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SEQ_DRAWFRAMES as i64);
    brna.def_property_ui_text(prop, "Use Timecode", "Show timing as a timecode instead of frames");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_SHOW_MARKERS as i64);
    brna.def_property_ui_text(prop, "Show Markers", "If any exists, show markers in a separate row at the bottom of the editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "display_channel", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("chanshown"));
    brna.def_property_ui_text(prop, "Display Channel", "Preview all channels less than or equal to this value. 0 shows every channel, and negative values climb that many meta-strip levels if applicable, showing every channel there.");
    brna.def_property_range(prop, -5.0, seq::MAX_CHANNELS as f64);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_update_cache"));
    prop = brna.def_property(srna, "preview_channels", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, preview_channels_items);
    brna.def_property_ui_text(prop, "Display Channels", "Channels of the preview to display");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_update_cache"));
    prop = brna.def_property(srna, "use_zoom_to_fit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_ZOOM_TO_FIT as i64);
    brna.def_property_ui_text(prop, "Zoom to Fit", "Automatically zoom preview image to make it fully fit the region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_overexposed", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("zebra"));
    brna.def_property_ui_text(prop, "Show Overexposed", "Show overexposed areas with zebra stripes");
    brna.def_property_range(prop, 0.0, 110.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "proxy_render_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("render_size"));
    brna.def_property_enum_items(prop, proxy_render_size_items);
    brna.def_property_ui_text(prop, "Proxy Render Size", "Display preview using full resolution or different proxy resolutions");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_render_size_update"));
    prop = brna.def_property(srna, "use_proxies", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_USE_PROXIES as i64);
    brna.def_property_ui_text(prop, "Use Proxies", "Use optimized files for faster scrubbing when available");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_update_cache"));
    prop = brna.def_property(srna, "use_clamp_view", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_CLAMP_VIEW as i64);
    brna.def_property_boolean_funcs(prop, Some("rna_SequenceEditor_clamp_view_get"), Some("rna_SequenceEditor_clamp_view_set"));
    brna.def_property_ui_text(prop, "Limit View to Contents", "Limit timeline height to maximum used channel slot");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_scrubbing_region", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_SHOW_SCRUBBING_REGION as i64);
    brna.def_property_ui_text(prop, "Show Scrubbing Region", "Region with full playback range for scrubbing in the sequencer");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "annotation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gpd"));
    brna.def_property_struct_type(prop, "Annotation");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_GPencil_datablocks_annotations_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Annotation", "Annotation data for this Preview region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "overlay_frame_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("overlay_frame_type"));
    brna.def_property_enum_items(prop, overlay_frame_type_items);
    brna.def_property_ui_text(prop, "Overlay Type", "Overlay display method");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_transform_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("draw_flag"), SEQ_DRAW_EDIT_POINT_PREVIEW as i64);
    brna.def_property_ui_text(prop, "Preview Edit Point", "While editing in the timeline, show the affected frame instead of the current frame, such as in the blade tool, or when tweaking handles");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SEQ_GIZMO_HIDE as i64);
    brna.def_property_ui_text(prop, "Show Gizmo", "Show gizmos of all types");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_gizmo_navigate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SEQ_GIZMO_HIDE_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Navigate Gizmo", "Viewport navigation gizmo");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_gizmo_context", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SEQ_GIZMO_HIDE_CONTEXT as i64);
    brna.def_property_ui_text(prop, "Context Gizmo", "Context sensitive gizmos for the active item");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_gizmo_tool", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SEQ_GIZMO_HIDE_TOOL as i64);
    brna.def_property_ui_text(prop, "Tool Gizmo", "Active tool gizmo");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_SHOW_OVERLAY as i64);
    brna.def_property_ui_text(prop, "Show Overlays", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "preview_overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SequencerPreviewOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceSequenceEditor_preview_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Preview Overlay Settings", "Settings for display of overlays");
    prop = brna.def_property(srna, "timeline_overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SequencerTimelineOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceSequenceEditor_timeline_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Timeline Overlay Settings", "Settings for display of overlays");
    prop = brna.def_property(srna, "cache_overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SequencerCacheOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceSequenceEditor_cache_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Cache Overlay Settings", "Settings for display of overlays");
    rna_def_space_sequencer_preview_overlay(brna);
    rna_def_space_sequencer_timeline_overlay(brna);
    rna_def_space_sequencer_cache_overlay(brna);
    prop = brna.def_property(srna, "cursor_location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("cursor"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "2D Cursor Location", "2D cursor location for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "zoom_percentage", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_funcs(prop, Some("rna_SpaceSequenceEditor_zoom_percentage_get"), Some("rna_SpaceSequenceEditor_zoom_percentage_set"), None);
    brna.def_property_float_default(prop, 100.0);
    brna.def_property_range(prop, 0.4, 80000.0);
    brna.def_property_ui_range(prop, 25.0, 400.0, 100.0, 0);
    brna.def_property_ui_text(prop, "Zoom", "Zoom percentage");
}

fn rna_def_space_text(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("SpaceTextEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceText");
    brna.def_struct_ui_text(srna, "Space Text Editor", "Text editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (1 << RGN_TYPE_UI) | (1 << RGN_TYPE_FOOTER));
    prop = brna.def_property(srna, "text", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Text", "Text displayed and edited in this space");
    brna.def_property_pointer_funcs(prop, None, Some("rna_SpaceTextEditor_text_set"), None, None);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "show_word_wrap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("wordwrap"), 0);
    brna.def_property_boolean_funcs(prop, None, Some("rna_SpaceTextEditor_word_wrap_set"));
    brna.def_property_ui_text(prop, "Word Wrap", "Wrap words if there is not enough horizontal space");
    brna.def_property_ui_icon(prop, ICON_WORDWRAP_ON, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "show_line_numbers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("showlinenrs"), 0);
    brna.def_property_ui_text(prop, "Line Numbers", "Show line numbers next to the text");
    brna.def_property_ui_icon(prop, ICON_LINENUMBERS_ON, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    func = brna.def_function(srna, "is_syntax_highlight_supported", Some("rna_SpaceTextEditor_text_is_syntax_highlight_supported"));
    let ret = brna.def_boolean(func, "is_syntax_highlight_supported", false, "", "");
    brna.def_function_return(func, ret);
    brna.def_function_ui_description(func, "Returns True if the editor supports syntax highlighting for the current text data-block");
    prop = brna.def_property(srna, "show_syntax_highlight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("showsyntax"), 0);
    brna.def_property_ui_text(prop, "Syntax Highlight", "Syntax highlight for scripting");
    brna.def_property_ui_icon(prop, ICON_SYNTAX_ON, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "show_line_highlight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("line_hlight"), 0);
    brna.def_property_ui_text(prop, "Highlight Line", "Highlight the current line");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "tab_width", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("tabnumber"));
    brna.def_property_range(prop, 2.0, 8.0);
    brna.def_property_ui_text(prop, "Tab Width", "Number of spaces to display tabs with");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, Some("rna_SpaceTextEditor_updateEdited"));
    prop = brna.def_property(srna, "font_size", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("line_height"));
    brna.def_property_range(prop, 1.0, 256.0);
    brna.def_property_ui_text(prop, "Font Size", "Font size to use for displaying the text");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "show_margin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), ST_SHOW_MARGIN as i64);
    brna.def_property_ui_text(prop, "Show Margin", "Show right margin");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "margin_column", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("margin_column"));
    brna.def_property_range(prop, 0.0, 1024.0);
    brna.def_property_ui_text(prop, "Margin Column", "Column number to show right margin at");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "top", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("top"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Top Line", "Top line visible");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "visible_lines", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_SpaceTextEditor_visible_lines_get"), None, None);
    brna.def_property_ui_text(prop, "Visible Lines", "Amount of lines that can be visible in current editor");
    prop = brna.def_property(srna, "use_overwrite", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overwrite"), 1);
    brna.def_property_ui_text(prop, "Overwrite", "Overwrite characters when typing rather than inserting them");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "use_live_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("live_edit"), 1);
    brna.def_property_ui_text(prop, "Live Edit", "Run Python while editing");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "use_find_all", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), ST_FIND_ALL as i64);
    brna.def_property_ui_text(prop, "Find All", "Search in all text data-blocks, instead of only the active one");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "use_find_wrap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), ST_FIND_WRAP as i64);
    brna.def_property_ui_text(prop, "Find Wrap", "Search again from the start of the file when reaching the end");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "use_match_case", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), ST_MATCH_CASE as i64);
    brna.def_property_ui_text(prop, "Match Case", "Search string is sensitive to uppercase and lowercase letters");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "find_text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("findstr"));
    brna.def_property_ui_text(prop, "Find Text", "Text to search for with the find tool");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "replace_text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("replacestr"));
    brna.def_property_ui_text(prop, "Replace Text", "Text to replace selected text with using the replace tool");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    api_space_text(brna, srna);
}

fn rna_def_space_dopesheet_overlays(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceDopeSheetOverlay", None);
    brna.def_struct_sdna(srna, "SpaceAction");
    brna.def_struct_nested(srna, "SpaceDopeSheetEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceDopeSheetOverlay_path"));
    brna.def_struct_ui_text(srna, "Overlay Settings", "");
    prop = brna.def_property(srna, "show_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlays.flag"), ADS_OVERLAY_SHOW_OVERLAYS as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Show Overlays", "Display overlays");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_scene_strip_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlays.flag"), ADS_SHOW_SCENE_STRIP_FRAME_RANGE as i64);
    brna.def_property_ui_text(prop, "Show Scene Strip Range", "When using scene time synchronization in the sequence editor, display the range of the current scene strip");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
}

fn rna_def_space_dopesheet(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceDopeSheetEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceAction");
    brna.def_struct_ui_text(srna, "Space Dope Sheet Editor", "Dope Sheet space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (((1 << RGN_TYPE_FOOTER) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_CHANNELS));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_space_action_mode_all_items);
    brna.def_property_ui_text(prop, "Mode", "Editing context being displayed");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, Some("rna_SpaceDopeSheetEditor_mode_update"));
    prop = brna.def_property(srna, "ui_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_space_action_ui_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Editing context being displayed");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, Some("rna_SpaceDopeSheetEditor_mode_update"));
    prop = brna.def_property(srna, "show_seconds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_DRAWTIME as i64);
    brna.def_property_ui_text(prop, "Use Timecode", "Show timing as a timecode instead of frames");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "show_sliders", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_SLIDERS as i64);
    brna.def_property_ui_text(prop, "Show Sliders", "Show sliders beside F-Curve channels");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "show_pose_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_POSEMARKERS_SHOW as i64);
    brna.def_property_ui_text(prop, "Show Pose Markers", "Show markers belonging to the active action instead of Scene markers (Action and Shape Key Editors only)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "show_interpolation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_SHOW_INTERPOLATION as i64);
    brna.def_property_ui_text(prop, "Show Handles and Interpolation", "Display keyframe handle types and non-Bézier interpolation modes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "show_extremes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_SHOW_EXTREMES as i64);
    brna.def_property_ui_text(prop, "Show Curve Extremes", "Mark keyframes where the key value flow changes direction, based on comparison with adjacent keys");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "show_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_SHOW_MARKERS as i64);
    brna.def_property_ui_text(prop, "Show Markers", "If any exists, show markers in a separate row at the bottom of the editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "use_auto_merge_keyframes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SACTION_NOTRANSKEYCULL as i64);
    brna.def_property_ui_text(prop, "Auto-Merge Keyframes", "Automatically merge nearby keyframes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "use_realtime_update", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SACTION_NOREALTIMEUPDATES as i64);
    brna.def_property_ui_text(prop, "Realtime Updates", "When transforming keyframes, changes to the animation data are flushed to other views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, None);
    prop = brna.def_property(srna, "use_marker_sync", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SACTION_MARKERS_MOVE as i64);
    brna.def_property_ui_text(prop, "Sync Markers", "Sync Markers with keyframe edits");
    prop = brna.def_property(srna, "dopesheet", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "DopeSheet");
    brna.def_property_pointer_sdna(prop, None, Some("ads"));
    brna.def_property_ui_text(prop, "Dope Sheet", "Settings for filtering animation data");
    prop = brna.def_property(srna, "show_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_DISPLAY as i64);
    brna.def_property_ui_text(prop, "Show Cache", "Show the status of cached frames in the timeline");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_softbody", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_SOFTBODY as i64);
    brna.def_property_ui_text(prop, "Softbody", "Show the active object's softbody point cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_particles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_PARTICLES as i64);
    brna.def_property_ui_text(prop, "Particles", "Show the active object's particle point cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_cloth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_CLOTH as i64);
    brna.def_property_ui_text(prop, "Cloth", "Show the active object's cloth point cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_smoke", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_SMOKE as i64);
    brna.def_property_ui_text(prop, "Smoke", "Show the active object's smoke cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_compositor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_COMPOSITOR as i64);
    brna.def_property_ui_text(prop, "Compositor", "Show the interactive compositor playback cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_simulation_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_SIMULATION_NODES as i64);
    brna.def_property_ui_text(prop, "Simulation Nodes", "Show the active object's simulation nodes cache and bake data");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_dynamicpaint", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_DYNAMICPAINT as i64);
    brna.def_property_ui_text(prop, "Dynamic Paint", "Show the active object's Dynamic Paint cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "cache_rigidbody", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_display"), TIME_CACHE_RIGIDBODY as i64);
    brna.def_property_ui_text(prop, "Rigid Body", "Show the active object's Rigid Body cache");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, None);
    prop = brna.def_property(srna, "overlays", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SpaceDopeSheetOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceDopeSheet_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Overlay Settings", "Settings for display of overlays");
    rna_def_space_dopesheet_overlays(brna);
}

fn rna_def_space_graph(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static gpivot_items: &[EnumPropertyItem] = &[
        item(V3D_AROUND_CENTER_BOUNDS, "BOUNDING_BOX_CENTER", ICON_PIVOT_BOUNDBOX, "Bounding Box Center", ""),
        item(V3D_AROUND_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "2D Cursor", ""),
        item(V3D_AROUND_LOCAL_ORIGINS, "INDIVIDUAL_ORIGINS", ICON_PIVOT_INDIVIDUAL, "Individual Centers", ""),
    ];
    srna = brna.def_struct("SpaceGraphEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceGraph");
    brna.def_struct_ui_text(srna, "Space Graph Editor", "Graph Editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (((1 << RGN_TYPE_FOOTER) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_CHANNELS));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_space_graph_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Editing context being displayed");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, Some("rna_SpaceGraphEditor_display_mode_update"));
    prop = brna.def_property(srna, "show_seconds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIPO_DRAWTIME as i64);
    brna.def_property_ui_text(prop, "Use Timecode", "Show timing as a timecode instead of frames");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "show_sliders", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIPO_SLIDERS as i64);
    brna.def_property_ui_text(prop, "Show Sliders", "Show sliders beside F-Curve channels");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "show_handles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIPO_NOHANDLES as i64);
    brna.def_property_ui_text(prop, "Show Handles", "Show handles of Bézier control points");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "use_auto_lock_translation_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIPO_AUTOLOCK_AXIS as i64);
    brna.def_property_ui_text(prop, "Auto-Lock Key Axis", "Automatically locks the movement of keyframes to the dominant axis");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "use_only_selected_keyframe_handles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIPO_SELVHANDLESONLY as i64);
    brna.def_property_ui_text(prop, "Only Selected Keyframes Handles", "Only show and edit handles of selected keyframes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "show_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIPO_SHOW_MARKERS as i64);
    brna.def_property_ui_text(prop, "Show Markers", "If any exists, show markers in a separate row at the bottom of the editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "show_extrapolation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIPO_NO_DRAW_EXTRAPOLATION as i64);
    brna.def_property_ui_text(prop, "Show Extrapolation", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "use_auto_merge_keyframes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIPO_NOTRANSKEYCULL as i64);
    brna.def_property_ui_text(prop, "Auto-Merge Keyframes", "Automatically merge nearby keyframes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "use_realtime_update", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIPO_NOREALTIMEUPDATES as i64);
    brna.def_property_ui_text(prop, "Realtime Updates", "When transforming keyframes, changes to the animation data are flushed to other views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "show_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIPO_NODRAWCURSOR as i64);
    brna.def_property_ui_text(prop, "Show Cursor", "Show 2D cursor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "cursor_position_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cursorTime"));
    brna.def_property_ui_text(prop, "Cursor X-Value", "Graph Editor 2D-Value cursor - X-Value component");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "cursor_position_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cursorVal"));
    brna.def_property_ui_text(prop, "Cursor Y-Value", "Graph Editor 2D-Value cursor - Y-Value component");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "pivot_point", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("around"));
    brna.def_property_enum_items(prop, gpivot_items);
    brna.def_property_ui_text(prop, "Pivot Point", "Pivot center for rotation/scaling");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
    prop = brna.def_property(srna, "dopesheet", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "DopeSheet");
    brna.def_property_pointer_sdna(prop, None, Some("ads"));
    brna.def_property_ui_text(prop, "Dope Sheet", "Settings for filtering animation data");
    prop = brna.def_property(srna, "has_ghost_curves", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceGraphEditor_has_ghost_curves_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Ghost Curves", "Graph Editor instance has some ghost curves stored");
    prop = brna.def_property(srna, "use_normalization", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SIPO_NORMALIZE as i64);
    brna.def_property_ui_text(prop, "Use Normalization", "Display curves in normalized range from -1 to 1, for easier editing of multiple curves with different ranges");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, Some("rna_SpaceGraphEditor_normalize_update"));
    prop = brna.def_property(srna, "use_auto_normalization", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SIPO_NORMALIZE_FREEZE as i64);
    brna.def_property_ui_text(prop, "Auto Normalization", "Automatically recalculate curve normalization on every curve edit");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, None);
}

fn rna_def_space_nla(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceNLA", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceNla");
    brna.def_struct_ui_text(srna, "Space Nla Editor", "NLA editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (((1 << RGN_TYPE_FOOTER) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_CHANNELS));
    prop = brna.def_property(srna, "show_seconds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SNLA_DRAWTIME as i64);
    brna.def_property_ui_text(prop, "Use Timecode", "Show timing as a timecode instead of frames");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NLA, None);
    prop = brna.def_property(srna, "show_strip_curves", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SNLA_NOSTRIPCURVES as i64);
    brna.def_property_ui_text(prop, "Show Control F-Curves", "Show influence F-Curves on strips");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NLA, None);
    prop = brna.def_property(srna, "show_local_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SNLA_NOLOCALMARKERS as i64);
    brna.def_property_ui_text(prop, "Show Local Markers", "Show action-local markers on the strips, useful when synchronizing timing across strips");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NLA, None);
    prop = brna.def_property(srna, "show_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SNLA_SHOW_MARKERS as i64);
    brna.def_property_ui_text(prop, "Show Markers", "If any exists, show markers in a separate row at the bottom of the editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NLA, None);
    prop = brna.def_property(srna, "use_realtime_update", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SNLA_NOREALTIMEUPDATES as i64);
    brna.def_property_ui_text(prop, "Realtime Updates", "When transforming strips, changes to the animation data are flushed to other views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NLA, None);
    prop = brna.def_property(srna, "dopesheet", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "DopeSheet");
    brna.def_property_pointer_sdna(prop, None, Some("ads"));
    brna.def_property_ui_text(prop, "Dope Sheet", "Settings for filtering animation data");
}

fn rna_def_console_line(brna: &mut BlenderRna) {
    static console_line_type_items: &[EnumPropertyItem] = &[
        item(CONSOLE_LINE_OUTPUT, "OUTPUT", 0, "Output", ""),
        item(CONSOLE_LINE_INPUT, "INPUT", 0, "Input", ""),
        item(CONSOLE_LINE_INFO, "INFO", 0, "Info", ""),
        item(CONSOLE_LINE_ERROR, "ERROR", 0, "Error", ""),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ConsoleLine", None);
    brna.def_struct_ui_text(srna, "Console Input", "Input line for the interactive console");
    prop = brna.def_property(srna, "body", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_ConsoleLine_body_get"), Some("rna_ConsoleLine_body_length"), Some("rna_ConsoleLine_body_set"));
    brna.def_property_ui_text(prop, "Line", "Text in the line");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CONSOLE, None);
    brna.def_property_translation_context(prop, Some("Text"));
    prop = brna.def_property(srna, "current_character", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_ConsoleLine_current_character_get"), Some("rna_ConsoleLine_current_character_set"), None);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CONSOLE, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, console_line_type_items);
    brna.def_property_ui_text(prop, "Type", "Console line type when used in scrollback");
}

fn rna_def_space_console(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceConsole", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceConsole");
    brna.def_struct_ui_text(srna, "Space Console", "Interactive Python console");
    prop = brna.def_property(srna, "font_size", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("line_height"));
    brna.def_property_range(prop, 1.0, 256.0);
    brna.def_property_ui_text(prop, "Font Size", "Font size to use for displaying the text");
    brna.def_property_update(prop, 0, Some("rna_SpaceConsole_rect_update"));
    prop = brna.def_property(srna, "select_start", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("sel_start"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CONSOLE, None);
    prop = brna.def_property(srna, "select_end", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("sel_end"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CONSOLE, None);
    prop = brna.def_property(srna, "prompt", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Prompt", "Command line prompt");
    prop = brna.def_property(srna, "language", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Language", "Command line prompt language");
    brna.def_property_translation_context(prop, Some("Python console"));
    prop = brna.def_property(srna, "history", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("history"), None);
    brna.def_property_struct_type(prop, "ConsoleLine");
    brna.def_property_ui_text(prop, "History", "Command history");
    prop = brna.def_property(srna, "scrollback", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("scrollback"), None);
    brna.def_property_struct_type(prop, "ConsoleLine");
    brna.def_property_ui_text(prop, "Output", "Command output");
}

fn rna_def_fileselect_idfilter(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("FileSelectIDFilter", None);
    brna.def_struct_sdna(srna, "FileSelectParams");
    brna.def_struct_nested(srna, "FileSelectParams");
    brna.def_struct_ui_text(srna, "File Select ID Filter", "Which ID types to show/hide, when browsing a library");
    rna_def_id_filters(brna, srna);
}

fn rna_def_fileselect_asset_idfilter(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("FileAssetSelectIDFilter", None);
    brna.def_struct_sdna(srna, "FileSelectParams");
    brna.def_struct_nested(srna, "FileSelectParams");
    brna.def_struct_ui_text(srna, "File Select Asset Filter", "Which asset types to show/hide, when browsing an asset library");
    rna_def_asset_id_filters(brna, srna);
}

fn rna_def_fileselect_entry(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("FileSelectEntry", None);
    brna.def_struct_sdna(srna, "FileDirEntry");
    brna.def_struct_ui_text(srna, "File Select Entry", "A file viewable in the File Browser");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_FILENAME);
    brna.def_property_editable_func(prop, Some("rna_FileBrowser_FileSelectEntry_name_editable"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_FileBrowser_FileSelectEntry_name_get"), Some("rna_FileBrowser_FileSelectEntry_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "relative_path", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_funcs(prop, Some("rna_FileBrowser_FileSelectEntry_relative_path_get"), Some("rna_FileBrowser_FileSelectEntry_relative_path_length"), None);
    brna.def_property_ui_text(prop, "Relative Path", "Path relative to the directory currently displayed in the File Browser (includes the file name)");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "preview_icon_id", 0, INT_MIN, INT_MAX, "Icon ID", "Unique integer identifying the preview of this file as an icon (zero means invalid)", INT_MIN, INT_MAX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_FileBrowser_FileSelectEntry_preview_icon_id_get"), None, None);
    prop = brna.def_property(srna, "asset_data", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "AssetMetaData");
    brna.def_property_pointer_funcs(prop, Some("rna_FileBrowser_FileSelectEntry_asset_data_get"), None, None, None);
    brna.def_property_ui_text(prop, "Asset Data", "Asset data, valid if the file represents an asset");
}

fn rna_def_fileselect_params(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static display_size_items: &[EnumPropertyItem] = &[
        item(32, "TINY", 0, "Tiny", ""),
        item(64, "SMALL", 0, "Small", ""),
        item(96, "NORMAL", 0, "Medium", ""),
        item(128, "BIG", 0, "Big", ""),
        item(192, "LARGE", 0, "Large", ""),
    ];
    srna = brna.def_struct("FileSelectParams", None);
    brna.def_struct_path_func(srna, Some("rna_FileSelectParams_path"));
    brna.def_struct_ui_text(srna, "File Select Parameters", "File Select Parameters");
    prop = brna.def_property(srna, "title", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("title"));
    brna.def_property_ui_text(prop, "Title", "Title for the file browser");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_BYTESTRING);
    brna.def_property_string_sdna(prop, None, Some("dir"));
    brna.def_property_ui_text(prop, "Directory", "Directory displayed in the file browser");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "filename", PROP_STRING, PROP_FILENAME);
    brna.def_property_string_sdna(prop, None, Some("file"));
    brna.def_property_ui_text(prop, "File Name", "Active file in the file browser");
    brna.def_property_editable_func(prop, Some("rna_FileSelectParams_filename_editable"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_library_browsing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Library Browser", "Whether we may browse Blender files' content or not");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_FileSelectParams_use_lib_get"), None);
    prop = brna.def_property(srna, "display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("display"));
    brna.def_property_enum_items(prop, fileselectparams_display_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_FileSelectParams_display_type_itemf"));
    brna.def_property_enum_default_func(prop, Some("rna_FileSelectParams_display_type_default"));
    brna.def_property_ui_text(prop, "Display Mode", "Display mode for the file list");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "recursion_level", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, fileselectparams_recursion_level_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_FileSelectParams_recursion_level_itemf"));
    brna.def_property_ui_text(prop, "Recursion", "Numbers of dirtree levels to show simultaneously");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "show_details_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("details_flags"), FILE_DETAILS_SIZE as i64);
    brna.def_property_ui_text(prop, "File Size", "Show a column listing the size of each file");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "show_details_datetime", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("details_flags"), FILE_DETAILS_DATETIME as i64);
    brna.def_property_ui_text(prop, "File Modification Date", "Show a column listing the date and time of modification for each file");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FILE_FILTER as i64);
    brna.def_property_ui_text(prop, "Filter Files", "Enable filtering of files");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "show_hidden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), FILE_HIDE_DOT as i64);
    brna.def_property_ui_text(prop, "Show Hidden", "Show hidden dot files");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "sort_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("sort"));
    brna.def_property_enum_items(prop, rna_enum_fileselect_params_sort_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_FileSelectParams_sort_method_itemf"));
    brna.def_property_ui_text(prop, "Sort", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_sort_invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FILE_SORT_INVERT as i64);
    brna.def_property_ui_text(prop, "Reverse Sorting", "Sort items descending, from highest value to lowest");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_image", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_IMAGE as i64);
    brna.def_property_ui_text(prop, "Filter Images", "Show image files");
    brna.def_property_ui_icon(prop, ICON_FILE_IMAGE, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_blender", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_BLENDER as i64);
    brna.def_property_ui_text(prop, "Filter Blender", "Show .blend files");
    brna.def_property_ui_icon(prop, ICON_FILE_BLEND, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_backup", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_BLENDER_BACKUP as i64);
    brna.def_property_ui_text(prop, "Filter Blender Backup Files", "Show .blend1, .blend2, etc. files");
    brna.def_property_ui_icon(prop, ICON_FILE_BACKUP, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_movie", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_MOVIE as i64);
    brna.def_property_ui_text(prop, "Filter Movies", "Show movie files");
    brna.def_property_ui_icon(prop, ICON_FILE_MOVIE, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_script", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_PYSCRIPT as i64);
    brna.def_property_ui_text(prop, "Filter Script", "Show script files");
    brna.def_property_ui_icon(prop, ICON_FILE_SCRIPT, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_font", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_FTFONT as i64);
    brna.def_property_ui_text(prop, "Filter Fonts", "Show font files");
    brna.def_property_ui_icon(prop, ICON_FILE_FONT, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_sound", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_SOUND as i64);
    brna.def_property_ui_text(prop, "Filter Sound", "Show sound files");
    brna.def_property_ui_icon(prop, ICON_FILE_SOUND, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_text", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_TEXT as i64);
    brna.def_property_ui_text(prop, "Filter Text", "Show text files");
    brna.def_property_ui_icon(prop, ICON_FILE_TEXT, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_VOLUME as i64);
    brna.def_property_ui_text(prop, "Filter Volume", "Show 3D volume files");
    brna.def_property_ui_icon(prop, ICON_FILE_VOLUME, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_folder", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), FILE_TYPE_FOLDER as i64);
    brna.def_property_ui_text(prop, "Filter Folder", "Show folders");
    brna.def_property_ui_icon(prop, ICON_FILE_FOLDER, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_blendid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter"), -2147483648);
    brna.def_property_ui_text(prop, "Filter Blender IDs", "Show .blend files items (objects, materials, etc.)");
    brna.def_property_ui_icon(prop, ICON_BLENDER, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "use_filter_asset_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), FILE_ASSETS_ONLY as i64);
    brna.def_property_ui_text(prop, "Only Assets", "Hide .blend files items that are not data-blocks with asset metadata");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "filter_id", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "FileSelectIDFilter");
    brna.def_property_pointer_funcs(prop, Some("rna_FileSelectParams_filter_id_get"), None, None, None);
    brna.def_property_ui_text(prop, "Filter ID Types", "Which ID types to show/hide, when browsing a library");
    prop = brna.def_property(srna, "filter_glob", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("filter_glob"));
    brna.def_property_ui_text(prop, "Extension Filter", "UNIX shell-like filename patterns matching, supports wildcards ('*') and list of patterns separated by ';'");
    brna.def_property_string_funcs(prop, None, None, Some("rna_FileSelectParams_filter_glob_set"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    prop = brna.def_property(srna, "filter_search", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("filter_search"));
    brna.def_property_ui_text(prop, "Name or Tag Filter", "Filter by name or tag, supports '*' wildcard");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    prop = brna.def_property(srna, "display_size", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("thumbnail_size"));
    brna.def_property_ui_text(prop, "Display Size", "Change the size of thumbnails");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    brna.def_property_int_default(prop, 96);
    brna.def_property_range(prop, 16.0, 256.0);
    brna.def_property_ui_range(prop, 24.0, 256.0, 1.0, 0);
    prop = brna.def_property(srna, "display_size_discrete", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("thumbnail_size"));
    brna.def_property_enum_items(prop, display_size_items);
    brna.def_property_ui_text(prop, "Display Size", "Change the size of thumbnails in discrete steps");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    prop = brna.def_property(srna, "list_display_size", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("list_thumbnail_size"));
    brna.def_property_ui_text(prop, "Display Size", "Change the size of thumbnails in list views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    brna.def_property_int_default(prop, 32);
    brna.def_property_range(prop, 16.0, 128.0);
    brna.def_property_ui_range(prop, 16.0, 128.0, 1.0, 0);
    prop = brna.def_property(srna, "list_column_size", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Columns Size", "The width of columns in horizontal list views");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    brna.def_property_int_default(prop, 32);
    brna.def_property_range(prop, 32.0, 750.0);
    brna.def_property_ui_range(prop, 32.0, 750.0, 1.0, 0);
}

fn rna_def_fileselect_asset_params(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FileAssetSelectParams", Some("FileSelectParams"));
    brna.def_struct_ui_text(srna, "Asset Select Parameters", "Settings for the file selection in Asset Browser mode");
    prop = rna_def_asset_library_ui_reference_common(brna, srna, "rna_FileAssetSelectParams_asset_library_get", "rna_FileAssetSelectParams_asset_library_set");
    brna.def_property_ui_text(prop, "Asset Library", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "catalog_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_FileAssetSelectParams_catalog_id_get"), Some("rna_FileAssetSelectParams_catalog_id_length"), Some("rna_FileAssetSelectParams_catalog_id_set"));
    brna.def_property_ui_text(prop, "Catalog UUID", "The UUID of the catalog shown in the browser");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "asset_catalog_visibility", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("asset_catalog_visibility"));
    brna.def_property_enum_items(prop, rna_enum_asset_catalog_visibility_items);
    brna.def_property_ui_text(prop, "Catalog Visibility", "Which assets to show based on catalog filter");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "filter_asset_id", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "FileAssetSelectIDFilter");
    brna.def_property_pointer_funcs(prop, Some("rna_FileAssetSelectParams_filter_id_get"), None, None, None);
    brna.def_property_ui_text(prop, "Filter Asset Types", "Which asset types to show/hide, when browsing an asset library");
    prop = brna.def_property(srna, "import_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_fileselect_params_asset_import_method_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_FileAssetSelectParams_import_method_itemf"));
    brna.def_property_ui_text(prop, "Import Method", "Determine how the asset will be imported");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_LIST, None);
    prop = brna.def_property(srna, "instance_collections_on_link", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("import_flags"), FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK as i64);
    brna.def_property_ui_text(prop, "Instance Collections on Linking", "Create instances for collections when linking, rather than adding them directly to the scene");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "asset_access", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_access_items);
    brna.def_property_ui_text(prop, "Asset Access", "Choose the visibility of online and offline assets");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    prop = brna.def_property(srna, "instance_collections_on_append", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("import_flags"), FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_APPEND as i64);
    brna.def_property_ui_text(prop, "Instance Collections on Appending", "Create instances for collections when appending, rather than adding them directly to the scene");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
}

fn rna_def_filemenu_entry(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FileBrowserFSMenuEntry", None);
    brna.def_struct_sdna(srna, "FSMenuEntry");
    brna.def_struct_ui_text(srna, "File Select Parameters", "File Select Parameters");
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_funcs(prop, Some("rna_FileBrowser_FSMenuEntry_path_get"), Some("rna_FileBrowser_FSMenuEntry_path_length"), Some("rna_FileBrowser_FSMenuEntry_path_set"));
    brna.def_property_ui_text(prop, "Path", "");
    brna.def_property_translation_context(prop, Some("File browser"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_FILENAME);
    brna.def_property_string_funcs(prop, Some("rna_FileBrowser_FSMenuEntry_name_get"), Some("rna_FileBrowser_FSMenuEntry_name_length"), Some("rna_FileBrowser_FSMenuEntry_name_set"));
    brna.def_property_editable_func(prop, Some("rna_FileBrowser_FSMenuEntry_name_get_editable"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "icon", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_FileBrowser_FSMenuEntry_icon_get"), Some("rna_FileBrowser_FSMenuEntry_icon_set"), None);
    brna.def_property_ui_text(prop, "Icon", "");
    prop = brna.def_property(srna, "use_save", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_FileBrowser_FSMenuEntry_use_save_get"), None);
    brna.def_property_ui_text(prop, "Save", "Whether this path is saved in bookmarks, or generated from OS");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_space_filebrowser(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceFileBrowser", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceFile");
    brna.def_struct_ui_text(srna, "Space File Browser", "File browser space data");
    rna_def_space_generic_show_region_toggles(brna, srna, ((1 << RGN_TYPE_TOOLS) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_TOOL_PROPS));
    prop = brna.def_property(srna, "browse_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_space_file_browse_mode_items);
    brna.def_property_ui_text(prop, "Browsing Mode", "Type of the File Editor view (regular file browsing or asset browsing)");
    brna.def_property_update(prop, 0, Some("rna_SpaceFileBrowser_browse_mode_update"));
    prop = brna.def_property(srna, "params", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "FileSelectParams");
    brna.def_property_pointer_funcs(prop, Some("rna_FileBrowser_params_get"), None, Some("rna_FileBrowser_params_typef"), None);
    brna.def_property_ui_text(prop, "Filebrowser Parameter", "Parameters and Settings for the Filebrowser");
    prop = brna.def_property(srna, "active_operator", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("op"));
    brna.def_property_ui_text(prop, "Active Operator", "");
    prop = brna.def_property(srna, "operator", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("op"));
    brna.def_property_ui_text(prop, "Active Operator", "");
    prop = brna.def_collection(srna, "system_folders", "FileBrowserFSMenuEntry", "System Folders", "System's folders (usually root, available hard drives, etc)");
    brna.def_property_collection_funcs(prop, Some("rna_FileBrowser_FSMenuSystem_data_begin"), Some("rna_FileBrowser_FSMenu_next"), Some("rna_FileBrowser_FSMenu_end"), Some("rna_FileBrowser_FSMenu_get"), Some("rna_FileBrowser_FSMenuSystem_data_length"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "system_folders_active", -1, -1, INT_MAX, "Active System Folder", "Index of active system folder (-1 if none)", -1, INT_MAX);
    brna.def_property_int_sdna(prop, None, Some("systemnr"));
    brna.def_property_int_funcs(prop, Some("rna_FileBrowser_FSMenuSystem_active_get"), Some("rna_FileBrowser_FSMenuSystem_active_set"), Some("rna_FileBrowser_FSMenuSystem_active_range"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, Some("rna_FileBrowser_FSMenu_active_update"));
    prop = brna.def_collection(srna, "system_bookmarks", "FileBrowserFSMenuEntry", "System Bookmarks", "System's bookmarks");
    brna.def_property_collection_funcs(prop, Some("rna_FileBrowser_FSMenuSystemBookmark_data_begin"), Some("rna_FileBrowser_FSMenu_next"), Some("rna_FileBrowser_FSMenu_end"), Some("rna_FileBrowser_FSMenu_get"), Some("rna_FileBrowser_FSMenuSystemBookmark_data_length"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "system_bookmarks_active", -1, -1, INT_MAX, "Active System Bookmark", "Index of active system bookmark (-1 if none)", -1, INT_MAX);
    brna.def_property_int_sdna(prop, None, Some("system_bookmarknr"));
    brna.def_property_int_funcs(prop, Some("rna_FileBrowser_FSMenuSystemBookmark_active_get"), Some("rna_FileBrowser_FSMenuSystemBookmark_active_set"), Some("rna_FileBrowser_FSMenuSystemBookmark_active_range"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, Some("rna_FileBrowser_FSMenu_active_update"));
    prop = brna.def_collection(srna, "bookmarks", "FileBrowserFSMenuEntry", "Bookmarks", "User's bookmarks");
    brna.def_property_collection_funcs(prop, Some("rna_FileBrowser_FSMenuBookmark_data_begin"), Some("rna_FileBrowser_FSMenu_next"), Some("rna_FileBrowser_FSMenu_end"), Some("rna_FileBrowser_FSMenu_get"), Some("rna_FileBrowser_FSMenuBookmark_data_length"), None, None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "bookmarks_active", -1, -1, INT_MAX, "Active Bookmark", "Index of active bookmark (-1 if none)", -1, INT_MAX);
    brna.def_property_int_sdna(prop, None, Some("bookmarknr"));
    brna.def_property_int_funcs(prop, Some("rna_FileBrowser_FSMenuBookmark_active_get"), Some("rna_FileBrowser_FSMenuBookmark_active_set"), Some("rna_FileBrowser_FSMenuBookmark_active_range"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, Some("rna_FileBrowser_FSMenu_active_update"));
    prop = brna.def_collection(srna, "recent_folders", "FileBrowserFSMenuEntry", "Recent Folders", "");
    brna.def_property_collection_funcs(prop, Some("rna_FileBrowser_FSMenuRecent_data_begin"), Some("rna_FileBrowser_FSMenu_next"), Some("rna_FileBrowser_FSMenu_end"), Some("rna_FileBrowser_FSMenu_get"), Some("rna_FileBrowser_FSMenuRecent_data_length"), None, None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "recent_folders_active", -1, -1, INT_MAX, "Active Recent Folder", "Index of active recent folder (-1 if none)", -1, INT_MAX);
    brna.def_property_int_sdna(prop, None, Some("recentnr"));
    brna.def_property_int_funcs(prop, Some("rna_FileBrowser_FSMenuRecent_active_get"), Some("rna_FileBrowser_FSMenuRecent_active_set"), Some("rna_FileBrowser_FSMenuRecent_active_range"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, Some("rna_FileBrowser_FSMenu_active_update"));
    api_space_filebrowser(brna, srna);
}

fn rna_def_space_info(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceInfo", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceInfo");
    brna.def_struct_ui_text(srna, "Space Info", "Info space data");
    prop = brna.def_property(srna, "show_report_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rpt_mask"), INFO_RPT_DEBUG as i64);
    brna.def_property_ui_text(prop, "Show Debug", "Display debug reporting info");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO_REPORT, None);
    prop = brna.def_property(srna, "show_report_info", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rpt_mask"), INFO_RPT_INFO as i64);
    brna.def_property_ui_text(prop, "Show Info", "Display general information");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO_REPORT, None);
    prop = brna.def_property(srna, "show_report_operator", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rpt_mask"), INFO_RPT_OP as i64);
    brna.def_property_ui_text(prop, "Show Operator", "Display the operator log");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO_REPORT, None);
    prop = brna.def_property(srna, "show_report_warning", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rpt_mask"), INFO_RPT_WARN as i64);
    brna.def_property_ui_text(prop, "Show Warn", "Display warnings");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO_REPORT, None);
    prop = brna.def_property(srna, "show_report_error", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("rpt_mask"), INFO_RPT_ERR as i64);
    brna.def_property_ui_text(prop, "Show Error", "Display error text");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO_REPORT, None);
}

fn rna_def_space_userpref(brna: &mut BlenderRna) {
    static filter_type_items: &[EnumPropertyItem] = &[
        item(0, "NAME", 0, "Name", "Filter based on the operator name"),
        item(1, "KEY", 0, "Key-Binding", "Filter based on key bindings"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpacePreferences", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceUserPref");
    brna.def_struct_ui_text(srna, "Space Preferences", "Blender preferences space data");
    rna_def_space_generic_show_region_toggles(brna, srna, 1 << RGN_TYPE_UI);
    prop = brna.def_property(srna, "filter_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("filter_type"));
    brna.def_property_enum_items(prop, filter_type_items);
    brna.def_property_ui_text(prop, "Filter Type", "Filter method");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "filter_text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("filter"));
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_ui_text(prop, "Filter", "Search term for filtering in the UI");
    prop = brna.def_property(srna, "tab_search_results", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_array(prop, 0);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceUserPref_tab_search_results_get"), None);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_SpaceUserPref_tab_search_results_getlength"));
    brna.def_property_ui_text(prop, "Tab Search Results", "Whether or not each visible tab has a search result");
    prop = brna.def_property(srna, "search_filter", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_SpaceUserPref_search_filter_get"), Some("rna_SpaceUserPref_search_filter_length"), Some("rna_SpaceUserPref_search_filter_set"));
    brna.def_property_editable_func(prop, Some("rna_SpaceUserPref_search_filter_editable"));
    brna.def_property_ui_text(prop, "Display Filter", "Live search filtering string");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, Some("rna_SpaceUserPref_search_filter_update"));
}

fn rna_def_node_tree_path(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeTreePath", None);
    brna.def_struct_sdna(srna, "bNodeTreePath");
    brna.def_struct_ui_text(srna, "Node Tree Path", "Element of the node space tree path");
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Node Tree", "Base node tree from context");
}

fn rna_def_space_node_path_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "SpaceNodeEditorPath");
    srna = brna.def_struct("SpaceNodeEditorPath", None);
    brna.def_struct_sdna(srna, "SpaceNode");
    brna.def_struct_ui_text(srna, "Space Node Editor Path", "History of node trees in the editor");
    prop = brna.def_property(srna, "to_string", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_SpaceNodeEditor_path_get"), Some("rna_SpaceNodeEditor_path_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_struct_ui_text(srna, "Path", "Get the node tree path as a string");
    brna.def_property_translation_context(prop, Some("File browser"));
    func = brna.def_function(srna, "clear", Some("rna_SpaceNodeEditor_path_clear"));
    brna.def_function_ui_description(func, "Reset the node tree path");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "start", Some("rna_SpaceNodeEditor_path_start"));
    brna.def_function_ui_description(func, "Set the root node tree");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "node_tree", "NodeTree", "Node Tree", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "append", Some("rna_SpaceNodeEditor_path_append"));
    brna.def_function_ui_description(func, "Append a node group tree to the path");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "node_tree", "NodeTree", "Node Tree", "Node tree to append to the node editor path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Group node linking to this node tree");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    func = brna.def_function(srna, "pop", Some("rna_SpaceNodeEditor_path_pop"));
    brna.def_function_ui_description(func, "Remove the last node tree from the path");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
}

fn rna_def_space_node_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static preview_shapes: &[EnumPropertyItem] = &[
        item(SN_OVERLAY_PREVIEW_FLAT, "FLAT", ICON_MESH_PLANE, "Flat", "Use the default flat previews"),
        item(SN_OVERLAY_PREVIEW_3D, "3D", ICON_SPHERE, "3D", "Use the material preview scene for the node previews"),
    ];
    srna = brna.def_struct("SpaceNodeOverlay", None);
    brna.def_struct_sdna(srna, "SpaceNode");
    brna.def_struct_nested(srna, "SpaceNodeEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceNodeOverlay_path"));
    brna.def_struct_ui_text(srna, "Overlay Settings", "Settings for display of overlays in the Node Editor");
    prop = brna.def_property(srna, "show_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_OVERLAYS as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Show Overlays", "Display overlays like colored or dashed wires");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_wire_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_WIRE_COLORS as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Show Wire Colors", "Color node links based on their connected sockets");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_reroute_auto_labels", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_REROUTE_AUTO_LABELS as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Show Reroute Auto Labels", "Label reroute nodes based on the label of connected reroute nodes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_timing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_TIMINGS as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Show Timing", "Display each node's last execution time");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_context_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_PATH as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Show Tree Path", "Display breadcrumbs for the editor's context");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_named_attributes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_NAMED_ATTRIBUTES as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Show Named Attributes", "Show when nodes are using named attributes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_previews", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_PREVIEWS as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Show Node Previews", "Display each node's preview if node is toggled");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "preview_shape", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("overlay.preview_shape"));
    brna.def_property_enum_items(prop, preview_shapes);
    brna.def_property_enum_default(prop, SN_OVERLAY_PREVIEW_FLAT);
    brna.def_property_ui_text(prop, "Preview Shape", "Preview shape used by the node previews");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_render_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_RENDER_REGION as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Render Region", "Display the region of the final render");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_text_info", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SN_OVERLAY_SHOW_TEXT_INFO as i64);
    brna.def_property_ui_text(prop, "Text Info", "Display overlay text");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "passepartout_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overlay.passepartout_alpha"));
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_ui_text(prop, "Passepartout Alpha", "Opacity of the darkened overlay outside the render region");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
}

fn rna_def_space_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static texture_id_type_items: &[EnumPropertyItem] = &[
        item(SNODE_TEX_WORLD, "WORLD", ICON_WORLD_DATA, "World", "Edit texture nodes from World"),
        item(SNODE_TEX_BRUSH, "BRUSH", ICON_BRUSH_DATA, "Brush", "Edit texture nodes from Brush"),
        item(SNODE_TEX_LINESTYLE, "LINESTYLE", ICON_LINE_DATA, "Line Style", "Edit texture nodes from Line Style"),
    ];
    static shader_type_items: &[EnumPropertyItem] = &[
        item(SNODE_SHADER_OBJECT, "OBJECT", ICON_OBJECT_DATA, "Object", "Edit shader nodes from Object"),
        item(SNODE_SHADER_WORLD, "WORLD", ICON_WORLD_DATA, "World", "Edit shader nodes from World"),
        item(SNODE_SHADER_LINESTYLE, "LINESTYLE", ICON_LINE_DATA, "Line Style", "Edit shader nodes from Line Style"),
    ];
    static backdrop_channels_items: &[EnumPropertyItem] = &[
        item(SNODE_USE_ALPHA, "COLOR_ALPHA", ICON_IMAGE_RGB_ALPHA, "Color & Alpha", "Display image with RGB colors and alpha transparency"),
        item(0, "COLOR", ICON_IMAGE_RGB, "Color", "Display image with RGB colors"),
        item(SNODE_SHOW_ALPHA, "ALPHA", ICON_IMAGE_ALPHA, "Alpha", "Display alpha transparency channel"),
        item(SNODE_SHOW_R, "RED", ICON_RGB_RED, "Red", ""),
        item(SNODE_SHOW_G, "GREEN", ICON_RGB_GREEN, "Green", ""),
        item(SNODE_SHOW_B, "BLUE", ICON_RGB_BLUE, "Blue", ""),
    ];
    static insert_ofs_dir_items: &[EnumPropertyItem] = &[
        item_opt(SNODE_INSERTOFS_DIR_RIGHT, "RIGHT", 0, Some("Right"), None),
        item_opt(SNODE_INSERTOFS_DIR_LEFT, "LEFT", 0, Some("Left"), None),
    ];
    srna = brna.def_struct("SpaceNodeEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceNode");
    brna.def_struct_ui_text(srna, "Space Node Editor", "Node editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, ((1 << RGN_TYPE_TOOLS) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_ASSET_SHELF));
    prop = brna.def_property(srna, "tree_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, Some("rna_SpaceNodeEditor_tree_type_get"), Some("rna_SpaceNodeEditor_tree_type_set"), Some("rna_SpaceNodeEditor_tree_type_itemf"));
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_ui_text(prop, "Tree Type", "Node tree type to display and edit");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "texture_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("texfrom"));
    brna.def_property_enum_items(prop, texture_id_type_items);
    brna.def_property_ui_text(prop, "Texture Type", "Type of data to take texture from");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "shader_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shaderfrom"));
    brna.def_property_enum_items(prop, shader_type_items);
    brna.def_property_ui_text(prop, "Shader Type", "Type of data to take shader from");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "node_tree_sub_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("node_tree_sub_type"));
    brna.def_property_enum_items(prop, rna_enum_dummy_NULL_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_SpaceNodeEditor_node_tree_sub_type_itemf"));
    brna.def_property_ui_text(prop, "Node Tree Sub-Type", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, Some("rna_SpaceNodeEditor_node_tree_sub_type_update"));
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "ID", "Data-block whose nodes are being edited");
    prop = brna.def_property(srna, "id_from", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("from"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "ID From", "Data-block from which the edited data-block is linked");
    prop = brna.def_property(srna, "path", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("treepath"), None);
    brna.def_property_struct_type(prop, "NodeTreePath");
    brna.def_property_ui_text(prop, "Node Tree Path", "Path from the data-block to the currently edited node tree");
    rna_def_space_node_path_api(brna, prop);
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_SpaceNodeEditor_node_tree_set"), None, Some("rna_SpaceNodeEditor_node_tree_poll"));
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Node Tree", "Base node tree from context");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, Some("rna_SpaceNodeEditor_node_tree_update"));
    prop = brna.def_property(srna, "edit_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("edittree"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Edit Tree", "Node tree being displayed and edited");
    prop = brna.def_property(srna, "pin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SNODE_PIN as i64);
    brna.def_property_ui_text(prop, "Pinned", "Use the pinned node tree");
    brna.def_property_ui_icon(prop, ICON_UNPINNED, 1);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, None);
    prop = brna.def_property(srna, "show_backdrop", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SNODE_BACKDRAW as i64);
    brna.def_property_ui_text(prop, "Backdrop", "Use active Viewer Node output as backdrop for compositing nodes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, Some("rna_SpaceNodeEditor_show_backdrop_update"));
    prop = brna.def_property(srna, "selected_node_group", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_SpaceNodeEditor_selected_node_group_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Selected Node Group", "Node group to edit");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE, Some("rna_SpaceNodeEditor_node_tree_update"));
    prop = brna.def_property(srna, "show_annotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SNODE_SHOW_GPENCIL as i64);
    brna.def_property_ui_text(prop, "Show Annotation", "Show annotations for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "backdrop_zoom", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("zoom"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.01, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Backdrop Zoom", "Backdrop zoom factor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "backdrop_offset", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("xof"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Backdrop Offset", "Backdrop offset");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "backdrop_channels", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, backdrop_channels_items);
    brna.def_property_ui_text(prop, "Display Channels", "Channels of the image to draw");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "cursor_location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_SpaceNodeEditor_cursor_location_get"), Some("rna_SpaceNodeEditor_cursor_location_set"), None);
    brna.def_property_ui_text(prop, "Cursor Location", "Location for adding new nodes");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "insert_offset_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("insert_ofs_dir"));
    brna.def_property_enum_items(prop, insert_ofs_dir_items);
    brna.def_property_ui_text(prop, "Auto-offset Direction", "Direction to offset nodes on insertion");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "show_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SNODE_GIZMO_HIDE as i64);
    brna.def_property_ui_text(prop, "Show Gizmo", "Show gizmos of all types");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "show_gizmo_active_node", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SNODE_GIZMO_HIDE_ACTIVE_NODE as i64);
    brna.def_property_ui_text(prop, "Active Node", "Context sensitive gizmo for the active node");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_NODE_VIEW, None);
    prop = brna.def_property(srna, "overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SpaceNodeOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceNode_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Overlay Settings", "Settings for display of overlays in the Node Editor");
    prop = brna.def_property(srna, "supports_previews", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SpaceNode_supports_previews"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Supports Previews", "Whether the node editor's type supports displaying node previews");
    rna_def_space_node_overlay(brna);
    api_space_node(brna, srna);
}

fn rna_def_space_clip_overlay(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpaceClipOverlay", None);
    brna.def_struct_sdna(srna, "SpaceClip");
    brna.def_struct_nested(srna, "SpaceClipEditor");
    brna.def_struct_path_func(srna, Some("rna_SpaceClipOverlay_path"));
    brna.def_struct_ui_text(srna, "Overlay Settings", "Settings for display of overlays in the Movie Clip editor");
    prop = brna.def_property(srna, "show_overlays", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SC_SHOW_OVERLAYS as i64);
    brna.def_property_ui_text(prop, "Show Overlays", "Display overlays like cursor and annotations");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay.flag"), SC_SHOW_CURSOR as i64);
    brna.def_property_ui_text(prop, "Show Overlays", "Display 2D cursor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
}

fn rna_def_space_clip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static view_items: &[EnumPropertyItem] = &[
        item(SC_VIEW_CLIP, "CLIP", ICON_SEQUENCE, "Clip", "Show editing clip preview"),
        item(SC_VIEW_GRAPH, "GRAPH", ICON_GRAPH, "Graph", "Show graph view for active element"),
        item(SC_VIEW_DOPESHEET, "DOPESHEET", ICON_ACTION, "Dope Sheet", "Dope Sheet view for tracking data"),
    ];
    static annotation_source_items: &[EnumPropertyItem] = &[
        item(SC_GPENCIL_SRC_CLIP, "CLIP", 0, "Clip", "Show annotation data-block which belongs to movie clip"),
        item(SC_GPENCIL_SRC_TRACK, "TRACK", 0, "Track", "Show annotation data-block which belongs to active track"),
    ];
    static pivot_items: &[EnumPropertyItem] = &[
        item(V3D_AROUND_CENTER_BOUNDS, "BOUNDING_BOX_CENTER", ICON_PIVOT_BOUNDBOX, "Bounding Box Center", "Pivot around bounding box center of selected object(s)"),
        item(V3D_AROUND_CURSOR, "CURSOR", ICON_PIVOT_CURSOR, "2D Cursor", "Pivot around the 2D cursor"),
        item(V3D_AROUND_LOCAL_ORIGINS, "INDIVIDUAL_ORIGINS", ICON_PIVOT_INDIVIDUAL, "Individual Origins", "Pivot around each object's own origin"),
        item(V3D_AROUND_CENTER_MEDIAN, "MEDIAN_POINT", ICON_PIVOT_MEDIAN, "Median Point", "Pivot around the median point of selected objects"),
    ];
    srna = brna.def_struct("SpaceClipEditor", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceClip");
    brna.def_struct_ui_text(srna, "Space Clip Editor", "Clip editor space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (((1 << RGN_TYPE_TOOLS) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_HUD)) | (1 << RGN_TYPE_CHANNELS));
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Movie Clip", "Movie clip displayed and edited in this space");
    brna.def_property_pointer_funcs(prop, None, Some("rna_SpaceClipEditor_clip_set"), None, None);
    brna.def_property_clear_flag(prop, PROP_ID_REFCOUNT);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "clip_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "MovieClipUser");
    brna.def_property_pointer_sdna(prop, None, Some("user"));
    brna.def_property_ui_text(prop, "Movie Clip User", "Parameters defining which frame of the movie clip is displayed");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    rna_def_space_mask_info(brna, srna, NC_SPACE | ND_SPACE_CLIP, "rna_SpaceClipEditor_mask_set");
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_clip_editor_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Editing context being displayed");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, Some("rna_SpaceClipEditor_clip_mode_update"));
    prop = brna.def_property(srna, "view", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("view"));
    brna.def_property_enum_items(prop, view_items);
    brna.def_property_ui_text(prop, "View", "Type of the clip editor view");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, Some("rna_SpaceClipEditor_view_type_update"));
    prop = brna.def_property(srna, "show_marker_pattern", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Show Marker Pattern", "Show pattern boundbox for markers");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_MARKER_PATTERN as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_marker_search", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Show Marker Search", "Show search boundbox for markers");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_MARKER_SEARCH as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "lock_selection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Lock to Selection", "Lock viewport to selected markers during playback");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_LOCK_SELECTION as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, Some("rna_SpaceClipEditor_lock_selection_update"));
    prop = brna.def_property(srna, "lock_time_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Lock to Time Cursor", "Lock curves view to time cursor during playback and tracking");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_LOCK_TIMECURSOR as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_track_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_TRACK_PATH as i64);
    brna.def_property_ui_text(prop, "Show Track Path", "Show path of how track moves");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "path_length", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("path_length"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Path Length", "Length of displaying path, in frames");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_tiny_markers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Show Tiny Markers", "Show markers in a more compact manner");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_TINY_MARKER as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_bundles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Show Bundles", "Show projection of 3D markers into footage");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_BUNDLES as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "use_mute_footage", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Mute Footage", "Mute footage and show black background instead");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_MUTE_FOOTAGE as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_disabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Show Disabled", "Show disabled tracks from the footage");
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SC_HIDE_DISABLED as i64);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_metadata", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_METADATA as i64);
    brna.def_property_ui_text(prop, "Show Metadata", "Show metadata of clip");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "scopes", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("scopes"));
    brna.def_property_struct_type(prop, "MovieClipScopes");
    brna.def_property_ui_text(prop, "Scopes", "Scopes to visualize movie clip statistics");
    prop = brna.def_property(srna, "show_names", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_NAMES as i64);
    brna.def_property_ui_text(prop, "Show Names", "Show track names and status");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_grid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_GRID as i64);
    brna.def_property_ui_text(prop, "Show Grid", "Show grid showing lens distortion");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_stable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_STABLE as i64);
    brna.def_property_ui_text(prop, "Show Stable", "Show stable footage in editor (if stabilization is enabled)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "use_manual_calibration", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_MANUAL_CALIBRATION as i64);
    brna.def_property_ui_text(prop, "Manual Calibration", "Use manual calibration helpers");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_annotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_ANNOTATION as i64);
    brna.def_property_ui_text(prop, "Show Annotation", "Show annotations for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_filters", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_FILTERS as i64);
    brna.def_property_ui_text(prop, "Show Filters", "Show filters for graph editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_graph_frames", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_GRAPH_FRAMES as i64);
    brna.def_property_ui_text(prop, "Show Frames", "Show curve for per-frame average error (camera motion should be solved first)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_graph_tracks_motion", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_GRAPH_TRACKS_MOTION as i64);
    brna.def_property_ui_text(prop, "Show Tracks Motion", "Display speed curves for the selected tracks");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_graph_tracks_error", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_GRAPH_TRACKS_ERROR as i64);
    brna.def_property_ui_text(prop, "Show Tracks Error", "Display the reprojection error curve for selected tracks");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_graph_only_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_GRAPH_SEL_ONLY as i64);
    brna.def_property_ui_text(prop, "Only Show Selected", "Only include channels relating to selected objects and data");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_graph_hidden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_GRAPH_HIDDEN as i64);
    brna.def_property_ui_text(prop, "Display Hidden", "Include channels from objects/bone that are not visible");
    brna.def_property_ui_icon(prop, ICON_GHOST_ENABLED, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_red_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("postproc_flag"), MovieClipPostprocFlag::DisableRed as i64);
    brna.def_property_ui_text(prop, "Show Red Channel", "Show red channel in the frame");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_green_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("postproc_flag"), MovieClipPostprocFlag::DisableGreen as i64);
    brna.def_property_ui_text(prop, "Show Green Channel", "Show green channel in the frame");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_blue_channel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("postproc_flag"), MovieClipPostprocFlag::DisableBlue as i64);
    brna.def_property_ui_text(prop, "Show Blue Channel", "Show blue channel in the frame");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "use_grayscale_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("postproc_flag"), MovieClipPostprocFlag::PreviewGray as i64);
    brna.def_property_ui_text(prop, "Grayscale", "Display frame in grayscale mode");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "show_seconds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SC_SHOW_SECONDS as i64);
    brna.def_property_ui_text(prop, "Use Timecode", "Show timing as a timecode instead of frames");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "annotation_source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpencil_src"));
    brna.def_property_enum_items(prop, annotation_source_items);
    brna.def_property_ui_text(prop, "Annotation Source", "Where the annotation comes from");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "cursor_location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("cursor"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "2D Cursor Location", "2D cursor location for this view");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "pivot_point", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("around"));
    brna.def_property_enum_items(prop, pivot_items);
    brna.def_property_ui_text(prop, "Pivot Point", "Pivot center for rotation/scaling");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SCLIP_GIZMO_HIDE as i64);
    brna.def_property_ui_text(prop, "Show Gizmo", "Show gizmos of all types");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "show_gizmo_navigate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gizmo_flag"), SCLIP_GIZMO_HIDE_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Navigate Gizmo", "Viewport navigation gizmo");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_CLIP, None);
    prop = brna.def_property(srna, "zoom_percentage", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_funcs(prop, Some("rna_SpaceClipEditor_zoom_percentage_get"), Some("rna_SpaceClipEditor_zoom_percentage_set"), None);
    brna.def_property_float_default(prop, 100.0);
    brna.def_property_range(prop, 0.4, 80000.0);
    brna.def_property_ui_range(prop, 25.0, 400.0, 100.0, 0);
    brna.def_property_ui_text(prop, "Zoom", "Zoom percentage");
    prop = brna.def_property(srna, "overlay", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SpaceClipOverlay");
    brna.def_property_pointer_funcs(prop, Some("rna_SpaceClip_overlay_get"), None, None, None);
    brna.def_property_ui_text(prop, "Overlay Settings", "Settings for display of overlays in the Movie Clip editor");
    rna_def_space_clip_overlay(brna);
}

fn rna_def_spreadsheet_column_id(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpreadsheetColumnID", None);
    brna.def_struct_sdna(srna, "SpreadsheetColumnID");
    brna.def_struct_ui_text(srna, "Spreadsheet Column ID", "Data used to identify a spreadsheet column");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Column Name", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
}

fn rna_def_spreadsheet_column(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static data_type_items: &[EnumPropertyItem] = &[
        item(SPREADSHEET_VALUE_TYPE_INT32, "INT32", ICON_NONE, "Integer", ""),
        item(SPREADSHEET_VALUE_TYPE_FLOAT, "FLOAT", ICON_NONE, "Float", ""),
        item(SPREADSHEET_VALUE_TYPE_BOOL, "BOOLEAN", ICON_NONE, "Boolean", ""),
        item(SPREADSHEET_VALUE_TYPE_INSTANCES, "INSTANCES", ICON_NONE, "Instances", ""),
    ];
    srna = brna.def_struct("SpreadsheetColumn", None);
    brna.def_struct_sdna(srna, "SpreadsheetColumn");
    brna.def_struct_ui_text(srna, "Spreadsheet Column", "Persistent data associated with a spreadsheet column");
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("data_type"));
    brna.def_property_enum_items(prop, data_type_items);
    brna.def_property_ui_text(prop, "Data Type", "The data type of the corresponding column visible in the spreadsheet");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    rna_def_spreadsheet_column_id(brna);
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SpreadsheetColumnID");
    brna.def_property_ui_text(prop, "ID", "Data used to identify the corresponding data from the data source");
}

fn rna_def_spreadsheet_table_id(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpreadsheetTableID", None);
    brna.def_struct_ui_text(srna, "Spreadsheet Table ID", "Data used to identify a spreadsheet table");
    brna.def_struct_refine_func(srna, Some("rna_SpreadsheetTableID_refine"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, spreadsheet_table_id_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Type", "The type of the table identifier");
}

fn rna_def_spreadsheet_table_id_geometry(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpreadsheetTableIDGeometry", Some("SpreadsheetTableID"));
    prop = brna.def_property(srna, "object_eval_state", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, spreadsheet_object_eval_state_items);
    brna.def_property_ui_text(prop, "Object Evaluation State", "");
    prop = brna.def_property(srna, "geometry_component_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_geometry_component_type_items);
    brna.def_property_ui_text(prop, "Geometry Component", "Part of the geometry to display data from");
    prop = brna.def_property(srna, "attribute_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_ui_text(prop, "Attribute Domain", "Attribute domain to display");
    prop = brna.def_property(srna, "geometry_item_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_geometry_item_type_items);
    brna.def_property_ui_text(prop, "Geometry Item Type", "Item Type");
    prop = brna.def_property(srna, "viewer_path", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Viewer Path", "Path to the data that is displayed");
    prop = brna.def_property(srna, "layer_index", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Layer Index", "Index of the Grease Pencil layer");
}

fn rna_def_spreadsheet_table(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_spreadsheet_table_id(brna);
    rna_def_spreadsheet_table_id_geometry(brna);
    rna_def_spreadsheet_column(brna);
    srna = brna.def_struct("SpreadsheetTable", None);
    brna.def_struct_ui_text(srna, "Spreadsheet Table", "Persistent data associated with a table");
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SpreadsheetTableID");
    brna.def_property_ui_text(prop, "ID", "Data used to identify the table");
    prop = brna.def_property(srna, "columns", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "SpreadsheetColumn");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_SpreadsheetTable_columns_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_iterator_SpreadsheetTable_columns_length"), None, None, None);
    brna.def_property_ui_text(prop, "Columns", "Columns within the table");
}

fn rna_def_spreadsheet_tables(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpreadsheetTables", None);
    brna.def_struct_sdna(srna, "SpaceSpreadsheet");
    brna.def_struct_ui_text(srna, "Spreadsheet Tables", "Active table and persisted state of previously displayed tables");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SpreadsheetTable");
    brna.def_property_pointer_funcs(prop, Some("rna_SpreadsheetTables_active_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Table", "");
}

fn rna_def_spreadsheet_row_filter(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static rule_operation_items: &[EnumPropertyItem] = &[
        item(SPREADSHEET_ROW_FILTER_EQUAL, "EQUAL", ICON_NONE, "Equal To", ""),
        item(SPREADSHEET_ROW_FILTER_GREATER, "GREATER", ICON_NONE, "Greater Than", ""),
        item(SPREADSHEET_ROW_FILTER_LESS, "LESS", ICON_NONE, "Less Than", ""),
    ];
    srna = brna.def_struct("SpreadsheetRowFilter", None);
    brna.def_struct_sdna(srna, "SpreadsheetRowFilter");
    brna.def_struct_ui_text(srna, "Spreadsheet Row Filter", "");
    prop = brna.def_property(srna, "enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SPREADSHEET_ROW_FILTER_ENABLED as i64);
    brna.def_property_ui_text(prop, "Enabled", "");
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_DEHLT, 1);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SPREADSHEET_ROW_FILTER_UI_EXPAND as i64);
    brna.def_property_ui_text(prop, "Show Expanded", "");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "column_name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Column Name", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "operation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rule_operation_items);
    brna.def_property_ui_text(prop, "Operation", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_float", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Float Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_float2", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "2D Vector Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_float3", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vector Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_float4", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "4D Vector Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_color", PROP_FLOAT, PROP_NONE);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Color Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_string", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Text Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Threshold", "How close float values need to be to be equal");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_int", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("value_int"));
    brna.def_property_ui_text(prop, "Integer Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_int8", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("value_int"));
    brna.def_property_range(prop, -128.0, 127.0);
    brna.def_property_ui_text(prop, "8-Bit Integer Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_int2", PROP_INT, PROP_NONE);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "2D Vector Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_int3", PROP_INT, PROP_NONE);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "3D Vector Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "value_boolean", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SPREADSHEET_ROW_FILTER_BOOL_VALUE as i64);
    brna.def_property_ui_text(prop, "Boolean Value", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
}

pub(crate) static viewer_path_elem_type_items: &[EnumPropertyItem] = &[
    item(VIEWER_PATH_ELEM_TYPE_ID, "ID", ICON_NONE, "ID", ""),
    item(VIEWER_PATH_ELEM_TYPE_MODIFIER, "MODIFIER", ICON_NONE, "Modifier", ""),
    item(VIEWER_PATH_ELEM_TYPE_GROUP_NODE, "GROUP_NODE", ICON_NONE, "Group Node", ""),
    item(VIEWER_PATH_ELEM_TYPE_SIMULATION_ZONE, "SIMULATION_ZONE", ICON_NONE, "Simulation Zone", ""),
    item(VIEWER_PATH_ELEM_TYPE_VIEWER_NODE, "VIEWER_NODE", ICON_NONE, "Viewer Node", ""),
    item(VIEWER_PATH_ELEM_TYPE_REPEAT_ZONE, "REPEAT_ZONE", ICON_NONE, "Repeat", ""),
    item(VIEWER_PATH_ELEM_TYPE_FOREACH_GEOMETRY_ELEMENT_ZONE, "FOREACH_GEOMETRY_ELEMENT_ZONE", ICON_NONE, "For Each Geometry Element", ""),
    item(VIEWER_PATH_ELEM_TYPE_EVALUATE_CLOSURE, "EVALUATE_CLOSURE", ICON_NONE, "EvaluateClosure", ""),
];

fn rna_def_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ViewerPathElem", None);
    brna.def_struct_ui_text(srna, "Viewer Path Element", "Element of a viewer path");
    brna.def_struct_refine_func(srna, Some("rna_viewer_path_elem_refine"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, viewer_path_elem_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of the path element");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "ui_name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "UI Name", "Name that can be displayed in the UI for this element");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_id_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("IDViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "ID", "");
}

fn rna_def_modifier_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ModifierViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "modifier_uid", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Modifier UID", "The persistent UID of the modifier");
}

fn rna_def_group_node_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GroupNodeViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Node ID", "");
}

fn rna_def_simulation_zone_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SimulationZoneViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "sim_output_node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Simulation Output Node ID", "");
}

fn rna_def_repeat_zone_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("RepeatZoneViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "repeat_output_node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Repeat Output Node ID", "");
}

fn rna_def_foreach_geometry_element_zone_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ForeachGeometryElementZoneViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "zone_output_node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Zone Output Node ID", "");
}

fn rna_def_evaluate_closure_node_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("EvaluateClosureNodeViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "evaluate_node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Evaluate Node ID", "");
    prop = brna.def_property(srna, "source_output_node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Closure Node ID", "");
    prop = brna.def_property(srna, "source_node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Source Tree", "");
}

fn rna_def_viewer_node_viewer_path_elem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ViewerNodeViewerPathElem", Some("ViewerPathElem"));
    prop = brna.def_property(srna, "node_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Node ID", "");
}

fn rna_def_viewer_path(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_viewer_path_elem(brna);
    rna_def_id_viewer_path_elem(brna);
    rna_def_modifier_viewer_path_elem(brna);
    rna_def_group_node_viewer_path_elem(brna);
    rna_def_simulation_zone_viewer_path_elem(brna);
    rna_def_repeat_zone_viewer_path_elem(brna);
    rna_def_foreach_geometry_element_zone_viewer_path_elem(brna);
    rna_def_evaluate_closure_node_viewer_path_elem(brna);
    rna_def_viewer_node_viewer_path_elem(brna);
    srna = brna.def_struct("ViewerPath", None);
    brna.def_struct_ui_text(srna, "Viewer Path", "Path to data that is viewed");
    prop = brna.def_property(srna, "path", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ViewerPathElem");
    brna.def_property_ui_text(prop, "Viewer Path", "");
}

fn rna_def_space_spreadsheet(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    rna_def_spreadsheet_table(brna);
    rna_def_spreadsheet_tables(brna);
    srna = brna.def_struct("SpaceSpreadsheet", Some("Space"));
    brna.def_struct_ui_text(srna, "Space Spreadsheet", "Spreadsheet space data");
    rna_def_space_generic_show_region_toggles(brna, srna, (((1 << RGN_TYPE_TOOLS) | (1 << RGN_TYPE_UI)) | (1 << RGN_TYPE_CHANNELS)) | (1 << RGN_TYPE_FOOTER));
    prop = brna.def_property(srna, "is_pinned", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SPREADSHEET_FLAG_PINNED as i64);
    brna.def_property_ui_text(prop, "Is Pinned", "Context path is pinned");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "show_internal_attributes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SPREADSHEET_FLAG_SHOW_INTERNAL_ATTRIBUTES as i64);
    brna.def_property_ui_text(prop, "Show Internal Attributes", "Display attributes with names starting with a period that are meant for internal use");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "use_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_flag"), SPREADSHEET_FILTER_ENABLE as i64);
    brna.def_property_ui_text(prop, "Use Filter", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "viewer_path", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("geometry_id.viewer_path"));
    brna.def_property_ui_text(prop, "Viewer Path", "Path to the data that is displayed in the spreadsheet");
    prop = brna.def_property(srna, "show_only_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_flag"), SPREADSHEET_FILTER_SELECTED_ONLY as i64);
    brna.def_property_ui_text(prop, "Show Only Selected", "Only include rows that correspond to selected elements");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, 0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "geometry_item_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("geometry_id.geometry_item_type"));
    brna.def_property_enum_items(prop, rna_enum_geometry_item_type_items);
    brna.def_property_ui_text(prop, "Geometry Item Type", "Item Type");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "geometry_component_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("geometry_id.geometry_component_type"));
    brna.def_property_enum_items(prop, rna_enum_geometry_component_type_items);
    brna.def_property_ui_text(prop, "Geometry Component", "Part of the geometry to display data from");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, Some("rna_SpaceSpreadsheet_geometry_component_type_update"));
    prop = brna.def_property(srna, "attribute_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("geometry_id.attribute_domain"));
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_SpaceSpreadsheet_attribute_domain_itemf"));
    brna.def_property_ui_text(prop, "Attribute Domain", "Attribute domain to display");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "object_eval_state", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("geometry_id.object_eval_state"));
    brna.def_property_enum_items(prop, spreadsheet_object_eval_state_items);
    brna.def_property_ui_text(prop, "Object Evaluation State", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
    prop = brna.def_property(srna, "tables", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "SpreadsheetTable");
    brna.def_property_srna(prop, "SpreadsheetTables");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_SpaceSpreadsheet_tables_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_iterator_SpaceSpreadsheet_tables_length"), None, None, None);
    brna.def_property_ui_text(prop, "Tables", "Persistent data for the tables shown in this spreadsheet editor");
    rna_def_spreadsheet_row_filter(brna);
    prop = brna.def_property(srna, "row_filters", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("row_filters"), None);
    brna.def_property_struct_type(prop, "SpreadsheetRowFilter");
    brna.def_property_ui_text(prop, "Row Filters", "Filters to remove rows from the displayed data");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SPREADSHEET, None);
}

fn rna_def_space_project(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("SpaceProject", Some("Space"));
    brna.def_struct_sdna(srna, "SpaceProject");
    brna.def_struct_ui_text(srna, "Space Project", "Project space data");
    rna_def_space_generic_show_region_toggles(brna, srna, 1 << RGN_TYPE_UI);
    let mut prop: PropId;
    prop = brna.def_property(srna, "active_section", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_region_panel_category_items);
    brna.def_property_enum_funcs(prop, Some("rna_SpaceProject_active_section_get"), Some("rna_SpaceProject_active_section_set"), Some("rna_SpaceProject_active_section_itemf"));
    brna.def_property_ui_text(prop, "Active Section", "Choose the category of options to display");
}

pub fn def_space(brna: &mut BlenderRna) {
    rna_def_space(brna);
    rna_def_viewer_path(brna);
    rna_def_space_image(brna);
    rna_def_space_sequencer(brna);
    rna_def_space_text(brna);
    rna_def_fileselect_entry(brna);
    rna_def_fileselect_params(brna);
    rna_def_fileselect_asset_params(brna);
    rna_def_fileselect_idfilter(brna);
    rna_def_fileselect_asset_idfilter(brna);
    rna_def_filemenu_entry(brna);
    rna_def_space_filebrowser(brna);
    rna_def_space_outliner(brna);
    rna_def_space_view3d(brna);
    rna_def_space_properties(brna);
    rna_def_space_dopesheet(brna);
    rna_def_space_graph(brna);
    rna_def_space_nla(brna);
    rna_def_space_console(brna);
    rna_def_console_line(brna);
    rna_def_space_info(brna);
    rna_def_space_userpref(brna);
    rna_def_node_tree_path(brna);
    rna_def_space_node(brna);
    rna_def_space_clip(brna);
    rna_def_space_spreadsheet(brna);
    rna_def_space_project(brna);
}

// By hand (tools/by_hand).

/// The tabs of the properties editor, each shown or hidden.
fn rna_def_visible_tabs(brna: &mut BlenderRna, srna: StructId) {
    let filter_items = [
        "show_properties_tool",
        "show_properties_render",
        "show_properties_output",
        "show_properties_scene",
        "show_properties_view_layer",
        "show_properties_compositor",
        "show_properties_world",
        "show_properties_collection",
        "show_properties_object",
        "show_properties_constraints",
        "show_properties_modifiers",
        "show_properties_data",
        "show_properties_bone",
        "show_properties_bone_constraints",
        "show_properties_material",
        "show_properties_texture",
        "show_properties_particles",
        "show_properties_physics",
        "show_properties_effects",
        "show_properties_strip",
        "show_properties_strip_modifier",
    ];
    for (name, item) in filter_items.into_iter().zip(buttons_context_items) {
        let prop = brna.def_property(srna, name, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("visible_tabs"), 1 << item.value);
        brna.def_property_ui_text(prop, item.name.clone().unwrap_or_default(), "");
        brna.def_property_update(
            prop,
            NC_SPACE | ND_SPACE_PROPERTIES,
            Some("rna_SpaceProperties_context_update"),
        );
    }
}

/// A filter for each kind of ID, then for the categories they are in.
fn rna_def_id_filters(brna: &mut BlenderRna, srna: StructId) {
    for item in rna_enum_id_type_filter_items.iter().chain(rna_enum_space_file_id_filter_categories) {
        let prop = brna.def_property(srna, item.identifier, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("filter_id"), item.flag);
        brna.def_property_ui_text(prop, item.name, item.description);
        brna.def_property_ui_icon(prop, item.icon, 0);
        brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    }
}

/// The same filters for assets; those only experiments make assets of are named so.
fn rna_def_asset_id_filters(brna: &mut BlenderRna, srna: StructId) {
    for item in rna_enum_id_type_filter_items {
        let is_experimental = i64::from(ED_ASSET_TYPE_IDS_NON_EXPERIMENTAL_FLAGS) & item.flag == 0;
        let identifier =
            if is_experimental { format!("experimental_{}", item.identifier).into() } else { Str::from(item.identifier) };
        let prop = brna.def_property(srna, identifier, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("filter_id"), item.flag);
        brna.def_property_ui_text(prop, item.name, item.description);
        brna.def_property_ui_icon(prop, item.icon, 0);
        brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    }
}
