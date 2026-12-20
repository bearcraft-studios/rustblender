// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/depsgraph_query_iter.cc (v5.3.1).

//! The objects to draw or to render: those of the view layer and their instances, as they are
//! evaluated.
//!
//! ```ignore
//! for shown in graph.object_iter(&main, ObjectIterSettings::RENDER_ENGINE) {
//!     let object = graph.eval(shown.id_node);
//!     draw(object, shown.object_to_world);
//! }
//! ```
//!
//! **Seam:** what is previewed in a viewer node (`DEGObjectIterSettings::viewer_path`) waits for
//! geometry nodes.

use crate::depsgraph::{Depsgraph, EvalMode};
use crate::node::LinkedState;
use crate::object_dupli::{DupliCache, DupliObject, object_duplilist};
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use blenkernel::object_runtime::{
    OB_VISIBLE_INSTANCES, OB_VISIBLE_PARTICLES, OB_VISIBLE_SELF, ObjectRuntime, object_visibility,
};
use blenlib::Float4x4;
use dna::Object;

/// `DEGObjectIterSettings`: which objects are gone through.
#[derive(Debug, Clone, Copy)]
pub struct ObjectIterSettings<'s> {
    /// Objects of the view layer (`DEG_ITER_OBJECT_FLAG_LINKED_DIRECTLY`).
    pub linked_directly: bool,
    /// Those only there because something uses them. They may not be fully evaluated.
    pub linked_indirectly: bool,
    /// Those of background scenes.
    pub linked_via_set: bool,
    /// Without hidden ones.
    pub only_visible: bool,
    /// With instances.
    pub instances: bool,
    /// Only these (originals), for local view.
    pub included: Option<&'s [IdRef]>,
}

impl ObjectIterSettings<'_> {
    /// `DEG_OBJECT_ITER_FOR_RENDER_ENGINE_FLAGS`.
    pub const RENDER_ENGINE: ObjectIterSettings<'static> = ObjectIterSettings {
        linked_directly: true,
        linked_indirectly: false,
        linked_via_set: true,
        only_visible: true,
        instances: true,
        included: None,
    };
}

/// An object to draw: of the view layer, or an instance of one.
#[derive(Debug, Clone)]
pub struct DrawObject {
    /// The original.
    pub ob: IdRef,
    /// Where its evaluated copy is: [`Depsgraph::eval`].
    pub id_node: u32,
    /// The data to draw with it, as an original.
    pub ob_data: Option<IdRef>,
    pub object_to_world: Float4x4,
    pub world_to_object: Float4x4,
    pub is_negative_scale: bool,
    /// `eBase_Flag`s: an instance is selected with its instancer.
    pub base_flag: i32,
    pub base_local_view_bits: u16,
    pub local_collections_bits: u16,
    pub color: [f32; 4],
    /// `Object.dt`: how it is drawn at most.
    pub dt: i8,
    /// `OB_VISIBLE_*`: what of the object itself is shown.
    pub visibility: u8,
    /// Who makes the instance, and which it is.
    pub dupli: Option<(IdRef, DupliObject)>,
}

/// What an instance takes from the object that makes it.
struct Instancer {
    ob: IdRef,
    base_flag: i32,
    base_local_view_bits: u16,
    local_collections_bits: u16,
    color: [f32; 4],
    dt: i8,
}

/// `DEG_OBJECT_ITER_BEGIN`.
pub struct ObjectIter<'g> {
    graph: &'g Depsgraph,
    main: &'g Main,
    settings: ObjectIterSettings<'g>,
    id_node: u32,
    instancer: Option<Instancer>,
    duplis: std::vec::IntoIter<DupliObject>,
    cache: DupliCache,
}

impl Depsgraph {
    /// The objects in the order of the graph, each followed by its instances.
    #[must_use]
    pub fn object_iter<'g>(&'g self, main: &'g Main, settings: ObjectIterSettings<'g>) -> ObjectIter<'g> {
        ObjectIter {
            graph: self,
            main,
            settings,
            id_node: 0,
            instancer: None,
            duplis: Vec::new().into_iter(),
            cache: DupliCache::default(),
        }
    }

    /// `deg_object_hide_original`: objects that are shown as instances on their parent aren't
    /// themselves, except while working.
    fn hides_original(&self, main: &Main, ob: &Object, dupli: Option<&DupliObject>) -> bool {
        if self.mode != EvalMode::Render && dupli.is_none() {
            return false;
        }
        let hiding = OB_DUPLIVERTS | OB_DUPLIFACES;
        if dupli.is_some_and(|d| d.kind & hiding != 0) {
            return false;
        }
        let parent = main.find(ob.parent).and_then(|p| self.evaluated(p));
        parent.is_some_and(|p| p.data.own::<Object>().is_some_and(|p| i32::from(p.transflag) & hiding != 0))
    }
}

