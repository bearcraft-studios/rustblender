// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2009 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The context (`bContext`): where the pointer is, and what that makes active and selected.
//!
//! Ported from blenkernel/intern/context.cc, editors/screen/screen_context.cc and
//! editors/space_buttons/buttons_context.cc (v5.3.1): the window's data, the active object in all
//! its modes, objects by what they are, and the Properties editor's scene, world, object and data.
//! Strips, keyframes, bones and Grease Pencil wait for their editors.

use dna::{DnaStruct, ListBase, Ptr};
use rna::{Data, DataPtr, EnumPropertyItem, PointerRna, PropertyKind, Res, Rna, RnaData, RnaError, StructId};

/// Where in the windows something happens (`bContext::wm`), as data of the file or program.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Context {
    pub manager: Option<DataPtr>,
    pub window: Option<DataPtr>,
    pub screen: Option<DataPtr>,
    pub area: Option<DataPtr>,
    pub region: Option<DataPtr>,
    /// What an area shows (`area->spacedata.first`).
    pub space: Option<DataPtr>,
    pub preferences: Option<DataPtr>,
}

/// A member of the context.
#[derive(Clone, Debug, PartialEq)]
pub enum Member {
    Pointer(PointerRna),
    List(Vec<PointerRna>),
    Text(String),
    /// Known, but there is none now.
    None,
}

/// The items of a list, by their `next` pointers.
pub fn list_items(main: &dyn RnaData, owner: DataPtr, list: &ListBase) -> Vec<DataPtr> {
    let mut out = Vec::new();
    let mut at = main.find(owner, list.first_);
    while let Some(p) = at {
        // A broken file may go in circles.
        if out.len() > 1_000_000 {
            break;
        }
        out.push(p);
        at = main.read::<Ptr>(p).ok().filter(|n| !n.is_null()).and_then(|n| main.find(p, n));
    }
    out
}

pub(crate) fn follow(main: &dyn RnaData, from: DataPtr, to: Ptr) -> Option<DataPtr> {
    if to.is_null() { None } else { main.find(from, to) }
}

/// The layout a window shows. The pointer to it is cleared in files, where the workspace knows what
/// it last showed in each window (`BKE_workspace_active_layout_get`,
/// `workspace_relation_get_data_matching_parent`).
fn active_layout(main: &dyn RnaData, hook: DataPtr, winid: i32) -> Option<DataPtr> {
    let h = *main.dna::<dna::WorkSpaceInstanceHook>(hook).ok()?;
    if let Some(layout) = follow(main, hook, h.act_layout) {
        return Some(layout);
    }
    let workspace = follow(main, hook, h.active)?;
    let relations = main.dna::<dna::WorkSpace>(workspace).ok()?.hook_layout_relations;
    list_items(main, workspace, &relations).into_iter().find_map(|r| {
        let relation = *main.dna::<dna::WorkSpaceDataRelation>(r).ok()?;
        if relation.parentid == winid { follow(main, r, relation.value) } else { None }
    })
}

/// `eObjectMode`.
mod mode {
    pub const EDIT: i32 = 1 << 0;
    pub const SCULPT: i32 = 1 << 1;
    pub const VERTEX_PAINT: i32 = 1 << 2;
    pub const WEIGHT_PAINT: i32 = 1 << 3;
    pub const TEXTURE_PAINT: i32 = 1 << 4;
    pub const PARTICLE_EDIT: i32 = 1 << 5;
    pub const POSE: i32 = 1 << 6;
    pub const PAINT_GREASE_PENCIL: i32 = 1 << 8;
    pub const SCULPT_GREASE_PENCIL: i32 = 1 << 9;
    pub const WEIGHT_GREASE_PENCIL: i32 = 1 << 10;
    pub const VERTEX_GREASE_PENCIL: i32 = 1 << 11;
    pub const SCULPT_CURVES: i32 = 1 << 12;
}

