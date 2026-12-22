// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_data_update.cc (v5.3.1): `mesh_calc_modifiers` and
// `mesh_build_data` as far as they are about an object in the graph, `BKE_modifiers_get_virtual_modifierlist`
// of intern/modifier.cc, and `get_render_subsurf_level` of intern/scene.cc.

//! Meshes of evaluated objects: the original's shared as long as no modifier works on it, else what the
//! stack of the crate `modifiers` makes of it.
//!
//! What isn't there yet is named in [`EvaluatedMesh::not_ported`], never passed over in silence.

use crate::depsgraph::{EvalId, EvalMode};
use crate::geometry::mesh;
use crate::parts::{EvalContext, OriginalGeometry};
use crate::rig::EvalPose;
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute, AttributeStorage};
use blenkernel::bmain::IdData;
use blenkernel::id_read::IdReader;
use blenkernel::key::{Key, KeyOwner};
use blenkernel::object_eval::{DeformVerts, EvalObject};
use blenkernel::object_runtime::EvalData;
use blenlib::Float3;
use bmesh::MeshData;
use bmesh::customdata::{CdType, DeformWeight, LayerData};
use dna::{MDeformVert, MDeformWeight, ModifierData, Ptr, str_of};
use modifiers::dna_modifier_types as types;
use modifiers::mod_meshdeform::MeshDeformBind;
use modifiers::mod_surfacedeform::{SDefBind, SDefVert};
use modifiers::modifier::{BoundData, ModifierCaches};
use modifiers::{Modifier, ModifierEvalContext, mesh_calc_modifiers};
use std::any::Any;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

/// The name the drawn colour attribute's linear values go through the subdivision under (a name with a
/// dot, which no file's attribute has).
const GPU_SUBDIV_COLOR: &str = ".gpu_subdiv_color";

/// `BKE_subsurf_modifier_can_do_gpu_subdiv`: no split normals (`BKE_subsurf_modifier_has_split_normals`).
/// **Seam:** the user's preference (`USER_GPU_FLAG_SUBDIVISION_EVALUATION`, on by default) and
/// `is_subdivision_evaluation_possible_on_gpu` are taken as true: the 3D view always has a GPU.
fn can_do_gpu_subdiv(smd: &dna::SubsurfModifierData, mesh: &MeshData) -> bool {
    use blenkernel::mesh_normals::{NormalsDomain, normals_domain};
    // `BKE_subsurf_modifier_use_custom_loop_normals`.
    let custom_loop_normals = smd.flags & types::eSubsurfModifierFlag_UseCustomNormals != 0
        && mesh.attributes.lookup("custom_normal").is_some_and(|a| {
            a.domain == AttrDomain::Corner
                && matches!(
                    &a.data,
                    AttrData::Array(AttrValues::Int16_2D(_)) | AttrData::Single(AttrValues::Int16_2D(_))
                )
        });
    !custom_loop_normals && normals_domain(&mesh.as_mesh()) != NormalsDomain::Corner
}

/// `AttributeConverter<ColorGeometry4b>::convert`: an 8-bit sRGB colour in linear space, as 16 bits a
/// channel (alpha stays as it is).
fn color_byte_to_u16(c: [u8; 4]) -> [u16; 4] {
    // `unit_float_to_ushort_clamp`.
    let to_u16 = |v: f32| {
        if v <= 0.0 {
            0
        } else if v > 1.0 - 0.5 / 65535.0 {
            65535
        } else {
            (65535.0 * v + 0.5) as u16
        }
    };
    let [r, g, b] =
        blenlib::math_color::srgb_to_linearrgb_v3([c[0], c[1], c[2]].map(|v| f32::from(v) / 255.0)).map(to_u16);
    [r, g, b, u16::from(c[3]) * 257]
}

/// The mesh's drawn colour attribute (`mesh_has_color_attribute`'s: the active one, else the default one)
/// when it has 8 bits a channel, put on the corners in linear space as the draw code's coarse buffer has
/// it, under [`GPU_SUBDIV_COLOR`]; the subdivision then spreads it as the GPU does
/// (`subdiv_attrib_interp`'s bilinear mix in each face, the same weights as the CPU's). Float colours
/// spread the same way on both, so they are left as they are. Returns the attribute's name.
fn add_gpu_subdiv_color(mesh: &mut MeshData) -> Option<String> {
    let name = mesh.active_color.as_deref().or(mesh.default_color.as_deref())?.to_owned();
    let attr = mesh.attributes.lookup(&name)?;
    let (single, values) = match &attr.data {
        AttrData::Array(AttrValues::ColorByte(v)) => (false, v),
        AttrData::Single(AttrValues::ColorByte(v)) => (true, v),
        _ => return None,
    };
    let linear = |c: &[u8; 4]| color_byte_to_u16(*c).map(|v| f32::from(v) / 65535.0);
    let data = match attr.domain {
        _ if single => AttrData::Single(AttrValues::ColorFloat(values.iter().map(linear).collect())),
        AttrDomain::Corner => AttrData::Array(AttrValues::ColorFloat(values.iter().map(linear).collect())),
        // `extract_attribute_data` puts a point's colour on its corners.
        AttrDomain::Point => AttrData::Array(AttrValues::ColorFloat(
            mesh.corner_verts
                .iter()
                .map(|&v| usize::try_from(v).ok().and_then(|v| values.get(v)).map_or([0.0; 4], linear))
                .collect(),
        )),
        _ => return None,
    };
    mesh.attributes.add(Attribute { name: GPU_SUBDIV_COLOR.to_owned(), domain: AttrDomain::Corner, data });
    Some(name)
}

