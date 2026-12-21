// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_construct.cc (v5.3.1).

//! Making faces from loosely given edges or vertices, and copying elements' attributes and meshes.

use crate::array::Array;
use crate::bmesh_class::{
    AllocTemplate, BM_EDGE, BM_ELEM_SELECT, BM_ELEM_SELECT_UV, BM_ELEM_SELECT_UV_EDGE, BM_FACE, BM_VERT, BMesh, EdgeId,
    Elem, ElemId, FLAG_MF, FLAG_MV, FLAG_OVERLAP, FaceId, LoopId, VertId,
};
use crate::bmesh_core::{CreateFlag, NO_DOUBLE, NOP, SKIP_CD};
use crate::bmesh_iterators::{Cursor, LoopsOfFace};
use crate::math_extra::angle_signed_on_axis_v3v3v3_v3;
use crate::sort::std_sort;

/// The flags `dst` gets when the attributes of `src` are copied: all but the selection.
fn copied_hflag(src: u8, dst: u8, keep: u8) -> u8 {
    (dst & keep) | (src & !keep)
}

impl BMesh {
    /// `BM_verts_from_edges`: the vertices between edges that follow each other.
    #[must_use]
    pub fn verts_from_edges(&self, edges: &[EdgeId]) -> Option<Vec<VertId>> {
        let mut e_prev = *edges.last()?;
        edges
            .iter()
            .map(|&e| {
                let v = self.edge_share_vert(e_prev, e);
                e_prev = e;
                v
            })
            .collect()
    }

    /// `BM_edges_from_verts`: the edges from each vertex to the next, if all exist.
    #[must_use]
    pub fn edges_from_verts(&self, verts: &[VertId]) -> Option<Vec<EdgeId>> {
        let next = verts.iter().skip(1).chain(verts.first());
        verts.iter().zip(next).map(|(&a, &b)| self.edge_exists(a, b)).collect()
    }

    /// `BM_edges_from_verts_ensure`: the edges from each vertex to the next, made where missing.
    pub fn edges_from_verts_ensure(&mut self, verts: &[VertId]) -> Vec<EdgeId> {
        // The edge that closes the ring comes first, as in the original: it decides the order of edges.
        let Some(&last) = verts.last() else { return Vec::new() };
        let mut v_prev = last;
        let mut edges: Vec<EdgeId> = Vec::with_capacity(verts.len());
        for &v in verts {
            edges.push(self.edge_create(v_prev, v, None, NO_DOUBLE));
            v_prev = v;
        }
        edges.rotate_left(1);
        edges
    }

    /// `BM_face_create_quad_tri`.
    pub fn face_create_quad_tri(&mut self, verts: &[VertId], example: Option<FaceId>, flag: CreateFlag) -> FaceId {
        let edges = self.edges_from_verts_ensure(verts);
        self.face_create(verts, &edges, example, flag)
    }

    /// `BM_face_copy_shared`: a new face's corners get the values of the corners next to them in other
    /// faces that pass `filter`.
    pub fn face_copy_shared(&mut self, f: FaceId, filter: impl Fn(&Self, LoopId) -> bool) {
        let mut loops = LoopsOfFace::new(self, f);
        while let Some(l) = loops.step(self) {
            let this = self.loops[l];
            let other = this.radial_next;
            if other.is_none() || other == l {
                continue;
            }
            let other_next = self.loops[other].next;
            let src = if self.loops[other].v == this.v { [other, other_next] } else { [other_next, other] };
            for (dst, src) in [l, this.next].into_iter().zip(src) {
                if !self.loops[dst].api_test(FLAG_OVERLAP) && filter(self, src) {
                    self.ldata.copy_block(src.slot(), dst.slot());
                    self.loops[dst].api_enable(FLAG_OVERLAP);
                }
            }
        }
        let mut loops = LoopsOfFace::new(self, f);
        while let Some(l) = loops.step(self) {
            self.loops[l].api_disable(FLAG_OVERLAP);
        }
    }

    /// `bm_edges_sort_winding`: puts edges that form a ring in order, starting with the one from `v1` to
    /// `v2`, with their first vertices.
    fn edges_sort_winding(&mut self, v1: VertId, v2: VertId, edges: &[EdgeId]) -> Option<(Vec<EdgeId>, Vec<VertId>)> {
        for &e in edges {
            self.edges[e].api_enable(FLAG_MF);
            for v in self.verts_of_edge(e) {
                self.verts[v].api_enable(FLAG_MV);
            }
        }
        let sorted = self.edges_sort_winding_marked(v1, v2, edges.len());
        if sorted.is_none() {
            for &e in edges {
                self.edges[e].api_disable(FLAG_MF);
                for v in self.verts_of_edge(e) {
                    self.verts[v].api_disable(FLAG_MV);
                }
            }
        }
        sorted
    }