/// `ObjectType`.
mod kind {
    pub const MESH: i16 = 1;
    pub const CURVES_LEGACY: i16 = 2;
    pub const SURF: i16 = 3;
    pub const FONT: i16 = 4;
    pub const MBALL: i16 = 5;
    pub const LATTICE: i16 = 22;
    pub const ARMATURE: i16 = 25;
    pub const CURVES: i16 = 27;
    pub const POINTCLOUD: i16 = 28;
    pub const GREASE_PENCIL: i16 = 30;
}

/// The flags of a `Base` (`VISIBLE` is `BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT`).
mod base {
    pub const SELECTED: i16 = 1 << 0;
    pub const SELECTABLE: i16 = 1 << 2;
    pub const VISIBLE: i16 = 1 << 1;
}

/// Answers for a context.
pub struct Reader<'r, 'a> {
    pub c: &'r Context,
    pub rna: &'r Rna<'a>,
}

impl Reader<'_, '_> {
    fn main(&self) -> Res<&dyn RnaData> {
        self.rna.main()
    }

    fn window(&self) -> Option<(DataPtr, &dna::wmWindow)> {
        let w = self.c.window?;
        Some((w, self.main().ok()?.dna(w).ok()?))
    }

    /// What the properties' callbacks read of the context.
    pub fn pointers(&self) -> rna::ContextPointers {
        rna::ContextPointers {
            window_manager: self.c.manager,
            window: self.c.window,
            workspace: self.workspace(),
            screen: self.c.screen,
            preferences: self.c.preferences,
            area: self.c.area,
            region: self.c.region,
            space: self.c.space,
            scene: self.scene(),
            view_layer: self.view_layer(),
            object: self.active_object(),
        }
    }

    /// `WM_window_get_active_scene`.
    #[must_use]
    pub fn scene(&self) -> Option<DataPtr> {
        let (at, w) = self.window()?;
        let child = follow(self.main().ok()?, at, w.parent);
        if let Some(parent) = child {
            let p: &dna::wmWindow = self.main().ok()?.dna(parent).ok()?;
            return follow(self.main().ok()?, parent, p.scene);
        }
        follow(self.main().ok()?, at, w.scene)
    }

    /// `WM_window_get_active_view_layer`.
    #[must_use]
    pub fn view_layer(&self) -> Option<DataPtr> {
        let main = self.main().ok()?;
        let scene = self.scene()?;
        let layers = list_items(main, scene, &main.dna::<dna::Scene>(scene).ok()?.view_layers);
        let wanted = self.window().map(|w| w.1.view_layer_name);
        let named = |l: &&DataPtr| main.dna::<dna::ViewLayer>(**l).is_ok_and(|v| Some(v.name) == wanted);
        layers.iter().find(named).or(layers.first()).copied()
    }

    /// `WM_window_get_active_workspace`.
    #[must_use]
    pub fn workspace(&self) -> Option<DataPtr> {
        let main = self.main().ok()?;
        let (at, w) = self.window()?;
        let hook = follow(main, at, w.workspace_hook)?;
        follow(main, hook, main.dna::<dna::WorkSpaceInstanceHook>(hook).ok()?.active)
    }

    fn bases(&self) -> Vec<(DataPtr, dna::Base)> {
        let Some(layer) = self.view_layer() else { return Vec::new() };
        let Ok(main) = self.main() else { return Vec::new() };
        let Ok(l) = main.dna::<dna::ViewLayer>(layer) else { return Vec::new() };
        list_items(main, layer, &l.object_bases)
            .into_iter()
            .filter_map(|b| Some((b, *main.dna::<dna::Base>(b).ok()?)))
            .collect()
    }

    /// `BKE_view_layer_active_object_get`.
    #[must_use]
    pub fn active_object(&self) -> Option<DataPtr> {
        let main = self.main().ok()?;
        let layer = self.view_layer()?;
        let base = follow(main, layer, main.dna::<dna::ViewLayer>(layer).ok()?.basact)?;
        follow(main, base, main.dna::<dna::Base>(base).ok()?.object)
    }