/// What the GPU writes of a spread value (`subdiv_attrib_interp`'s `write`: 16 bits, cut, not rounded),
/// as the vertex shader reads it back.
#[must_use]
pub fn gpu_subdiv_written(v: [f32; 4]) -> [f32; 4] {
    v.map(|c| f32::from((c * 65535.0) as u16) / 65535.0)
}

/// `R_SIMPLIFY`.
const R_SIMPLIFY: i32 = 1 << 24;
/// `OB_MODIFIER_FLAG_ADD_REST_POSITION`.
const ADD_REST_POSITION: u8 = 1 << 0;
/// `Object.shapeflag`: the shape keys are mixed in edit mode too.
const OB_SHAPE_EDIT_MODE: u8 = 1 << 2;
/// `CD_MDEFORMVERT`.
const CD_MDEFORMVERT: i32 = 2;
/// `CD_MVERT_SKIN`, `CD_MDISPS`, `CD_GRID_PAINT_MASK`: layers that only sculpting and the Skin modifier read.
const LAYERS_LEFT_OUT: [(i32, &str); 3] = [(36, "CD_MVERT_SKIN"), (19, "CD_MDISPS"), (35, "CD_GRID_PAINT_MASK")];

/// The mesh of an evaluated object.
pub struct EvaluatedMesh {
    /// The object data it was made from.
    pub original: OriginalGeometry,
    /// After the modifiers; `None` while it is the original's, which is shared then.
    changed: Option<Arc<MeshData>>,
    /// Nothing but places of vertices was changed (`Mesh::runtime->deformed_only`).
    pub deformed_only: bool,
    /// What went wrong, by the modifier's name (`BKE_modifier_set_error`).
    pub errors: Vec<(String, Cow<'static, str>)>,
    /// What modifiers bound themselves to in this evaluation. The graph gives a Corrective Smooth modifier's to the
    /// original object (`Depsgraph::write_back`); for Laplacian Deform that is the operator's work
    /// (`laplaciandeform_bind_exec`).
    pub bound: Vec<BoundData>,
    /// What the modifiers keep for the next evaluation, and which copy of the object they belong to
    /// (`EvalId::copied_at`): the original has it in the modifiers, which go when the object is copied again.
    caches: Mutex<ModifierCaches>,
    copied_at: u64,
    /// What the stack asks for and this port doesn't have yet. It was left out.
    pub not_ported: Vec<String>,
    /// The colour attribute as Blender draws it when it subdivides on the GPU ([`gpu_subdiv_color`]): its
    /// name and the linear values of the changed mesh's corners, in place of its 8-bit ones.
    pub gpu_subdiv_color: Option<(String, Attribute<'static>)>,
}

impl EvaluatedMesh {
    /// The evaluated mesh of an object, if it is one.
    #[must_use]
    pub fn of(data: Option<&Arc<dyn EvalData>>) -> Option<&EvaluatedMesh> {
        data?.as_any().downcast_ref::<EvaluatedMesh>()
    }

    /// The mesh after the modifiers, `None` when it is the original's.
    #[must_use]
    pub fn changed(&self) -> Option<&Arc<MeshData>> {
        self.changed.as_ref()
    }

    /// The whole mesh, copied only when it is the original's.
    #[must_use]
    pub fn mesh_data(&self) -> Arc<MeshData> {
        self.changed.clone().unwrap_or_else(|| Arc::new(mesh_data_of(&self.original.data)))
    }

    /// Every attribute of the changed mesh by name, the places of the vertices among them.
    #[must_use]
    pub fn attributes(&self) -> Option<AttributeStorage<'static>> {
        let me = self.changed.as_ref()?;
        let mut out = me.attributes.clone();
        out.add(Attribute {
            name: "position".to_owned(),
            domain: AttrDomain::Point,
            data: AttrData::Array(AttrValues::Float3(Cow::Owned(me.positions.clone()))),
        });
        Some(out)
    }

    /// The vertex groups of the mesh, as readers of weights want them.
    #[must_use]
    pub fn deform_verts(&self) -> Option<DeformVerts> {
        let data = self.mesh_data();
        let layers = &data.vert_data.layers;
        let weights = |w: &DeformWeight| MDeformWeight { def_nr: w.def_nr, weight: w.weight };
        layers.iter().find_map(|l| match &l.data {
            LayerData::DeformVert(v) => Some(DeformVerts::new(v.iter().map(|v| v.iter().map(weights).collect()))),
            _ => None,
        })
    }
}

impl EvalData for EvaluatedMesh {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn mesh(&self) -> Option<blenkernel::Mesh<'_>> {
        let Some(me) = &self.changed else { return self.original.mesh() };
        let bools = |name: &str, n: usize| match me.attributes.lookup(name)?.data {
            AttrData::Array(AttrValues::Bool(ref v)) => Some(v.iter().map(|b| *b != 0).collect()),
            AttrData::Single(AttrValues::Bool(ref v)) => Some(vec![v.first().is_some_and(|b| *b != 0); n]),
            _ => None,
        };
        let mut out = me.as_mesh();
        out.name =
            self.original.data.id().map(|id| str_of(id.name.get(2..).unwrap_or(&[])).into_owned()).unwrap_or_default();
        out.sharp_faces = bools("sharp_face", me.faces_num());
        out.sharp_edges = bools("sharp_edge", me.edges.len());
        out.material_indices = me.attributes.lookup("material_index").and_then(|a| match &a.data {
            AttrData::Array(AttrValues::Int32(v)) => Some(Cow::Borrowed(&**v)),
            AttrData::Single(AttrValues::Int32(v)) => {
                Some(Cow::Owned(vec![v.first().copied().unwrap_or(0); me.faces_num()]))
            }
            _ => None,
        });
        out.custom_normals = me.attributes.lookup("custom_normal").and_then(|a| match &a.data {
            AttrData::Array(AttrValues::Int16_2D(v)) => Some(Cow::Borrowed(&**v)),
            _ => None,
        });
        Some(out)
    }

