// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/object_dupli.cc (v5.3.1).

//! Instances: copies of objects that other objects show, of a collection, at their vertices or on
//! their faces, also within each other.
//!
//! **Seams:** instances in evaluated geometry wait for geometry nodes ([`EvalData::has_instances`]),
//! those of particles for particle systems, and those of letters for text as curves: none of these
//! make any yet.

use crate::depsgraph::{Depsgraph, EvalMode, EvalRead};
use crate::node::LinkedState;
use blenkernel::bmain::{IdRef, Main};
use blenkernel::collection::{CollectionBase, collection_object_cache};
use blenkernel::dna_enums::*;
use blenkernel::mesh_normals::vert_normals;
use blenkernel::object_runtime::EvalData;
use blenlib::hash::{hash_int, hash_int_2d, hash_string};
use blenlib::math_geom::{area_poly_v3, cross_poly_v3};
use blenlib::math_rotation::{tri_to_quat_ex, vec_to_quat};
use blenlib::math_vector::normalize_v3;
use blenlib::{Float3, Float4x4};
use dna::{Object, Ptr};
use rustc_hash::FxHashMap;
use std::rc::Rc;
use std::sync::Arc;

/// How deep instances may be in each other.
pub const MAX_DUPLI_RECUR: usize = 8;

/// `DupliObject`: one instance.
#[derive(Debug, Clone, PartialEq)]
pub struct DupliObject {
    /// The object there is an instance of.
    pub ob: IdRef,
    /// The data that is shown: the object's, or a part of the instancer's geometry.
    pub ob_data: Option<IdRef>,
    pub mat: Float4x4,
    /// Where on the instancer it is: in its undeformed coordinates, and in its UV map.
    pub orco: Float3,
    pub uv: [f32; 2],
    /// What made it (`OB_DUPLICOLLECTION` and the like).
    pub kind: i32,
    /// It is part of something else that is drawn (metaballs).
    pub no_draw: bool,
    /// How deep it is in other instances.
    pub level: usize,
    /// A number at each level that stays the same while the instancer changes: the last level first,
    /// `i32::MAX` after the first.
    pub persistent_id: [i32; MAX_DUPLI_RECUR],
    /// A number for shading that differs from instance to instance.
    pub random_id: u32,
}

/// Lists that many instancers need.
#[derive(Default)]
pub struct DupliCache {
    collections: FxHashMap<IdRef, Rc<Vec<CollectionBase>>>,
    /// The objects of the view layer that have a parent, with their numbers among all.
    children: Option<Rc<Vec<(i32, IdRef)>>>,
}

/// What all levels share.
struct Shared<'g> {
    graph: &'g Depsgraph,
    main: &'g Main,
    root: IdRef,
    included: Option<&'g [IdRef]>,
    cache: &'g mut DupliCache,
    /// The instancers on the way to here.
    instance_stack: Vec<IdRef>,
    kinds: Vec<i32>,
    list: Vec<DupliObject>,
}

/// `DupliContext`: a level.
#[derive(Clone)]
struct Context {
    collection: Option<IdRef>,
    object: IdRef,
    space_mat: Float4x4,
    persistent_id: [i32; MAX_DUPLI_RECUR],
    level: usize,
    generator: Option<Generator>,
}

/// `DupliGenerator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Generator {
    Collection,
    Verts,
    Faces,
}

impl Generator {
    fn kind(self) -> i32 {
        match self {
            Generator::Collection => OB_DUPLICOLLECTION,
            Generator::Verts => OB_DUPLIVERTS,
            Generator::Faces => OB_DUPLIFACES,
        }
    }
}

/// `invert_m4_m4`: all zero for a matrix without an inverse.
fn inverted(m: &Float4x4) -> Float4x4 {
    m.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]))
}

fn object_of<'e>(e: &'e EvalRead<'_>) -> Option<&'e Object> {
    e.data.own::<Object>()
}

