// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_legacy_convert.cc (v5.3.1): the conversions
// `version_mesh_legacy_to_struct_of_array_format` (versioning_400.cc) runs, the bevel weight,
// crease, sculpt mask and custom normal layers made generic; and from customdata.cc the order
// and the active layers of `customData_add_layer__internal`.

//! Meshes of files before 4.0: vertices, edges, faces and corners were arrays of structs
//! (`MVert`, `MEdge`, `MPoly`, `MLoop`, `MLoopUV`) with flags in them; now each value is an array
//! of its own, found by name. Without these steps the original reads such a mesh, saved as a
//! current one, with no geometry.

use super::attributes::{attr_type_of, unique_name, update_typemap};
use crate::bmain::Main;
use dna::{CustomDataLayer, Ptr};

/// `eCustomDataType` values of the layers these steps replace and make.
const CD_MVERT: i32 = 0;
const CD_MEDGE: i32 = 3;
const CD_PROP_FLOAT: i32 = 10;
const CD_PROP_INT32: i32 = 11;
const CD_MLOOPUV: i32 = 16;
const CD_PROP_BYTE_COLOR: i32 = 17;
const CD_PROP_INT16_2D: i32 = 22;
const CD_MPOLY: i32 = 25;
const CD_MLOOP: i32 = 26;
const CD_BWEIGHT: i32 = 29;
const CD_CREASE: i32 = 30;
const CD_PAINT_MASK: i32 = 34;
const CD_CUSTOMLOOPNORMAL: i32 = 41;
const CD_SCULPT_FACE_SETS: i32 = 42;
const CD_PROP_INT32_2D: i32 = 46;
const CD_PROP_COLOR: i32 = 47;
const CD_PROP_FLOAT3: i32 = 48;
const CD_PROP_FLOAT2: i32 = 49;
const CD_PROP_BOOL: i32 = 50;
/// `CD_FLAG_COLOR_ACTIVE`, `CD_FLAG_COLOR_RENDER` (`CustomDataLayer::flag`).
const CD_FLAG_COLOR_ACTIVE: i32 = 1 << 5;
const CD_FLAG_COLOR_RENDER: i32 = 1 << 6;
/// `ME_CDFLAG_VERT_BWEIGHT`, `ME_CDFLAG_EDGE_BWEIGHT`, `ME_CDFLAG_EDGE_CREASE` (`Mesh::cd_flag`).
const ME_CDFLAG_VERT_BWEIGHT: i8 = 1 << 0;
const ME_CDFLAG_EDGE_BWEIGHT: i8 = 1 << 1;
const ME_CDFLAG_EDGE_CREASE: i8 = 1 << 2;
/// Flags of `MVert`, `MEdge` and `MPoly`.
const SELECT: i32 = 1 << 0;
const ME_SEAM: i32 = 1 << 2;
const ME_HIDE: i32 = 1 << 4;
const ME_SHARP: i32 = 1 << 9;
const ME_SMOOTH: i32 = 1 << 0;
const ME_FACE_SEL: i32 = 1 << 1;
/// `MLOOPUV_PINNED`.
const MLOOPUV_PINNED: i32 = 1 << 2;

/// `AttrDomain`, also the index of a domain's layers in [`MeshEdit`].
const POINT: usize = 0;
const EDGE: usize = 1;
const FACE: usize = 2;
const CORNER: usize = 3;

/// A mesh taken out of its blocks to be changed, and put back by [`MeshEdit::store`].
struct MeshEdit {
    /// The mesh's ID block.
    me: usize,
    mesh: dna::Mesh,
    /// The layers of the four `CustomData`, by domain.
    layers: [Vec<CustomDataLayer>; 4],
    /// The attributes in `AttributeStorage` and their names.
    attrs: Vec<dna::Attribute>,
    names: Vec<String>,
}

impl MeshEdit {
    fn open(main: &Main<'_>, me: usize) -> Option<MeshEdit> {
        let mesh = main.get::<dna::Mesh>(me, 0)?;
        let layers = [mesh.vert_data, mesh.edge_data, mesh.face_data, mesh.corner_data].map(|cd| {
            let n = usize::try_from(cd.totlayer).unwrap_or(0);
            let block = main.resolve(me, cd.layers);
            block.map(|b| main.get_all::<CustomDataLayer>(b).into_iter().take(n).collect()).unwrap_or_default()
        });
        let storage = mesh.attribute_storage;
        let n = usize::try_from(storage.dna_attributes_num).unwrap_or(0);
        let attrs: Vec<dna::Attribute> = main
            .resolve(me, storage.dna_attributes)
            .map(|b| main.get_all(b).into_iter().take(n).collect())
            .unwrap_or_default();
        let name = |a: &dna::Attribute| main.resolve(me, a.name).map(|b| dna::str_of(main.data(b)).into_owned());
        let names = attrs.iter().map(|a| name(a).unwrap_or_default()).collect();
        Some(MeshEdit { me, mesh, layers, attrs, names })
    }

