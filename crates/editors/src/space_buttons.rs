// SPDX-FileCopyrightText: 2009 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! What the Properties editor shows: the path from the scene to the data of its tab, and which tabs
//! there are for what is active.
//!
//! Ported from source/blender/editors/space_buttons/buttons_context.cc and, for the tabs' names,
//! space_buttons.cc (v5.3.1). Textures (`buttons_texture_context_compute`) and Freestyle's line
//! styles have no path yet: both need the users of textures and the line sets.

use crate::context::{Reader, follow, list_items};
use crate::screen::listen::Subject;
use blenfont::Icon;
use dna::{ListBase, Ptr, SpaceProperties};
use rna::{Data, DataPtr, PointerRna, Res, RnaData};
use windowmanager::notifier::*;
use windowmanager::screen::{ARegion, ScrArea};
use windowmanager::space::SpaceData;

/// `eSpaceButtons_Context`.
pub mod tab {
    pub const RENDER: i16 = 0;
    pub const SCENE: i16 = 1;
    pub const WORLD: i16 = 2;
    pub const OBJECT: i16 = 3;
    pub const DATA: i16 = 4;
    pub const MATERIAL: i16 = 5;
    pub const TEXTURE: i16 = 6;
    pub const PARTICLE: i16 = 7;
    pub const PHYSICS: i16 = 8;
    pub const BONE: i16 = 9;
    pub const MODIFIER: i16 = 10;
    pub const CONSTRAINT: i16 = 11;
    pub const BONE_CONSTRAINT: i16 = 12;
    pub const VIEW_LAYER: i16 = 13;
    pub const TOOL: i16 = 14;
    pub const SHADERFX: i16 = 15;
    pub const OUTPUT: i16 = 16;
    pub const COLLECTION: i16 = 17;
    pub const STRIP: i16 = 18;
    pub const STRIP_MODIFIER: i16 = 19;
    pub const COMPOSITOR: i16 = 20;
    pub const TOT: i16 = 21;
}

/// `eSpaceButtons_Flag`.
const PIN_CONTEXT: u8 = 1 << 1;
const SHADING_CONTEXT: u8 = 1 << 4;

/// `ObjectType`.
mod kind {
    pub const EMPTY: i16 = 0;
    pub const MESH: i16 = 1;
    pub const CURVES_LEGACY: i16 = 2;
    pub const SURF: i16 = 3;
    pub const FONT: i16 = 4;
    pub const MBALL: i16 = 5;
    pub const LAMP: i16 = 10;
    pub const CAMERA: i16 = 11;
    pub const SPEAKER: i16 = 12;
    pub const LIGHTPROBE: i16 = 13;
    pub const LATTICE: i16 = 22;
    pub const ARMATURE: i16 = 25;
    pub const CURVES: i16 = 27;
    pub const POINTCLOUD: i16 = 28;
    pub const VOLUME: i16 = 29;
    pub const GREASE_PENCIL: i16 = 30;
}

/// `OB_EMPTY_IMAGE`.
const EMPTY_IMAGE: u8 = 8;

/// The types of data that count as an object's, with the objects that have them.
const DATA_TYPES: [(&str, &[i16]); 13] = [
    ("Mesh", &[kind::MESH]),
    ("Curve", &[kind::CURVES_LEGACY, kind::SURF, kind::FONT]),
    ("Armature", &[kind::ARMATURE]),
    ("MetaBall", &[kind::MBALL]),
    ("Lattice", &[kind::LATTICE]),
    ("Camera", &[kind::CAMERA]),
    ("Light", &[kind::LAMP]),
    ("Speaker", &[kind::SPEAKER]),
    ("LightProbe", &[kind::LIGHTPROBE]),
    ("GreasePencil", &[kind::GREASE_PENCIL]),
    ("Curves", &[kind::CURVES]),
    ("PointCloud", &[kind::POINTCLOUD]),
    ("Volume", &[kind::VOLUME]),
];

/// What the editor shows now (`ButsContextPath` and the members `buttons_context_compute` sets).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    /// From the scene to the data of the tab; a pointer to nothing where data has no type.
    pub path: Vec<PointerRna>,
    pub mainb: i16,
    /// One bit for each tab there is.
    pub pathflag: i32,
    pub dataicon: i32,
    pub flag: u8,
}

