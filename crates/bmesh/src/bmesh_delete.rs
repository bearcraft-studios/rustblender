// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/intern/bmesh_delete.cc (v5.3.1). The original has every function
// twice, for tool flags and for header flags; here the kind of flag is an argument.

//! Removing marked elements, with what belongs to them.

use crate::bmesh_class::{BM_ALL_NOLOOP, BM_EDGE, BM_FACE, BM_VERT, BMesh, EdgeId, Elem, FaceId, VertId};

/// `DEL_VERTS` and so on: what else goes with the marked elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DeleteContext {
    /// The vertices and all that uses them.
    Verts = 1,
    /// The edges, their faces, and vertices left without edges.
    Edges = 2,
    OnlyFaces = 3,
    /// The edges and their faces.
    EdgesFaces = 4,
    /// The faces, and the edges and vertices only they used.
    Faces = 5,
    /// As `Faces`, but open edges stay.
    FacesKeepBoundary = 6,
    /// Marked elements of every kind.
    OnlyTagged = 7,
}

impl DeleteContext {
    #[must_use]
    pub fn from_int(v: i32) -> Option<Self> {
        [
            Self::Verts,
            Self::Edges,
            Self::OnlyFaces,
            Self::EdgesFaces,
            Self::Faces,
            Self::FacesKeepBoundary,
            Self::OnlyTagged,
        ]
        .into_iter()
        .find(|d| *d as i32 == v)
    }
}

/// A mark on elements: an operator's own, or one in the header.
#[derive(Clone, Copy, Debug)]
pub enum Mark {
    Tool(i16),
    Header(u8),
}

impl BMesh {
    fn marked(&self, ele: Elem, mark: Mark) -> bool {
        match mark {
            Mark::Tool(oflag) => self.oflag_test(ele, oflag),
            Mark::Header(hflag) => self.elem_flag_test(ele, hflag),
        }
    }

    fn set_mark(&mut self, ele: Elem, mark: Mark, value: bool) {
        match mark {
            Mark::Tool(oflag) => self.oflag_set(ele, oflag, value),
            Mark::Header(hflag) => self.elem_flag_set(ele, hflag, value),
        }
    }

    fn remove_tagged_faces(&mut self, mark: Mark) {
        let mut it = self.faces.iter_mutable();
        while let Some(f) = it.step(&self.faces) {
            if self.marked(Elem::Face(f), mark) {
                self.face_kill(f);
            }
        }
    }

    fn remove_tagged_edges(&mut self, mark: Mark) {
        let mut it = self.edges.iter_mutable();
        while let Some(e) = it.step(&self.edges) {
            if self.marked(Elem::Edge(e), mark) {
                self.edge_kill(e);
            }
        }
    }

    fn remove_tagged_verts(&mut self, mark: Mark, only_loose: bool) {
        let mut it = self.verts.iter_mutable();
        while let Some(v) = it.step(&self.verts) {
            if self.marked(Elem::Vert(v), mark) && (!only_loose || self.verts[v].e.is_none()) {
                self.vert_kill(v);
            }
        }
    }

    /// `BMO_mesh_delete_oflag_tagged`, `BM_mesh_delete_hflag_tagged`: removes the marked elements of
    /// some kinds.
    pub fn delete_tagged(&mut self, mark: Mark, htype: u8) {
        if htype & BM_FACE != 0 {
            self.remove_tagged_faces(mark);
        }
        if htype & BM_EDGE != 0 {
            self.remove_tagged_edges(mark);
        }
        if htype & BM_VERT != 0 {
            self.remove_tagged_verts(mark, false);
        }
    }

    /// `BMO_mesh_delete_oflag_context`, `BM_mesh_delete_hflag_context`.
    pub fn delete_context(&mut self, mark: Mark, context: DeleteContext) {
        self.delete_context_prepare(mark, context, |_| {});
    }

    /// [`Self::delete_context`]; `prepare` is called when everything that goes is marked.
    pub fn delete_context_prepare(&mut self, mark: Mark, context: DeleteContext, prepare: impl FnOnce(&mut Self)) {
        match context {
            DeleteContext::Verts => {
                prepare(self);
                self.remove_tagged_verts(mark, false);
            }
            DeleteContext::Edges => {
                let edges: Vec<EdgeId> = self.edges.ids().filter(|&e| self.marked(Elem::Edge(e), mark)).collect();
                for e in edges {
                    for v in self.verts_of_edge(e) {
                        self.set_mark(Elem::Vert(v), mark, true);
                    }
                }
                prepare(self);
                self.remove_tagged_edges(mark);
                self.remove_tagged_verts(mark, true);
            }
            DeleteContext::EdgesFaces => {
                prepare(self);
                self.remove_tagged_edges(mark);
            }
            DeleteContext::OnlyFaces => {
                prepare(self);
                self.remove_tagged_faces(mark);
            }
            DeleteContext::OnlyTagged => {
                prepare(self);
                self.delete_tagged(mark, BM_ALL_NOLOOP);
            }
            DeleteContext::Faces | DeleteContext::FacesKeepBoundary => {
                // Edges and vertices of the faces go, except those of the faces that stay.
                for gone in [true, false] {
                    let parts: Vec<(VertId, EdgeId)> = self
                        .faces
                        .ids()
                        .filter(|&f: &FaceId| self.marked(Elem::Face(f), mark) == gone)
                        .flat_map(|f| self.loops_of_face(f))
                        .map(|l| (self.loops[l].v, self.loops[l].e))
                        .collect();
                    for (v, e) in parts {
                        self.set_mark(Elem::Vert(v), mark, gone);
                        self.set_mark(Elem::Edge(e), mark, gone);
                    }
                }
                let edges: Vec<EdgeId> = self.edges.ids().collect();
                for e in edges {
                    if context == DeleteContext::FacesKeepBoundary && self.edge_is_boundary(e) {
                        self.set_mark(Elem::Edge(e), mark, false);
                    }
                    if !self.marked(Elem::Edge(e), mark) {
                        for v in self.verts_of_edge(e) {
                            self.set_mark(Elem::Vert(v), mark, false);
                        }
                    }
                }
                prepare(self);
                self.delete_tagged(mark, BM_ALL_NOLOOP);
            }
        }
    }
}
