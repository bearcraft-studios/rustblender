// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_ID.cc (v5.3.1), the RNA_RUNTIME half: names,
// types and states; and BKE_id_rename of blenkernel/intern/lib_id.cc. Copying, marking as an asset and library overrides wait for
// blenkernel's IDs.

//! IDs.

use super::strncpy;
use crate::consts::{
    ID_FLAG_EMBEDDED_DATA, ID_FLAG_FAKEUSER, ID_FLAG_LINKED_AND_PACKED, ID_RECALC_GEOMETRY, ID_RECALC_SYNC_TO_EVAL,
    ID_TAG_COPIED_ON_EVAL, ID_TAG_LOCALIZED, ID_TAG_NO_MAIN, ID_TAG_RUNTIME, ID_TAG_TEMP_MAIN, OB_MBALL,
};
use blenkernel::main_namemap::{Listed, sorted_place, unique_name, valid_name};
use rna::{Data, DataPtr, Func, PROP_EDITABLE, PointerRna, Registry, Res, Rna, RnaError, rna_id_type_name};
use std::mem::offset_of;

fn id<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a dna::ID> {
    r.dna(p)
}

fn bytes(chars: &[u8]) -> Vec<u8> {
    chars.split(|&c| c == 0).next().unwrap_or(&[]).to_vec()
}

fn name_get(r: &Rna, p: &PointerRna) -> Res<Vec<u8>> {
    Ok(bytes(id(r, p)?.name.get(2..).unwrap_or(&[])))
}

/// `BKE_id_full_name_get`: the name, with its library's when it is linked.
fn name_full_get(r: &Rna, p: &PointerRna) -> Res<Vec<u8>> {
    let mut out = name_get(r, p)?;
    let lib = p.dna()?.offset(std::mem::offset_of!(dna::ID, lib));
    if let Some(lib) = r.main()?.follow(lib)? {
        let lib: &dna::ID = r.main()?.dna(lib)?;
        out.extend(b" [");
        out.extend(bytes(lib.name.get(2..).unwrap_or(&[])));
        out.push(b']');
    }
    Ok(out)
}

/// `BKE_idtype_idcode_to_name`.
fn type_name(code: [u8; 2]) -> &'static str {
    match &code {
        b"AC" => "Action",
        b"GD" => "Annotation",
        b"AR" => "Armature",
        b"BR" => "Brush",
        b"CF" => "CacheFile",
        b"CA" => "Camera",
        b"GR" => "Collection",
        b"CU" => "Curve",
        b"CV" => "Curves",
        b"GP" => "GreasePencil",
        b"IM" => "Image",
        b"KE" => "Key",
        b"LT" => "Lattice",
        b"LI" => "Library",
        b"LA" => "Light",
        b"LP" => "LightProbe",
        b"LS" => "FreestyleLineStyle",
        b"MS" => "Mask",
        b"MA" => "Material",
        b"MB" => "Metaball",
        b"ME" => "Mesh",
        b"MC" => "MovieClip",
        b"NT" => "NodeTree",
        b"OB" => "Object",
        b"PC" => "PaintCurve",
        b"PL" => "Palette",
        b"PA" => "ParticleSettings",
        b"PT" => "PointCloud",
        b"SC" => "Scene",
        b"SR" => "Screen",
        b"SO" => "Sound",
        b"SK" => "Speaker",
        b"TX" => "Text",
        b"TE" => "Texture",
        b"VF" => "Font",
        b"VO" => "Volume",
        b"WM" => "WindowManager",
        b"WS" => "WorkSpace",
        b"WO" => "World",
        _ => "",
    }
}