    fn uv_map(&self) -> &[[f32; 2]] {
        let Some(me) = &self.changed else { return self.original.uv_map() };
        let found = me.default_uv_map.as_ref().and_then(|name| me.attributes.lookup(name));
        match found.map(|a| &a.data) {
            Some(AttrData::Array(AttrValues::Float2(v))) => v,
            _ => &[],
        }
    }

    fn parent_vertex(&self, nr: i32, use_evaluated_indices: bool) -> Option<Float3> {
        let Some(me) = &self.changed else { return self.original.parent_vertex(nr, use_evaluated_indices) };
        if use_evaluated_indices && !self.deformed_only {
            // The mean of all vertices that came from this one.
            log::warn!("not ported: CD_ORIGINDEX, for the parent vertex of a mesh with new vertices");
            return None;
        }
        me.positions.get(usize::try_from(nr).ok()?).copied()
    }
}

/// A mesh of the running program with everything the modifiers work on. What only edit mode needs (the active
/// face, the order of selection) stays with the original.
#[must_use]
pub fn mesh_data_of(data: &IdData) -> MeshData {
    let (Some(me), Some(shape)) = (data.own::<dna::Mesh>(), mesh(data)) else { return MeshData::default() };
    let mut attributes = AttributeStorage::default();
    for a in AttributeStorage::of_mesh(data).iter() {
        // These have arrays of their own.
        if matches!(a.name.as_str(), "position" | ".edge_verts" | ".corner_vert" | ".corner_edge") {
            continue;
        }
        let values = match &a.data {
            AttrData::Array(v) => AttrData::Array(v.clone().into_owned()),
            AttrData::Single(v) => AttrData::Single(v.clone().into_owned()),
        };
        attributes.add(Attribute { name: a.name.clone(), domain: a.domain, data: values });
    }
    let name = |at: Ptr| Some(data.string(at).into_owned()).filter(|n| !n.is_empty());
    let mut out = MeshData {
        positions: shape.positions.into_owned(),
        edges: shape.edges.into_owned(),
        face_offsets: shape.face_offsets.into_owned(),
        corner_verts: shape.corner_verts.into_owned(),
        corner_edges: shape.corner_edges.into_owned(),
        attributes,
        active_uv_map: name(me.active_uv_map_attribute),
        default_uv_map: name(me.default_uv_map_attribute),
        active_color: name(me.active_color_attribute),
        default_color: name(me.default_color_attribute),
        vertex_group_names: data
            .list::<dna::bDeformGroup>(me.vertex_group_names)
            .map(|(_, g)| str_of(&g.name).into_owned())
            .collect(),
        ..MeshData::default()
    };
    let layers = data.structs::<dna::CustomDataLayer>(me.vert_data.layers, me.vert_data.totlayer);
    if let Some(l) = layers.iter().find(|l| l.r#type == CD_MDEFORMVERT) {
        let weight = |w: &MDeformWeight| DeformWeight { def_nr: w.def_nr, weight: w.weight };
        let verts = data.structs::<MDeformVert>(l.data, me.verts_num).iter();
        let verts = verts.map(|v| data.structs::<MDeformWeight>(v.dw, v.totweight).iter().map(weight).collect());
        let at = out.vert_data.add_layer(CdType::DeformVert, "", 0);
        if let Some(layer) = out.vert_data.layers.get_mut(at) {
            layer.data = LayerData::DeformVert(verts.collect());
        }
    }
    out
}