impl Shown {
    #[must_use]
    pub fn is_pinned(&self) -> bool {
        self.flag & PIN_CONTEXT != 0
    }
}

/// `buttons_main_region_context_string`: a tab as its panels name it.
#[must_use]
pub fn context_string(mainb: i16) -> &'static str {
    match mainb {
        tab::SCENE => "scene",
        tab::RENDER => "render",
        tab::OUTPUT => "output",
        tab::VIEW_LAYER => "view_layer",
        tab::WORLD => "world",
        tab::COLLECTION => "collection",
        tab::OBJECT => "object",
        tab::DATA => "data",
        tab::MATERIAL => "material",
        tab::TEXTURE => "texture",
        tab::PARTICLE => "particle",
        tab::PHYSICS => "physics",
        tab::BONE => "bone",
        tab::MODIFIER => "modifier",
        tab::SHADERFX => "shaderfx",
        tab::CONSTRAINT => "constraint",
        tab::BONE_CONSTRAINT => "bone_constraint",
        tab::TOOL => "tool",
        tab::STRIP => "strip",
        tab::STRIP_MODIFIER => "strip_modifier",
        tab::COMPOSITOR => "compositor",
        _ => "",
    }
}

/// Makes one path (`buttons_context_path`).
struct Maker<'c, 'r, 'a> {
    r: &'c Reader<'r, 'a>,
    main: &'c dyn RnaData,
    space: DataPtr,
    sbuts: &'c SpaceProperties,
    path: Vec<PointerRna>,
}

