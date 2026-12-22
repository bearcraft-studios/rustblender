// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mball.cc (`BKE_mball_data_update`), mball_tessellate.cc
// (`init_meta`, `object_has_zero_axis_matrix`) and scene.cc (`BKE_scene_base_iter_next`), v5.3.1.

//! Metaballs as the graph evaluates them: the basis object of a family (the one whose name has the lowest number)
//! gathers the elements of every metaball object with the same name before the number, from the graph's view layer
//! and the instances its objects make, and has the surface of all of them; the others have none.
//! **Waits for**: set scenes, a lattice parent's deformation and the elements of edit mode answer "not ported" in
//! `not_ported`.

use crate::builder::lookup::mball_basis_find;
use crate::depsgraph::{EvalId, EvalMode};
use crate::object_dupli::{DupliCache, object_duplilist};
use crate::parts::{EvalContext, OriginalGeometry};
use blenkernel::bmain::{IdData, IdRef};
use blenkernel::dna_enums::{OB_DUPLI, OB_DUPLIFACES, OB_DUPLIVERTS, OB_LATTICE, OB_MBALL, PARSKEL};
use blenkernel::mball_tessellate::{MB_HIDE, MetaElement, polygonize};
use blenkernel::mesh_data::MeshData;
use blenkernel::object_runtime::{EvalData, OB_VISIBLE_SELF, object_visibility};
use blenlib::string_utils::split_name_number;
use blenlib::{Float3, Float4x4};
use std::any::Any;
use std::sync::Arc;

/// The evaluated data of a metaball object: the surface of its family on the basis object.
pub struct EvalMballData {
    /// The geometry set's mesh (`BKE_mball_polygonize`); none on the other objects of the family.
    pub mesh: Option<Arc<MeshData>>,
    /// The normals the tessellation summed, which the original assigns to the mesh (`mesh_vert_normals_assign`).
    pub vert_normals: Vec<Float3>,
    /// How many elements the family had.
    pub elements: usize,
    pub not_ported: Vec<String>,
    original: OriginalGeometry,
}

impl EvalData for EvalMballData {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn parent_vertex(&self, nr: i32, use_evaluated_indices: bool) -> Option<Float3> {
        self.original.parent_vertex(nr, use_evaluated_indices)
    }
}

/// An object as `BKE_scene_base_iter_next` gives it: itself, or an instance with the instance's matrix.
struct Visited {
    ob: IdRef,
    world: Float4x4,
    from_dupli: bool,
}

