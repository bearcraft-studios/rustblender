// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_brush.cc and what it uses of
// source/blender/blenkernel/intern/brush.cc (v5.3.1), the RNA_RUNTIME half.

//! Brushes: the menus that depend on what is painted, and the two sizes that follow each other.

use super::items as tables;
use super::rna_space::{PaintMode, paint_mode};
use crate::consts::*;
use crate::define::{
    rna_brush::rna_enum_brush_texture_slot_map_all_mode_items, rna_rna::rna_enum_dummy_DEFAULT_items as NO_CHOICE,
};
use dna::Brush;
use rna::{EnumPropertyItem, Func, PointerRna, PropId, Registry, Res, Rna, item};
use std::borrow::Cow;
use std::mem::offset_of;

type Items = Cow<'static, [EnumPropertyItem]>;

static SMOOTH: &[EnumPropertyItem] = &[
    item(0, "SMOOTH", ICON_ADD, "Smooth", "Smooth the surface"),
    item(BRUSH_DIR_IN, "ENHANCE_DETAILS", ICON_REMOVE, "Enhance Details", "Enhance the surface detail"),
];
static PINCH_MAGNIFY: &[EnumPropertyItem] = &[
    item(BRUSH_DIR_IN, "MAGNIFY", ICON_ADD, "Magnify", "Subtract effect of brush"),
    item(0, "PINCH", ICON_REMOVE, "Pinch", "Add effect of brush"),
];
static INFLATE: &[EnumPropertyItem] = &[
    item(0, "INFLATE", ICON_ADD, "Inflate", "Add effect of brush"),
    item(BRUSH_DIR_IN, "DEFLATE", ICON_REMOVE, "Deflate", "Subtract effect of brush"),
];
static SOFTEN: &[EnumPropertyItem] = &[
    item(BRUSH_DIR_IN, "SHARPEN", ICON_ADD, "Sharpen", "Sharpen effect of brush"),
    item(0, "SOFTEN", ICON_REMOVE, "Soften", "Blur effect of brush"),
];
static PINCH: &[EnumPropertyItem] = &[
    item(0, "ADD", ICON_ADD, "Pinch", "Add effect of brush"),
    item(BRUSH_DIR_IN, "SUBTRACT", ICON_REMOVE, "Inflate", "Subtract effect of brush"),
];
static TWIST: &[EnumPropertyItem] = &[
    item(0, "ADD", ICON_ADD, "Counter-Clockwise", "Add effect of brush"),
    item(BRUSH_DIR_IN, "SUBTRACT", ICON_REMOVE, "Clockwise", "Subtract effect of brush"),
];

/// `rna_Brush_direction_itemf`: what a brush's two directions are called, if it has two.
fn directions(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let b: &Brush = r.dna(p)?;
    let both = tables::prop_direction_items;
    Ok(Cow::Borrowed(match paint_mode(r)? {
        PaintMode::Sculpt => match i32::from(b.sculpt_brush_type as u8) {
            SCULPT_BRUSH_TYPE_DRAW
            | SCULPT_BRUSH_TYPE_DRAW_SHARP
            | SCULPT_BRUSH_TYPE_CREASE
            | SCULPT_BRUSH_TYPE_BLOB
            | SCULPT_BRUSH_TYPE_LAYER
            | SCULPT_BRUSH_TYPE_CLAY
            | SCULPT_BRUSH_TYPE_CLAY_STRIPS
            | SCULPT_BRUSH_TYPE_PLANE
            | SCULPT_BRUSH_TYPE_SCENE_PROJECT => both,
            SCULPT_BRUSH_TYPE_SMOOTH => SMOOTH,
            SCULPT_BRUSH_TYPE_MASK if b.mask_tool as i32 == BRUSH_MASK_DRAW => both,
            SCULPT_BRUSH_TYPE_PINCH => PINCH_MAGNIFY,
            SCULPT_BRUSH_TYPE_INFLATE => INFLATE,
            _ => NO_CHOICE,
        },
        PaintMode::Texture2D | PaintMode::Texture3D
            if i32::from(b.image_brush_type as u8) == IMAGE_PAINT_BRUSH_TYPE_SOFTEN =>
        {
            SOFTEN
        }
        PaintMode::SculptCurves => match i32::from(b.curves_sculpt_brush_type as u8) {
            CURVES_SCULPT_BRUSH_TYPE_GROW_SHRINK
            | CURVES_SCULPT_BRUSH_TYPE_SELECTION_PAINT
            | CURVES_SCULPT_BRUSH_TYPE_PINCH => both,
            _ => NO_CHOICE,
        },
        PaintMode::SculptGPencil => match i32::from(b.gpencil_sculpt_brush_type as u8) {
            GPSCULPT_BRUSH_TYPE_THICKNESS | GPSCULPT_BRUSH_TYPE_STRENGTH => both,
            GPSCULPT_BRUSH_TYPE_TWIST => TWIST,
            GPSCULPT_BRUSH_TYPE_PINCH => PINCH,
            _ => NO_CHOICE,
        },
        PaintMode::WeightGPencil if i32::from(b.gpencil_weight_brush_type as u8) == GPWEIGHT_BRUSH_TYPE_DRAW => both,
        _ => NO_CHOICE,
    }))
}

