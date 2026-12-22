// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_space.cc, rna_space_api.cc, rna_context.cc and
// rna_scene.cc (units, orientations, render engines), and what they use of
// source/blender/blenkernel/intern/studiolight.cc, scene.cc, unit.cc and
// source/blender/editors/space_buttons/space_buttons.cc (v5.3.1).

//! Editors: the 3D view's shading and studio lights, the Properties editor's tabs; transform
//! orientations, units and render engines as menus; and the context.

use super::items as tables;
use super::{chars, of_name, rna_screen::links};
use crate::consts::*;
use crate::define::{
    rna_scene::rna_enum_transform_orientation_items,
    rna_space::{
        rna_enum_shading_type_items, rna_enum_space_action_mode_items, rna_enum_space_file_browse_mode_items,
        rna_enum_space_graph_mode_items, rna_enum_space_image_mode_items, rna_enum_space_type_items,
    },
};
use dna::{
    ID, Object, RegionView3D, RenderData, Scene, ScrArea, SpaceProperties, TransformOrientation,
    TransformOrientationSlot, UnitSettings, View3D, View3DShading, bScreen, wmWindow, wmWindowManager,
};
use rna::{Data, DataPtr, EnumPropertyItem, Func, PointerRna, PropId, PropRef, Registry, Res, Rna, RnaError, item};
use std::borrow::Cow;
use std::mem::offset_of;

/// `V3D_ORIENT_DEFAULT`: a slot that follows that of the scene.
const V3D_ORIENT_DEFAULT: i32 = -1;

type Items = Cow<'static, [EnumPropertyItem]>;

/// The items with these values, in the order of the values (`RNA_enum_items_add_value`).
fn picked(items: &[EnumPropertyItem], values: &[i32]) -> Items {
    Cow::Owned(values.iter().filter_map(|v| items.iter().find(|i| i.value == *v)).cloned().collect())
}

fn owned(value: i32, identifier: &str, name: &str, icon: i32) -> EnumPropertyItem {
    EnumPropertyItem {
        value,
        identifier: Cow::Owned(identifier.to_owned()),
        icon,
        name: Some(Cow::Owned(name.to_owned())),
        description: None,
    }
}

const SEPARATOR: EnumPropertyItem = rna::item_opt(0, "", 0, None, None);

/// The render engines (`R_engines`): identifier, name, and whether they draw the 3D view. Cycles
/// isn't ported.
static ENGINES: &[(&str, &str)] = &[("BLENDER_EEVEE", "EEVEE"), ("BLENDER_WORKBENCH", "Workbench")];

fn engine_of(r: &Rna, scene: DataPtr) -> Res<Vec<u8>> {
    Ok(chars(&r.main()?.dna::<Scene>(scene)?.r.engine))
}

/// `CTX_data_engine_type`: an engine that isn't there is EEVEE.
fn registered_engine(r: &Rna, scene: DataPtr) -> Res<Vec<u8>> {
    let engine = engine_of(r, scene)?;
    let there = ENGINES.iter().any(|e| e.0.as_bytes() == engine);
    Ok(if there { engine } else { b"BLENDER_EEVEE".to_vec() })
}

/// `WM_windows_scene_get_from_screen`: the scene of the window that shows a screen.
fn scene_of_screen(r: &Rna, screen: DataPtr) -> Res<Option<DataPtr>> {
    let main = r.main()?;
    for manager in main.ids(*b"WM") {
        for win in links(r, manager.offset(offset_of!(wmWindowManager, windows)))? {
            if main.follow(win.offset(offset_of!(wmWindow, screen)))? == Some(screen) {
                return main.follow(win.offset(offset_of!(wmWindow, scene)));
            }
        }
    }
    Ok(None)
}

/// `rna_3DViewShading_scene`.
fn shading_scene(r: &Rna, p: &PointerRna) -> Res<Option<DataPtr>> {
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    match r.main()?.dna::<ID>(owner)?.name {
        [b'S', b'C', ..] => Ok(Some(owner)),
        [b'W', b'M', ..] => Ok(None),
        _ => scene_of_screen(r, owner),
    }
}

