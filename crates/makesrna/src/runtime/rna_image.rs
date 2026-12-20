// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_image.cc, and what it uses of
// source/blender/blenkernel/intern/image.cc (v5.3.1). What the pixels tell waits for imbuf.

//! Images.

use super::{chars, pointed, rna_screen::links};
use crate::consts::IMA_GEN_FLOAT;
use dna::{Image, ImagePackedFile, ImageTile, ImageView};
use rna::{DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// `BKE_image_get_tile` with tile 0: the first.
fn base_tile<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a ImageTile> {
    let main = r.main()?;
    main.dna(main.follow(p.dna()?.offset(offset_of!(Image, tiles)))?.ok_or(RnaError::NoData)?)
}

/// [`base_tile`], to write.
fn base_tile_mut<'a>(r: &'a mut Rna, p: &PointerRna) -> Res<&'a mut ImageTile> {
    let at = r.main()?.follow(p.dna()?.offset(offset_of!(Image, tiles)))?.ok_or(RnaError::NoData)?;
    r.main_mut()?.dna_mut(at)
}

fn view_names(r: &Rna, image: DataPtr) -> Res<Vec<Vec<u8>>> {
    let views = links(r, image.offset(offset_of!(Image, views)))?;
    views.into_iter().map(|v| Ok(chars(&r.main()?.dna::<ImageView>(v)?.name))).collect()
}

/// `BKE_image_is_multiview`.
fn is_multiview(names: &[Vec<u8>]) -> bool {
    names.len() > 1 || names.first().is_some_and(|n| !n.is_empty())
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Image_generated_width_get", Func::IntGet(|r, p| Ok(base_tile(r, p)?.gen_x))),
    ("rna_Image_generated_height_get", Func::IntGet(|r, p| Ok(base_tile(r, p)?.gen_y))),
    ("rna_Image_generated_type_get", Func::EnumGet(|r, p| Ok(i32::from(base_tile(r, p)?.gen_type)))),
    (
        "rna_Image_generated_float_get",
        Func::BoolGet(|r, p| Ok(i32::from(base_tile(r, p)?.gen_flag) & IMA_GEN_FLOAT != 0)),
    ),
    (
        "rna_Image_generated_color_get",
        Func::FloatArrayGet(|r, p, v| {
            for (to, from) in v.iter_mut().zip(base_tile(r, p)?.gen_color) {
                *to = from;
            }
            Ok(())
        }),
    ),
    (
        "rna_Image_generated_width_set",
        Func::IntSet(|r, p, v| {
            base_tile_mut(r, p)?.gen_x = v.clamp(1, 65536);
            Ok(())
        }),
    ),
    (
        "rna_Image_generated_height_set",
        Func::IntSet(|r, p, v| {
            base_tile_mut(r, p)?.gen_y = v.clamp(1, 65536);
            Ok(())
        }),
    ),
    (
        "rna_Image_generated_type_set",
        Func::EnumSet(|r, p, v| {
            base_tile_mut(r, p)?.gen_type = v as _;
            Ok(())
        }),
    ),
    (
        "rna_Image_generated_float_set",
        Func::BoolSet(|r, p, v| {
            let tile = base_tile_mut(r, p)?;
            let flag = i32::from(tile.gen_flag);
            tile.gen_flag = (if v { flag | IMA_GEN_FLOAT } else { flag & !IMA_GEN_FLOAT }) as _;
            Ok(())
        }),
    ),
    (
        "rna_Image_generated_color_set",
        Func::FloatArraySet(|r, p, v| {
            for (to, from) in base_tile_mut(r, p)?.gen_color.iter_mut().zip(v) {
                // `std::clamp`: not a number stays.
                *to = from.clamp(0.0, f32::MAX);
            }
            Ok(())
        }),
    ),
    ("rna_Image_is_multiview_get", Func::BoolGet(|r, p| Ok(is_multiview(&view_names(r, p.dna()?)?)))),
    (
        "rna_Image_is_stereo_3d_get",
        Func::BoolGet(|r, p| {
            let names = view_names(r, p.dna()?)?;
            Ok(is_multiview(&names) && [&b"left"[..], b"right"].iter().all(|side| names.iter().any(|n| n == side)))
        }),
    ),
    (
        "rna_Image_packed_file_get",
        Func::PointerGet(|r, p| match links(r, p.dna()?.offset(offset_of!(Image, packedfiles)))?.first() {
            Some(file) => pointed(r, p, file.offset(offset_of!(ImagePackedFile, packedfile)), "PackedFile"),
            None => Ok(PointerRna::default()),
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
