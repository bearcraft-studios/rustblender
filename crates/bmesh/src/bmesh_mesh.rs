// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_mesh.cc (v5.3.1): indices, tables and reordering.
// Pools and creation are in bmesh_class.rs.

//! Keeping elements' indices and tables up to date, and reordering a mesh.

use crate::bmesh_class::{
    BM_ALL_NOLOOP, BM_EDGE, BM_FACE, BM_LOOP, BM_VERT, BMesh, EdgeId, Elem, ElemId, Element, FaceId, LoopId, Pool,
    VertId,
};
use rayon::prelude::*;

/// Numbers the elements of an arena in order.
fn number<T: Element>(pool: &mut Pool<T>) {
    for (i, item) in pool.iter_mut().enumerate() {
        item.head_mut().index = i32::try_from(i).unwrap_or(-1);
    }
}

impl BMesh {
    /// `BM_mesh_elem_index_ensure`: makes the indices of some kinds the elements' places in the mesh's
    /// order.
    pub fn elem_index_ensure(&mut self, htype: u8) {
        let needed = self.elem_index_dirty & htype;
        if needed & BM_VERT != 0 {
            number(&mut self.verts);
        }
        if needed & BM_EDGE != 0 {
            number(&mut self.edges);
        }
        if needed & BM_FACE != 0 {
            number(&mut self.faces);
        }
        if needed & BM_LOOP != 0 {
            let mut index = 0;
            let (faces, loops) = (&self.faces, &mut self.loops);
            for f in faces.iter() {
                let mut l = f.l_first;
                for _ in 0..f.len {
                    let this = &mut loops[l];
                    this.head.index = index;
                    index += 1;
                    l = this.next;
                }
            }
        }
        self.elem_index_dirty &= !htype;
    }

    /// `BM_mesh_elem_table_ensure`: makes the tables for [`Self::vert_at_index`] and its kin.
    pub fn elem_table_ensure(&mut self, htype: u8) {
        let needed = self.elem_table_dirty & htype & BM_ALL_NOLOOP;
        if needed & BM_VERT != 0 {
            self.vtable = self.verts.ids().collect();
        }
        if needed & BM_EDGE != 0 {
            self.etable = self.edges.ids().collect();
        }
        if needed & BM_FACE != 0 {
            self.ftable = self.faces.ids().collect();
        }
        self.elem_table_dirty &= !needed;
    }

    /// `BM_vert_at_index`, after [`Self::elem_table_ensure`]; none for a bad index.
    #[inline]
    #[must_use]
    pub fn vert_at_index(&self, i: usize) -> VertId {
        debug_assert!(self.elem_table_dirty & BM_VERT == 0);
        self.vtable.get(i).copied().unwrap_or_default()
    }

    /// `BM_edge_at_index`.
    #[inline]
    #[must_use]
    pub fn edge_at_index(&self, i: usize) -> EdgeId {
        debug_assert!(self.elem_table_dirty & BM_EDGE == 0);
        self.etable.get(i).copied().unwrap_or_default()
    }

    /// `BM_face_at_index`.
    #[inline]
    #[must_use]
    pub fn face_at_index(&self, i: usize) -> FaceId {
        debug_assert!(self.elem_table_dirty & BM_FACE == 0);
        self.ftable.get(i).copied().unwrap_or_default()
    }