    fn edges_sort_winding_marked(&mut self, v1: VertId, v2: VertId, len: usize) -> Option<(Vec<EdgeId>, Vec<VertId>)> {
        let mut e_iter =
            self.edges_of_vert(v1).find(|&e| self.edges[e].api_test(FLAG_MF) && self.edges[e].other_vert(v1) == v2)?;
        let (mut edges_sort, mut verts_sort) = (Vec::with_capacity(len), Vec::with_capacity(len));
        let mut v_iter = v1;
        let mut e_first = e_iter;
        loop {
            if self.edges[e_iter].api_test(FLAG_MF) {
                if !self.verts[v_iter].api_test(FLAG_MV) {
                    // The ring meets the vertex more than once.
                    return None;
                }
                self.edges[e_iter].api_disable(FLAG_MF);
                edges_sort.push(e_iter);
                self.verts[v_iter].api_disable(FLAG_MV);
                verts_sort.push(v_iter);
                v_iter = self.edges[e_iter].other_vert(v_iter);
                if edges_sort.len() == len {
                    return (verts_sort.first() == Some(&v_iter)).then_some((edges_sort, verts_sort));
                }
                e_first = e_iter;
            }
            e_iter = self.disk_edge_next(e_iter, v_iter);
            if e_iter == e_first {
                return None;
            }
        }
    }

    /// `BM_face_create_ngon`: a face from edges in any order; `v1` to `v2` is the first edge and gives
    /// the winding. `None` when they don't form one ring.
    pub fn face_create_ngon(
        &mut self,
        v1: VertId,
        v2: VertId,
        edges: &[EdgeId],
        example: Option<FaceId>,
        flag: CreateFlag,
    ) -> Option<FaceId> {
        let (edges, verts) = self.edges_sort_winding(v1, v2, edges)?;
        self.face_create(&verts, &edges, example, flag).opt()
    }

    /// `BM_face_create_ngon_verts`: a face from its vertices in order; with `calc_winding` turned to
    /// wind the same way as the faces next to it.
    pub fn face_create_ngon_verts(
        &mut self,
        verts: &[VertId],
        example: Option<FaceId>,
        flag: CreateFlag,
        calc_winding: bool,
        create_edges: bool,
    ) -> Option<FaceId> {
        let (&first, &last) = (verts.first()?, verts.last()?);
        let (mut v_prev, mut edges, mut winding) = (last, Vec::with_capacity(verts.len()), [0u32; 2]);
        for &v in verts {
            let e =
                if create_edges { self.edge_create(v_prev, v, None, NO_DOUBLE) } else { self.edge_exists(v_prev, v)? };
            edges.push(e);
            if calc_winding && !self.edge_is_wire(e) {
                // The new face goes the other way along the edge.
                if v_prev == self.edge_ordered_verts(e).0 {
                    winding[1] += 1;
                } else {
                    winding[0] += 1;
                }
            }
            v_prev = v;
        }
        let (v1, v2) = if calc_winding && winding[0] < winding[1] { (first, last) } else { (last, first) };
        self.face_create_ngon(v1, v2, &edges, example, flag)
    }

    /// `BM_verts_sort_radial_plane`: sorts vertices around their middle.
    pub fn verts_sort_radial_plane(&self, verts: &mut [VertId]) {
        let (nor, cent, index_tangent) = self.verts_calc_normal_from_cloud_ex(verts);
        let Some(&v_far) = verts.get(index_tangent) else { return };
        let far = self.verts[v_far].co;
        let mut vang: Vec<(f32, VertId)> =
            verts.iter().map(|&v| (angle_signed_on_axis_v3v3v3_v3(far, cent, self.verts[v].co, nor), v)).collect();
        std_sort(&mut vang, |a, b| a.0 < b.0);
        for (v, (_, sorted)) in verts.iter_mut().zip(vang) {
            *v = sorted;
        }
    }