impl Maker<'_, '_, '_> {
    /// The data at the end, if it is of a type (or derived from it).
    fn last(&self, name: &str) -> Option<DataPtr> {
        let ptr = self.path.last()?;
        let brna = self.r.rna.brna;
        let is = brna.struct_is_a(ptr.type_?, brna.struct_find(name)?);
        if let Data::Dna(at) = ptr.data
            && is
        {
            Some(at)
        } else {
            None
        }
    }

    fn push_id(&mut self, id: DataPtr) -> Res<()> {
        self.path.push(self.r.rna.id_pointer_create(id)?);
        Ok(())
    }

    fn push(&mut self, owner: Option<DataPtr>, name: &str, at: DataPtr) -> Res<()> {
        let Some(t) = self.r.rna.brna.struct_find(name) else { return Ok(()) };
        self.path.push(self.r.rna.pointer_create(owner, t, Data::Dna(at))?);
        Ok(())
    }

    fn follow(&self, from: DataPtr, to: Ptr) -> Option<DataPtr> {
        follow(self.main, from, to)
    }

    /// The first item of a list a test picks.
    fn pick<T: dna::DnaStruct>(&self, from: DataPtr, list: &ListBase, is: impl Fn(&T) -> bool) -> Option<DataPtr> {
        list_items(self.main, from, list).into_iter().find(|i| self.main.dna::<T>(*i).is_ok_and(&is))
    }

    fn view_layer(&mut self) -> Res<bool> {
        const RENDER: i16 = 1 << 0;
        if self.last("ViewLayer").is_some() {
            return Ok(true);
        }
        let Some(scene) = self.last("Scene") else { return Ok(false) };
        let layer = if self.r.scene() == Some(scene) {
            self.r.view_layer()
        } else {
            // `BKE_view_layer_default_view`.
            let layers = self.main.dna::<dna::Scene>(scene)?.view_layers;
            let shown = self.pick::<dna::ViewLayer>(scene, &layers, |l| l.flag & RENDER == 0);
            shown.or_else(|| list_items(self.main, scene, &layers).first().copied())
        };
        let Some(layer) = layer else { return Ok(false) };
        self.push(Some(scene), "ViewLayer", layer)?;
        Ok(true)
    }

    /// Also true without a world, so that the tab stays.
    fn world(&mut self) -> Res<bool> {
        if self.last("World").is_some() {
            return Ok(true);
        }
        let Some(scene) = self.last("Scene") else { return Ok(false) };
        if let Some(w) = self.follow(scene, self.main.dna::<dna::Scene>(scene)?.world) {
            self.push_id(w)?;
        }
        Ok(true)
    }

    fn collection(&mut self) -> Res<bool> {
        if self.last("Collection").is_some() {
            return Ok(true);
        }
        if !self.view_layer()? {
            return Ok(false);
        }
        let (Some(layer), Some(scene)) = (self.last("ViewLayer"), self.r.scene()) else { return Ok(false) };
        let Some(active) = self.follow(layer, self.main.dna::<dna::ViewLayer>(layer)?.active_collection) else {
            return Ok(false);
        };
        let collection = self.main.dna::<dna::LayerCollection>(active)?.collection;
        // Not for the scene's own.
        if collection == self.main.dna::<dna::Scene>(scene)?.master_collection {
            return Ok(false);
        }
        let Some(c) = self.follow(active, collection) else { return Ok(false) };
        self.push_id(c)?;
        Ok(true)
    }

    fn object(&mut self) -> Res<Option<DataPtr>> {
        if let Some(o) = self.last("Object") {
            return Ok(Some(o));
        }
        let Some(layer) = self.last("ViewLayer") else { return Ok(None) };
        let base = self.follow(layer, self.main.dna::<dna::ViewLayer>(layer)?.basact);
        let Some(base) = base else { return Ok(None) };
        let Some(o) = self.follow(base, self.main.dna::<dna::Base>(base)?.object) else { return Ok(None) };
        self.push_id(o)?;
        Ok(Some(o))
    }

    /// `wanted` is a type of object, or any.
    fn data(&mut self, wanted: Option<i16>) -> Res<bool> {
        let fits = |t: &[i16]| wanted.is_none_or(|w| t.contains(&w));
        if DATA_TYPES.iter().any(|(name, of)| fits(of) && self.last(name).is_some()) {
            return Ok(true);
        }
        let Some(at) = self.object()? else { return Ok(false) };
        let ob = *self.main.dna::<dna::Object>(at)?;
        if !fits(&[ob.r#type]) {
            return Ok(false);
        }
        let data = self.follow(at, ob.data);
        if ob.r#type == kind::EMPTY && ob.empty_drawtype != EMPTY_IMAGE {
            let is_image = data.is_some_and(|d| self.main.dna::<dna::ID>(d).is_ok_and(|i| i.name.starts_with(b"IM")));
            if is_image {
                self.path.push(PointerRna::default());
                return Ok(true);
            }
        }
        match data {
            Some(d) => self.push_id(d)?,
            None => self.path.push(PointerRna::default()),
        }
        Ok(true)
    }

    fn modifier(&mut self) -> Res<bool> {
        const ACTIVE: i16 = 1 << 2;
        let Some(at) = self.object()? else { return Ok(false) };
        let ob = *self.main.dna::<dna::Object>(at)?;
        let has = [
            kind::EMPTY,
            kind::MESH,
            kind::CURVES_LEGACY,
            kind::FONT,
            kind::SURF,
            kind::LATTICE,
            kind::GREASE_PENCIL,
            kind::CURVES,
            kind::POINTCLOUD,
            kind::VOLUME,
        ];
        if !has.contains(&ob.r#type) {
            return Ok(false);
        }
        if let Some(m) = self.pick::<dna::ModifierData>(at, &ob.modifiers, |m| m.flag & ACTIVE != 0) {
            self.push(Some(at), "Modifier", m)?;
        }
        Ok(true)
    }

    fn material(&mut self) -> Res<bool> {
        if self.last("Material").is_some() {
            return Ok(true);
        }
        let Some(at) = self.object()? else { return Ok(false) };
        let ob = *self.main.dna::<dna::Object>(at)?;
        // `OB_TYPE_SUPPORT_MATERIAL`.
        let t = ob.r#type;
        if !((kind::MESH..=kind::MBALL).contains(&t) || (kind::CURVES..=kind::GREASE_PENCIL).contains(&t)) {
            return Ok(false);
        }
        // `BKE_object_material_get` is what the property asks.
        let object = self.r.rna.id_pointer_create(at)?;
        let prop = object.type_.and_then(|t| self.r.rna.brna.struct_find_property(t, "active_material"));
        let material = prop.map(|p| self.r.rna.pointer_get(&object, p)).transpose()?;
        // A slot kept with the data shows the data on the way.
        let slot = (ob.actcol - 1).max(0) as usize;
        let of_data = match self.follow(at, ob.matbits) {
            Some(bits) => self.main.bytes(bits).and_then(|b| b.get(slot).copied()) == Some(0),
            None => false,
        };
        if of_data {
            self.data(None)?;
        }
        if let Some(m) = material.filter(|m| !m.is_null()) {
            self.path.push(m);
        }
        Ok(true)
    }

    fn bone(&mut self) -> Res<bool> {
        if !self.data(Some(kind::ARMATURE))? {
            return Ok(false);
        }
        let Some(at) = self.last("Armature") else { return Ok(false) };
        let arm = *self.main.dna::<dna::bArmature>(at)?;
        let (name, bone) = if arm.edbo.is_null() { ("Bone", arm.act_bone) } else { ("EditBone", arm.act_edbone) };
        let Some(bone) = self.follow(at, bone) else { return Ok(false) };
        self.push(Some(at), name, bone)?;
        Ok(true)
    }

    fn pose_bone(&mut self) -> Res<bool> {
        if self.last("PoseBone").is_some() {
            return Ok(true);
        }
        let Some(at) = self.object()? else { return Ok(false) };
        let ob = *self.main.dna::<dna::Object>(at)?;
        if ob.r#type != kind::ARMATURE {
            return Ok(false);
        }
        let Some(arm_at) = self.follow(at, ob.data) else { return Ok(false) };
        let arm = *self.main.dna::<dna::bArmature>(arm_at)?;
        let (Some(bone), Some(pose)) = (self.follow(arm_at, arm.act_bone), self.follow(at, ob.pose)) else {
            return Ok(false);
        };
        if !arm.edbo.is_null() {
            return Ok(false);
        }
        let name = self.main.dna::<dna::Bone>(bone)?.name;
        let channels = self.main.dna::<dna::bPose>(pose)?.chanbase;
        let same = |c: &dna::bPoseChannel| dna::str_of(&c.name) == dna::str_of(&name);
        let Some(c) = self.pick::<dna::bPoseChannel>(pose, &channels, same) else { return Ok(false) };
        self.push(Some(at), "PoseBone", c)?;
        Ok(true)
    }

    fn particle(&mut self) -> Res<bool> {
        /// `PSYS_CURRENT`.
        const CURRENT: i32 = 1 << 0;
        if self.last("ParticleSettings").is_some() {
            return Ok(true);
        }
        let Some(at) = self.object()? else { return Ok(false) };
        let ob = *self.main.dna::<dna::Object>(at)?;
        if ob.r#type != kind::MESH {
            return Ok(false);
        }
        let current = |p: &dna::ParticleSystem| p.flag & CURRENT != 0;
        if let Some(p) = self.pick::<dna::ParticleSystem>(at, &ob.particlesystem, current) {
            self.push(Some(at), "ParticleSystem", p)?;
        }
        Ok(true)
    }

    fn strip(&mut self) -> Res<Option<DataPtr>> {
        if let Some(s) = self.last("Strip") {
            return Ok(Some(s));
        }
        let Some(scene) = self.last("Scene") else { return Ok(None) };
        let Some(ed) = self.follow(scene, self.main.dna::<dna::Scene>(scene)?.ed) else { return Ok(None) };
        let Some(strip) = self.follow(ed, self.main.dna::<dna::Editing>(ed)?.act_strip) else { return Ok(None) };
        self.push(Some(scene), "Strip", strip)?;
        Ok(Some(strip))
    }

    fn strip_modifier(&mut self, scene: DataPtr) -> Res<bool> {
        const ACTIVE: u32 = 1 << 2;
        let Some(strip) = self.strip()? else { return Ok(false) };
        let list = self.main.dna::<dna::Strip>(strip)?.modifiers;
        let active = |m: &dna::StripModifierData| m.flag & ACTIVE != 0;
        if let Some(m) = self.pick::<dna::StripModifierData>(strip, &list, active) {
            self.push(Some(scene), "StripModifier", m)?;
        }
        Ok(true)
    }

    fn compositor(&mut self) -> Res<bool> {
        const ACTIVE: u8 = 1 << 2;
        if self.last("SceneCompositorEffect").is_some() {
            return Ok(true);
        }
        let Some(scene) = self.last("Scene") else { return Ok(false) };
        let list = self.main.dna::<dna::Scene>(scene)?.compositor_effects;
        let active = |e: &dna::SceneCompositorEffect| e.flags & ACTIVE != 0;
        if let Some(e) = self.pick::<dna::SceneCompositorEffect>(scene, &list, active) {
            self.push(Some(scene), "SceneCompositorEffect", e)?;
        }
        Ok(true)
    }

    /// `buttons_context_path`: whether there is something for a tab, with the path to it.
    fn make(&mut self, mainb: i16) -> Res<bool> {
        self.path.clear();
        let workspace = self.r.workspace();
        let of_strips = matches!(mainb, tab::STRIP | tab::STRIP_MODIFIER);
        let sequencer = match workspace {
            Some(w) => self.follow(w, self.main.dna::<dna::WorkSpace>(w)?.sequencer_scene),
            None => None,
        };
        let scene = self.r.scene();
        if let Some(id) = self.follow(self.space, self.sbuts.pinid) {
            self.push_id(id)?;
        } else if mainb != tab::TOOL {
            let Some(root) = (if of_strips { sequencer } else { scene }) else { return Ok(false) };
            self.push_id(root)?;
            let alone = matches!(
                mainb,
                tab::SCENE | tab::RENDER | tab::OUTPUT | tab::VIEW_LAYER | tab::WORLD | tab::COMPOSITOR
            );
            if !(alone || of_strips)
                && let Some(layer) = self.r.view_layer()
            {
                self.push(None, "ViewLayer", layer)?;
            }
        }
        match mainb {
            tab::SCENE | tab::RENDER | tab::OUTPUT => Ok(self.last("Scene").is_some()),
            tab::VIEW_LAYER => self.view_layer(),
            tab::WORLD => self.world(),
            tab::COLLECTION => self.collection(),
            tab::TOOL => Ok(true),
            tab::OBJECT | tab::PHYSICS | tab::CONSTRAINT => self.object().map(|o| o.is_some()),
            tab::MODIFIER => self.modifier(),
            tab::SHADERFX => {
                let Some(o) = self.object()? else { return Ok(false) };
                Ok(self.main.dna::<dna::Object>(o)?.r#type == kind::GREASE_PENCIL)
            }
            tab::DATA => self.data(None),
            tab::PARTICLE => self.particle(),
            tab::MATERIAL => self.material(),
            tab::BONE => Ok(self.bone()? || self.data(Some(kind::ARMATURE))?),
            tab::BONE_CONSTRAINT => self.pose_bone(),
            tab::STRIP => self.strip().map(|s| s.is_some()),
            tab::STRIP_MODIFIER => match sequencer {
                Some(s) => self.strip_modifier(s),
                None => Ok(false),
            },
            tab::COMPOSITOR => self.compositor(),
            _ => Ok(false),
        }
    }
}