/// Layers of the original that [`mesh_data_of`] leaves out.
fn layers_left_out(data: &IdData) -> Vec<String> {
    let Some(me) = data.own::<dna::Mesh>() else { return Vec::new() };
    let kinds = [&me.vert_data, &me.edge_data, &me.face_data, &me.corner_data];
    let layers = kinds.into_iter().flat_map(|d| data.structs::<dna::CustomDataLayer>(d.layers, d.totlayer));
    let name =
        |l: &dna::CustomDataLayer| LAYERS_LEFT_OUT.iter().find(|(k, _)| *k == l.r#type).map(|(_, n)| (*n).to_owned());
    layers.filter_map(name).collect()
}

/// The bind of a Surface Deform modifier, as its `blend_read` leaves it: none if the array of the vertices is shorter
/// than its count, a vertex without places if that of its places is, and a place without corners if one of its own
/// arrays is.
fn surface_bind_of(data: &IdData, md: &dna::SurfaceDeformModifierData) -> Option<Arc<[SDefVert]>> {
    fn whole<T: Clone>(items: &[T], num: u32) -> Option<&[T]> {
        (u32::try_from(items.len()).ok()? == num).then_some(items)
    }
    let count = |num: u32| i32::try_from(num).unwrap_or(-1);
    let verts = whole(data.structs::<dna::SDefVert>(md.verts, count(md.bind_verts_num)), md.bind_verts_num)?;
    let bind = |b: &dna::SDefBind| {
        // Two modes have the weights of three points, however many corners the face has.
        let is_ngon = b.mode == modifiers::dna_modifier_types::MOD_SDEF_MODE_NGONS;
        let weights_num = if is_ngon { b.verts_num } else { 3 };
        let inds = whole(data.array::<u32>(b.vert_inds, count(b.verts_num)), b.verts_num);
        let weights = whole(data.array::<f32>(b.vert_weights, count(weights_num)), weights_num);
        let (vert_inds, vert_weights) = inds.zip(weights).unwrap_or_default();
        SDefBind {
            mode: b.mode,
            vert_inds: vert_inds.to_vec(),
            vert_weights: vert_weights.to_vec(),
            normal_dist: b.normal_dist,
            influence: b.influence,
        }
    };
    let vert = |v: &dna::SDefVert| {
        let binds = whole(data.structs::<dna::SDefBind>(v.binds, count(v.binds_num)), v.binds_num);
        SDefVert { binds: binds.unwrap_or_default().iter().map(bind).collect(), vertex_idx: v.vertex_idx }
    };
    Some(verts.iter().map(vert).collect())
}

/// The bind of a Mesh Deform modifier, as its `blend_read` leaves it, with whether all its arrays are as long as
/// their counts. An array that isn't is none, and its count 0; without `bindcagecos` there is no bind.
fn cage_bind_of(data: &IdData, md: &mut dna::MeshDeformModifierData) -> (Option<MeshDeformBind>, bool) {
    let mut is_whole = true;
    let mut check = |len: usize, ptr: Ptr, num: i32| {
        let is_ok = ptr.is_null() || i32::try_from(len) == Ok(num);
        is_whole &= is_ok;
        is_ok
    };
    let mut bind = MeshDeformBind::default();
    let influences = |ptr: Ptr, num: i32| data.structs::<dna::MDefInfluence>(ptr, num).to_vec();
    bind.influences = influences(md.bindinfluences, md.influences_num);
    if !check(bind.influences.len(), md.bindinfluences, md.influences_num) {
        (bind.influences, md.influences_num) = (Vec::new(), 0);
    }
    let offsets_num = md.verts_num.checked_add(1).filter(|_| md.verts_num > 0).unwrap_or(0);
    bind.offsets = data.array::<i32>(md.bindoffsets, offsets_num).to_vec();
    if !check(bind.offsets.len(), md.bindoffsets, offsets_num) {
        bind.offsets = Vec::new();
    }
    bind.cagecos = data.array::<[f32; 3]>(md.bindcagecos, md.cage_verts_num).to_vec();
    if !check(bind.cagecos.len(), md.bindcagecos, md.cage_verts_num) {
        (md.bindcagecos, md.cage_verts_num) = (Ptr::NULL, 0);
    }
    let size3 = md.dyngridsize.checked_pow(3).unwrap_or(0);
    bind.dyngrid = data.structs::<dna::MDefCell>(md.dyngrid, size3).to_vec();
    if !check(bind.dyngrid.len(), md.dyngrid, size3) {
        bind.dyngrid = Vec::new();
    }
    bind.dyninfluences = influences(md.dyninfluences, md.influences_num);
    if !check(bind.dyninfluences.len(), md.dyninfluences, md.influences_num) {
        (bind.dyninfluences, md.influences_num) = (Vec::new(), 0);
    }
    bind.dynverts = data.array::<i32>(md.dynverts, md.verts_num).to_vec();
    if !check(bind.dynverts.len(), md.dynverts, md.verts_num) {
        (bind.dynverts, md.verts_num) = (Vec::new(), 0);
    }
    ((!md.bindcagecos.is_null()).then_some(bind), is_whole)
}

/// The other objects a modifier looks at (`foreach_ID_link`). Every type is named: a new one has to say what it
/// looks at before this compiles.
fn foreach_object(md: &Modifier, mut f: impl FnMut(Ptr)) {
    match md {
        Modifier::Array(md) => [md.start_cap, md.end_cap, md.curve_ob, md.offset_ob].into_iter().for_each(f),
        Modifier::Mirror(md) => f(md.mirror_ob),
        Modifier::Screw(md) => f(md.ob_axis),
        Modifier::UVProject(md) => md.projectors.into_iter().for_each(f),
        Modifier::Hook(md) => f(md.object),
        Modifier::Cast(md) => f(md.object),
        Modifier::SimpleDeform(md) => f(md.origin),
        Modifier::UVWarp(md) => [md.object_src, md.object_dst].into_iter().for_each(f),
        Modifier::Warp(md) => [md.object_from, md.object_to, md.map_object].into_iter().for_each(f),
        Modifier::Wave(md) => [md.objectcenter, md.map_object].into_iter().for_each(f),
        Modifier::Displace(md) => f(md.map_object),
        Modifier::Mask(md) => f(md.ob_arm),
        Modifier::Armature(md) => f(md.object),
        // The objects of its collection are in `boolean_collections`.
        Modifier::Boolean(md) => f(md.object),
        Modifier::SurfaceDeform(md) => f(md.target),
        Modifier::MeshDeform(md) => f(md.object),
        Modifier::Subsurf(_)
        | Modifier::Build(_)
        | Modifier::Decimate(_)
        | Modifier::EdgeSplit(_)
        | Modifier::Smooth(_)
        | Modifier::LaplacianSmooth(_)
        | Modifier::CorrectiveSmooth(_)
        | Modifier::LaplacianDeform(_)
        | Modifier::Bevel(_)
        | Modifier::Solidify(_)
        | Modifier::Triangulate(_)
        | Modifier::Wireframe(_)
        | Modifier::Weld(_) => {}
    }
}

/// The objects whose evaluated mesh a modifier reads: the caps of Array, the operand of Boolean, the target
/// of Surface Deform and the cage of Mesh Deform.
fn meshes_read(md: &Modifier) -> Vec<Ptr> {
    match md {
        Modifier::Array(md) => vec![md.start_cap, md.end_cap],
        Modifier::Boolean(md) => vec![md.object],
        Modifier::SurfaceDeform(md) => vec![md.target],
        Modifier::MeshDeform(md) => vec![md.object],
        _ => Vec::new(),
    }
}

/// The objects of the collections Boolean modifiers take (`FOREACH_COLLECTION_OBJECT_RECURSIVE`), by the
/// collection's address.
fn boolean_collections(cx: &EvalContext<'_>, stack: &[(String, Modifier)]) -> HashMap<Ptr, Vec<Ptr>> {
    let mut out = HashMap::new();
    for (_, md) in stack {
        let Modifier::Boolean(md) = md else { continue };
        if md.flag & types::eBooleanModifierFlag_Collection == 0 || out.contains_key(&md.collection) {
            continue;
        }
        let Some(collection) = cx.main.find(md.collection) else { continue };
        let objects = blenkernel::collection::collection_object_cache(cx.main, collection);
        let addrs = objects.iter().filter_map(|b| cx.main.id(b.object).map(|id| id.data.addr)).collect();
        out.insert(md.collection, addrs);
    }
    out
}

/// The material of each slot of object data (`BKE_object_material_array_p`), by the material's `IdRef`.
/// **Waits for** other data than meshes.
fn data_materials(cx: &EvalContext<'_>, data: &IdData) -> Vec<Option<u32>> {
    let Some(me) = data.own::<dna::Mesh>() else { return Vec::new() };
    data.array::<Ptr>(me.mat, i32::from(me.totcol)).iter().map(|&m| cx.main.find(m).map(|r| r.0)).collect()
}

/// `BKE_object_material_get` for each slot of an object: the object's own material where the slot is linked
/// to it, else its data's; out of the data's slots the last of them, none when the data has no slot.
fn object_materials(cx: &EvalContext<'_>, ob: &IdData, d: &dna::Object, data: &[Option<u32>]) -> Vec<Option<u32>> {
    let Some(last) = data.len().checked_sub(1) else { return Vec::new() };
    let own = ob.array::<Ptr>(d.mat, d.totcol);
    let bits = ob.array::<u8>(d.matbits, d.totcol);
    let slots = usize::try_from(d.totcol).unwrap_or(0);
    (0..slots)
        .map(|i| {
            let i = i.min(last);
            if i < slots.min(data.len()) && bits.get(i).is_some_and(|&b| b != 0) {
                own.get(i).and_then(|&m| cx.main.find(m)).map(|r| r.0)
            } else {
                data.get(i).copied().flatten()
            }
        })
        .collect()
}

/// An evaluated object as modifiers see it. Its mesh only `with_mesh` (see `meshes_read`); its pose when it is
/// an armature.
fn target(cx: &EvalContext<'_>, ob: Ptr, with_mesh: bool) -> Option<modifiers::Object> {
    let e = cx.graph.evaluated_snapshot(cx.main.find(ob)?)?;
    let d = e.data.own::<dna::Object>()?;
    let data = cx.main.find(d.data).and_then(|r| cx.main.id(r)).map(|id| data_materials(cx, &id.data));
    let data = data.unwrap_or_default();
    let mut mesh =
        if with_mesh { EvaluatedMesh::of(e.object.data_eval.as_ref()).map(EvaluatedMesh::mesh_data) } else { None };
    // An unchanged mesh is read anew from the original, without the materials only the graph knows.
    if let Some(mesh) = mesh.as_mut().filter(|m| m.materials.is_empty() && !data.is_empty()) {
        Arc::make_mut(mesh).materials.clone_from(&data);
    }
    let armature = EvalPose::of(e.object.data_eval.as_ref())
        .map(|p| Arc::new(modifiers::PosedArmature { armature: p.pose.armature.clone(), pose: p.pose.view() }));
    let materials = object_materials(cx, &e.data, d, &data);
    let is_camera = i32::from(d.r#type) == blenkernel::dna_enums::OB_CAMERA;
    Some(modifiers::Object {
        object_to_world: e.object.object_to_world,
        totcol: d.totcol,
        mesh,
        materials,
        armature,
        is_camera,
    })
}

/// The shape keys of a mesh as the graph has them now.
fn shape_keys(cx: &EvalContext<'_>, me: &dna::Mesh) -> Option<Key> {
    let data = cx.graph.evaluated(cx.main.find(me.key)?)?.data.clone();
    Some(Key::read(&IdReader::of(&data), data.own::<dna::Key>()?)).filter(|k| !k.blocks.is_empty())
}

/// Names a modifier whose type isn't ported, as its number in `ModifierType`.
fn kind_name(kind: i32) -> String {
    match kind {
        types::eModifierType_Armature => "Armature".to_owned(),
        types::eModifierType_Curve => "Curve".to_owned(),
        types::eModifierType_Lattice => "Lattice".to_owned(),
        types::eModifierType_Nodes => "Nodes".to_owned(),
        _ => format!("modifier type {kind}"),
    }
}

/// `mesh_build_data`: the mesh of object `ob`, whose data is `data`.
#[must_use]
pub fn mesh_build_data(cx: &EvalContext<'_>, ob: &EvalId, data: &IdData) -> EvaluatedMesh {
    let mut out = EvaluatedMesh {
        original: OriginalGeometry { data: data.clone() },
        changed: None,
        deformed_only: true,
        errors: Vec::new(),
        bound: Vec::new(),
        caches: Mutex::default(),
        copied_at: ob.copied_at,
        not_ported: Vec::new(),
        gpu_subdiv_color: None,
    };
    let (Some(d), Some(me)) = (ob.data.own::<dna::Object>(), data.own::<dna::Mesh>()) else { return out };
    if let Some(before) = EvaluatedMesh::of(ob.object.data_eval.as_ref()).filter(|m| m.copied_at == ob.copied_at) {
        out.caches = Mutex::new(std::mem::take(&mut *before.caches.lock().unwrap_or_else(PoisonError::into_inner)));
    }
    let use_render = cx.graph.mode == EvalMode::Render;
    // An object in edit mode has an edit mesh (`mesh->runtime->edit_mesh`), and shows the modifiers that are on in
    // edit mode: `BKE_subsurf_modifier_eval_required_mode`.
    let is_editmode = d.mode & blenkernel::dna_enums::OB_MODE_EDIT != 0;
    let required_mode = modifiers::mod_subsurf::eval_required_mode(use_render, is_editmode);

    // `BKE_modifiers_get_virtual_modifierlist`: the shape keys come first, then the parent that deforms.
    let key = shape_keys(cx, me);
    if d.partype & blenkernel::rig_enums::PARTYPE == blenkernel::rig_enums::PARSKEL
        && let Some(parent) = cx.main.find(d.parent).and_then(|id| cx.main.own::<dna::Object>(id))
    {
        // **The place of the Armature, Curve and Lattice modifiers** that a parent stands for.
        match i32::from(parent.r#type) {
            blenkernel::dna_enums::OB_ARMATURE => out.not_ported.push("Armature".to_owned()),
            blenkernel::dna_enums::OB_CURVES_LEGACY => out.not_ported.push("Curve".to_owned()),
            blenkernel::dna_enums::OB_LATTICE => out.not_ported.push("Lattice".to_owned()),
            _ => {}
        }
    }

    // The modifiers with their names, also those that are off: an Armature modifier looks past them for the
    // ones it is mixed with (`MOD_previous_vcos_store`), and `mesh_calc_modifiers` skips them.
    let mut stack: Vec<(String, Modifier)> = Vec::new();
    let mut left_out = false;
    for (at, md) in ob.data.list::<ModifierData>(d.modifiers) {
        let is_on = md.mode & required_mode == required_mode && md.mode & types::eModifierMode_DisableTemporary == 0;
        match ob.data.bytes_at(at).and_then(|bytes| Modifier::from_bytes(md.r#type, bytes)) {
            Some(m) => stack.push((str_of(&md.name).into_owned(), m)),
            None if is_on => {
                out.not_ported.push(kind_name(md.r#type));
                left_out = true;
            }
            None => {}
        }
    }
    let add_rest_position = d.modifier_flag & ADD_REST_POSITION != 0;

    if key.is_some() || add_rest_position || !stack.is_empty() {
        // `get_render_subsurf_level`: Simplify of the scene limits the levels.
        let simplify = cx.graph.evaluated(cx.graph.scene).and_then(|s| {
            let r = &s.data.own::<dna::Scene>()?.r;
            let limit = if use_render { r.simplify_subsurf_render } else { r.simplify_subsurf };
            (r.mode & R_SIMPLIFY != 0).then_some(limit)
        });
        let data_slots = data_materials(cx, data);
        let materials = object_materials(cx, &ob.data, d, &data_slots);
        let own = modifiers::Object {
            object_to_world: ob.object.object_to_world,
            totcol: d.totcol,
            mesh: None,
            materials,
            armature: None,
            is_camera: i32::from(d.r#type) == blenkernel::dna_enums::OB_CAMERA,
        };
        let collections = boolean_collections(cx, &stack);
        let mut objects: HashMap<Ptr, modifiers::Object> = HashMap::new();
        let mut add = |ptr: Ptr, with_mesh: bool| {
            if ptr.is_null() || objects.get(&ptr).is_some_and(|o| o.mesh.is_some() || !with_mesh) {
                return;
            }
            // The object itself is being read already.
            let found = if ptr == ob.data.addr { Some(own.clone()) } else { target(cx, ptr, with_mesh) };
            if let Some(found) = found {
                objects.insert(ptr, found);
            }
        };
        for (_, md) in &mut stack {
            if let (Modifier::Subsurf(md), Some(limit)) = (&mut *md, simplify) {
                let levels = if use_render { &mut md.renderLevels } else { &mut md.levels };
                *levels = (*levels).min(limit);
            }
            let with_mesh = meshes_read(md);
            foreach_object(md, |ptr| add(ptr, with_mesh.contains(&ptr)));
        }
        for &ptr in collections.values().flatten() {
            add(ptr, true);
        }
        let mut ctx = ModifierEvalContext::new(&own, &objects);
        ctx.use_render = use_render;
        ctx.edit_mode = is_editmode;
        ctx.ctime = cx.graph.ctime;
        ctx.collections = collections;
        ctx.graph_is_active = cx.graph.is_active;
        ctx.caches = RefCell::new(std::mem::take(out.caches.get_mut().unwrap_or_else(PoisonError::into_inner)));
        // The points modifiers were bound to. A file whose array is shorter than its count has none
        // (`BLO_read_array_and_validate_size` in the modifiers' `blend_read`).
        let mut bind_coords = |ptr: &mut Ptr, num: i32| {
            let coords = ob.data.array::<[f32; 3]>(*ptr, num);
            let is_whole = usize::try_from(num).is_ok_and(|num| num == coords.len());
            if !ptr.is_null() && is_whole {
                ctx.bind_coords.insert(*ptr, coords.to_vec());
            } else {
                *ptr = Ptr::NULL;
            }
            is_whole
        };
        for (_, md) in &mut stack {
            match md {
                Modifier::CorrectiveSmooth(md) => {
                    // It may read the mesh as stored (`ob->data`).
                    ctx.original_positions.get_or_insert_with(|| crate::geometry::positions(data, me).to_vec());
                    // `uint(-1)` asks for a bind.
                    if md.bind_coords_num != u32::MAX
                        && !bind_coords(&mut md.bind_coords, i32::try_from(md.bind_coords_num).unwrap_or(-1))
                    {
                        md.bind_coords_num = 0;
                    }
                }
                Modifier::LaplacianDeform(md) => {
                    if !bind_coords(&mut md.vertexco, md.verts_num) {
                        md.verts_num = 0;
                    }
                }
                Modifier::SurfaceDeform(md) if !md.verts.is_null() => {
                    let mut caches = ctx.caches.borrow_mut();
                    let kept = &mut caches.surface_deform.entry(md.modifier.persistent_uid).or_default().verts;
                    let kept_verts = kept.as_ref().filter(|(at, _)| *at == md.verts).map(|(_, v)| Arc::clone(v));
                    if let Some(verts) = kept_verts.or_else(|| surface_bind_of(&ob.data, md)) {
                        *kept = Some((md.verts, Arc::clone(&verts)));
                        ctx.surface_binds.insert(md.verts, verts);
                    } else {
                        (*kept, md.verts, md.bind_verts_num) = (None, Ptr::NULL, 0);
                    }
                }
                Modifier::MeshDeform(md) if !md.bindcagecos.is_null() => {
                    let mut caches = ctx.caches.borrow_mut();
                    let kept = &mut caches.mesh_deform.entry(md.modifier.persistent_uid).or_default().bind;
                    if let Some((at, bind)) = kept.as_ref().filter(|(at, _)| *at == md.bindcagecos) {
                        ctx.mesh_binds.insert(*at, Arc::clone(bind));
                    } else {
                        let (bind, is_whole) = cage_bind_of(&ob.data, md);
                        let bind = bind.map(|bind| (md.bindcagecos, Arc::new(bind)));
                        ctx.mesh_binds.extend(bind.clone());
                        // The counts of a broken one are corrected at every evaluation.
                        *kept = bind.filter(|_| is_whole);
                    }
                }
                _ => {}
            }
        }
        // Those whose settings do nothing don't cost a copy of the mesh.
        let enabled = |md: &Modifier| md.is_enabled(&ctx, required_mode);
        let any_enabled = stack.iter().any(|(_, md)| enabled(md));

        if key.is_some() || add_rest_position || any_enabled {
            out.not_ported.extend(layers_left_out(data));
            let mut mesh = mesh_data_of(data);
            mesh.materials = data_slots;
            if add_rest_position {
                // `set_rest_position`.
                mesh.attributes.remove("rest_position");
                mesh.attributes.add(Attribute {
                    name: "rest_position".to_owned(),
                    domain: AttrDomain::Point,
                    data: AttrData::Array(AttrValues::Float3(Cow::Owned(mesh.positions.clone()))),
                });
            }
            if let Some(key) = &key {
                let weights = mesh.vert_data.layers.iter().find_map(|l| match &l.data {
                    LayerData::DeformVert(v) => Some(v),
                    _ => None,
                });
                let weight = |w: &DeformWeight| MDeformWeight { def_nr: w.def_nr, weight: w.weight };
                let weights = weights.map(|v| DeformVerts::new(v.iter().map(|v| v.iter().map(weight).collect())));
                let owner = KeyOwner {
                    elements: mesh.positions.len(),
                    vertex_groups: &mesh.vertex_group_names,
                    deform_verts: weights.as_ref(),
                    only: EvalObject::of(d, &ob.object).shape_only,
                };
                // An edit mesh holds the active shape key's points (`EDBM_mesh_make`: `BM_mesh_bm_from_me` with
                // `object_shapenr_basis_index_ensured`, the basis when none is active), and its stack mixes the
                // keys only when they are shown in edit mode (`BKE_modifiers_get_virtual_modifierlist`: the
                // ShapeKey modifier is on in edit mode with `OB_SHAPE_EDIT_MODE`) and are relative
                // (`MOD_shapekey.cc`'s `deform_verts_EM`).
                let mixed_in_edit_mode = d.shapeflag & OB_SHAPE_EDIT_MODE != 0 && key.is_relative;
                if is_editmode && !mixed_in_edit_mode {
                    let active = usize::try_from(d.shapenr).unwrap_or(0).max(1) - 1;
                    if let Some(block) = key.blocks.get(active).filter(|kb| kb.data.len() == mesh.positions.len()) {
                        mesh.positions.clone_from(&block.data);
                    }
                } else if let Some(shaped) = key.evaluate(&owner, None).filter(|s| s.len() == mesh.positions.len()) {
                    mesh.positions = shaped;
                }
            }
            let (names, stack): (Vec<String>, Vec<Modifier>) = stack.into_iter().unzip();
            out.deformed_only = stack.iter().filter(|md| enabled(md)).all(Modifier::only_deforms);
            // `MOD_subsurf.cc`'s `modify_mesh`: a Subsurf modifier last in the stack leaves the subdivision to
            // the draw code when the GPU can do it, which spreads the drawn attributes from the corners of
            // the mesh before it (`extract_attribute_subdiv`). Its corners are made here as the CPU makes them.
            let last = stack.iter().rposition(enabled).filter(|_| !left_out);
            let (mesh, errors) = match last.and_then(|i| Some((i, stack.get(i)?))) {
                Some((i, Modifier::Subsurf(smd))) => {
                    let (before, rest) = stack.split_at(i);
                    let (mut coarse, mut errors) = mesh_calc_modifiers(before, &ctx, mesh);
                    let color = can_do_gpu_subdiv(smd, &coarse).then(|| add_gpu_subdiv_color(&mut coarse)).flatten();
                    let (mut mesh, more) = mesh_calc_modifiers(rest, &ctx, coarse);
                    errors.extend(more);
                    out.gpu_subdiv_color = color.and_then(|name| {
                        let values = mesh.attributes.remove(GPU_SUBDIV_COLOR)?;
                        Some((name, values))
                    });
                    (mesh, errors)
                }
                _ => mesh_calc_modifiers(&stack, &ctx, mesh),
            };
            out.caches = Mutex::new(ctx.caches.take());
            out.bound = ctx.take_bound();
            out.errors = names.into_iter().zip(errors).filter_map(|(n, e)| Some((n, e?))).collect();
            out.changed = Some(Arc::new(mesh));
        }
    }
    for name in &out.not_ported {
        log::warn!("not ported: {name}, on {}", str_of(&d.id.name));
    }
    out
}
