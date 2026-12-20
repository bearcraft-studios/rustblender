// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_color.cc, rna_nodetree.cc and rna_scene.cc, and
// the menus of source/blender/imbuf/intern/colormanagement.cc (v5.3.1). The colours themselves wait
// for imbuf.

//! Colour management: displays, views, looks and colour spaces by name.

use super::chars;
use super::color_names::{COLOR_SPACES, ColorSpace, DISPLAYS, LOOKS, VIEWS};
use dna::{
    ColorManagedColorspaceSettings, ColorManagedDisplaySettings, ColorManagedViewSettings, NodeConvertColorSpace,
    Scene, bNode,
};
use rna::{EnumPropertyItem, Func, PointerRna, PropId, Registry, Res, Rna, RnaError, item};
use std::borrow::Cow;
use std::mem::offset_of;

type Items = Cow<'static, [EnumPropertyItem]>;

/// The number of "the working space of the file" among the colour spaces.
const SCENE_LINEAR: i32 = COLOR_SPACES.len() as i32;

const fn named(
    value: i32,
    identifier: &'static str,
    name: &'static str,
    description: &'static str,
) -> EnumPropertyItem {
    item(value, identifier, 0, name, description)
}

/// `Config::get_color_space`, by any of its names, in any case.
fn space(name: &[u8]) -> Option<(i32, &'static ColorSpace)> {
    let is = |n: &str| n.as_bytes().eq_ignore_ascii_case(name);
    let found = COLOR_SPACES.iter().position(|s| is(s.name) || s.aliases.iter().any(|a| is(a)))?;
    Some((found as i32, COLOR_SPACES.get(found)?))
}

/// `IMB_colormanagement_colorspace_get_named_index`.
fn space_index(name: &[u8]) -> i32 {
    if name == b"scene_linear" { SCENE_LINEAR } else { space(name).map_or(-1, |s| s.0) }
}

/// `IMB_colormanagement_colorspace_get_interop_id_index`.
fn interop_index(name: &[u8], id: &[u8]) -> i32 {
    match space(name) {
        Some((i, s)) if is_primary(i as usize, s) => {
            let alternate = !id.is_empty() && s.alternate_id.as_bytes() == id;
            i + if alternate { SCENE_LINEAR } else { 0 }
        }
        _ => -1,
    }
}

/// Whether a colour space is the first with its interop ID.
fn is_primary(index: usize, s: &ColorSpace) -> bool {
    !s.interop_id.is_empty() && COLOR_SPACES.iter().position(|o| o.interop_id == s.interop_id) == Some(index)
}

/// `IMB_colormanagement_colorspace_items_add`.
fn space_items(_: &Rna, _: &PointerRna, _: PropId) -> Res<Items> {
    let all = COLOR_SPACES.iter().enumerate().map(|(i, s)| named(i as i32, s.name, s.name, s.description));
    let working = named(SCENE_LINEAR, "scene_linear", "Working Space", "Working color space of the current file");
    Ok(Cow::Owned(all.chain([working]).collect()))
}

/// `IMB_colormanagement_interop_id_items_add`.
fn interop_items(_: &Rna, _: &PointerRna, _: PropId) -> Res<Items> {
    let mut primary: Vec<_> = COLOR_SPACES.iter().enumerate().filter(|(i, s)| is_primary(*i, s)).collect();
    primary.sort_by_key(|(_, s)| s.interop_id);
    let mut out = vec![named(-1, "NONE", "None", "The color space has no interop ID")];
    out.extend(primary.iter().map(|(i, s)| named(*i as i32, s.interop_id, s.interop_id, s.name)));
    let others = primary.iter().filter(|(_, s)| !s.alternate_id.is_empty());
    out.extend(others.map(|(i, s)| named(*i as i32 + SCENE_LINEAR, s.alternate_id, s.alternate_id, s.name)));
    Ok(Cow::Owned(out))
}

/// `rna_display_settings_from_view_settings`: the display next to a view.
fn display_of(r: &Rna, p: &PointerRna) -> Res<Vec<u8>> {
    let parent = p.parent();
    if !parent.is_null()
        && let Some(prop) = r.struct_find_property(&parent, "display_settings")?
    {
        let display = r.pointer_get(&parent, prop)?;
        if !display.is_null() {
            return Ok(chars(&r.dna::<ColorManagedDisplaySettings>(&display)?.display_device));
        }
    }
    let owner =
        p.owner_id.filter(|id| r.main().and_then(|m| m.dna::<dna::ID>(*id)).is_ok_and(|i| i.name.starts_with(b"SC")));
    let scene = owner.or(r.context.and_then(|c| c.scene)).ok_or(RnaError::NoData)?;
    Ok(chars(&r.main()?.dna::<Scene>(scene)?.display_settings.display_device))
}

/// The HDR-ness of the scene's own view, and whether another display can show it.
fn scene_view(r: &Rna, p: &PointerRna) -> Res<(bool, bool)> {
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    let is_scene = r.main()?.dna::<dna::ID>(owner)?.name.starts_with(b"SC");
    if !is_scene || owner.offset(offset_of!(Scene, view_settings)) != p.dna()? {
        return Ok((false, false));
    }
    let display = chars(&r.main()?.dna::<Scene>(owner)?.display_settings.display_device);
    let view = chars(&r.dna::<ColorManagedViewSettings>(p)?.view_transform);
    let views = DISPLAYS.iter().find(|d| d.0.as_bytes() == display).map_or(&[][..], |d| d.1);
    Ok(views.iter().find(|v| v.0.as_bytes() == view).map_or((false, false), |v| (v.1, v.2)))
}

