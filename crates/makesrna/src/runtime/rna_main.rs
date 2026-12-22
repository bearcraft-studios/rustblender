// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_main.cc (v5.3.1).

//! The lists of `bpy.data`.

use rna::{CollectionPropertyIterator, Func, PointerRna, Registry, Res, Rna};

/// `RNA_MAIN_LISTBASE_FUNCS_DEF`.
fn ids(r: &Rna, iter: &mut CollectionPropertyIterator, code: [u8; 2]) -> Res<()> {
    let items: Res<Vec<PointerRna>> = r.main()?.ids(code).into_iter().map(|id| r.id_pointer_create(id)).collect();
    super::gathered(iter, items?);
    Ok(())
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Main_actions_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"AC"))),
    ("rna_Main_armatures_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"AR"))),
    ("rna_Main_brushes_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"BR"))),
    ("rna_Main_cachefiles_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"CF"))),
    ("rna_Main_cameras_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"CA"))),
    ("rna_Main_collections_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"GR"))),
    ("rna_Main_curves_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"CU"))),
    ("rna_Main_fonts_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"VF"))),
    ("rna_Main_gpencils_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"GD"))),
    ("rna_Main_grease_pencils_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"GP"))),
    ("rna_Main_hair_curves_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"CV"))),
    ("rna_Main_images_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"IM"))),
    ("rna_Main_lattices_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"LT"))),
    ("rna_Main_libraries_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"LI"))),
    ("rna_Main_lightprobes_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"LP"))),
    ("rna_Main_lights_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"LA"))),
    ("rna_Main_linestyles_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"LS"))),
    ("rna_Main_masks_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"MS"))),
    ("rna_Main_materials_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"MA"))),
    ("rna_Main_meshes_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"ME"))),
    ("rna_Main_metaballs_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"MB"))),
    ("rna_Main_movieclips_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"MC"))),
    ("rna_Main_nodetrees_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"NT"))),
    ("rna_Main_objects_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"OB"))),
    ("rna_Main_paintcurves_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"PC"))),
    ("rna_Main_palettes_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"PL"))),
    ("rna_Main_particles_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"PA"))),
    ("rna_Main_pointclouds_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"PT"))),
    ("rna_Main_scenes_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"SC"))),
    ("rna_Main_screens_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"SR"))),
    ("rna_Main_shapekeys_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"KE"))),
    ("rna_Main_sounds_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"SO"))),
    ("rna_Main_speakers_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"SK"))),
    ("rna_Main_texts_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"TX"))),
    ("rna_Main_textures_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"TE"))),
    ("rna_Main_volumes_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"VO"))),
    ("rna_Main_wm_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"WM"))),
    ("rna_Main_workspaces_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"WS"))),
    ("rna_Main_worlds_begin", Func::CollectionBegin(|r, iter, _| ids(r, iter, *b"WO"))),
];

pub(super) fn register(r: &mut Registry) {
    r.add(FUNCS);
}