fn shading_type(r: &Rna, p: &PointerRna) -> Res<i32> {
    let type_ = i32::from(r.dna::<View3DShading>(p)?.r#type);
    let Some(scene) = shading_scene(r, p)? else { return Ok(type_) };
    Ok(match engine_of(r, scene)?.as_slice() {
        b"BLENDER_EEVEE" => type_,
        b"BLENDER_WORKBENCH" if type_ == OB_MATERIAL => OB_SOLID,
        b"BLENDER_WORKBENCH" => type_,
        // An engine that isn't here draws no view.
        _ if type_ == OB_RENDER => OB_MATERIAL,
        _ => type_,
    })
}

/// `rna_3DViewShading_type_update`, with `ED_view3d_shade_update` (editors/space_view3d/view3d_edit.cc
/// and view3d_view.cc).
fn shading_type_update(r: &mut Rna, p: &PointerRna, _: PropRef) -> Res<()> {
    let (Some(screen), Data::Dna(shading)) = (p.owner_id, &p.data) else { return Ok(()) };
    if r.main()?.dna::<ID>(screen)?.name.get(..2) != Some(b"SR".as_slice()) {
        return Ok(());
    }
    let type_ = i32::from(r.dna::<View3DShading>(p)?.r#type);
    let scene = r.context.as_ref().and_then(|c| c.scene);
    let workbench = scene.map(|s| engine_of(r, s)).transpose()?.is_some_and(|e| e == b"BLENDER_WORKBENCH");
    if type_ == OB_MATERIAL || (type_ == OB_RENDER && !workbench) {
        // The geometry of sculpt sessions (`Object::runtime->sculpt_session`), which objects in sculpt,
        // vertex paint and weight paint mode have, is made again for the engine.
        const SCULPT_SESSION: i32 = 1 << 1 | 1 << 2 | 1 << 3;
        const ID_RECALC_GEOMETRY: i32 = 1 << 1;
        for ob in r.main()?.ids(*b"OB") {
            if r.main()?.dna::<dna::Object>(ob)?.mode & SCULPT_SESSION != 0 {
                r.id_tag_update(ob, ID_RECALC_GEOMETRY);
            }
        }
    }
    const SPACE_VIEW3D: u8 = 1;
    for area in links(r, screen.offset(offset_of!(bScreen, areabase)))? {
        for space in links(r, area.offset(offset_of!(dna::ScrArea, spacedata)))? {
            let is_view = r.main()?.dna::<dna::SpaceLink>(space)?.spacetype == SPACE_VIEW3D;
            if is_view && space.offset(offset_of!(View3D, shading)).addr == shading.addr {
                if type_ != OB_RENDER {
                    r.events.push(rna::UpdateEvent::ViewStopRenderPreview { view: space });
                }
                return Ok(());
            }
        }
    }
    Ok(())
}

fn shading_types(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let engine = shading_scene(r, p)?.map(|s| engine_of(r, s)).transpose()?;
    let values: &[i32] = match engine.as_deref() {
        None | Some(b"BLENDER_EEVEE") => &[OB_WIRE, OB_SOLID, OB_MATERIAL, OB_RENDER],
        Some(b"BLENDER_WORKBENCH") => &[OB_WIRE, OB_SOLID, OB_RENDER],
        _ => &[OB_WIRE, OB_SOLID, OB_MATERIAL],
    };
    Ok(picked(rna_enum_shading_type_items, values))
}

/// The studio lights that come with the program, as `BKE_studiolight_init` reads them: their
/// number is the order they are found in.
static STUDIO_LIGHTS: &[(i32, &[&str])] = &[
    (STUDIOLIGHT_INTERNAL | STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS, &["Default"]),
    (
        STUDIOLIGHT_EXTERNAL_FILE | STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS,
        &["basic.sl", "outdoor.sl", "paint.sl", "rim.sl", "studio.sl"],
    ),
    (
        STUDIOLIGHT_EXTERNAL_FILE | STUDIOLIGHT_TYPE_WORLD,
        &[
            "city.exr",
            "courtyard.exr",
            "forest.exr",
            "interior.exr",
            "night.exr",
            "studio.exr",
            "sunrise.exr",
            "sunset.exr",
        ],
    ),
    (
        STUDIOLIGHT_EXTERNAL_FILE | STUDIOLIGHT_TYPE_MATCAP,
        &[
            "basic_bright.exr",
            "basic_dark.exr",
            "basic_grey.exr",
            "basic_side.exr",
            "ceramic_dark.exr",
            "ceramic_lightbulb.exr",
            "check_gradient.exr",
            "check_normal+y.exr",
            "check_reflection_horizontal.exr",
            "check_reflection_vertical.exr",
            "check_rim_dark.exr",
            "check_rim_light.exr",
            "clay_brown.exr",
            "clay_green.exr",
            "clay_studio.exr",
            "clay_warm.exr",
            "fullmetal.exr",
            "hard_surface_grey.exr",
            "hard_surface_red.exr",
            "metal_bronze.exr",
            "metal_carpaint.exr",
            "pearl.exr",
            "red_wax.exr",
            "resin.exr",
            "toon_dark.exr",
            "toon_light.exr",
        ],
    ),
];

/// The lights with their number and flags.
fn studio_lights() -> impl Iterator<Item = (i32, &'static str, i32)> {
    let all = STUDIO_LIGHTS.iter().flat_map(|&(flag, names)| names.iter().map(move |&n| (n, flag)));
    all.enumerate().map(|(i, (name, flag))| (i as i32 + 1, name, flag))
}

/// The name a shading keeps for its kind of light, and that kind
/// (`rna_View3DShading_studio_light_get_storage`).
fn light_kind(s: &View3DShading) -> (Vec<u8>, i32) {
    let (type_, light) = (i32::from(s.r#type), i32::from(s.light));
    if type_ != OB_SOLID {
        (chars(&s.lookdev_light), STUDIOLIGHT_TYPE_WORLD)
    } else if light == V3D_LIGHTING_MATCAP {
        (chars(&s.matcap), STUDIOLIGHT_TYPE_MATCAP)
    } else {
        (chars(&s.studio_light), STUDIOLIGHT_TYPE_STUDIO)
    }
}

/// `BKE_studiolight_find`: by name when it is of the kind, else the first of the kind.
fn studio_light(r: &Rna, p: &PointerRna) -> Res<i32> {
    let (name, kind) = light_kind(r.dna(p)?);
    let named = studio_lights().find(|l| l.1.as_bytes() == name && l.2 & kind != 0);
    Ok(named.or_else(|| studio_lights().find(|l| l.2 & kind != 0)).map_or(0, |l| l.0))
}

/// A light the program has, by its number.
fn light_at(p: &PointerRna) -> Res<(i32, &'static str, i32)> {
    let Data::Number(n) = p.data else { return Err(RnaError::NoData) };
    studio_lights().find(|l| l.0 == n).ok_or(RnaError::NoData)
}

/// The kinds of editors, those with more than one use as many (`rna_Area_ui_type_itemf`).
fn editors(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let mut out = Vec::new();
    let empty = i32::from(r.dna::<ScrArea>(p)?.spacetype) == SPACE_EMPTY;
    let types = rna_enum_space_type_items.iter().skip(usize::from(!empty));
    for type_ in types.filter(|t| ![SPACE_TOPBAR, SPACE_STATUSBAR].contains(&t.value)) {
        let uses: &[EnumPropertyItem] = match type_.value {
            // A gap has no editor, though its number is that of one.
            _ if type_.identifier.is_empty() => &[],
            // As the original: what an editor is divided into is asked of it with a context only.
            _ if r.context.is_none() => &[],
            SPACE_ACTION => rna_enum_space_action_mode_items,
            SPACE_FILE => rna_enum_space_file_browse_mode_items,
            SPACE_GRAPH => rna_enum_space_graph_mode_items,
            SPACE_IMAGE => rna_enum_space_image_mode_items,
            SPACE_NODE => super::rna_nodetree::TREE_ITEMS,
            _ => &[],
        };
        let of = |i: &EnumPropertyItem, sub: i32| EnumPropertyItem { value: type_.value << 16 | sub, ..i.clone() };
        if uses.is_empty() {
            out.push(of(type_, 0));
        }
        out.extend(uses.iter().map(|i| of(i, i.value)));
    }
    Ok(Cow::Owned(out))
}

/// `rna_Area_ui_type_get`: the editor and which of its uses it is in (`space_subtype_get`).
fn editor(r: &Rna, p: &PointerRna) -> Res<i32> {
    let a: &ScrArea = r.dna(p)?;
    if i32::from(a.spacetype) == SPACE_EMPTY {
        return Ok(SPACE_EMPTY);
    }
    if i32::from(a.butspacetype) != SPACE_EMPTY {
        return Ok(i32::from(a.butspacetype) << 16 | i32::from(a.butspacetype_subtype));
    }
    let main = r.main()?;
    let type_ = i32::from(a.spacetype);
    let sub = match main.follow(p.dna()?.offset(offset_of!(ScrArea, spacedata)))? {
        None => 0,
        Some(s) => match type_ {
            SPACE_ACTION if i32::from(main.dna::<dna::SpaceAction>(s)?.mode) == SACTCONT_TIMELINE => SACTCONT_TIMELINE,
            SPACE_ACTION => SACTCONT_DOPESHEET,
            SPACE_FILE => i32::from(main.dna::<dna::SpaceFile>(s)?.browse_mode),
            SPACE_GRAPH => i32::from(main.dna::<dna::SpaceGraph>(s)?.mode),
            SPACE_IMAGE if i32::from(main.dna::<dna::SpaceImage>(s)?.mode) == SI_MODE_UV => SI_MODE_UV,
            SPACE_IMAGE => SI_MODE_VIEW,
            SPACE_NODE => super::rna_nodetree::tree_number(&main.dna::<dna::SpaceNode>(s)?.tree_idname),
            _ => 0,
        },
    };
    Ok(type_ << 16 | sub)
}

/// `rna_View3DShading_studio_light_itemf`. The pictures are made while the program runs: no icon.
fn studio_light_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let s: &View3DShading = r.dna(p)?;
    let type_ = i32::from(s.r#type);
    let matcap = type_ == OB_SOLID && i32::from(s.light) == V3D_LIGHTING_MATCAP;
    let is_shown = |flag: i32| {
        if matcap {
            flag & STUDIOLIGHT_EXTERNAL_FILE != 0 && flag & STUDIOLIGHT_TYPE_MATCAP != 0
        } else if flag & STUDIOLIGHT_INTERNAL != 0 {
            type_ == OB_SOLID
        } else if type_ == OB_SOLID || type_ == OB_TEXTURE {
            flag & STUDIOLIGHT_TYPE_STUDIO != 0
        } else {
            (type_ == OB_MATERIAL || type_ == OB_RENDER) && flag & STUDIOLIGHT_TYPE_WORLD != 0
        }
    };
    Ok(Cow::Owned(studio_lights().filter(|l| is_shown(l.2)).map(|l| owned(l.0, l.1, l.1, -1)).collect()))
}

/// `ED_buttons_tabs_list`: the tabs the Properties editor can show for what is active, with
/// [`None`] where there is a gap.
fn tabs(s: &SpaceProperties) -> Vec<Option<i32>> {
    let groups: [&[i32]; 8] = [
        &[BCONTEXT_TOOL],
        &[BCONTEXT_RENDER, BCONTEXT_OUTPUT, BCONTEXT_SCENE, BCONTEXT_VIEW_LAYER, BCONTEXT_COMPOSITOR, BCONTEXT_WORLD],
        &[BCONTEXT_COLLECTION],
        &[
            BCONTEXT_OBJECT,
            BCONTEXT_MODIFIER,
            BCONTEXT_SHADERFX,
            BCONTEXT_PARTICLE,
            BCONTEXT_PHYSICS,
            BCONTEXT_CONSTRAINT,
            BCONTEXT_DATA,
            BCONTEXT_BONE,
            BCONTEXT_BONE_CONSTRAINT,
            BCONTEXT_MATERIAL,
        ],
        &[BCONTEXT_TEXTURE],
        &[BCONTEXT_STRIP, BCONTEXT_STRIP_MODIFIER],
        &[],
        &[],
    ];
    let mut out: Vec<Option<i32>> = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        if i > 0 && out.last().is_some_and(Option::is_some) && i < 6 {
            out.push(None);
        }
        let has = |t: &&i32| s.pathflag & (1 << **t) != 0 && s.visible_tabs as i32 & (1 << **t) != 0;
        out.extend(group.iter().filter(has).map(|t| Some(*t)));
    }
    out
}

fn tab_items(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    let s: &SpaceProperties = r.dna(p)?;
    let find = |t: i32| tables::buttons_context_items.iter().find(|i| i.value == t).cloned();
    let one = |t: Option<i32>| match t {
        None => Some(SEPARATOR),
        Some(t) => find(t).map(|i| if t == BCONTEXT_DATA { EnumPropertyItem { icon: s.dataicon, ..i } } else { i }),
    };
    Ok(Cow::Owned(tabs(s).into_iter().filter_map(one).collect()))
}

/// The first orientation slot of a scene is its own, the others may say "as the scene".
fn is_scene_slot(p: &PointerRna) -> Res<bool> {
    Ok(p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Scene, orientation_slots)).addr == p.dna()?.addr)
}

/// `rna_TransformOrientation_impl_itemf`.
fn orientations(r: &Rna, p: &PointerRna, _: PropId) -> Res<Items> {
    if r.context.is_none() {
        return Ok(Cow::Borrowed(rna_enum_transform_orientation_items));
    }
    let mut out = Vec::new();
    if !is_scene_slot(p)? {
        out.push(item(V3D_ORIENT_DEFAULT, "DEFAULT", ICON_OBJECT_ORIGIN, "Default", "Use the scene orientation"));
        out.push(SEPARATOR);
    }
    out.extend(rna_enum_transform_orientation_items.iter().cloned());
    let own = links(r, p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Scene, transform_spaces)))?;
    if !own.is_empty() {
        out.push(SEPARATOR);
    }
    for (i, at) in own.into_iter().enumerate() {
        let name = chars(&r.main()?.dna::<TransformOrientation>(at)?.name);
        let name = String::from_utf8_lossy(&name);
        out.push(owned(V3D_ORIENT_CUSTOM + i as i32, &name, &name, 0));
    }
    Ok(Cow::Owned(out))
}