impl ObjectIter<'_> {
    /// `deg_iterator_duplis_step`.
    fn next_dupli(&mut self) -> Option<DrawObject> {
        let instancer = self.instancer.as_ref()?;
        loop {
            let Some(dupli) = self.duplis.next() else {
                self.instancer = None;
                return None;
            };
            if dupli.no_draw || self.settings.included.is_some_and(|i| !i.contains(&dupli.ob)) {
                continue;
            }
            let Some(id_node) = self.graph.find_id_node(dupli.ob) else { continue };
            let Some(e) = self.graph.eval(id_node) else { continue };
            let Some(ob) = e.data.own::<Object>() else { continue };
            // `DEG_iterator_dupli_is_visible`.
            if i32::from(ob.r#type) != OB_MBALL && self.graph.hides_original(self.main, ob, Some(&dupli)) {
                continue;
            }
            // `DEG_iterator_temp_object_from_dupli`.
            let base_flag = instancer.base_flag | BASE_FROM_DUPLI | BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
            let runtime = ObjectRuntime { base_flag, ..e.object.clone() };
            let visibility = object_visibility(ob, &runtime, self.graph.mode == EvalMode::Render);
            if visibility & (OB_VISIBLE_SELF | OB_VISIBLE_PARTICLES) == 0 {
                continue;
            }
            return Some(DrawObject {
                ob: dupli.ob,
                id_node,
                ob_data: dupli.ob_data,
                object_to_world: dupli.mat,
                world_to_object: dupli.mat.inverted().unwrap_or(Float4x4([[0.0; 4]; 4])),
                is_negative_scale: dupli.mat.is_negative(),
                base_flag,
                base_local_view_bits: instancer.base_local_view_bits,
                local_collections_bits: instancer.local_collections_bits,
                color: instancer.color,
                dt: ob.dt.min(instancer.dt),
                visibility,
                dupli: Some((instancer.ob, dupli)),
            });
        }
    }

    /// `deg_iterator_objects_step`: the next object of the graph; `Err` when there is only what it
    /// makes instances of.
    fn next_object(&mut self) -> Option<Result<DrawObject, ()>> {
        loop {
            let id_node = self.id_node;
            let node = self.graph.id_nodes.get(id_node as usize)?;
            self.id_node += 1;
            let settings = &self.settings;
            let is_asked = match node.linked_state {
                LinkedState::Directly => settings.linked_directly,
                LinkedState::ViaSet => settings.linked_via_set,
                LinkedState::Indirectly => settings.linked_indirectly,
            };
            let is_included = settings.included.is_none_or(|i| i.contains(&node.id));
            if !node.is_visible_on_build || &node.code != b"OB" || !is_asked || !is_included {
                continue;
            }
            let Some(e) = self.graph.eval(id_node) else { continue };
            let Some(ob) = e.data.own::<Object>() else { continue };
            let mut visibility = OB_VISIBLE_SELF | OB_VISIBLE_PARTICLES | OB_VISIBLE_INSTANCES;
            if settings.only_visible {
                visibility = object_visibility(ob, &e.object, self.graph.mode == EvalMode::Render);
                // `DEG_iterator_object_is_visible`.
                if i32::from(ob.r#type) != OB_MBALL && self.graph.hides_original(self.main, ob, None) {
                    continue;
                }
            }
            let makes_instances = i32::from(ob.transflag) & OB_DUPLI != 0
                || e.object.data_eval.as_ref().is_some_and(|d| d.has_instances());
            if visibility & OB_VISIBLE_INSTANCES != 0 && settings.instances && makes_instances {
                let list = object_duplilist(self.graph, self.main, node.id, settings.included, &mut self.cache);
                self.duplis = list.into_iter();
                self.instancer = Some(Instancer {
                    ob: node.id,
                    base_flag: e.object.base_flag,
                    base_local_view_bits: e.object.base_local_view_bits,
                    local_collections_bits: e.object.local_collections_bits,
                    color: ob.color,
                    dt: ob.dt,
                });
            }
            if visibility & (OB_VISIBLE_SELF | OB_VISIBLE_PARTICLES) == 0 {
                return Some(Err(()));
            }
            return Some(Ok(DrawObject {
                ob: node.id,
                id_node,
                ob_data: self.main.find(ob.data),
                object_to_world: e.object.object_to_world,
                world_to_object: e.object.world_to_object,
                is_negative_scale: e.object.is_negative_scale,
                base_flag: e.object.base_flag,
                base_local_view_bits: e.object.base_local_view_bits,
                local_collections_bits: e.object.local_collections_bits,
                color: ob.color,
                dt: ob.dt,
                visibility,
                dupli: None,
            }));
        }
    }
}

impl Iterator for ObjectIter<'_> {
    type Item = DrawObject;

    fn next(&mut self) -> Option<DrawObject> {
        loop {
            if let Some(dupli) = self.next_dupli() {
                return Some(dupli);
            }
            if let Ok(object) = self.next_object()? {
                return Some(object);
            }
        }
    }
}