    /// `BM_elem_attrs_copy` for vertices: custom data, flags but for the selection, and the normal.
    pub fn vert_attrs_copy(&mut self, src: VertId, dst: VertId) {
        debug_assert!(src != dst);
        self.vdata.copy_block(src.slot(), dst.slot());
        let from = self.verts[src];
        let to = &mut self.verts[dst];
        to.head.hflag = copied_hflag(from.head.hflag, to.head.hflag, BM_ELEM_SELECT);
        to.no = from.no;
    }

    /// `BM_elem_attrs_copy` for edges.
    pub fn edge_attrs_copy(&mut self, src: EdgeId, dst: EdgeId) {
        debug_assert!(src != dst);
        self.edata.copy_block(src.slot(), dst.slot());
        let from = self.edges[src].head.hflag;
        let to = &mut self.edges[dst].head.hflag;
        *to = copied_hflag(from, *to, BM_ELEM_SELECT);
    }

    /// `BM_elem_attrs_copy` for faces: with the material and the normal.
    pub fn face_attrs_copy(&mut self, src: FaceId, dst: FaceId) {
        debug_assert!(src != dst);
        self.pdata.copy_block(src.slot(), dst.slot());
        let from = self.faces[src];
        let to = &mut self.faces[dst];
        to.head.hflag = copied_hflag(from.head.hflag, to.head.hflag, BM_ELEM_SELECT | BM_ELEM_SELECT_UV);
        to.no = from.no;
        to.mat_nr = from.mat_nr;
    }

    /// `BM_elem_attrs_copy` for loops.
    pub fn loop_attrs_copy(&mut self, src: LoopId, dst: LoopId) {
        debug_assert!(src != dst);
        self.ldata.copy_block(src.slot(), dst.slot());
        let from = self.loops[src].head.hflag;
        let to = &mut self.loops[dst].head.hflag;
        *to = copied_hflag(from, *to, BM_ELEM_SELECT | BM_ELEM_SELECT_UV | BM_ELEM_SELECT_UV_EDGE);
    }

    /// `BM_mesh_copy_init_customdata`: gives an empty mesh the layers of another.
    pub fn copy_init_customdata(&mut self, src: &Self) {
        for (dst, src) in [
            (&mut self.vdata, &src.vdata),
            (&mut self.edata, &src.edata),
            (&mut self.ldata, &src.ldata),
            (&mut self.pdata, &src.pdata),
        ] {
            dst.layers.clear();
            dst.merge_layout(src, |_| true, 0);
        }
    }