fn orientation(r: &Rna, p: &PointerRna) -> Res<i32> {
    let slot: &TransformOrientationSlot = r.dna(p)?;
    if !is_scene_slot(p)? && i32::from(slot.flag) & SELECT == 0 {
        return Ok(V3D_ORIENT_DEFAULT);
    }
    Ok(slot.r#type + if slot.r#type == V3D_ORIENT_CUSTOM { slot.index_custom } else { 0 })
}

/// The units of a system the interface offers, with their number (`BKE_unit_system_get`).
type Units = &'static [(i32, &'static str, &'static str)];

static METRIC_LENGTH: Units = &[
    (0, "KILOMETERS", "Kilometers"),
    (3, "METERS", "Meters"),
    (5, "CENTIMETERS", "Centimeters"),
    (6, "MILLIMETERS", "Millimeters"),
    (7, "MICROMETERS", "Micrometers"),
];
static IMPERIAL_LENGTH: Units =
    &[(0, "MILES", "Miles"), (4, "FEET", "Feet"), (5, "INCHES", "Inches"), (6, "THOU", "Thou")];
static METRIC_MASS: Units =
    &[(0, "TONNES", "Tonnes"), (2, "KILOGRAMS", "Kilograms"), (5, "GRAMS", "Grams"), (6, "MILLIGRAMS", "Milligrams")];
static IMPERIAL_MASS: Units = &[
    (0, "TONNES", "Tons"),
    (1, "CENTUM_WEIGHTS", "Centum weights"),
    (2, "STONES", "Stones"),
    (3, "POUNDS", "Pounds"),
    (4, "OUNCES", "Ounces"),
];
static TIME: Units = &[
    (0, "DAYS", "Days"),
    (1, "HOURS", "Hours"),
    (2, "MINUTES", "Minutes"),
    (3, "SECONDS", "Seconds"),
    (4, "MILLISECONDS", "Milliseconds"),
    (5, "MICROSECONDS", "Microseconds"),
];
static METRIC_TEMPERATURE: Units = &[(0, "KELVIN", "Kelvin"), (1, "CELSIUS", "Celsius")];
static IMPERIAL_TEMPERATURE: Units = &[(0, "KELVIN", "Kelvin"), (1, "FAHRENHEIT", "Fahrenheit")];

/// `rna_UnitSettings_itemf_wrapper`: "None" has only time.
fn unit_items(r: &Rna, p: &PointerRna, none: Units, metric: Units, imperial: Units) -> Res<Items> {
    let units = match i32::from(r.dna::<UnitSettings>(p)?.system) {
        USER_UNIT_METRIC => metric,
        USER_UNIT_IMPERIAL => imperial,
        _ => none,
    };
    let adaptive = owned(USER_UNIT_ADAPTIVE, "ADAPTIVE", "Adaptive", 0);
    Ok(Cow::Owned(std::iter::once(adaptive).chain(units.iter().map(|u| owned(u.0, u.1, u.2, 0))).collect()))
}

/// A pointer of the context, or nothing: without a context there is no one to ask.
fn context(r: &Rna) -> Res<rna::ContextPointers> {
    r.context.ok_or(RnaError::NoData)
}

fn id_or_none(r: &Rna, at: Option<DataPtr>) -> Res<PointerRna> {
    at.map_or(Ok(PointerRna::default()), |id| r.id_pointer_create(id))
}

fn inner(r: &Rna, owner: Option<DataPtr>, name: &str, at: Option<DataPtr>) -> Res<PointerRna> {
    r.pointer_create(owner, of_name(r, name)?, at.map_or(Data::Null, Data::Dna))
}

pub(super) static FUNCS: &[(&str, Func)] = &[
    ("rna_3DViewShading_type_get", Func::EnumGet(shading_type)),
    ("rna_3DViewShading_type_update", Func::Update(shading_type_update)),
    ("rna_3DViewShading_type_itemf", Func::EnumItems(shading_types)),
    ("rna_View3DShading_studio_light_get", Func::EnumGet(studio_light)),
    ("rna_View3DShading_studio_light_itemf", Func::EnumItems(studio_light_items)),
    (
        "rna_View3DShading_selected_studio_light_get",
        Func::PointerGet(|r, p| {
            let light = studio_light(r, p)?;
            r.pointer_create_with_parent(p, of_name(r, "StudioLight")?, Data::Number(light))
        }),
    ),
    ("rna_UserDef_studiolight_index_get", Func::IntGet(|_, p| Ok(light_at(p)?.0))),
    ("rna_UserDef_studiolight_name_get", Func::StringGet(|_, p| Ok(light_at(p)?.1.into()))),
    // Those that come with the program: the user's own aren't read yet.
    ("rna_UserDef_studiolight_is_user_defined_get", Func::BoolGet(|_, _| Ok(false))),
    (
        "rna_UserDef_studiolight_type_get",
        Func::EnumGet(|_, p| {
            Ok(light_at(p)?.2 & (STUDIOLIGHT_TYPE_STUDIO | STUDIOLIGHT_TYPE_WORLD | STUDIOLIGHT_TYPE_MATCAP))
        }),
    ),
    (
        "rna_UserDef_studiolight_has_specular_highlight_pass_get",
        Func::BoolGet(|_, p| Ok(light_at(p)?.2 & STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS != 0)),
    ),
    ("rna_Area_ui_type_itemf", Func::EnumItems(editors)),
    ("rna_Area_ui_type_get", Func::EnumGet(editor)),
    (
        "rna_RegionView3D_view_location_get",
        Func::FloatArrayGet(|r, p, v| {
            for (to, from) in v.iter_mut().zip(r.dna::<RegionView3D>(p)?.ofs) {
                *to = -from;
            }
            Ok(())
        }),
    ),
    (
        "rna_RegionView3D_is_orthographic_side_view_get",
        Func::BoolGet(|r, p| {
            let view = i32::from(r.dna::<RegionView3D>(p)?.view);
            Ok((RV3D_VIEW_FRONT..=RV3D_VIEW_BOTTOM).contains(&view))
        }),
    ),
    (
        "rna_SpaceView3D_icon_from_show_object_viewport_get",
        Func::IntGet(|r, p| {
            let v: &View3D = r.dna(p)?;
            let (view, select) = (v.object_type_exclude_viewport, v.object_type_exclude_select);
            Ok(ICON_VIS_SEL_11 + (i32::from(view != 0) << 1) + i32::from(select & !view != 0))
        }),
    ),
    (
        "rna_SpaceView3D_stereo3d_camera_itemf",
        Func::EnumItems(|r, _, _| {
            let scene = r.context.and_then(|c| c.scene);
            let views = scene.map(|s| r.main()?.dna::<Scene>(s).map(|s| i32::from(s.r.views_format))).transpose()?;
            let multi = views == Some(SCE_VIEWS_FORMAT_MULTIVIEW);
            Ok(Cow::Borrowed(if multi { tables::multiview_camera_items } else { tables::stereo3d_camera_items }))
        }),
    ),
    ("rna_SpaceProperties_context_itemf", Func::EnumItems(tab_items)),
    (
        "rna_SpaceProperties_tab_search_results_getlength",
        Func::ArrayLengthGet(|r, p, length| {
            let n = tabs(r.dna(p)?).len() as i32;
            if let Some(l) = length.first_mut() {
                *l = n;
            }
            Ok(n)
        }),
    ),
    (
        "rna_SpaceProperties_pin_id_typef",
        Func::PointerType(|r, p| {
            let pinned = r.main()?.follow(p.dna()?.offset(offset_of!(SpaceProperties, pinid)))?;
            let name = match pinned {
                Some(id) => rna::rna_id_type_name(&r.main()?.dna::<ID>(id)?.name).unwrap_or("ID"),
                None => "ID",
            };
            of_name(r, name).map(Some)
        }),
    ),
    ("rna_TransformOrientation_with_scene_itemf", Func::EnumItems(orientations)),
    ("rna_TransformOrientationSlot_type_get", Func::EnumGet(orientation)),
    (
        "rna_TransformOrientationSlot_get",
        Func::PointerGet(|r, p| {
            let slot: &TransformOrientationSlot = r.dna(p)?;
            let list = p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Scene, transform_spaces));
            let index = if slot.r#type < V3D_ORIENT_CUSTOM { -1 } else { slot.index_custom };
            super::nth(r, p, list, index, "TransformOrientation")
        }),
    ),
    (
        "rna_UnitSettings_length_unit_itemf",
        Func::EnumItems(|r, p, _| unit_items(r, p, &[], METRIC_LENGTH, IMPERIAL_LENGTH)),
    ),
    ("rna_UnitSettings_mass_unit_itemf", Func::EnumItems(|r, p, _| unit_items(r, p, &[], METRIC_MASS, IMPERIAL_MASS))),
    ("rna_UnitSettings_time_unit_itemf", Func::EnumItems(|r, p, _| unit_items(r, p, TIME, TIME, TIME))),
    (
        "rna_UnitSettings_temperature_unit_itemf",
        Func::EnumItems(|r, p, _| unit_items(r, p, &[], METRIC_TEMPERATURE, IMPERIAL_TEMPERATURE)),
    ),
    (
        "rna_RenderSettings_engine_itemf",
        Func::EnumItems(|_, _, _| {
            Ok(Cow::Owned(ENGINES.iter().enumerate().map(|(i, e)| owned(i as i32, e.0, e.1, 0)).collect()))
        }),
    ),
    (
        "rna_RenderSettings_engine_get",
        Func::EnumGet(|r, p| {
            let engine = chars(&r.dna::<RenderData>(p)?.engine);
            Ok(ENGINES.iter().position(|e| e.0.as_bytes() == engine).unwrap_or(0) as i32)
        }),
    ),
    ("rna_RenderSettings_multiple_engines_get", Func::BoolGet(|_, _| Ok(ENGINES.len() > 1))),
    // Only Cycles has it (`RE_USE_SPHERICAL_STEREO`).
    ("rna_RenderSettings_use_spherical_stereo_get", Func::BoolGet(|_, _| Ok(false))),
    // No project is open: opening one isn't ported yet.
    ("rna_Main_blender_project_get", Func::PointerGet(|_, _| Ok(PointerRna::default()))),
    // No keys are set up yet, as in background mode.
    ("rna_WindowManager_default_keyconfig_get", Func::PointerGet(|_, _| Ok(PointerRna::default()))),
    ("rna_Context_manager_get", Func::PointerGet(|r, _| id_or_none(r, context(r)?.window_manager))),
    ("rna_Context_workspace_get", Func::PointerGet(|r, _| id_or_none(r, context(r)?.workspace))),
    ("rna_Context_screen_get", Func::PointerGet(|r, _| id_or_none(r, context(r)?.screen))),
    ("rna_Context_scene_get", Func::PointerGet(|r, _| id_or_none(r, context(r)?.scene))),
    ("rna_Context_main_get", Func::PointerGet(|r, _| r.main_pointer_create())),
    ("rna_Context_preferences_get", Func::PointerGet(|r, _| inner(r, None, "Preferences", context(r)?.preferences))),
    (
        // `U.animation_flag`: without the user's settings no one can say.
        "rna_GreasePencilTreeNode_channel_color_editable",
        Func::Editable(|r, _| {
            let user = r.context.and_then(|c| c.preferences).ok_or(RnaError::NotPorted("U".into()))?;
            let shown =
                i32::from(r.main()?.dna::<dna::UserDef>(user)?.animation_flag) & USER_ANIM_SHOW_CHANNEL_GROUP_COLORS;
            let why = "Channel colors are disabled in Animation Preferences";
            Ok(if shown != 0 { (rna::PROP_EDITABLE, None) } else { (0, Some(why)) })
        }),
    ),
    (
        "rna_Context_window_get",
        Func::PointerGet(|r, _| inner(r, context(r)?.window_manager, "Window", context(r)?.window)),
    ),
    ("rna_Context_area_get", Func::PointerGet(|r, _| inner(r, context(r)?.screen, "Area", context(r)?.area))),
    ("rna_Context_region_get", Func::PointerGet(|r, _| inner(r, context(r)?.screen, "Region", context(r)?.region))),
    ("rna_Context_space_data_get", Func::PointerGet(|r, _| inner(r, context(r)?.screen, "Space", context(r)?.space))),
    (
        "rna_Context_view_layer_get",
        Func::PointerGet(|r, _| inner(r, context(r)?.scene, "ViewLayer", context(r)?.view_layer)),
    ),
    (
        "rna_Context_tool_settings_get",
        Func::PointerGet(|r, _| {
            let Some(scene) = context(r)?.scene else { return Ok(PointerRna::default()) };
            inner(r, Some(scene), "ToolSettings", r.main()?.follow(scene.offset(offset_of!(Scene, toolsettings)))?)
        }),
    ),
    (
        "rna_Context_engine_get",
        Func::StringGet(|r, _| context(r)?.scene.map_or(Ok(Vec::new()), |s| registered_engine(r, s))),
    ),
    (
        // `BKE_screen_animation_playing`: nothing plays in data alone.
        "rna_Screen_is_animation_playing_get",
        Func::BoolGet(|r, p| {
            r.id::<bScreen>(p)?;
            Ok(false)
        }),
    ),
];