/// `BKE_id_rename` with `IDNewNameMode::RenameExistingNever`: `value`, or the nearest to it that is free.
fn name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let at = p.dna()?;
    if name_get(r, p)? == value {
        return Ok(());
    }
    let main = r.main()?;
    let own: &dna::ID = main.dna(at)?;
    let &[a, b, ..] = &own.name;
    let ids: Vec<DataPtr> = main.ids([a, b]).into_iter().filter(|i| *i != at).collect();
    let list: Vec<&dna::ID> = ids.iter().map(|i| main.dna(*i)).collect::<Res<_>>()?;
    let of_library = list.iter().filter(|i| i.lib == own.lib);
    let taken: Vec<Vec<u8>> = of_library.map(|i| bytes(i.name.get(2..).unwrap_or(&[]))).collect();
    let name =
        unique_name(&valid_name(value, type_name([a, b])), taken.iter().filter_map(|n| std::str::from_utf8(n).ok()));
    let is_metaball = &[a, b] == b"OB" && i32::from(main.dna::<dna::Object>(at)?.r#type) == OB_MBALL;
    let full: Vec<u8> = [a, b].into_iter().chain(name.bytes()).collect();
    let names: Vec<Vec<u8>> = list.iter().map(|i| bytes(&i.name)).collect();
    let listed: Vec<_> = list.iter().zip(&names).map(|(i, name)| Listed { lib: i.lib, name }).collect();
    // The order is by name; the only ID of a type stays where it is.
    let before = sorted_place(&listed, Listed { lib: own.lib, name: &full }, !own.lib.is_null());
    let before = ids.get(before).copied();
    let is_changed = bytes(&own.name) != full;
    if is_changed {
        strncpy(&mut r.main_mut()?.dna_mut::<dna::ID>(at)?.name, &full);
    }
    if !ids.is_empty() {
        r.main_mut()?.move_id(at, before);
    }
    if is_changed {
        r.id_tag_update(at, ID_RECALC_SYNC_TO_EVAL);
        if is_metaball {
            r.id_tag_update(at, ID_RECALC_GEOMETRY);
        }
    }
    Ok(())
}

fn is_outside_of_main(tag: i32) -> bool {
    tag & (ID_TAG_NO_MAIN | ID_TAG_TEMP_MAIN | ID_TAG_LOCALIZED | ID_TAG_COPIED_ON_EVAL) != 0
}