/// `rna_Brush_stroke_itemf`.
fn strokes(r: &Rna, _: &PointerRna, _: PropId) -> Res<Items> {
    static STROKES: &[EnumPropertyItem] = &[
        item(BRUSH_STROKE_DOTS, "DOTS", 0, "Dots", "Apply paint on each mouse move step"),
        item(BRUSH_STROKE_SPACE, "SPACE", 0, "Space", "Limit brush application to the distance specified by spacing"),
        item(
            BRUSH_STROKE_AIRBRUSH,
            "AIRBRUSH",
            0,
            "Airbrush",
            "Keep applying paint effect while holding mouse (spray)",
        ),
        item(BRUSH_STROKE_LINE, "LINE", 0, "Line", "Draw a line with dabs separated according to spacing"),
        item(
            BRUSH_STROKE_CURVE,
            "CURVE",
            0,
            "Curve",
            "Define the stroke curve with a B\u{e9}zier curve. Dabs are separated according to spacing.",
        ),
    ];
    Ok(Cow::Borrowed(match paint_mode(r)? {
        PaintMode::Sculpt | PaintMode::Texture2D | PaintMode::Texture3D => tables::sculpt_stroke_method_items,
        _ => STROKES,
    }))
}

/// `rna_BrushTextureSlot_map_mode_itemf`.
fn map_modes(r: &Rna, _: &PointerRna, _: PropId) -> Res<Items> {
    static PAINT: &[EnumPropertyItem] = &[
        item(MTEX_MAP_MODE_VIEW, "VIEW_PLANE", 0, "View Plane", ""),
        item(MTEX_MAP_MODE_TILED, "TILED", 0, "Tiled", ""),
        item(MTEX_MAP_MODE_3D, "3D", 0, "3D", ""),
        item(MTEX_MAP_MODE_RANDOM, "RANDOM", 0, "Random", ""),
        item(MTEX_MAP_MODE_STENCIL, "STENCIL", 0, "Stencil", ""),
    ];
    let every = r.context.is_none() || paint_mode(r)? == PaintMode::Sculpt;
    Ok(Cow::Borrowed(if every { rna_enum_brush_texture_slot_map_all_mode_items } else { PAINT }))
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Brush_direction_itemf", Func::EnumItems(directions)),
    ("rna_Brush_stroke_itemf", Func::EnumItems(strokes)),
    ("rna_BrushTextureSlot_map_mode_itemf", Func::EnumItems(map_modes)),
    (
        "rna_GPencilBrush_pin_mode_get",
        Func::BoolGet(|r, p| {
            let Some(brush) = p.owner_id else { return Ok(false) };
            let settings = r.main()?.follow(brush.offset(offset_of!(Brush, gpencil_settings)))?;
            let mode = settings.map(|s| r.main()?.dna::<dna::BrushGpencilSettings>(s).map(|s| s.brush_draw_mode));
            Ok(mode.transpose()?.is_some_and(|m| m as i32 != GP_BRUSH_MODE_ACTIVE))
        }),
    ),
    (
        // `BKE_brush_scale_unprojected_size`: the size in the scene keeps its proportion.
        "rna_Brush_set_size",
        Func::IntSet(|r, p, v| {
            let b: &mut Brush = r.dna_mut(p)?;
            let scale = if b.size == 0 { v as f32 } else { v as f32 / b.size as f32 };
            b.unprojected_size *= scale;
            b.size = v;
            Ok(())
        }),
    ),
    (
        // `BKE_brush_scale_size`, which divides by the new size and not the old one (so the scale
        // is 1.0, but NaN for 0, NaN and infinity): written as Blender writes it.
        "rna_Brush_set_unprojected_size",
        Func::FloatSet(|r, p, v| {
            let b: &mut Brush = r.dna_mut(p)?;
            let mut scale = v;
            if b.unprojected_size != 0.0 {
                scale /= v;
            }
            b.size = (b.size as f32 * scale) as i32;
            b.unprojected_size = v;
            Ok(())
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