impl EvalMballData {
    /// `BKE_mball_data_update` of the object `ob` (evaluated, with its evaluated metaball `data`).
    #[must_use]
    pub fn new(cx: &EvalContext<'_>, ob: &EvalId, data: &IdData) -> EvalMballData {
        let mut out = EvalMballData {
            mesh: None,
            vert_normals: Vec::new(),
            elements: 0,
            not_ported: Vec::new(),
            original: OriginalGeometry { data: data.clone() },
        };
        let (Some(id), Some(dna_ob), Some(mb)) =
            (cx.main.find(ob.data.addr), ob.data.own::<dna::Object>(), data.own::<dna::MetaBall>())
        else {
            return out;
        };
        let scene = cx.graph.scene;
        if mball_basis_find(cx.main, scene, id) != id {
            return out;
        }
        let is_render = cx.graph.mode == EvalMode::Render;
        let elems = init_meta(cx, id, dna_ob, &ob.object.object_to_world, is_render, &mut out.not_ported);
        out.elements = elems.len();
        if cx.main.own::<dna::Scene>(scene).is_some_and(|s| !s.set.is_null()) {
            out.not_ported.push("BKE_scene_base_iter_next: the objects of set scenes".to_owned());
        }
        let Some(surface) = polygonize(mb, is_render, &ob.object.object_to_world, elems) else { return out };
        let parent = cx.main.find(dna_ob.parent).and_then(|p| cx.main.own::<dna::Object>(p));
        if parent.is_some_and(|p| i32::from(p.r#type) == OB_LATTICE) && i32::from(dna_ob.partype) == PARSKEL {
            out.not_ported.push("BKE_lattice_deform_coords (a metaball deformed by its lattice parent)".to_owned());
        }
        out.mesh = Some(Arc::new(surface.to_mesh()));
        out.vert_normals = surface.vert_normals;
        out
    }
}

/// `init_meta`: the elements of every metaball object of the family of `ob` (named as it is before the number), in
/// the basis object's space. Objects come as `BKE_scene_base_iter_next` gives them: the graph's view layer in order,
/// an instancer's instances in place of the instancer.
fn init_meta(
    cx: &EvalContext<'_>,
    ob: IdRef,
    dna_ob: &dna::Object,
    world: &Float4x4,
    is_render: bool,
    not_ported: &mut Vec<String>,
) -> Vec<MetaElement> {
    let name_of = |id: IdRef| cx.main.id(id).map_or("", |id| id.name.get(2..).unwrap_or(""));
    let (obname, _) = split_name_number(name_of(ob), '.');
    // `invert_m4_m4` leaves zeros where there is no inverse.
    let obinv = world.inverted().unwrap_or(Float4x4([[0.0; 4]; 4]));
    // Copies: `object_duplilist` looks at the same objects again.
    let evaluated = |id: IdRef| cx.graph.evaluated_snapshot(id);
    // The original used for instancing is only part of it when its instancer is seen itself.
    let parent = cx.main.find(dna_ob.parent);
    let hidden_by_instancer = parent.and_then(evaluated).is_some_and(|p| {
        let Some(pd) = p.data.own::<dna::Object>() else { return false };
        i32::from(pd.transflag) & (OB_DUPLIFACES | OB_DUPLIVERTS) != 0
            && object_visibility(pd, &p.object, is_render) & OB_VISIBLE_SELF == 0
    });
    let mut cache = DupliCache::default();
    let mut visited = Vec::new();
    for base in &cx.main.layer_bases(cx.graph.scene, cx.graph.view_layer).bases {
        let Some(e) = evaluated(base.object) else { continue };
        let Some(d) = e.data.own::<dna::Object>() else { continue };
        // Collections can't be instanced for metaballs (their evaluation would come back here).
        if i32::from(d.transflag) & OB_DUPLI != 0 && d.instance_collection.is_null() {
            let list = object_duplilist(cx.graph, cx.main, base.object, None, &mut cache);
            if !list.is_empty() {
                visited.extend(list.iter().map(|i| Visited { ob: i.ob, world: i.mat, from_dupli: true }));
                continue;
            }
        }
        visited.push(Visited { ob: base.object, world: e.object.object_to_world, from_dupli: false });
    }
    let mut elems = Vec::new();
    for v in visited {
        let Some(e) = evaluated(v.ob) else { continue };
        let Some(bob) = e.data.own::<dna::Object>().filter(|b| i32::from(b.r#type) == OB_MBALL) else { continue };
        if !v.from_dupli && hidden_by_instancer {
            continue;
        }
        if v.ob != ob || v.from_dupli {
            let (name, _) = split_name_number(name_of(v.ob), '.');
            if name != obname {
                // Not part of this family.
                continue;
            }
        }
        // `object_has_zero_axis_matrix`: an object or a parent scaled to nothing gives no elements.
        let mut zero_axis = v.world.has_zero_axis();
        let mut p = cx.main.find(bob.parent);
        while let Some(pe) = p.and_then(evaluated) {
            zero_axis |= pe.object.object_to_world.has_zero_axis();
            p = pe.data.own::<dna::Object>().and_then(|pd| cx.main.find(pd.parent));
        }
        if zero_axis {
            continue;
        }
        let Some(data) = cx.main.find(bob.data).and_then(evaluated).map(|d| d.data.clone()) else { continue };
        let Some(mb) = data.own::<dna::MetaBall>() else { continue };
        if !mb.editelems.is_null() {
            not_ported.push("init_meta: the elements of edit mode (MetaBall.editelems)".to_owned());
        }
        for (_, ml) in data.list::<dna::MetaElem>(mb.elems) {
            if ml.flag & MB_HIDE == 0 {
                elems.push(MetaElement::new(ml, &obinv, &v.world));
            }
        }
    }
    elems
}