    /// Writes the changed layers, attributes and mesh back.
    fn store(mut self, main: &mut Main<'_>) {
        let m = &mut self.mesh;
        for (cd, layers) in
            [&mut m.vert_data, &mut m.edge_data, &mut m.face_data, &mut m.corner_data].into_iter().zip(&self.layers)
        {
            match main.resolve(self.me, cd.layers) {
                _ if layers.is_empty() => cd.layers = Ptr::NULL,
                Some(b) => main.set_array(b, layers),
                None => cd.layers = main.add_data(self.me, layers),
            }
            cd.totlayer = layers.len() as i32;
            cd.maxlayer = cd.totlayer;
            update_typemap(cd, layers);
        }
        let storage = &mut m.attribute_storage;
        match main.resolve(self.me, storage.dna_attributes) {
            _ if self.attrs.is_empty() => storage.dna_attributes = Ptr::NULL,
            Some(b) => main.set_array(b, &self.attrs),
            None => storage.dna_attributes = main.add_data(self.me, &self.attrs),
        }
        storage.dna_attributes_num = self.attrs.len() as i32;
        let mesh = self.mesh;
        main.modify::<dna::Mesh>(self.me, 0, |m| *m = mesh);
    }

    fn layers(&self, domain: usize) -> &[CustomDataLayer] {
        self.layers.get(domain).map_or(&[], Vec::as_slice)
    }

    fn size(&self, domain: usize) -> usize {
        let n = match domain {
            POINT => self.mesh.verts_num,
            EDGE => self.mesh.edges_num,
            FACE => self.mesh.faces_num,
            _ => self.mesh.corners_num,
        };
        usize::try_from(n).unwrap_or(0)
    }