/// `BKE_previewimg_id_get`: the preview of the kinds of ID that have one.
fn preview_get(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let offset = match id(r, p)?.name.get(..2).unwrap_or(&[]) {
        b"OB" => offset_of!(dna::Object, preview),
        b"MA" => offset_of!(dna::Material, preview),
        b"TE" => offset_of!(dna::Tex, preview),
        b"WO" => offset_of!(dna::World, preview),
        b"LA" => offset_of!(dna::Light, preview),
        b"IM" => offset_of!(dna::Image, preview),
        b"BR" => offset_of!(dna::Brush, preview),
        b"GR" => offset_of!(dna::Collection, preview),
        b"SC" => offset_of!(dna::Scene, preview),
        b"SR" => offset_of!(dna::bScreen, preview),
        b"AC" => offset_of!(dna::bAction, preview),
        b"NT" => offset_of!(dna::bNodeTree, preview),
        _ => return Ok(PointerRna::default()),
    };
    let at = r.main()?.follow(p.dna()?.offset(offset))?;
    r.pointer_create_with_parent(p, super::of_name(r, "ImagePreview")?, at.map_or(Data::Null, Data::Dna))
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_ID_refine",
        Func::StructRefine(|r, p| {
            let name = rna_id_type_name(&id(r, p)?.name).ok_or(RnaError::WrongType)?;
            super::of_name(r, name)
        }),
    ),
    ("rna_PropertyGroup_refine", Func::StructRefine(|_, p| p.type_.ok_or(RnaError::NoData))),
    (
        "rna_ID_name_editable",
        Func::Editable(|r, p| {
            let id: &dna::ID = r.dna(p)?;
            if !id.lib.is_null() {
                let packed = i32::from(id.flag) & ID_FLAG_LINKED_AND_PACKED != 0;
                let linked = "Linked data-blocks cannot be renamed";
                return Ok((0, Some(if packed { "Packed data-blocks cannot be renamed" } else { linked })));
            }
            // `BKE_id_is_in_global_main`: the node trees, master collections and the like inside of
            // other IDs are in no list of `Main`.
            if i32::from(id.flag) & ID_FLAG_EMBEDDED_DATA != 0 {
                return Ok((0, Some("Data-blocks not in global Main data-base cannot be renamed")));
            }
            // `BKE_vfont_is_builtin`.
            let builtin = id.name.starts_with(b"VF") && super::chars(&r.dna::<dna::VFont>(p)?.filepath) == b"<builtin>";
            Ok(if builtin { (0, Some("Built-in fonts cannot be renamed")) } else { (rna::PROP_EDITABLE, None) })
        }),
    ),
    ("rna_IDPreview_get", Func::PointerGet(preview_get)),
    ("rna_ID_name_get", Func::StringGet(name_get)),
    ("rna_ID_name_set", Func::StringSet(name_set)),
    (
        // `ID_IS_EDITABLE`: linked data is not, but for some kinds in a library opened for it.
        "rna_ID_is_editable_get",
        Func::BoolGet(|r, p| {
            if id(r, p)?.lib.is_null() { Ok(true) } else { Err(RnaError::NotPorted("ID_IS_EDITABLE".into())) }
        }),
    ),
    ("rna_ID_deephash_get", Func::StringGet(|r, p| Ok(id(r, p)?.deep_hash.data.to_vec()))),
    ("rna_ID_name_full_get", Func::StringGet(name_full_get)),
    (
        "rna_ID_type_get",
        Func::EnumGet(|r, p| {
            let name = &id(r, p)?.name;
            Ok(name.get(..2).and_then(|c| c.try_into().ok()).map_or(0, |c| i32::from(i16::from_le_bytes(c))))
        }),
    ),
    // Data read from files is never an evaluated copy: it is its own original.
    ("rna_ID_is_evaluated_get", Func::BoolGet(|r, p| Ok(id(r, p)?.tag & ID_TAG_COPIED_ON_EVAL != 0))),
    (
        "rna_ID_original_get",
        Func::PointerGet(|r, p| match (&p.data, id(r, p)?.tag & ID_TAG_COPIED_ON_EVAL) {
            (Data::Dna(at), 0) => r.id_pointer_create(*at),
            _ => Err(RnaError::NotPorted("DEG_get_original".into())),
        }),
    ),
    (
        "rna_ID_extra_user_set",
        Func::BoolSet(|r, p, v| {
            // `id_us_ensure_real`, `id_us_clear_real`.
            const ID_TAG_EXTRAUSER: i32 = 1 << 4;
            const ID_TAG_EXTRAUSER_SET: i32 = 1 << 5;
            let id: &mut dna::ID = r.main_mut()?.dna_mut(p.dna()?)?;
            let limit = i32::from(id.flag & ID_FLAG_FAKEUSER as i16 != 0);
            if v {
                id.tag |= ID_TAG_EXTRAUSER;
                if id.us <= limit {
                    id.us = limit + 1;
                    id.tag |= ID_TAG_EXTRAUSER_SET;
                }
            } else if id.tag & ID_TAG_EXTRAUSER != 0 {
                if id.tag & ID_TAG_EXTRAUSER_SET != 0 {
                    id.us -= 1;
                }
                id.tag &= !(ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET);
            }
            Ok(())
        }),
    ),
    (
        "rna_ID_fake_user_set",
        Func::BoolSet(|r, p, v| {
            // `id_fake_user_set`, `id_fake_user_clear`.
            let Data::Dna(at) = p.data else { return Err(RnaError::NoData) };
            let id: &mut dna::ID = r.main_mut()?.dna_mut(at)?;
            let fake = ID_FLAG_FAKEUSER as i16;
            match (v, id.flag & fake != 0) {
                (true, false) => {
                    id.flag |= fake;
                    r.id_us_plus(at)
                }
                (false, true) => {
                    id.flag &= !fake;
                    r.id_us_min(at)
                }
                _ => Ok(()),
            }
        }),
    ),
    (
        "rna_ID_is_runtime_get",
        Func::BoolGet(|r, p| {
            let tag = id(r, p)?.tag;
            Ok(is_outside_of_main(tag) || tag & ID_TAG_RUNTIME != 0)
        }),
    ),
    (
        "rna_ID_is_runtime_editable",
        Func::Editable(|r, p| {
            Ok(if is_outside_of_main(id(r, p)?.tag) {
                let why = "Cannot edit 'runtime' status of non-blendfile data-blocks, as they are by definition \
                           always runtime";
                (0, Some(why))
            } else {
                (PROP_EDITABLE, None)
            })
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
