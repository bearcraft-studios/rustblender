// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_main.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static rna_enum_ocio_config_source_items: &[EnumPropertyItem] = &[
    item(ColorManagedConfigSource::EnvBlenderOCIO, "BLENDER_OCIO", 0, "BLENDER_OCIO environment variable", "The BLENDER_OCIO environment variable"),
    item(ColorManagedConfigSource::EnvOCIO, "OCIO", 0, "OCIO environment variable", "The OCIO environment variable"),
    item(ColorManagedConfigSource::Project, "PROJECT", 0, "Project", "The active project's OpenColorIO configuration setting"),
    item(ColorManagedConfigSource::Blender, "BLENDER", 0, "Blender", "The OpenColorIO configuration bundled with Blender"),
    item(ColorManagedConfigSource::Fallback, "FALLBACK", 0, "Fallback", "The built-in fallback configuration, if loading other configurations failed"),
];

fn rna_def_main_colorspace(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BlendFileColorspace", None);
    brna.def_struct_ui_text(srna, "Blend-File Color Space", "Information about the color space used for data-blocks in a blend file");
    prop = brna.def_property(srna, "working_space", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_dummy_NULL_items);
    brna.def_property_ui_text(prop, "Working Space", "Color space used for all scene linear colors in this file, and for compositing, shader and geometry nodes processing");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_enum_funcs(prop, Some("rna_MainColorspace_working_space_get"), None, Some("rna_MainColorspace_working_space_itemf"));
    prop = brna.def_property(srna, "working_space_interop_id", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Working Space Interop ID", "Unique identifier for common color spaces, as defined by the Color Interop Forum. May be empty if there is no interop ID for the working space. Common values are lin_rec709_scene, lin_rec2020_scene and lin_ap1_scene (for ACEScg)");
    brna.def_property_string_funcs(prop, Some("rna_MainColorspace_working_space_interop_id_get"), Some("rna_MainColorspace_working_space_interop_id_length"), None);
    prop = brna.def_property(srna, "is_missing_opencolorio_config", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_MainColorspace_is_missing_opencolorio_config_get"), None);
    brna.def_property_ui_text(prop, "Missing OpenColorIO Configuration", "A color space, view or display was not found, which likely means the OpenColorIO config used to create this blend file is missing");
    prop = brna.def_property(srna, "is_failed_opencolorio_config", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_MainColorspace_is_failed_opencolorio_config_get"), None);
    brna.def_property_ui_text(prop, "Failed OpenColorIO Configuration", "The requested OpenColorIO config failed to load");
    prop = brna.def_property(srna, "ocio_config_path", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_MainColorspace_ocio_config_path_get"), Some("rna_MainColorspace_ocio_config_path_length"), None);
    brna.def_property_ui_text(prop, "OpenColorIO Configuration", "File path or URI of the OpenColorIO configuration currently in use");
    prop = brna.def_property(srna, "ocio_config_source", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_ocio_config_source_items);
    brna.def_property_enum_funcs(prop, Some("rna_MainColorspace_ocio_config_source_get"), None, None);
    brna.def_property_ui_text(prop, "OpenColorIO Configuration Source", "Where the OpenColorIO configuration came from");
}

pub fn def_main(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static lists: &[MainCollectionDef] = &[
        MainCollectionDef { identifier: "cameras", type_: "Camera", iter_begin: "rna_Main_cameras_begin", name: "Cameras", description: "Camera data-blocks", func: Some(def_main_cameras) },
        MainCollectionDef { identifier: "scenes", type_: "Scene", iter_begin: "rna_Main_scenes_begin", name: "Scenes", description: "Scene data-blocks", func: Some(def_main_scenes) },
        MainCollectionDef { identifier: "objects", type_: "Object", iter_begin: "rna_Main_objects_begin", name: "Objects", description: "Object data-blocks", func: Some(def_main_objects) },
        MainCollectionDef { identifier: "materials", type_: "Material", iter_begin: "rna_Main_materials_begin", name: "Materials", description: "Material data-blocks", func: Some(def_main_materials) },
        MainCollectionDef { identifier: "node_groups", type_: "NodeTree", iter_begin: "rna_Main_nodetrees_begin", name: "Node Groups", description: "Node group data-blocks", func: Some(def_main_node_groups) },
        MainCollectionDef { identifier: "meshes", type_: "Mesh", iter_begin: "rna_Main_meshes_begin", name: "Meshes", description: "Mesh data-blocks", func: Some(def_main_meshes) },
        MainCollectionDef { identifier: "lights", type_: "Light", iter_begin: "rna_Main_lights_begin", name: "Lights", description: "Light data-blocks", func: Some(def_main_lights) },
        MainCollectionDef { identifier: "libraries", type_: "Library", iter_begin: "rna_Main_libraries_begin", name: "Libraries", description: "Library data-blocks", func: Some(def_main_libraries) },
        MainCollectionDef { identifier: "screens", type_: "Screen", iter_begin: "rna_Main_screens_begin", name: "Screens", description: "Screen data-blocks", func: Some(def_main_screens) },
        MainCollectionDef { identifier: "window_managers", type_: "WindowManager", iter_begin: "rna_Main_wm_begin", name: "Window Managers", description: "Window manager data-blocks", func: Some(def_main_window_managers) },
        MainCollectionDef { identifier: "images", type_: "Image", iter_begin: "rna_Main_images_begin", name: "Images", description: "Image data-blocks", func: Some(def_main_images) },
        MainCollectionDef { identifier: "lattices", type_: "Lattice", iter_begin: "rna_Main_lattices_begin", name: "Lattices", description: "Lattice data-blocks", func: Some(def_main_lattices) },
        MainCollectionDef { identifier: "curves", type_: "Curve", iter_begin: "rna_Main_curves_begin", name: "Curves", description: "Curve data-blocks", func: Some(def_main_curves) },
        MainCollectionDef { identifier: "metaballs", type_: "MetaBall", iter_begin: "rna_Main_metaballs_begin", name: "Metaballs", description: "Metaball data-blocks", func: Some(def_main_metaballs) },
        MainCollectionDef { identifier: "fonts", type_: "VectorFont", iter_begin: "rna_Main_fonts_begin", name: "Vector Fonts", description: "Vector font data-blocks", func: Some(def_main_fonts) },
        MainCollectionDef { identifier: "textures", type_: "Texture", iter_begin: "rna_Main_textures_begin", name: "Textures", description: "Texture data-blocks", func: Some(def_main_textures) },
        MainCollectionDef { identifier: "brushes", type_: "Brush", iter_begin: "rna_Main_brushes_begin", name: "Brushes", description: "Brush data-blocks", func: Some(def_main_brushes) },
        MainCollectionDef { identifier: "worlds", type_: "World", iter_begin: "rna_Main_worlds_begin", name: "Worlds", description: "World data-blocks", func: Some(def_main_worlds) },
        MainCollectionDef { identifier: "collections", type_: "Collection", iter_begin: "rna_Main_collections_begin", name: "Collections", description: "Collection data-blocks", func: Some(def_main_collections) },
        MainCollectionDef { identifier: "shape_keys", type_: "Key", iter_begin: "rna_Main_shapekeys_begin", name: "Shape Keys", description: "Shape Key data-blocks", func: None },
        MainCollectionDef { identifier: "texts", type_: "Text", iter_begin: "rna_Main_texts_begin", name: "Texts", description: "Text data-blocks", func: Some(def_main_texts) },
        MainCollectionDef { identifier: "speakers", type_: "Speaker", iter_begin: "rna_Main_speakers_begin", name: "Speakers", description: "Speaker data-blocks", func: Some(def_main_speakers) },
        MainCollectionDef { identifier: "sounds", type_: "Sound", iter_begin: "rna_Main_sounds_begin", name: "Sounds", description: "Sound data-blocks", func: Some(def_main_sounds) },
        MainCollectionDef { identifier: "armatures", type_: "Armature", iter_begin: "rna_Main_armatures_begin", name: "Armatures", description: "Armature data-blocks", func: Some(def_main_armatures) },
        MainCollectionDef { identifier: "actions", type_: "Action", iter_begin: "rna_Main_actions_begin", name: "Actions", description: "Action data-blocks", func: Some(def_main_actions) },
        MainCollectionDef { identifier: "particles", type_: "ParticleSettings", iter_begin: "rna_Main_particles_begin", name: "Particles", description: "Particle data-blocks", func: Some(def_main_particles) },
        MainCollectionDef { identifier: "palettes", type_: "Palette", iter_begin: "rna_Main_palettes_begin", name: "Palettes", description: "Palette data-blocks", func: Some(def_main_palettes) },
        MainCollectionDef { identifier: "annotations", type_: "Annotation", iter_begin: "rna_Main_gpencils_begin", name: "Annotation", description: "Annotation data-blocks (legacy Grease Pencil)", func: Some(def_main_annotations) },
        MainCollectionDef { identifier: "grease_pencils", type_: "GreasePencil", iter_begin: "rna_Main_grease_pencils_begin", name: "Grease Pencil", description: "Grease Pencil data-blocks", func: Some(def_main_grease_pencil) },
        MainCollectionDef { identifier: "movieclips", type_: "MovieClip", iter_begin: "rna_Main_movieclips_begin", name: "Movie Clips", description: "Movie Clip data-blocks", func: Some(def_main_movieclips) },
        MainCollectionDef { identifier: "masks", type_: "Mask", iter_begin: "rna_Main_masks_begin", name: "Masks", description: "Masks data-blocks", func: Some(def_main_masks) },
        MainCollectionDef { identifier: "linestyles", type_: "FreestyleLineStyle", iter_begin: "rna_Main_linestyles_begin", name: "Line Styles", description: "Line Style data-blocks", func: Some(def_main_linestyles) },
        MainCollectionDef { identifier: "cache_files", type_: "CacheFile", iter_begin: "rna_Main_cachefiles_begin", name: "Cache Files", description: "Cache Files data-blocks", func: Some(def_main_cachefiles) },
        MainCollectionDef { identifier: "paint_curves", type_: "PaintCurve", iter_begin: "rna_Main_paintcurves_begin", name: "Paint Curves", description: "Paint Curves data-blocks", func: Some(def_main_paintcurves) },
        MainCollectionDef { identifier: "workspaces", type_: "WorkSpace", iter_begin: "rna_Main_workspaces_begin", name: "Workspaces", description: "Workspace data-blocks", func: Some(def_main_workspaces) },
        MainCollectionDef { identifier: "lightprobes", type_: "LightProbe", iter_begin: "rna_Main_lightprobes_begin", name: "Light Probes", description: "Light Probe data-blocks", func: Some(def_main_lightprobes) },
        MainCollectionDef { identifier: "hair_curves", type_: "Curves", iter_begin: "rna_Main_hair_curves_begin", name: "Hair Curves", description: "Hair curve data-blocks", func: Some(def_main_hair_curves) },
        MainCollectionDef { identifier: "pointclouds", type_: "PointCloud", iter_begin: "rna_Main_pointclouds_begin", name: "Point Clouds", description: "Point cloud data-blocks", func: Some(def_main_pointclouds) },
        MainCollectionDef { identifier: "volumes", type_: "Volume", iter_begin: "rna_Main_volumes_begin", name: "Volumes", description: "Volume data-blocks", func: Some(def_main_volumes) },
    ];
    let mut i: i32;
    srna = brna.def_struct("BlendData", None);
    brna.def_struct_ui_text(srna, "Blend-File Data", "Main data structure representing a .blend file and all its data-blocks");
    brna.def_struct_ui_icon(srna, ICON_BLENDER);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_string_funcs(prop, Some("rna_Main_filepath_get"), Some("rna_Main_filepath_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Filename", "Path to the .blend file");
    prop = brna.def_property(srna, "is_dirty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Main_is_dirty_get"), None);
    brna.def_property_ui_text(prop, "File Has Unsaved Changes", "Have recent edits been saved to disk");
    prop = brna.def_property(srna, "is_saved", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Main_is_saved_get"), None);
    brna.def_property_ui_text(prop, "File is Saved", "Has the current session been saved to disk as a .blend file");
    prop = brna.def_property(srna, "use_autopack", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Main_use_autopack_get"), Some("rna_Main_use_autopack_set"));
    brna.def_property_ui_text(prop, "Use Auto-Pack", "Automatically pack all external data into .blend file");
    prop = brna.def_int_vector(srna, "version", 3, NO_INTS, 0, INT_MAX, "Version", "File format version the .blend file was saved with", 0, INT_MAX);
    brna.def_property_int_funcs(prop, Some("rna_Main_version_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_THICK_WRAP);
    for it in lists {
        prop = brna.def_property(srna, it.identifier, PROP_COLLECTION, PROP_NONE);
        brna.def_property_struct_type(prop, it.type_);
        brna.def_property_collection_funcs(prop, Some(it.iter_begin), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
        brna.def_property_ui_text(prop, it.name, it.description);
        let func = it.func;
        if let Some(func) = func {
            func(brna, prop);
        }
    }
    rna_def_main_colorspace(brna);
    prop = brna.def_property(srna, "colorspace", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "BlendFileColorspace");
    brna.def_property_pointer_funcs(prop, Some("rna_Main_colorspace_get"), None, None, None);
    brna.def_property_ui_text(prop, "Color Space", "Information about the color space used for data-blocks in a blend file");
    prop = brna.def_property(srna, "all_ids", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_BlendData_all_ids_begin"), Some("rna_iterator_BlendData_all_ids_next"), Some("rna_iterator_BlendData_all_ids_end"), Some("rna_iterator_BlendData_all_ids_get"), Some("rna_iterator_BlendData_all_ids_length"), None, None, None);
    brna.def_property_ui_text(prop, "All Data-Blocks", "Read-only list of all IDs listed in Blender data-base. Warning: Order is not guaranteed and should be considered an internal implementation detail");
    prop = brna.def_property(srna, "project", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "BlenderProject");
    brna.def_property_pointer_funcs(prop, Some("rna_Main_blender_project_get"), None, None, None);
    brna.def_property_ui_text(prop, "Project", "The currently active Blender project, if any");
    brna.def_property_translation_context(prop, Some("Preferences"));
    api_main(brna, srna);
}