/// `object_duplilist`: the instances that an object makes, with those in them.
#[must_use]
pub fn object_duplilist(
    graph: &Depsgraph,
    main: &Main,
    ob: IdRef,
    included: Option<&[IdRef]>,
    cache: &mut DupliCache,
) -> Vec<DupliObject> {
    let mut s =
        Shared { graph, main, root: ob, included, cache, instance_stack: vec![ob], kinds: vec![0], list: vec![] };
    let mut ctx = Context {
        collection: None,
        object: ob,
        space_mat: Float4x4::IDENTITY,
        persistent_id: [0; MAX_DUPLI_RECUR],
        level: 0,
        generator: None,
    };
    ctx.generator = s.generator(&ctx);
    if let Some(g) = ctx.generator {
        s.kinds.push(g.kind());
        s.make_duplis(&ctx, g);
    }
    s.list
}

impl Shared<'_> {
    /// `get_dupli_generator`.
    fn generator(&self, ctx: &Context) -> Option<Generator> {
        let e = self.graph.evaluated(ctx.object)?;
        let ob = object_of(&e)?;
        let (transflag, kind) = (i32::from(ob.transflag), i32::from(ob.r#type));
        if transflag & OB_DUPLI == 0 && !e.object.data_eval.as_ref().is_some_and(|d| d.has_instances()) {
            return None;
        }
        // Metaballs in instances are part of those of the first level.
        if kind == OB_MBALL && ctx.level > 0 {
            return None;
        }
        let hidden = if self.graph.mode == EvalMode::Render { OB_HIDE_RENDER } else { OB_HIDE_VIEWPORT };
        if ob.visibility_flag & hidden != 0 {
            return None;
        }
        if transflag & OB_DUPLIVERTS != 0 && kind == OB_FONT {
            return None;
        }
        let is_collection = transflag & OB_DUPLICOLLECTION != 0;
        if kind == OB_EMPTY && is_collection && ob.modifiers.first_.is_null() {
            return Some(Generator::Collection);
        }
        if transflag & OB_DUPLIPARTS != 0 {
            return None;
        }
        if transflag & OB_DUPLIVERTS != 0 {
            (kind == OB_MESH).then_some(Generator::Verts)
        } else if transflag & OB_DUPLIFACES != 0 {
            (kind == OB_MESH).then_some(Generator::Faces)
        } else {
            is_collection.then_some(Generator::Collection)
        }
    }

    fn make_duplis(&mut self, ctx: &Context, generator: Generator) {
        match generator {
            Generator::Collection => self.collection(ctx),
            Generator::Verts => self.verts(ctx),
            Generator::Faces => self.faces(ctx),
        }
    }

    /// `copy_dupli_context`: a level further in, or nothing when that is too deep. The caller takes the
    /// generator's kind off again.
    fn context_in(&mut self, ctx: &Context, ob: IdRef, mat: Option<&Float4x4>, index: i32) -> Option<Context> {
        let mut r = ctx.clone();
        if ctx.generator == Some(Generator::Collection) {
            r.collection = self.instance_collection(ctx.object);
        }
        r.object = ob;
        if let Some(mat) = mat {
            r.space_mat = ctx.space_mat.mul(mat);
        }
        if let Some(id) = r.persistent_id.get_mut(r.level) {
            *id = index;
        }
        r.level += 1;
        if r.level == MAX_DUPLI_RECUR - 1 {
            log::warn!("Maximum instance recursion level reached in \"{}\" object.", self.name(ob));
            return None;
        }
        r.generator = self.generator(&r);
        if let Some(g) = r.generator {
            self.kinds.push(g.kind());
        }
        Some(r)
    }

    fn name(&self, id: IdRef) -> &str {
        self.main.id(id).and_then(|i| i.name.get(2..)).unwrap_or("")
    }

    fn instance_collection(&self, ob: IdRef) -> Option<IdRef> {
        let e = self.graph.evaluated(ob)?;
        self.main.find(object_of(&e)?.instance_collection)
    }

    fn pop_kind(&mut self) {
        self.kinds.pop();
    }

    /// `make_dupli`. `mat` is in the space of the level.
    fn make_dupli(&mut self, ctx: &Context, ob: IdRef, mat: &Float4x4, index: i32) -> Option<&mut DupliObject> {
        let data = {
            let e = self.graph.evaluated(ob)?;
            object_of(&e)?.data
        };
        let ob_data = self.main.find(data);
        let mut persistent_id = [i32::MAX; MAX_DUPLI_RECUR];
        let levels = ctx.persistent_id.get(..ctx.level).unwrap_or(&[]);
        for (to, from) in persistent_id.iter_mut().zip(std::iter::once(&index).chain(levels.iter().rev())) {
            *to = *from;
        }
        let mut random_id = hash_string(self.name(ob).as_bytes());
        if index == i32::MAX {
            random_id = hash_int_2d(random_id, 0);
        } else {
            for id in persistent_id.iter().take(ctx.level + 1) {
                random_id = hash_int_2d(random_id, id.cast_unsigned());
            }
        }
        if self.root != ob {
            random_id ^= hash_int(hash_string(self.name(self.root).as_bytes()));
        }
        let dupli = DupliObject {
            ob,
            ob_data,
            mat: ctx.space_mat.mul(mat),
            orco: [0.0; 3],
            uv: [0.0; 2],
            kind: if ctx.generator.is_none() { 0 } else { self.kinds.last().copied().unwrap_or(0) },
            // Metaballs are drawn as part of the first of their family.
            no_draw: ob_data.and_then(|d| self.main.id(d)).is_some_and(|d| d.data.code == *b"MB"),
            level: ctx.level,
            persistent_id,
            random_id,
        };
        self.list.push(dupli);
        self.list.last_mut()
    }

    /// `make_recursive_duplis`: what an instance makes instances of in its turn.
    fn make_recursive_duplis(&mut self, ctx: &Context, ob: IdRef, space_mat: &Float4x4, index: i32) {
        // Most objects make none.
        if ctx.level >= MAX_DUPLI_RECUR {
            return;
        }
        if self.instance_stack.contains(&ob) {
            log::warn!("'{}' object is trying to instance itself.", self.name(ob));
            return;
        }
        let Some(inner) = self.context_in(ctx, ob, Some(space_mat), index) else { return };
        if let Some(g) = inner.generator {
            self.instance_stack.push(ob);
            self.make_duplis(&inner, g);
            self.instance_stack.pop();
            self.pop_kind();
        }
    }

    /// `FOREACH_COLLECTION_VISIBLE_OBJECT_RECURSIVE_BEGIN`: objects with their numbers.
    fn visible_objects(&mut self, collection: IdRef) -> Vec<(i32, IdRef)> {
        let main = self.main;
        let bases = self.cache.collections.entry(collection);
        let bases = Rc::clone(bases.or_insert_with(|| Rc::new(collection_object_cache(main, collection))));
        let (base_flag, hidden) = match self.graph.mode {
            EvalMode::Viewport => (BASE_ENABLED_VIEWPORT, OB_HIDE_VIEWPORT),
            EvalMode::Render => (BASE_ENABLED_RENDER, OB_HIDE_RENDER),
        };
        let shown = |b: &CollectionBase| {
            let ob = self.graph.evaluated(b.object);
            b.flag & base_flag != 0
                && ob.is_some_and(|e| object_of(&e).is_some_and(|ob| ob.visibility_flag & hidden == 0))
        };
        (0..).zip(bases.iter()).filter(|(_, b)| shown(b)).map(|(i, b)| (i, b.object)).collect()
    }

    /// `make_duplis_collection`.
    fn collection(&mut self, ctx: &Context) {
        let Some(collection) = self.instance_collection(ctx.object) else { return };
        let Some(offset) = self.main.own::<dna::Collection>(collection).map(|c| c.instance_offset) else { return };
        let Some(world) = self.world(ctx.object) else { return };
        let collection_mat = world.mul(&Float4x4::IDENTITY.with_location(offset.map(|o| 0.0 - o)));
        for (index, ob) in self.visible_objects(collection) {
            if ob == ctx.object || self.included.is_some_and(|i| !i.contains(&ob)) {
                continue;
            }
            let Some(world) = self.world(ob) else { continue };
            self.make_dupli(ctx, ob, &collection_mat.mul(&world), index);
            self.make_recursive_duplis(ctx, ob, &collection_mat, index);
        }
    }

    fn world(&self, ob: IdRef) -> Option<Float4x4> {
        Some(self.graph.evaluated(ob)?.object.object_to_world)
    }

    /// `is_child`: whether `parent` is above `ob`.
    fn is_child(&self, ob: IdRef, parent: IdRef) -> bool {
        let parent_of = |ob: IdRef| {
            let e = self.graph.evaluated(ob)?;
            self.main.find(object_of(&e)?.parent)
        };
        let mut at = parent_of(ob);
        // Parents in a circle don't end.
        for _ in 0..self.graph.id_nodes.len() {
            match at {
                Some(p) if p == parent => return true,
                Some(p) => at = parent_of(p),
                None => return false,
            }
        }
        false
    }

    /// `make_child_duplis`: calls `make` for each child of the instancer. A child is as a level of its own,
    /// but what it is instanced as stays on the instancer's.
    fn for_children(&mut self, ctx: &Context, mut make: impl FnMut(&mut Self, IdRef)) {
        let objects = match ctx.collection {
            Some(collection) => Rc::new(self.visible_objects(collection)),
            None => self.parented_objects(),
        };
        for &(id, ob) in objects.iter() {
            if !self.is_child(ob, ctx.object) {
                continue;
            }
            if self.context_in(ctx, ctx.object, None, id).is_some() {
                make(self, ob);
                self.pop_kind();
            }
        }
    }

    /// The objects of the view layer (and its background scenes') that can be somebody's children.
    fn parented_objects(&mut self) -> Rc<Vec<(i32, IdRef)>> {
        let graph = self.graph;
        let list = self.cache.children.get_or_insert_with(|| {
            let objects = graph
                .id_nodes
                .iter()
                .filter(|n| n.is_visible_on_build && &n.code == b"OB" && n.linked_state != LinkedState::Indirectly);
            let has_parent =
                |id: IdRef| graph.evaluated(id).is_some_and(|e| object_of(&e).is_some_and(|ob| ob.parent != Ptr::NULL));
            Rc::new((0..).zip(objects.map(|n| n.id)).filter(|(_, id)| has_parent(*id)).collect())
        });
        Rc::clone(list)
    }

    /// The evaluated geometry of an object (`mesh_data_from_duplicator_object`).
    fn geometry(&self, ob: IdRef) -> Option<Arc<dyn EvalData>> {
        self.graph.evaluated(ob)?.object.data_eval.clone()
    }

    /// `make_duplis_verts`: each child at each vertex.
    fn verts(&mut self, ctx: &Context) {
        let Some(geometry) = self.geometry(ctx.object) else { return };
        let Some(mesh) = geometry.mesh() else { return };
        let use_rotation = {
            let e = self.graph.evaluated(ctx.object);
            e.is_some_and(|e| object_of(&e).is_some_and(|ob| i32::from(ob.transflag) & OB_DUPLIROT != 0))
        };
        let normals = if use_rotation { vert_normals(&mesh) } else { Vec::new() };
        let orco = geometry.orco();
        self.for_children(ctx, |s, ob| {
            let Some(child) = s.child(ctx, ob) else { return };
            for (index, (co, i)) in mesh.positions.iter().zip(0..).enumerate() {
                // `get_duplivert_transform`.
                let quat = match normals.get(index) {
                    Some(no) => vec_to_quat(no.map(|n| -n), child.trackflag, child.upflag),
                    None => [1.0, 0.0, 0.0, 0.0],
                };
                let place = Float4x4::from_loc_quat_size(child.imat.transform_direction(*co), quat, [1.0; 3]);
                let mat = child.world.mul(&place);
                if let Some(dupli) = s.make_dupli(ctx, ob, &mat, i)
                    && let Some(co) = orco.get(index)
                {
                    dupli.orco = *co;
                }
                s.make_recursive_duplis(ctx, ob, &mat.mul(&child.world_inverse), i);
            }
        });
    }

    /// `make_duplis_faces`: each child on each face.
    fn faces(&mut self, ctx: &Context) {
        let Some(geometry) = self.geometry(ctx.object) else { return };
        let Some(mesh) = geometry.mesh() else { return };
        let (use_scale, scale_fac) = {
            let e = self.graph.evaluated(ctx.object);
            let Some(ob) = e.as_ref().and_then(|e| object_of(e)) else { return };
            (i32::from(ob.transflag) & OB_DUPLIFACES_SCALE != 0, ob.instance_faces_scale)
        };
        let (orco, uv_map) = (geometry.orco(), geometry.uv_map());
        self.for_children(ctx, |s, ob| {
            let Some(child) = s.child(ctx, ob) else { return };
            let parentinv = child.parentinv.to_3x3().to_4x4();
            let mut coords: Vec<Float3> = Vec::new();
            for (face, i) in (0..mesh.faces_num()).zip(0..) {
                let corners = mesh.face(face);
                let verts = mesh.corner_verts.get(corners.clone()).unwrap_or(&[]);
                coords.clear();
                coords.extend(verts.iter().map(|v| mesh.position(*v)));
                let place = face_transform(&coords, use_scale.then_some(scale_fac));
                let place = place.with_location(child.imat.transform_direction(place.location()));
                let mat = child.world.mul(&parentinv.mul(&place));
                let weight = 1.0 / verts.len() as f32;
                if let Some(dupli) = s.make_dupli(ctx, ob, &mat, i) {
                    if !orco.is_empty() {
                        for co in verts.iter().filter_map(|v| orco.get(usize::try_from(*v).ok()?)) {
                            dupli.orco.iter_mut().zip(co).for_each(|(to, c)| *to += c * weight);
                        }
                    }
                    // A single value stands for all corners.
                    for uv in corners.filter_map(|c| uv_map.get(c).or(uv_map.first())) {
                        dupli.uv.iter_mut().zip(uv).for_each(|(to, c)| *to += c * weight);
                    }
                }
                s.make_recursive_duplis(ctx, ob, &mat.mul(&child.world_inverse), i);
            }
        });
    }

    fn child(&self, ctx: &Context, ob: IdRef) -> Option<Child> {
        let parent_world = self.world(ctx.object)?;
        let e = self.graph.evaluated(ob)?;
        let o = object_of(&e)?;
        let world = e.object.object_to_world;
        let world_inverse = inverted(&world);
        Some(Child {
            world,
            world_inverse,
            imat: world_inverse.mul(&parent_world),
            parentinv: Float4x4(o.parentinv),
            trackflag: o.trackflag,
            upflag: o.upflag,
        })
    }
}

/// What the instances of a child have in common.
struct Child {
    world: Float4x4,
    world_inverse: Float4x4,
    /// From the instancer's space to the child's.
    imat: Float4x4,
    parentinv: Float4x4,
    trackflag: i16,
    upflag: i16,
}

/// `get_dupliface_transform_from_coords`: in the middle of a face, with X along its first edge. `scale`
/// is the factor for the size of the face.
fn face_transform(coords: &[Float3], scale: Option<f32>) -> Float4x4 {
    let mut location = [0.0f32; 3];
    for co in coords {
        location.iter_mut().zip(co).for_each(|(l, c)| *l += c);
    }
    let one = 1.0 / coords.len() as f32;
    let quat = match coords {
        [a, b, ..] => tri_to_quat_ex(*a, *b, normalize_v3(cross_poly_v3(coords)).0),
        _ => [1.0, 0.0, 0.0, 0.0],
    };
    let size = scale.map_or(1.0, |fac| area_poly_v3(coords).sqrt() * fac);
    Float4x4::from_loc_quat_size(location.map(|l| l * one), quat, [size; 3])
}