    fn object(&self, at: DataPtr) -> Option<&dna::Object> {
        self.main().ok()?.dna(at).ok()
    }

    /// The active object if it is in one of some modes.
    fn object_in(&self, modes: i32) -> Option<DataPtr> {
        self.active_object().filter(|o| self.object(*o).is_some_and(|o| o.mode & modes != 0))
    }

    /// `BKE_view_layer_edit_object_get`.
    #[must_use]
    pub fn edit_object(&self) -> Option<DataPtr> {
        self.object_in(mode::EDIT)
    }

    /// `CTX_data_mode_enum`: its place in the list of modes.
    #[must_use]
    pub fn mode(&self) -> i32 {
        const OBJECT: i32 = 16;
        let Some(active) = self.active_object().and_then(|o| self.object(o)) else { return OBJECT };
        let (t, m) = (active.r#type, active.mode);
        if m & mode::EDIT != 0 {
            let all = [
                kind::MESH,
                kind::CURVES_LEGACY,
                kind::SURF,
                kind::FONT,
                kind::ARMATURE,
                kind::MBALL,
                kind::LATTICE,
                kind::CURVES,
                kind::GREASE_PENCIL,
                kind::POINTCLOUD,
            ];
            return all.iter().position(|k| *k == t).map_or(OBJECT, |i| i as i32);
        }
        let pencil = t == kind::GREASE_PENCIL;
        let all = [
            (mode::POSE, 10, true),
            (mode::SCULPT, 11, true),
            (mode::WEIGHT_PAINT, 12, true),
            (mode::VERTEX_PAINT, 13, true),
            (mode::TEXTURE_PAINT, 14, true),
            (mode::PARTICLE_EDIT, 15, true),
            (mode::PAINT_GREASE_PENCIL, 23, pencil),
            (mode::SCULPT_GREASE_PENCIL, 24, pencil),
            (mode::WEIGHT_GREASE_PENCIL, 25, pencil),
            (mode::VERTEX_GREASE_PENCIL, 26, pencil),
            (mode::SCULPT_CURVES, 22, true),
        ];
        all.iter().find(|(bit, _, fits)| m & bit != 0 && *fits).map_or(OBJECT, |e| e.1)
    }

    fn type_(&self, name: &str) -> Res<StructId> {
        self.rna.brna.struct_find(name).ok_or(RnaError::WrongType)
    }

    fn id(&self, at: Option<DataPtr>) -> Res<Member> {
        at.map_or(Ok(Member::None), |p| self.rna.id_pointer_create(p).map(Member::Pointer))
    }

    /// Data owned by an ID.
    fn inner(&self, owner: Option<DataPtr>, name: &str, at: Option<DataPtr>) -> Res<Member> {
        let Some(at) = at else { return Ok(Member::None) };
        self.rna.pointer_create(owner, self.type_(name)?, Data::Dna(at)).map(Member::Pointer)
    }

    fn objects(&self, keep: impl Fn(&dna::Base, &dna::Object) -> bool) -> Res<Member> {
        let main = self.main()?;
        let mut out = Vec::new();
        for (at, b) in self.bases() {
            let Some(o) = follow(main, at, b.object) else { continue };
            if self.object(o).is_some_and(|ob| keep(&b, ob)) {
                out.push(self.rna.id_pointer_create(o)?);
            }
        }
        Ok(Member::List(out))
    }

    /// The data an object shows, if it is of a type (`buttons_context_path_data`).
    fn object_data(&self, name: &str) -> Res<Member> {
        let main = self.main()?;
        let data = self.active_object().and_then(|o| follow(main, o, self.object(o)?.data));
        let Some(data) = data else { return Ok(Member::None) };
        let ptr = self.rna.id_pointer_create(data)?;
        let wanted = self.type_(name)?;
        let is = ptr.type_.is_some_and(|t| self.rna.brna.struct_is_a(t, wanted));
        Ok(if is { Member::Pointer(ptr) } else { Member::None })
    }

    /// `CTX_data_collection`: the active one of the view layer.
    fn collection(&self) -> Res<Member> {
        let main = self.main()?;
        let layer = self.layer_collection();
        let at = layer.and_then(|l| follow(main, l, main.dna::<dna::LayerCollection>(l).ok()?.collection));
        // The scene's own collection belongs to the scene.
        match at.filter(|a| main.owner(*a) == Some(*a)) {
            Some(a) => self.id(Some(a)),
            None => self.inner(self.scene(), "Collection", at),
        }
    }

    fn layer_collection(&self) -> Option<DataPtr> {
        let main = self.main().ok()?;
        let layer = self.view_layer()?;
        follow(main, layer, main.dna::<dna::ViewLayer>(layer).ok()?.active_collection)
    }

    /// What the Properties editor adds (`buttons_context`); none if it has no such member.
    fn properties_member(&self, name: &str) -> Res<Option<Member>> {
        let main = self.main()?;
        Ok(Some(match name {
            "world" => {
                let scene = self.scene();
                self.id(scene.and_then(|s| follow(main, s, main.dna::<dna::Scene>(s).ok()?.world)))?
            }
            "mesh" => self.object_data("Mesh")?,
            "armature" => self.object_data("Armature")?,
            "lattice" => self.object_data("Lattice")?,
            "curve" => self.object_data("Curve")?,
            "curves" => self.object_data("Curves")?,
            "meta_ball" => self.object_data("MetaBall")?,
            "light" => self.object_data("Light")?,
            "speaker" => self.object_data("Speaker")?,
            "lightprobe" => self.object_data("LightProbe")?,
            "camera" => self.object_data("Camera")?,
            "pointcloud" => self.object_data("PointCloud")?,
            "volume" => self.object_data("Volume")?,
            "grease_pencil" => self.object_data("GreasePencil")?,
            "material" | "material_slot" => {
                let Some(o) = self.active_object() else { return Ok(Some(Member::None)) };
                let o = self.rna.id_pointer_create(o)?;
                let find = |n: &str| o.type_.and_then(|t| self.rna.brna.struct_find_property(t, n));
                if name == "material" {
                    let p = find("active_material").ok_or(RnaError::WrongType)?;
                    Member::Pointer(self.rna.pointer_get(&o, p)?)
                } else {
                    let slots = find("material_slots").ok_or(RnaError::WrongType)?;
                    let index = find("active_material_index").ok_or(RnaError::WrongType)?;
                    let at = self.rna.int_get(&o, index)?;
                    self.rna.collection_lookup_int(&o, slots, at)?.map_or(Member::None, Member::Pointer)
                }
            }
            _ => return Ok(None),
        }))
    }

    /// `CTX_data_pointer_get` and the members every context has; none for an unknown name.
    pub fn member(&self, name: &str) -> Res<Option<Member>> {
        let main = self.main()?;
        let c = self.c;
        if self.area_shows("SpaceProperties")
            && let Some(m) = self.properties_member(name)?
        {
            return Ok(Some(m));
        }
        let visible = |b: &dna::Base| b.flag & base::VISIBLE != 0;
        let selected = |b: &dna::Base| visible(b) && b.flag & base::SELECTED != 0;
        // `BKE_id_is_editable`: not from another file.
        let editable = |o: &dna::Object| o.id.lib.is_null();
        Ok(Some(match name {
            "window_manager" => self.id(c.manager)?,
            "window" => self.inner(c.manager, "Window", c.window)?,
            "workspace" => self.id(self.workspace())?,
            "screen" => self.id(c.screen)?,
            "area" => self.inner(c.screen.or(c.manager), "Area", c.area)?,
            "region" => self.inner(c.screen.or(c.manager), "Region", c.region)?,
            "region_popup" => Member::None,
            "space_data" => self.inner(c.screen.or(c.manager), "Space", c.space)?,
            "region_data" => {
                let r = c.region.and_then(|r| main.dna::<dna::ARegion>(r).ok().map(|a| (r, a.regiondata)));
                let at = r.and_then(|(r, d)| follow(main, r, d)).filter(|_| self.area_shows("SpaceView3D"));
                self.inner(c.screen, "RegionView3D", at)?
            }
            "blend_data" => Member::Pointer(self.rna.main_pointer_create()?),
            "scene" | "sequencer_scene" => self.id(self.scene())?,
            "view_layer" => self.inner(self.scene(), "ViewLayer", self.view_layer())?,
            "collection" => self.collection()?,
            "layer_collection" => self.inner(self.scene(), "LayerCollection", self.layer_collection())?,
            "engine" => {
                let engine = self.scene().and_then(|s| Some(main.dna::<dna::Scene>(s).ok()?.r.engine));
                let text = engine.map(|e| e.iter().take_while(|b| **b != 0).copied().collect::<Vec<u8>>());
                Member::Text(String::from_utf8(text.unwrap_or_default()).unwrap_or_default())
            }
            "tool_settings" => {
                let scene = self.scene();
                let at = scene.and_then(|s| follow(main, s, main.dna::<dna::Scene>(s).ok()?.toolsettings));
                self.inner(scene, "ToolSettings", at)?
            }
            "preferences" => self.inner(None, "Preferences", c.preferences)?,
            "mode" => Member::Text(self.mode_name()),
            "object" | "active_object" => self.id(self.active_object())?,
            "edit_object" => self.id(self.edit_object())?,
            "sculpt_object" => self.id(self.object_in(mode::SCULPT))?,
            "vertex_paint_object" => self.id(self.object_in(mode::VERTEX_PAINT))?,
            "weight_paint_object" => self.id(self.object_in(mode::WEIGHT_PAINT | mode::WEIGHT_GREASE_PENCIL))?,
            "image_paint_object" => self.id(self.object_in(mode::TEXTURE_PAINT))?,
            "particle_edit_object" => self.id(self.object_in(mode::PARTICLE_EDIT))?,
            // An armature that deforms the active object counts too, with modifiers.
            "pose_object" => self.id(self.object_in(mode::POSE))?,
            "visible_objects" => self.objects(|b, _| visible(b))?,
            "selectable_objects" => self.objects(|b, _| visible(b) && b.flag & base::SELECTABLE != 0)?,
            "selected_objects" => self.objects(|b, _| selected(b))?,
            "selected_editable_objects" => self.objects(|b, o| selected(b) && editable(o))?,
            "editable_objects" => self.objects(|b, o| visible(b) && editable(o))?,
            "objects_in_mode" | "objects_in_mode_unique_data" => {
                let m = self.active_object().and_then(|o| self.object(o)).map_or(0, |o| o.mode);
                if m == 0 { Member::List(Vec::new()) } else { self.objects(|b, o| visible(b) && o.mode == m)? }
            }
            "selected_ids" if self.area_shows("SpaceOutliner") => self.objects(|b, _| selected(b))?,
            "active_bone"
            | "active_pose_bone"
            | "active_operator"
            | "asset"
            | "asset_library_reference"
            | "gizmo_group"
            | "active_nla_track"
            | "active_nla_strip"
            | "annotation_data"
            | "annotation_data_owner"
            | "active_annotation_layer"
            | "active_action"
            | "active_editable_fcurve"
            | "active_strip"
            | "ui_list"
            | "property"
            | "grease_pencil"
            | "button_pointer"
            | "button_prop"
            | "button_operator"
            | "id"
            | "texture_slot"
            | "world"
            | "bone"
            | "edit_bone"
            | "pose_bone"
            | "particle_system"
            | "cloth"
            | "soft_body"
            | "fluid"
            | "collision"
            | "brush"
            | "dynamic_paint"
            | "line_style"
            | "gpencil"
            | "active_file"
            | "edit_movieclip"
            | "edit_mask"
            | "edit_image"
            | "edit_text"
            | "active_node" => Member::None,
            "selected_bones"
            | "selected_editable_bones"
            | "visible_bones"
            | "editable_bones"
            | "visible_pose_bones"
            | "selected_pose_bones"
            | "selected_pose_bones_from_active_object"
            | "selected_nla_strips"
            | "selected_visible_actions"
            | "selected_editable_actions"
            | "selected_editable_fcurves"
            | "selected_visible_fcurves"
            | "visible_fcurves"
            | "editable_fcurves"
            | "selected_editable_keyframes"
            | "strips"
            | "selected_strips"
            | "selected_editable_strips"
            | "selected_movieclip_tracks"
            | "selected_nodes"
            | "selected_assets"
            | "selected_files"
            | "markers"
            | "selected_markers" => Member::List(Vec::new()),
            _ => return Ok(None),
        }))
    }

    /// Whether the area shows an editor, by the name of its type.
    fn area_shows(&self, name: &str) -> bool {
        let space = self.c.space.and_then(|s| self.inner(None, "Space", Some(s)).ok());
        let Some(Member::Pointer(p)) = space else { return false };
        p.type_.is_some_and(|t| *self.rna.brna.srna(t).identifier == *name)
    }

    /// The mode as scripts name it: `EDIT_MESH`.
    fn mode_name(&self) -> String {
        let mode = self.mode();
        let context = self.rna.brna.struct_find("Context");
        let prop = context.and_then(|c| self.rna.brna.struct_find_property(c, "mode"));
        let items: &[EnumPropertyItem] = match prop.map(|p| &self.rna.brna.prop(p).kind) {
            Some(PropertyKind::Enum(k)) => k.items(),
            _ => &[],
        };
        let found = rna::enum_from_value(items, mode).and_then(|i| items.get(i));
        found.map_or_else(|| "OBJECT".to_owned(), |i| i.identifier.to_string())
    }
}

/// `BKE_main_id_refcount_recompute`, for the pointers the start-up file has: files keep no counts.
/// Scenes, workspaces and window managers have a user of their own; the rest are counted from
/// collections (objects, collections), objects (data, materials), data (materials) and scenes
/// (worlds). What only modifiers, constraints, nodes or brushes use counts as unused until
/// `BKE_library_foreach_ID_link` is ported.
fn count_users(main: &mut dyn RnaData) {
    const FAKE_USER: i16 = 1 << 9;
    let mut used: Vec<DataPtr> = Vec::new();
    let materials = |main: &dyn RnaData, at: DataPtr, mat: Ptr, n: usize| -> Vec<DataPtr> {
        let Some(slots) = follow(main, at, mat) else { return Vec::new() };
        let slot = |i: usize| main.read::<Ptr>(slots.offset(i * size_of::<Ptr>())).ok();
        (0..n).filter_map(|i| follow(main, at, slot(i)?)).collect()
    };
    {
        let main = &*main;
        let mut collections = main.ids(*b"GR");
        for scene in main.ids(*b"SC") {
            let Ok(s) = main.dna::<dna::Scene>(scene) else { continue };
            used.extend(follow(main, scene, s.world));
            collections.extend(follow(main, scene, s.master_collection));
        }
        for c in collections {
            let Ok(collection) = main.dna::<dna::Collection>(c).copied() else { continue };
            for o in list_items(main, c, &collection.gobject) {
                used.extend(main.dna::<dna::CollectionObject>(o).ok().and_then(|l| follow(main, o, l.ob)));
            }
            for k in list_items(main, c, &collection.children) {
                used.extend(main.dna::<dna::CollectionChild>(k).ok().and_then(|l| follow(main, k, l.collection)));
            }
        }
        for ob in main.ids(*b"OB") {
            let Ok(o) = main.dna::<dna::Object>(ob) else { continue };
            used.extend(follow(main, ob, o.data));
            used.extend(materials(main, ob, o.mat, o.totcol.max(0) as usize));
        }
        for me in main.ids(*b"ME") {
            let Ok(m) = main.dna::<dna::Mesh>(me) else { continue };
            used.extend(follow(main, me, m.key));
            used.extend(materials(main, me, m.mat, m.totcol.max(0) as usize));
        }
        for cu in main.ids(*b"CU") {
            let Ok(c) = main.dna::<dna::Curve>(cu) else { continue };
            used.extend(materials(main, cu, c.mat, c.totcol.max(0) as usize));
        }
    }
    let mut counts: std::collections::HashMap<DataPtr, i32> = std::collections::HashMap::new();
    for id in used {
        *counts.entry(id).or_default() += 1;
    }
    for code in [*b"SC", *b"WM", *b"WS", *b"GR", *b"OB", *b"ME", *b"CU", *b"MA", *b"WO", *b"CA", *b"LA", *b"KE"] {
        let always = i32::from(matches!(&code, b"SC" | b"WM" | b"WS"));
        for id in main.ids(code) {
            let n = counts.get(&id).copied().unwrap_or(0);
            if let Ok(i) = main.dna_mut::<dna::ID>(id) {
                i.us = i32::from(i.flag & FAKE_USER != 0) + always + n;
            }
        }
    }
}

/// What reading a file does to its data that the interface shows: areas show no other editor than
/// their own (`BKE_screen_area_blend_read_after_liblink`), and users are counted. Both are for the
/// file's reader to do.
/// The user's preferences become part of the data; where they are is the answer.
pub fn after_reading(main: &mut dyn RnaData, preferences: &dna::UserDef) -> Option<DataPtr> {
    count_users(main);
    let mut all = Vec::new();
    for screen in main.ids(*b"SR").into_iter().chain(main.ids(*b"SN")) {
        let list = main.dna::<dna::bScreen>(screen).map(|s| s.areabase);
        all.extend(list.map(|l| list_items(main, screen, &l)).unwrap_or_default());
    }
    for manager in main.ids(*b"WM") {
        let Ok(windows) = main.dna::<dna::wmWindowManager>(manager).map(|m| m.windows) else { continue };
        for window in list_items(main, manager, &windows) {
            let list = main.dna::<dna::wmWindow>(window).map(|w| w.global_areas.areabase);
            all.extend(list.map(|l| list_items(main, window, &l)).unwrap_or_default());
        }
    }
    for area in all {
        if let Ok(a) = main.dna_mut::<dna::ScrArea>(area) {
            (a.butspacetype, a.butspacetype_subtype) = (0, 0);
        }
    }
    // Owned by nothing: a block no one has makes it its own.
    let nothing = DataPtr { addr: Ptr::default(), block: u32::MAX };
    let at = main.alloc(nothing, dna::UserDef::SDNA_INDEX, bytemuck::bytes_of(preferences));
    Some(at)
}

/// The windows of a file and what each shows: all the contexts there are, one for each region.
pub fn contexts(main: &dyn RnaData) -> Res<Vec<(Context, u8, i16)>> {
    let mut out = Vec::new();
    for manager in main.ids(*b"WM") {
        let windows = main.dna::<dna::wmWindowManager>(manager)?.windows;
        for window in list_items(main, manager, &windows) {
            let w = *main.dna::<dna::wmWindow>(window)?;
            let mut base = Context { manager: Some(manager), window: Some(window), ..Context::default() };
            // Bars of the window itself, then those of the screen.
            let hook = follow(main, window, w.workspace_hook);
            let layout = hook.and_then(|h| active_layout(main, h, w.winid));
            let screen = layout.and_then(|l| follow(main, l, main.dna::<dna::WorkSpaceLayout>(l).ok()?.screen));
            base.screen = screen;
            let mut areas = list_items(main, window, &w.global_areas.areabase);
            if let Some(s) = screen {
                areas.extend(list_items(main, s, &main.dna::<dna::bScreen>(s)?.areabase));
            }
            for area in areas {
                let a = *main.dna::<dna::ScrArea>(area)?;
                let space = main.find(area, a.spacedata.first_);
                for region in list_items(main, area, &a.regionbase) {
                    let r = main.dna::<dna::ARegion>(region)?;
                    let c = Context { area: Some(area), space, region: Some(region), ..base };
                    out.push((c, a.spacetype, r.regiontype));
                }
            }
        }
    }
    Ok(out)
}