/// `PaintMode`, from the active object and the editor (`BKE_paintmode_get_active_from_context`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PaintMode {
    Sculpt,
    Vertex,
    Weight,
    Texture3D,
    Texture2D,
    GPencil,
    VertexGPencil,
    SculptGPencil,
    WeightGPencil,
    SculptCurves,
    Invalid,
}

pub(super) fn paint_mode(r: &Rna) -> Res<PaintMode> {
    let Some(c) = r.context.filter(|c| c.scene.is_some() && c.view_layer.is_some()) else {
        return Ok(PaintMode::Invalid);
    };
    let main = r.main()?;
    let object = c.object.map(|o| main.dna::<Object>(o)).transpose()?;
    let space = c.space.map(|s| main.dna::<dna::SpaceLink>(s)).transpose()?;
    if let (Some(at), Some(space)) = (c.space, space)
        && i32::from(space.spacetype) == SPACE_IMAGE
    {
        let painting = i32::from(main.dna::<dna::SpaceImage>(at)?.mode) == SI_MODE_PAINT;
        let editing = object.is_some_and(|o| o.mode == OB_MODE_EDIT);
        return Ok(if editing && !painting { PaintMode::Invalid } else { PaintMode::Texture2D });
    }
    let Some(object) = object else { return Ok(PaintMode::Texture2D) };
    Ok(match object.mode {
        OB_MODE_SCULPT => PaintMode::Sculpt,
        OB_MODE_SCULPT_GREASE_PENCIL if i32::from(object.r#type) == OB_GREASE_PENCIL => PaintMode::SculptGPencil,
        OB_MODE_SCULPT_GREASE_PENCIL => PaintMode::Invalid,
        OB_MODE_PAINT_GREASE_PENCIL => PaintMode::GPencil,
        OB_MODE_WEIGHT_GREASE_PENCIL => PaintMode::WeightGPencil,
        OB_MODE_VERTEX_GREASE_PENCIL => PaintMode::VertexGPencil,
        OB_MODE_VERTEX_PAINT => PaintMode::Vertex,
        OB_MODE_WEIGHT_PAINT => PaintMode::Weight,
        OB_MODE_TEXTURE_PAINT => PaintMode::Texture3D,
        OB_MODE_SCULPT_CURVES => PaintMode::SculptCurves,
        _ => PaintMode::Texture2D,
    })
}

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