fn view_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let display = display_of(r, p)?;
    let views = DISPLAYS.iter().find(|d| d.0.as_bytes() == display).map_or(&[][..], |d| d.1);
    let number = |n: &str| VIEWS.iter().position(|v| *v == n).map_or(-1, |i| i as i32);
    Ok(Cow::Owned(views.iter().map(|v| named(number(v.0), v.0, v.0, "")).collect()))
}

/// `IMB_colormanagement_look_items_add`: the looks for a view, by its whole name or the part
/// before " - ", or those for any.
fn look_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let view = chars(&r.dna::<ColorManagedViewSettings>(p)?.view_transform);
    let view = String::from_utf8_lossy(&view);
    let has = |v: &str| LOOKS.iter().any(|l| !l.2.is_empty() && l.2 == v);
    let short = view.split_once(" - ").map_or("", |v| v.0);
    let filter = if has(&view) {
        &view
    } else if has(short) {
        short
    } else {
        ""
    };
    let looks = LOOKS.iter().enumerate().filter(|(_, l)| l.2 == filter);
    let none = named(0, "None", "None", "");
    Ok(Cow::Owned(std::iter::once(none).chain(looks.map(|(i, l)| named(i as i32 + 1, l.0, l.1, ""))).collect()))
}

/// The settings of a Convert Colorspace node.
fn convert<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a NodeConvertColorSpace> {
    r.main()?.dna(super::target(r, p.dna()?.offset(offset_of!(bNode, storage)))?)
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_ColorManagedColorspaceSettings_colorspace_itemf", Func::EnumItems(space_items)),
    (
        "rna_ColorManagedColorspaceSettings_colorspace_get",
        Func::EnumGet(|r, p| Ok(space_index(&chars(&r.dna::<ColorManagedColorspaceSettings>(p)?.name)))),
    ),
    ("rna_ColorManagedColorspaceSettings_interop_id_itemf", Func::EnumItems(interop_items)),
    (
        "rna_ColorManagedColorspaceSettings_interop_id_get",
        Func::EnumGet(|r, p| {
            let s: &ColorManagedColorspaceSettings = r.dna(p)?;
            Ok(interop_index(&chars(&s.name), &chars(&s.interop_id)))
        }),
    ),
    (
        "rna_ColorManagedColorspaceSettings_is_data_get",
        Func::BoolGet(|r, p| Ok(chars(&r.dna::<ColorManagedColorspaceSettings>(p)?.name) == b"Non-Color")),
    ),
    ("rna_NodeConvertColorSpace_color_space_itemf", Func::EnumItems(space_items)),
    ("rna_NodeConvertColorSpace_interop_id_itemf", Func::EnumItems(interop_items)),
    (
        "rna_NodeConvertColorSpace_from_color_space_get",
        Func::EnumGet(|r, p| Ok(space_index(&chars(&convert(r, p)?.from_color_space)))),
    ),
    (
        "rna_NodeConvertColorSpace_to_color_space_get",
        Func::EnumGet(|r, p| Ok(space_index(&chars(&convert(r, p)?.to_color_space)))),
    ),
    (
        "rna_NodeConvertColorSpace_from_interop_id_get",
        Func::EnumGet(|r, p| {
            let s = convert(r, p)?;
            Ok(interop_index(&chars(&s.from_color_space), &chars(&s.from_interop_id)))
        }),
    ),
    (
        "rna_NodeConvertColorSpace_to_interop_id_get",
        Func::EnumGet(|r, p| {
            let s = convert(r, p)?;
            Ok(interop_index(&chars(&s.to_color_space), &chars(&s.to_interop_id)))
        }),
    ),
    (
        "rna_ColorManagedDisplaySettings_display_device_itemf",
        Func::EnumItems(|_, _, _| {
            Ok(Cow::Owned(DISPLAYS.iter().enumerate().map(|(i, d)| named(i as i32, d.0, d.0, "")).collect()))
        }),
    ),
    (
        "rna_ColorManagedDisplaySettings_display_device_get",
        Func::EnumGet(|r, p| {
            let name = chars(&r.dna::<ColorManagedDisplaySettings>(p)?.display_device);
            Ok(DISPLAYS.iter().position(|d| d.0.as_bytes() == name).map_or(-1, |i| i as i32))
        }),
    ),
    ("rna_ColorManagedViewSettings_view_transform_itemf", Func::EnumItems(view_items)),
    (
        "rna_ColorManagedViewSettings_view_transform_get",
        Func::EnumGet(|r, p| {
            let name = chars(&r.dna::<ColorManagedViewSettings>(p)?.view_transform);
            Ok(VIEWS.iter().position(|v| v.as_bytes() == name).map_or(-1, |i| i as i32))
        }),
    ),
    ("rna_ColorManagedViewSettings_look_itemf", Func::EnumItems(look_items)),
    (
        "rna_ColorManagedViewSettings_look_get",
        Func::EnumGet(|r, p| {
            let name = chars(&r.dna::<ColorManagedViewSettings>(p)?.look);
            let found = LOOKS.iter().position(|l| l.0.as_bytes() == name).map(|i| i as i32 + 1);
            Ok(if name == b"None" { 0 } else { found.unwrap_or(-1) })
        }),
    ),
    ("rna_ColorManagedViewSettings_is_hdr_get", Func::BoolGet(|r, p| Ok(scene_view(r, p)?.0))),
    ("rna_ColorManagedViewSettings_support_emulation_get", Func::BoolGet(|r, p| Ok(scene_view(r, p)?.1))),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