    /// `BM_mesh_remap`: moves elements to other places in the order. `vert_idx[i]` is the new index of
    /// vertex `i`, and so on; `None` leaves that kind as it is.
    pub fn remap(&mut self, vert_idx: Option<&[u32]>, edge_idx: Option<&[u32]>, face_idx: Option<&[u32]>) {
        self.elem_table_ensure(
            if vert_idx.is_some() { BM_VERT } else { 0 }
                | if edge_idx.is_some() { BM_EDGE } else { 0 }
                | if face_idx.is_some() { BM_FACE } else { 0 },
        );
        let mut vmap = Vec::new();
        if let Some(idx) = vert_idx {
            vmap = move_items(&mut self.verts, &self.vtable, idx);
            let moves: Vec<(usize, usize)> = moves_of(&vmap);
            self.vdata.permute(&moves);
            self.elem_index_dirty |= BM_VERT;
            self.elem_table_dirty |= BM_VERT;
        }
        let mut emap = Vec::new();
        if let Some(idx) = edge_idx {
            emap = move_items(&mut self.edges, &self.etable, idx);
            let moves = moves_of(&emap);
            self.edata.permute(&moves);
            self.elem_index_dirty |= BM_EDGE;
            self.elem_table_dirty |= BM_EDGE;
        }
        let mut fmap = Vec::new();
        if let Some(idx) = face_idx {
            fmap = move_items(&mut self.faces, &self.ftable, idx);
            let moves = moves_of(&fmap);
            self.pdata.permute(&moves);
            self.elem_index_dirty |= BM_FACE | BM_LOOP;
            self.elem_table_dirty |= BM_FACE;
        }

        // What points at the moved elements.
        let v_new = |v: &mut VertId| *v = vmap.get(v.slot()).copied().unwrap_or(*v);
        let e_new = |e: &mut EdgeId| *e = emap.get(e.slot()).copied().unwrap_or(*e);
        let f_new = |f: &mut FaceId| *f = fmap.get(f.slot()).copied().unwrap_or(*f);
        self.verts.iter_mut().for_each(|v| e_new(&mut v.e));
        for e in self.edges.iter_mut() {
            v_new(&mut e.v1);
            v_new(&mut e.v2);
            for link in [&mut e.v1_disk_link, &mut e.v2_disk_link] {
                e_new(&mut link.next);
                e_new(&mut link.prev);
            }
        }
        for l in self.loops.iter_mut() {
            v_new(&mut l.v);
            e_new(&mut l.e);
            f_new(&mut l.f);
        }
        for ele in &mut self.selected {
            match ele {
                Elem::Vert(v) => v_new(v),
                Elem::Edge(e) => e_new(e),
                Elem::Face(f) => f_new(f),
                Elem::Loop(_) => {}
            }
        }
        f_new(&mut self.act_face);
    }

    /// `BM_mesh_vert_coords_get`.
    #[must_use]
    pub fn vert_coords(&self) -> Vec<[f32; 3]> {
        self.verts.iter().map(|v| v.co).collect()
    }

    /// `BM_mesh_vert_coords_apply`.
    pub fn vert_coords_apply(&mut self, coords: &[[f32; 3]]) {
        for (v, &co) in self.verts.iter_mut().zip(coords) {
            v.co = co;
        }
    }

    /// Clears a flag on every loop.
    pub fn loops_flag_disable(&mut self, hflag: u8) {
        self.loops.iter_mut().for_each(|l| l.disable(hflag));
    }

    /// The loops of the whole mesh, face by face.
    #[must_use]
    pub fn loops_in_order(&self) -> Vec<LoopId> {
        let faces: Vec<FaceId> = self.faces.ids().collect();
        faces.par_iter().with_min_len(1024).flat_map_iter(|&f| self.loops_of_face(f)).collect()
    }
}

/// Moves the elements of `table` to the places their new indices stand for. Where each place went.
fn move_items<T: Element>(pool: &mut Pool<T>, table: &[T::Id], new_idx: &[u32]) -> Vec<T::Id> {
    let mut map: Vec<T::Id> = (0..pool.places()).map(T::Id::from_slot).collect();
    let old: Vec<T> = table.iter().map(|&id| pool[id]).collect();
    for ((&from, &to), item) in table.iter().zip(new_idx).zip(old) {
        let Some(&to) = table.get(to as usize) else { continue };
        pool[to] = item;
        if let Some(m) = map.get_mut(from.slot()) {
            *m = to;
        }
    }
    map
}

/// The places that changed, from and to.
fn moves_of<I: ElemId>(map: &[I]) -> Vec<(usize, usize)> {
    map.iter().enumerate().map(|(from, to)| (from, to.slot())).filter(|(from, to)| from != to).collect()
}