    /// `AttributeAccessor::contains`: in the storage. Layers of `CustomData` are no attributes to it,
    /// so a step can make one of a name that such a layer has.
    fn contains(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name)
    }

    fn has_layer(&self, domain: usize, kind: i32) -> bool {
        self.layers(domain).iter().any(|l| l.r#type == kind)
    }

    fn has_named(&self, domain: usize, kind: i32, name: &str) -> bool {
        self.layers(domain).iter().any(|l| l.r#type == kind && dna::str_of(&l.name) == name)
    }

    /// `CustomData_get_layer` as structs: the domain's first layer of `kind` (these kinds have one).
    fn structs<T: dna::DnaStruct>(&self, main: &Main<'_>, domain: usize, kind: i32) -> Option<Vec<T>> {
        let layer = self.layers(domain).iter().find(|l| l.r#type == kind)?;
        Some(main.get_all::<T>(main.resolve(self.me, layer.data)?).into_iter().take(self.size(domain)).collect())
    }

    /// The structs at one of the mesh's own pointers (`mesh->mvert`, `mesh->medge`).
    fn structs_at<T: dna::DnaStruct>(&self, main: &Main<'_>, ptr: Ptr, domain: usize) -> Option<Vec<T>> {
        Some(main.get_all::<T>(main.resolve(self.me, ptr)?).into_iter().take(self.size(domain)).collect())
    }

    /// `CustomData_add_layer_named_with_data`: after the layers of lower and equal types, sharing
    /// the active indices of its type, with a name no other layer of the domain has.
    fn add_layer(&mut self, domain: usize, kind: i32, name: &str, data: Ptr) -> String {
        let generic = attr_type_of(kind).is_some();
        let taken: Vec<String> = self
            .layers(domain)
            .iter()
            .filter(|l| l.r#type == kind || (generic && attr_type_of(l.r#type).is_some()))
            .map(|l| dna::str_of(&l.name).into_owned())
            .collect();
        let name = if name.is_empty() && !generic { String::new() } else { unique_name(&taken, name) };
        let Some(layers) = self.layers.get_mut(domain) else { return name };
        let at = layers.iter().rposition(|l| l.r#type <= kind).map_or(0, |i| i + 1);
        let mut layer: CustomDataLayer = bytemuck::Zeroable::zeroed();
        layer.r#type = kind;
        layer.data = data;
        dna::set_str(&mut layer.name, &name);
        if let Some(before) = at.checked_sub(1).and_then(|i| layers.get(i)).filter(|l| l.r#type == kind) {
            (layer.active, layer.active_rnd) = (before.active, before.active_rnd);
        }
        layers.insert(at, layer);
        name
    }

    /// `CustomData_free_layers`: the layers of `kind` go, their data too.
    fn free_layers(&mut self, main: &mut Main<'_>, domain: usize, kind: i32) {
        let me = self.me;
        if let Some(layers) = self.layers.get_mut(domain) {
            layers.retain(|l| {
                if l.r#type == kind
                    && let Some(b) = main.resolve(me, l.data)
                {
                    main.remove(b);
                }
                l.r#type != kind
            });
        }
    }

    /// `replace_custom_data_layer_with_named`: the first layer of `old` becomes a generic layer
    /// `name` of type `new` with the same data.
    fn replace_layer(&mut self, domain: usize, old: i32, new: i32, name: &str) {
        let Some(layers) = self.layers.get_mut(domain) else { return };
        let Some(i) = layers.iter().position(|l| l.r#type == old) else { return };
        let data = layers.remove(i).data;
        if !data.is_null() {
            self.add_layer(domain, new, name, data);
        }
    }

    /// A new attribute in the storage (`lookup_or_add_for_write_only_span` for a missing name).
    fn add_attribute(&mut self, main: &mut Main<'_>, domain: usize, kind: i32, name: &str, data: Vec<u8>) {
        let Some(data_type) = attr_type_of(kind) else { return };
        let mut text = name.as_bytes().to_vec();
        text.push(0);
        let mut array: dna::AttributeArray = bytemuck::Zeroable::zeroed();
        array.size = self.size(domain) as i64;
        array.data = main.add_raw(self.me, data);
        let mut attr: dna::Attribute = bytemuck::Zeroable::zeroed();
        attr.name = main.add_raw(self.me, text);
        attr.data_type = data_type;
        attr.domain = domain as i8;
        attr.data = main.add_data(self.me, &[array]);
        self.attrs.push(attr);
        self.names.push(name.to_owned());
    }

    /// A boolean attribute from a flag, made only when some element has it.
    fn add_flag(&mut self, main: &mut Main<'_>, domain: usize, name: &str, values: impl Iterator<Item = bool>) {
        let values: Vec<u8> = values.map(u8::from).collect();
        if values.contains(&1) {
            self.add_attribute(main, domain, CD_PROP_BOOL, name, values);
        }
    }
}

/// `version_mesh_legacy_to_struct_of_array_format` (4.0.1).
pub(super) fn legacy_to_struct_of_arrays(main: &mut Main<'_>, me: usize) {
    let Some(mut e) = MeshEdit::open(main, me) else { return };
    let verts = e.structs_at::<dna::MVert>(main, e.mesh.mvert, POINT);
    let edges = e.structs_at::<dna::MEdge>(main, e.mesh.medge, EDGE);
    let polys = e.structs::<dna::MPoly>(main, FACE, CD_MPOLY);
    let faces = || polys.iter().flatten();

    // `BKE_mesh_legacy_convert_flags_to_selection_layers`, `..._to_hide_layers`.
    for (names, flag, face_flag) in [
        ([".select_vert", ".select_edge", ".select_poly"], SELECT, ME_FACE_SEL),
        ([".hide_vert", ".hide_edge", ".hide_poly"], ME_HIDE, ME_HIDE),
    ] {
        let Some(verts) = verts.as_ref().filter(|_| !names.iter().any(|n| e.contains(n))) else { continue };
        let [vert, edge, poly] = names;
        e.add_flag(main, POINT, vert, verts.iter().map(|v| i32::from(v.flag_legacy) & flag != 0));
        e.add_flag(main, EDGE, edge, edges.iter().flatten().map(|v| i32::from(v.flag_legacy) & flag != 0));
        e.add_flag(main, FACE, poly, faces().map(|p| i32::from(p.flag_legacy) & face_flag != 0));
    }
    uvs_to_generic(main, &mut e);
    // `BKE_mesh_legacy_convert_mpoly_to_material_indices`.
    if !e.contains("material_index") && faces().any(|p| p.mat_nr_legacy != 0) {
        let data = faces().flat_map(|p| i32::from(p.mat_nr_legacy).to_le_bytes()).collect();
        e.add_attribute(main, FACE, CD_PROP_INT32, "material_index", data);
    }
    // `BKE_mesh_legacy_sharp_faces_from_flags`.
    if !e.contains("sharp_face") {
        e.add_flag(main, FACE, "sharp_face", faces().map(|p| i32::from(p.flag_legacy) & ME_SMOOTH == 0));
    }
    // `BKE_mesh_legacy_bevel_weight_to_layers`, with `char` unsigned as the original is built.
    let weight = |b: i8| (f32::from(b.cast_unsigned()) / 255.0).to_le_bytes();
    if let Some(v) = verts.as_ref().filter(|_| !e.has_layer(POINT, CD_BWEIGHT))
        && e.mesh.cd_flag & ME_CDFLAG_VERT_BWEIGHT != 0
    {
        let data = main.add_raw(me, v.iter().flat_map(|v| weight(v.bweight_legacy)).collect());
        e.add_layer(POINT, CD_BWEIGHT, "", data);
    }
    if let Some(v) = edges.as_ref().filter(|_| !e.has_layer(EDGE, CD_BWEIGHT))
        && e.mesh.cd_flag & ME_CDFLAG_EDGE_BWEIGHT != 0
    {
        let data = main.add_raw(me, v.iter().flat_map(|v| weight(v.bweight_legacy)).collect());
        e.add_layer(EDGE, CD_BWEIGHT, "", data);
    }
    // `BKE_mesh_legacy_sharp_edges_from_flags`.
    if let Some(v) = edges.as_ref().filter(|_| !e.contains("sharp_edge")) {
        e.add_flag(main, EDGE, "sharp_edge", v.iter().map(|v| i32::from(v.flag_legacy) & ME_SHARP != 0));
    }
    // `BKE_mesh_legacy_face_set_to_generic`.
    if !e.contains(".sculpt_face_set") {
        e.replace_layer(FACE, CD_SCULPT_FACE_SETS, CD_PROP_INT32, ".sculpt_face_set");
    }
    // `BKE_mesh_legacy_edge_crease_to_layers`.
    if let Some(v) = edges.as_ref().filter(|_| !e.has_layer(EDGE, CD_CREASE))
        && e.mesh.cd_flag & ME_CDFLAG_EDGE_CREASE != 0
    {
        let data = main.add_raw(me, v.iter().flat_map(|v| weight(v.crease_legacy)).collect());
        e.add_layer(EDGE, CD_CREASE, "", data);
    }
    // `BKE_mesh_legacy_uv_seam_from_flags`.
    if let Some(v) = edges.as_ref().filter(|_| !e.contains(".uv_seam")) {
        e.add_flag(main, EDGE, ".uv_seam", v.iter().map(|v| i32::from(v.flag_legacy) & ME_SEAM != 0));
    }
    // `BKE_mesh_legacy_convert_verts_to_positions`.
    if let Some(v) = e.structs::<dna::MVert>(main, POINT, CD_MVERT)
        && !e.has_named(POINT, CD_PROP_FLOAT3, "position")
    {
        let co: Vec<[f32; 3]> = v.iter().map(|v| v.co_legacy).collect();
        let data = main.add_raw(me, bytemuck::cast_slice(&co).to_vec());
        e.add_layer(POINT, CD_PROP_FLOAT3, "position", data);
        e.free_layers(main, POINT, CD_MVERT);
        e.mesh.mvert = Ptr::NULL;
    }
    color_flags_to_strings(main, &mut e);
    // `BKE_mesh_legacy_convert_loops_to_corners`.
    if !(e.has_named(CORNER, CD_PROP_INT32, ".corner_vert") && e.has_named(CORNER, CD_PROP_INT32, ".corner_edge")) {
        let loops = e.structs::<dna::MLoop>(main, CORNER, CD_MLOOP).unwrap_or_default();
        let verts = main.add_raw(me, loops.iter().flat_map(|l| l.v.to_le_bytes()).collect());
        e.add_layer(CORNER, CD_PROP_INT32, ".corner_vert", verts);
        let edges = main.add_raw(me, loops.iter().flat_map(|l| l.e.to_le_bytes()).collect());
        e.add_layer(CORNER, CD_PROP_INT32, ".corner_edge", edges);
        e.free_layers(main, CORNER, CD_MLOOP);
    }
    if let Some(polys) = &polys {
        polys_to_offsets(main, &mut e, polys);
    }
    // `BKE_mesh_legacy_convert_edges_to_generic`.
    if let Some(v) = e.structs::<dna::MEdge>(main, EDGE, CD_MEDGE)
        && !e.has_named(EDGE, CD_PROP_INT32_2D, ".edge_verts")
    {
        let data = main.add_raw(me, v.iter().flat_map(|v| [v.v1, v.v2]).flat_map(i32::to_le_bytes).collect());
        e.add_layer(EDGE, CD_PROP_INT32_2D, ".edge_verts", data);
        e.free_layers(main, EDGE, CD_MEDGE);
        e.mesh.medge = Ptr::NULL;
    }
    e.store(main);
}

/// `BKE_mesh_legacy_convert_uvs_to_generic`: every `MLoopUV` layer becomes a 2D vector layer of
/// the same name, with a boolean layer for its pinned corners; the active and render maps stay.
fn uvs_to_generic(main: &mut Main<'_>, e: &mut MeshEdit) {
    let old: Vec<CustomDataLayer> = e.layers(CORNER).iter().filter(|l| l.r#type == CD_MLOOPUV).copied().collect();
    let Some(first) = old.first() else { return };
    let nth = |i: i32| usize::try_from(i).ok().filter(|&i| i < old.len());
    let (active, render) = (nth(first.active), nth(first.active_rnd));
    let mut names = Vec::new();
    for l in &old {
        let block = main.resolve(e.me, l.data);
        let uvs = block.map(|b| main.get_all::<dna::MLoopUV>(b)).unwrap_or_default();
        let uvs = uvs.get(..e.size(CORNER)).unwrap_or(&uvs);
        if let Some(layers) = e.layers.get_mut(CORNER)
            && let Some(i) = layers.iter().position(|x| x.r#type == CD_MLOOPUV && x.name == l.name)
        {
            layers.remove(i);
        }
        let coords = main.add_raw(e.me, uvs.iter().flat_map(|u| u.uv).flat_map(f32::to_le_bytes).collect());
        let name = e.add_layer(CORNER, CD_PROP_FLOAT2, &dna::str_of(&l.name), coords);
        if uvs.iter().any(|u| u.flag & MLOOPUV_PINNED != 0) {
            let pins = main.add_raw(e.me, uvs.iter().map(|u| u8::from(u.flag & MLOOPUV_PINNED != 0)).collect());
            // `BKE_uv_map_pin_name_get`.
            e.add_layer(CORNER, CD_PROP_BOOL, &format!(".pn.{name}"), pins);
        }
        names.push(name);
        if let Some(b) = block {
            main.remove(b);
        }
    }
    // `CustomData_set_layer_active_index`, `..._render_index`: every layer of the type holds the
    // number of the active one among them.
    let Some(layers) = e.layers.get_mut(CORNER) else { return };
    let index_of = |layers: &[CustomDataLayer], i: Option<usize>| {
        let name = names.get(i?)?;
        layers.iter().filter(|l| l.r#type == CD_PROP_FLOAT2).position(|l| dna::str_of(&l.name) == *name)
    };
    let (active, render) = (index_of(layers.as_slice(), active), index_of(layers.as_slice(), render));
    for l in layers.iter_mut().filter(|l| l.r#type == CD_PROP_FLOAT2) {
        if let Some(i) = active {
            l.active = i as i32;
        }
        if let Some(i) = render {
            l.active_rnd = i as i32;
        }
    }
}

/// `BKE_mesh_legacy_attribute_flags_to_strings`: the active and default colour attributes by
/// name, from the layers' flags, else from the active layer indices.
fn color_flags_to_strings(main: &mut Main<'_>, e: &mut MeshEdit) {
    let find = |e: &MeshEdit, flag: i32, render: bool| -> Option<String> {
        let by_flag = |d: usize| e.layers(d).iter().rfind(|l| l.flag & flag != 0);
        let by_index = |d: usize| {
            [CD_PROP_COLOR, CD_PROP_BYTE_COLOR].into_iter().find_map(|kind| {
                let mut of_kind = e.layers(d).iter().filter(|l| l.r#type == kind);
                let first = of_kind.clone().next()?;
                let n = if render { first.active_rnd } else { first.active };
                of_kind.nth(usize::try_from(n).ok()?)
            })
        };
        let layer = by_flag(POINT).or_else(|| by_flag(CORNER)).or_else(|| by_index(POINT)).or_else(|| by_index(CORNER));
        layer.map(|l| dna::str_of(&l.name).into_owned())
    };
    let text = |main: &mut Main<'_>, name: String| {
        let mut bytes = name.into_bytes();
        bytes.push(0);
        main.add_raw(e.me, bytes)
    };
    let active = if main.resolve(e.me, e.mesh.active_color_attribute).is_none() {
        find(e, CD_FLAG_COLOR_ACTIVE, false).map(|n| text(main, n))
    } else {
        None
    };
    let default = if main.resolve(e.me, e.mesh.default_color_attribute).is_none() {
        find(e, CD_FLAG_COLOR_RENDER, true).map(|n| text(main, n))
    } else {
        None
    };
    if let Some(p) = active {
        e.mesh.active_color_attribute = p;
    }
    if let Some(p) = default {
        e.mesh.default_color_attribute = p;
    }
}

/// `BKE_mesh_legacy_convert_polys_to_offsets`: where each face's corners start, and the total.
/// Faces stored in another order than their corners are put in the corners' order, with their
/// layers (attributes made from flags above are not, as in the original).
fn polys_to_offsets(main: &mut Main<'_>, e: &mut MeshEdit, polys: &[dna::MPoly]) {
    if main.resolve(e.me, e.mesh.face_offset_indices).is_some() {
        return;
    }
    if !polys.is_empty() {
        let mut offsets: Vec<i32> = Vec::with_capacity(polys.len() + 1);
        if polys.is_sorted_by_key(|p| p.loopstart) {
            offsets.extend(polys.iter().map(|p| p.loopstart));
        } else {
            let mut order: Vec<usize> = (0..polys.len()).collect();
            order.sort_by_key(|&i| polys.get(i).map_or(0, |p| p.loopstart));
            let mut at = 0i32;
            for p in order.iter().filter_map(|&i| polys.get(i)) {
                offsets.push(at);
                at = at.wrapping_add(p.totloop);
            }
            for l in e.layers(FACE).iter().filter(|l| l.r#type != CD_MPOLY) {
                if let Some(b) = main.resolve(e.me, l.data) {
                    main.reorder(b, &order);
                }
            }
        }
        // `BKE_mesh_face_offsets_ensure_alloc` sets the end.
        offsets.push(e.mesh.corners_num);
        e.mesh.face_offset_indices = main.add_raw(e.me, bytemuck::cast_slice(&offsets).to_vec());
    }
    e.free_layers(main, FACE, CD_MPOLY);
}

/// Replaces a layer of an old type with a generic one unless an attribute has the name already.
fn replace_unless_there(main: &mut Main<'_>, me: usize, items: &[(usize, i32, i32, &str)]) {
    let Some(mut e) = MeshEdit::open(main, me) else { return };
    let mut changed = false;
    for &(domain, old, new, name) in items {
        if e.has_layer(domain, old) && !e.contains(name) {
            e.replace_layer(domain, old, new, name);
            changed = true;
        }
    }
    if changed {
        e.store(main);
    }
}

/// `BKE_mesh_legacy_bevel_weight_to_generic` (4.0.2).
pub(super) fn bevel_weight_to_generic(main: &mut Main<'_>, me: usize) {
    let (v, e) = ("bevel_weight_vert", "bevel_weight_edge");
    replace_unless_there(main, me, &[(POINT, CD_BWEIGHT, CD_PROP_FLOAT, v), (EDGE, CD_BWEIGHT, CD_PROP_FLOAT, e)]);
}

/// `BKE_mesh_legacy_crease_to_generic` (4.0.7).
pub(super) fn crease_to_generic(main: &mut Main<'_>, me: usize) {
    let (v, e) = ("crease_vert", "crease_edge");
    replace_unless_there(main, me, &[(POINT, CD_CREASE, CD_PROP_FLOAT, v), (EDGE, CD_CREASE, CD_PROP_FLOAT, e)]);
}

/// `mesh_sculpt_mask_to_generic` and `mesh_custom_normals_to_generic` (5.0.1).
pub(super) fn mask_and_normals_to_generic(main: &mut Main<'_>, me: usize) {
    let mask = (POINT, CD_PAINT_MASK, CD_PROP_FLOAT, ".sculpt_mask");
    let normals = (CORNER, CD_CUSTOMLOOPNORMAL, CD_PROP_INT16_2D, "custom_normal");
    replace_unless_there(main, me, &[mask, normals]);
}

/// `rename_mesh_uv_seam_attribute` (5.0.1): the hidden seam attribute becomes a visible one.
pub(super) fn rename_uv_seam(main: &mut Main<'_>, me: usize) {
    let Some(mut e) = MeshEdit::open(main, me) else { return };
    let at = e.layers(EDGE).iter().position(|l| dna::str_of(&l.name) == ".uv_seam");
    let Some(at) = at else { return };
    let mut names: Vec<String> = e
        .layers
        .iter()
        .flatten()
        .filter(|l| attr_type_of(l.r#type).is_some())
        .map(|l| dna::str_of(&l.name).into_owned())
        .collect();
    for g in main.list(me, e.mesh.vertex_group_names.first_) {
        names.extend(main.get::<dna::bDeformGroup>(g, 0).map(|g| dna::str_of(&g.name).into_owned()));
    }
    let new = unique_name(&names, "uv_seam");
    if let Some(l) = e.layers.get_mut(EDGE).and_then(|l| l.get_mut(at)) {
        dna::set_str(&mut l.name, &new);
    }
    e.store(main);
}

/// `mesh_uv_select_to_single_attribute` (5.0.105): the selection of UV corners and edges, kept per
/// UV map (`.vs.NAME`, `.es.NAME`), becomes one of the mesh, the active map's, with one of faces.
pub(super) fn uv_select_to_single_attribute(main: &mut Main<'_>, me: usize) {
    let Some(mut e) = MeshEdit::open(main, me) else { return };
    let corners = e.layers(CORNER);
    let Some(first) = corners.iter().position(|l| l.r#type == CD_PROP_FLOAT2) else { return };
    let active = corners.get(first).and_then(|l| usize::try_from(l.active).ok()).unwrap_or(0);
    let Some(name) = corners.get(first + active).map(|l| dna::str_of(&l.name).into_owned()) else { return };
    let find = |e: &MeshEdit, name: &str| {
        e.layers(CORNER).iter().position(|l| l.r#type == CD_PROP_BOOL && dna::str_of(&l.name) == name)
    };
    let (vert, edge) = (find(&e, &format!(".vs.{name}")), find(&e, &format!(".es.{name}")));
    if let (Some(v), Some(d)) = (vert, edge) {
        let mut edge_data = None;
        if let Some(layers) = e.layers.get_mut(CORNER) {
            if let Some(l) = layers.get_mut(v) {
                dna::set_str(&mut l.name, ".uv_select_vert");
            }
            if let Some(l) = layers.get_mut(d) {
                dna::set_str(&mut l.name, ".uv_select_edge");
                edge_data = main.resolve(me, l.data);
            }
        }
        // A face is selected when all its edges are.
        let selected = edge_data.map(|b| main.data(b).to_vec()).unwrap_or_default();
        let offsets = main.resolve(me, e.mesh.face_offset_indices).map(|b| main.data(b).to_vec()).unwrap_or_default();
        let (offsets, _) = offsets.as_chunks::<4>();
        let at = |k: usize| offsets.get(k).map_or(0, |o| u32::from_le_bytes(*o) as usize);
        let faces: Vec<u8> = (0..e.size(FACE))
            .map(|f| u8::from(selected.get(at(f)..at(f + 1)).is_some_and(|s| !s.contains(&0))))
            .collect();
        let data = main.add_raw(me, faces);
        e.add_layer(FACE, CD_PROP_BOOL, ".uv_select_face", data);
    }
    if let Some(layers) = e.layers.get_mut(CORNER) {
        layers.retain(|l| {
            let name = dna::str_of(&l.name);
            l.r#type != CD_PROP_BOOL || !(name.starts_with(".vs.") || name.starts_with(".es."))
        });
    }
    e.store(main);
}

/// `mesh_freestyle_marks_to_generic` (5.2.9).
pub(super) fn freestyle_marks_to_generic(main: &mut Main<'_>, me: usize) {
    const CD_FREESTYLE_EDGE: i32 = 37;
    const CD_FREESTYLE_FACE: i32 = 38;
    let Some(mut e) = MeshEdit::open(main, me) else { return };
    let mut changed = false;
    for (domain, kind, name) in
        [(EDGE, CD_FREESTYLE_EDGE, "freestyle_edge"), (FACE, CD_FREESTYLE_FACE, "freestyle_face")]
    {
        let Some(layers) = e.layers.get_mut(domain) else { continue };
        let Some(at) = layers.iter().position(|l| l.r#type == kind) else { continue };
        let layer = layers.remove(at);
        changed = true;
        if let Some(b) = main.resolve(me, layer.data) {
            // The same bytes: a mark is 1.
            let data = main.data(b).to_vec();
            main.remove(b);
            e.add_attribute(main, domain, CD_PROP_BOOL, name, data);
        }
    }
    if changed {
        e.store(main);
    }
}

/// `mesh_skin_to_generic`, for files of every version: the Skin modifier's radii and flags.
pub(super) fn skin_to_generic(main: &mut Main<'_>, me: usize) {
    const CD_MVERT_SKIN: i32 = 36;
    const MVERT_SKIN_ROOT: i32 = 1;
    const MVERT_SKIN_LOOSE: i32 = 2;
    let Some(mut e) = MeshEdit::open(main, me) else { return };
    if !e.has_layer(POINT, CD_MVERT_SKIN) || e.contains("skin_modifier_radius") {
        return;
    }
    let Some(skin) = e.structs::<dna::MVertSkin>(main, POINT, CD_MVERT_SKIN) else { return };
    let radius = skin.iter().flat_map(|s| [s.radius[0], s.radius[1]]).flat_map(f32::to_le_bytes).collect();
    let flag = |f: i32| skin.iter().map(|s| u8::from(s.flag & f != 0)).collect();
    e.free_layers(main, POINT, CD_MVERT_SKIN);
    e.add_attribute(main, POINT, CD_PROP_FLOAT2, "skin_modifier_radius", radius);
    e.add_attribute(main, POINT, CD_PROP_BOOL, "skin_modifier_root", flag(MVERT_SKIN_ROOT));
    e.add_attribute(main, POINT, CD_PROP_BOOL, "skin_modifier_loose", flag(MVERT_SKIN_LOOSE));
    e.store(main);
}

/// `BKE_mesh_legacy_face_map_to_generic` (4.0.34): face maps become boolean attributes of faces,
/// with the names the objects had for them.
pub(super) fn face_maps_to_generic(main: &mut Main<'_>) {
    const CD_FACEMAP: i32 = 9;
    for me in main.ids(*b"ME") {
        let Some(mut e) = MeshEdit::open(main, me) else { continue };
        let Some(layer) = e.layers(FACE).iter().find(|l| l.r#type == CD_FACEMAP).copied() else { continue };
        let data = main.resolve(me, layer.data).map(|b| main.data(b).to_vec()).unwrap_or_default();
        let maps: Vec<i32> = data.as_chunks::<4>().0.iter().map(|v| i32::from_le_bytes(*v)).collect();
        e.free_layers(main, FACE, CD_FACEMAP);
        let most = maps.iter().copied().max().unwrap_or(-1);
        for k in 0..=most {
            let values = maps.iter().map(|&m| u8::from(m == k)).collect();
            e.add_attribute(main, FACE, CD_PROP_BOOL, &format!(".temp_face_map_{k}"), values);
        }
        e.store(main);
    }
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        let maps = main.list(ob, o.fmaps.first_);
        let Some(mut e) = main.resolve(ob, o.data).and_then(|me| MeshEdit::open(main, me)) else { continue };
        for (k, m) in maps.into_iter().enumerate() {
            let name = main.get::<dna::bFaceMap>(m, 0).map(|m| dna::str_of(&m.name).into_owned()).unwrap_or_default();
            let old = e.names.iter().position(|n| *n == format!(".temp_face_map_{k}"));
            if !name.is_empty()
                && !e.contains(&name)
                && let Some(at) = old
            {
                let ptr = main.add_str(e.me, &name);
                if let (Some(a), Some(n)) = (e.attrs.get_mut(at), e.names.get_mut(at)) {
                    a.name = ptr;
                    *n = name;
                }
            }
            main.remove(m);
        }
        e.store(main);
        main.modify::<dna::Object>(ob, 0, |o| o.fmaps = dna::ListBase { first_: Ptr::NULL, last_: Ptr::NULL });
    }
}

/// 3.2.6: the active colour attribute and the one to render with are named by the mesh, not by the
/// layers of one type.
pub(super) fn active_color_names(main: &mut Main<'_>) {
    const CD_PROP_BYTE_COLOR: i32 = 17;
    const CD_PROP_COLOR: i32 = 47;
    for me in main.ids(*b"ME") {
        let Some(e) = MeshEdit::open(main, me) else { continue };
        // `CustomData_get_active_layer_index`, `CustomData_get_render_layer_index`.
        let layer = |domain: usize, kind: i32, render: bool| {
            let first = e.layers(domain).iter().position(|l| l.r#type == kind)?;
            let l = e.layers(domain).get(first)?;
            let k = usize::try_from(if render { l.active_rnd } else { l.active }).ok()?;
            e.layers(domain).get(first + k).map(|l| dna::str_of(&l.name).into_owned())
        };
        let name =
            |render: bool| layer(POINT, CD_PROP_COLOR, render).or_else(|| layer(CORNER, CD_PROP_BYTE_COLOR, render));
        if let Some(n) = name(false) {
            let ptr = main.add_str(me, &n);
            main.modify::<dna::Mesh>(me, 0, |m| m.active_color_attribute = ptr);
        }
        if let Some(n) = name(true) {
            let ptr = main.add_str(me, &n);
            main.modify::<dna::Mesh>(me, 0, |m| m.default_color_attribute = ptr);
        }
    }
}

/// 3.4.1: hidden face sets had negative numbers.
pub(super) fn positive_face_sets(main: &mut Main<'_>) {
    const CD_SCULPT_FACE_SETS: i32 = 42;
    for me in main.ids(*b"ME") {
        let Some(e) = MeshEdit::open(main, me) else { continue };
        let layer =
            e.layers(FACE).iter().find(|l| l.r#type == CD_SCULPT_FACE_SETS).and_then(|l| main.resolve(me, l.data));
        if let Some(b) = layer {
            let values = main.data(b).as_chunks::<4>().0.iter().map(|v| i32::from_le_bytes(*v).wrapping_abs());
            let bytes = values.flat_map(i32::to_le_bytes).collect();
            main.set_raw(b, 0, bytes);
        }
    }
}

/// 2.83.8: the face set that new faces get is the first face's.
pub(super) fn default_face_set(main: &mut Main<'_>) {
    const CD_SCULPT_FACE_SETS: i32 = 42;
    for me in main.ids(*b"ME") {
        let Some(e) = MeshEdit::open(main, me).filter(|e| e.mesh.faces_num > 0) else { continue };
        let layer =
            e.layers(FACE).iter().find(|l| l.r#type == CD_SCULPT_FACE_SETS).and_then(|l| main.resolve(me, l.data));
        if let Some(first) = layer.and_then(|b| main.data(b).first_chunk::<4>()).copied() {
            main.modify::<dna::Mesh>(me, 0, |m| m.face_sets_color_default = i32::from_le_bytes(first).wrapping_abs());
        }
    }
}