    /// `BM_mesh_copy_init_customdata_from_mesh_array`: gives an empty mesh the layers of all the meshes, the
    /// attributes first in the order they are first met, then the other layers each mesh has. An error names what
    /// isn't ported: an attribute whose domain or type differs between the meshes (the original takes the domain of
    /// the highest priority and the most complex type).
    pub fn copy_init_customdata_from_mesh_array(
        &mut self,
        meshes: &[&crate::bmesh_mesh_convert::MeshData],
    ) -> Result<(), &'static str> {
        use crate::customdata::CdType;
        use blenkernel::attribute_storage::AttrDomain;
        // `GeometrySet::GatheredAttributes`.
        let mut gathered: Vec<(&str, AttrDomain, CdType)> = Vec::new();
        for mesh in meshes {
            for attr in mesh.attributes.iter() {
                if crate::bmesh_mesh_convert::attribute_stored_in_bmesh_builtin(&attr.name) {
                    continue;
                }
                let kind = CdType::from_attr(attr.kind());
                match gathered.iter().find(|(name, ..)| *name == attr.name.as_str()) {
                    None => gathered.push((attr.name.as_str(), attr.domain, kind)),
                    Some(&(_, domain, k)) if domain == attr.domain && k == kind => {}
                    Some(_) => {
                        return Err("not ported: attributes of one name with another type or domain in the meshes \
                                    of BM_mesh_copy_init_customdata_from_mesh_array");
                    }
                }
            }
        }
        for &(name, domain, kind) in &gathered {
            let cd = match domain {
                AttrDomain::Edge => &mut self.edata,
                AttrDomain::Face => &mut self.pdata,
                AttrDomain::Corner => &mut self.ldata,
                _ => &mut self.vdata,
            };
            cd.add_layer(kind, name, 0);
        }
        for mesh in meshes {
            for (domain, cd) in [
                (AttrDomain::Point, &mut self.vdata),
                (AttrDomain::Edge, &mut self.edata),
                (AttrDomain::Face, &mut self.pdata),
                (AttrDomain::Corner, &mut self.ldata),
            ] {
                cd.merge_layout(&crate::bmesh_mesh_convert::mesh_custom_layers(mesh, domain, 0), |_| true, 0);
            }
        }
        Ok(())
    }

    /// `BM_mesh_copy`: a copy without holes in its arenas. The indices of the old mesh are brought up to
    /// date.
    pub fn copy(&mut self) -> Self {
        let mut new = Self::new(&AllocTemplate {
            totvert: self.totvert(),
            totedge: self.totedge(),
            totloop: self.totloop(),
            totface: self.totface(),
        });
        new.copy_init_customdata(self);
        let vert_map = new.vdata.copy_map(&self.vdata);
        let edge_map = new.edata.copy_map(&self.edata);
        let loop_map = new.ldata.copy_map(&self.ldata);
        let face_map = new.pdata.copy_map(&self.pdata);
        self.elem_index_ensure(BM_VERT | BM_EDGE | BM_FACE);

        let mut vtable: Array<VertId> = Array::with_capacity(self.totvert());
        for v in self.verts.ids() {
            let old = self.verts[v];
            let v_new = new.vert_create(old.co, None, SKIP_CD);
            new.vdata.copy_block_from(&self.vdata, &vert_map, v.slot(), v_new.slot());
            let vert = &mut new.verts[v_new];
            vert.no = old.no;
            vert.head.hflag = old.head.hflag;
            vert.head.index = old.head.index;
            vtable.push(v_new);
        }
        let mut etable: Array<EdgeId> = Array::with_capacity(self.totedge());
        for e in self.edges.ids() {
            let old = self.edges[e];
            let (v1, v2) = (vtable[self.verts[old.v1].uindex()], vtable[self.verts[old.v2].uindex()]);
            let e_new = new.edge_create(v1, v2, None, SKIP_CD);
            new.edata.copy_block_from(&self.edata, &edge_map, e.slot(), e_new.slot());
            new.edges[e_new].head.hflag = old.head.hflag;
            new.edges[e_new].head.index = old.head.index;
            etable.push(e_new);
        }
        let mut ftable: Array<FaceId> = Array::with_capacity(self.totface());
        for f in self.faces.ids() {
            let old = self.faces[f];
            let loops: Vec<LoopId> = self.loops_of_face(f).collect();
            let verts: Vec<VertId> = loops.iter().map(|&l| vtable[self.verts[self.loops[l].v].uindex()]).collect();
            let edges: Vec<EdgeId> = loops.iter().map(|&l| etable[self.edges[self.loops[l].e].uindex()]).collect();
            let f_new = new.face_create(&verts, &edges, None, SKIP_CD);
            new.pdata.copy_block_from(&self.pdata, &face_map, f.slot(), f_new.slot());
            let face = &mut new.faces[f_new];
            face.no = old.no;
            face.mat_nr = old.mat_nr;
            face.head.hflag = old.head.hflag;
            face.head.index = old.head.index;
            let mut walk = LoopsOfFace::new(&new, f_new);
            for l in loops {
                let Some(l_new) = walk.step(&new) else { break };
                new.ldata.copy_block_from(&self.ldata, &loop_map, l.slot(), l_new.slot());
                new.loops[l_new].head.hflag = self.loops[l].head.hflag & !BM_ELEM_SELECT;
            }
            ftable.push(f_new);
            if f == self.act_face {
                new.act_face = f_new;
            }
        }
        new.elem_index_dirty &= !(BM_VERT | BM_EDGE | BM_FACE);
        (new.totvertsel, new.totedgesel, new.totfacesel) = (self.totvertsel, self.totedgesel, self.totfacesel);
        for &ele in &self.selected {
            let i = usize::try_from(self.head(ele).index).unwrap_or(usize::MAX);
            match ele {
                Elem::Vert(_) => new.select_history_store(Elem::Vert(vtable[i])),
                Elem::Edge(_) => new.select_history_store(Elem::Edge(etable[i])),
                Elem::Face(_) => new.select_history_store(Elem::Face(ftable[i])),
                Elem::Loop(_) => {}
            }
        }
        new.shapenr = self.shapenr;
        new.selectmode = self.selectmode;
        new
    }

    /// A copy of a vertex in the same place, with its attributes.
    pub fn vert_duplicate(&mut self, v: VertId) -> VertId {
        self.vert_create(self.verts[v].co, Some(v), NOP)
    }
}