/// `buttons_context_compute`: the tabs there are, which is shown, and the path to its data. None if
/// the context has no Properties editor.
pub fn compute(r: &Reader<'_, '_>) -> Res<Option<Shown>> {
    let Some(space) = r.c.space else { return Ok(None) };
    let main = r.rna.main()?;
    let Ok(sbuts) = main.dna::<SpaceProperties>(space).copied() else { return Ok(None) };
    let mut m = Maker { r, main, space, sbuts: &sbuts, path: Vec::new() };
    let mut out = Shown { mainb: sbuts.mainbuser, dataicon: sbuts.dataicon, flag: sbuts.flag, ..Shown::default() };
    let bit = |t: i16| 1 << t;
    for t in 0..tab::TOT {
        if !m.make(t)? {
            continue;
        }
        out.pathflag |= bit(t);
        if t == tab::DATA {
            let brna = r.rna.brna;
            out.dataicon = match m.path.last().and_then(|p| p.type_) {
                Some(_) if m.last("Light").is_some() => i32::from(Icon::OUTLINER_DATA_LIGHT.0),
                Some(type_) => brna.srna(type_).icon,
                None => i32::from(Icon::EMPTY_DATA.0),
            };
        }
    }
    // The tab the user chose, or the next best.
    let object = r.active_object().and_then(|o| main.dna::<dna::Object>(o).ok()).map(|o| o.r#type);
    let shades = matches!(object, Some(kind::LAMP | kind::CAMERA));
    let has = |t: i16| out.pathflag & bit(t) != 0;
    if !has(out.mainb) {
        out.mainb = if out.flag & SHADING_CONTEXT != 0 {
            // `buttons_shading_new_context`.
            if has(tab::MATERIAL) {
                tab::MATERIAL
            } else if shades && has(tab::DATA) {
                tab::DATA
            } else if has(tab::WORLD) {
                tab::WORLD
            } else {
                tab::RENDER
            }
        } else if out.pathflag & i32::from(tab::OBJECT) != 0 {
            // As the original has it: the tab's number, not its bit.
            tab::OBJECT
        } else {
            (0..tab::TOT).find(|t| has(*t)).unwrap_or(out.mainb)
        };
    }
    m.make(out.mainb)?;
    out.path = m.path;
    if out.pathflag & bit(out.mainb) == 0 {
        out.mainb = if out.pathflag & bit(tab::OBJECT) != 0 { tab::OBJECT } else { tab::SCENE };
    }
    // `buttons_shading_context`.
    if matches!(out.mainb, tab::MATERIAL | tab::WORLD | tab::TEXTURE) || out.mainb == tab::DATA && shades {
        out.flag |= SHADING_CONTEXT;
    } else {
        out.flag &= !SHADING_CONTEXT;
    }
    Ok(Some(out))
}

/// Keeps what was found with the editor, where its tabs are read from.
pub fn store(main: &mut dyn RnaData, space: DataPtr, s: &Shown) -> Res<()> {
    let sbuts = main.dna_mut::<SpaceProperties>(space)?;
    (sbuts.mainb, sbuts.pathflag, sbuts.dataicon, sbuts.flag) = (s.mainb, s.pathflag, s.dataicon, s.flag);
    Ok(())
}

/// The parts of the path its panel shows (`buttons_panel_context_draw`): the scene and the view layer
/// only in their own tabs.
#[must_use]
pub fn shown_path(brna: &rna::BlenderRna, s: &Shown) -> Vec<PointerRna> {
    let of_scene = matches!(s.mainb, tab::RENDER | tab::OUTPUT | tab::SCENE | tab::VIEW_LAYER | tab::WORLD);
    let of_strips = matches!(s.mainb, tab::STRIP | tab::STRIP_MODIFIER | tab::COMPOSITOR);
    let is = |p: &PointerRna, name: &str| p.type_.is_some() && p.type_ == brna.struct_find(name);
    let hides =
        |p: &&PointerRna| p.is_null() || is(p, "Scene") && !(of_scene || of_strips) || is(p, "ViewLayer") && !of_scene;
    s.path.iter().filter(|p| !hides(p)).cloned().collect()
}

/// `buttons_main_region_listener`.
pub fn main_region_listener(region: &mut ARegion, wmn: &Notifier) {
    if wmn.category == NC_SCREEN && wmn.data == ND_LAYER {
        region.tag_redraw();
    }
}

/// `buttons_header_region_message_subscribe`.
#[must_use]
pub fn header_region_message_subscribe(space: &SpaceProperties) -> Vec<Subject> {
    // Not only for tabs that need an active object: another view layer may have none, and other tabs.
    let mut out = vec![Subject::Prop("Window", "view_layer")];
    if !matches!(space.mainb, tab::RENDER | tab::OUTPUT | tab::SCENE | tab::WORLD) {
        out.push(Subject::Prop("ViewLayer", "name"));
    }
    if space.mainb == tab::TOOL {
        out.push(Subject::Prop("WorkSpace", "tools"));
    }
    out
}

/// `buttons_navigation_bar_region_message_subscribe`: the texture tab is there while the image editor
/// paints.
#[must_use]
pub fn navigation_bar_region_message_subscribe() -> Vec<Subject> {
    vec![Subject::Prop("Window", "view_layer"), Subject::Prop("SpaceImageEditor", "ui_mode")]
}

/// `buttons_area_listener`.
pub fn area_listener(area: &mut ScrArea, wmn: &Notifier) {
    let Some(SpaceData::Properties(space)) = area.spacedata.first().map(|s| &s.data) else { return };
    let mainb = space.mainb;
    // `buttons_area_redraw`: only when the tab is shown.
    let shown = |tabs: &[i16]| tabs.contains(&mainb);
    let (redraw, preview) = match wmn.category {
        NC_SCENE => match wmn.data {
            ND_RENDER_OPTIONS => (shown(&[tab::RENDER, tab::OUTPUT, tab::VIEW_LAYER]), false),
            ND_WORLD => (shown(&[tab::WORLD]), true),
            // Any tab can have animated properties.
            ND_FRAME | ND_OB_ACTIVE => (true, true),
            ND_KEYINGSET => (shown(&[tab::SCENE]), false),
            ND_RENDER_RESULT => (false, false),
            ND_NODES => (shown(&[tab::STRIP_MODIFIER]), false),
            ND_COMPO_RESULT => (shown(&[tab::COMPOSITOR]), false),
            _ => (true, false),
        },
        NC_OBJECT => match wmn.data {
            ND_TRANSFORM => (shown(&[tab::OBJECT, tab::DATA]), false),
            ND_POSE | ND_BONE_ACTIVE | ND_BONE_SELECT | ND_BONE_COLLECTION => {
                (shown(&[tab::BONE, tab::BONE_CONSTRAINT, tab::DATA]), false)
            }
            ND_MODIFIER => (wmn.action == NA_RENAME || shown(&[tab::MODIFIER, tab::PHYSICS]), false),
            ND_CONSTRAINT => (shown(&[tab::CONSTRAINT, tab::BONE_CONSTRAINT]), false),
            ND_SHADERFX => (shown(&[tab::SHADERFX]), false),
            ND_PARTICLE => (wmn.action == NA_EDITED && shown(&[tab::PARTICLE]), true),
            // The path shows the active particle system.
            ND_DRAW => (shown(&[tab::OBJECT, tab::DATA, tab::PHYSICS, tab::PARTICLE, tab::TOOL]), false),
            ND_DRAW_ANIMVIZ => (shown(&[tab::BONE, tab::OBJECT]), false),
            // Not all of an object's properties have an `ND_` of their own.
            _ => (true, false),
        },
        NC_GEOM => (matches!(wmn.data, ND_SELECT | ND_DATA | ND_VERTEX_GROUP), false),
        NC_MATERIAL => {
            let shades =
                matches!(wmn.data, ND_SHADING | ND_SHADING_DRAW | ND_SHADING_LINKS | ND_SHADING_PREVIEW | ND_NODES);
            (true, shades)
        }
        NC_WORLD => (shown(&[tab::WORLD]), true),
        NC_LAMP => (shown(&[tab::DATA]), true),
        NC_GROUP => (shown(&[tab::OBJECT]), false),
        NC_BRUSH => (shown(&[tab::TEXTURE, tab::TOOL]), false),
        NC_TEXTURE | NC_IMAGE => (wmn.action != NA_PAINTING, wmn.action != NA_PAINTING),
        NC_WORKSPACE => (shown(&[tab::TOOL]), false),
        NC_SPACE => (matches!(wmn.data, ND_SPACE_PROPERTIES | ND_SPACE_CHANGED), wmn.data == ND_SPACE_CHANGED),
        NC_ID => (matches!(wmn.action, NA_RENAME | NA_EDITED), false),
        NC_ANIMATION => match wmn.data {
            ND_KEYFRAME_PROP | ND_NLA_ACTCHANGE => (true, false),
            ND_KEYFRAME => (matches!(wmn.action, NA_EDITED | NA_ADDED | NA_REMOVED), false),
            ND_ANIMCHAN => (wmn.action == NA_SELECTED, false),
            _ => (false, false),
        },
        NC_GPENCIL => {
            let of_data = matches!(wmn.action, NA_EDITED | NA_ADDED | NA_REMOVED | NA_SELECTED | NA_RENAME);
            (if wmn.data == ND_DATA { of_data } else { wmn.action == NA_EDITED }, false)
        }
        // A new active node: another texture's preview.
        NC_NODE => (wmn.action == NA_SELECTED, wmn.action == NA_SELECTED && shown(&[tab::TEXTURE])),
        NC_WM => (wmn.data == ND_UNDO, wmn.data == ND_UNDO),
        NC_SCREEN => (wmn.data == ND_LAYOUTSET, wmn.data == ND_LAYOUTSET),
        NC_LINESTYLE => (true, true),
        _ => (false, false),
    };
    if redraw || wmn.data == ND_KEYS {
        area.tag_redraw();
    }
    if preview && let Some(SpaceData::Properties(space)) = area.spacedata.first_mut().map(|s| &mut s.data) {
        space.preview = 1;
    }
}
