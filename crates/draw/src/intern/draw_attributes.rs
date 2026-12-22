// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_attributes.cc and the attribute lookups of
// blenkernel/intern/mesh.cc it uses (v5.3.1): which colour attribute and UV map a mesh shows.
//
// Seam, until the kernel has attributes with their domain and type: they are read from the file's
// `AttributeStorage` and `CustomData` here.

use blenkernel::attribute_storage::{self as storage, AttrData, AttrValues};
use blenkernel::bmain::IdData;
use blenkernel::scene::EvaluatedAttributes;
use blenloader::{BlockRef, StructRef};

/// `bke::AttrDomain`, as far as meshes go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

/// `bke::AttrType`, the ones drawn so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrType {
    ColorByte,
    ColorFloat,
    Float2,
}

impl AttrType {
    fn size(self) -> usize {
        match self {
            AttrType::ColorByte => 4,
            AttrType::ColorFloat => 16,
            AttrType::Float2 => 8,
        }
    }
}

/// An attribute's values: one per element of the domain, or a single one for all.
#[derive(Debug, Clone, Copy)]
pub struct MeshAttribute<'a> {
    pub domain: AttrDomain,
    pub kind: AttrType,
    pub data: &'a [u8],
}

impl MeshAttribute<'_> {
    /// `bke::mesh::is_color_attribute`.
    #[must_use]
    pub fn is_color(&self) -> bool {
        matches!(self.domain, AttrDomain::Point | AttrDomain::Corner)
            && matches!(self.kind, AttrType::ColorByte | AttrType::ColorFloat)
    }

    /// `bke::mesh::is_uv_map`.
    #[must_use]
    pub fn is_uv_map(&self) -> bool {
        self.domain == AttrDomain::Corner && self.kind == AttrType::Float2
    }
}

const DOMAINS: [(&str, AttrDomain, &str); 4] = [
    ("vdata", AttrDomain::Point, "totvert"),
    ("edata", AttrDomain::Edge, "totedge"),
    ("pdata", AttrDomain::Face, "totpoly"),
    ("ldata", AttrDomain::Corner, "totloop"),
];

/// Custom data layer types (`eCustomDataType`): MLoopCol, MPropCol, float2.
const CD_PROP_BYTE_COLOR: i64 = 17;
const CD_PROP_COLOR: i64 = 47;
const CD_PROP_FLOAT2: i64 = 49;

/// Looks an attribute up by name.
#[must_use]
pub fn lookup<'a>(me: &StructRef<'a>, name: &str) -> Option<MeshAttribute<'a>> {
    if name.is_empty() {
        return None;
    }
    from_storage(me, name).or_else(|| from_custom_data(me, name))
}

fn make<'a>(me: &StructRef<'a>, domain: AttrDomain, kind: AttrType, block: BlockRef<'a>) -> Option<MeshAttribute<'a>> {
    let (_, _, count) = DOMAINS.iter().find(|(_, d, _)| *d == domain)?;
    let n = usize::try_from(me.int(count)?).ok()?;
    let data = block.data();
    // Blocks may be padded; a single value stands for the whole domain.
    let data = data.get(..n * kind.size()).or_else(|| data.get(..kind.size()))?;
    Some(MeshAttribute { domain, kind, data })
}

/// Values of an attribute of any kind of geometry: one per element, or a single one for all.
#[derive(Debug, Clone, Copy)]
pub struct AttributeValues<'a> {
    single: bool,
    data: &'a [u8],
}

impl AttributeValues<'_> {
    #[must_use]
    pub fn get<T: bytemuck::AnyBitPattern>(&self, i: usize) -> Option<T> {
        let size = size_of::<T>();
        let at = if self.single { 0 } else { i * size };
        self.data.get(at..at + size).map(bytemuck::pod_read_unaligned)
    }
}

/// An attribute of `owner` (a point cloud, or a curves block's geometry) by name, from where files
/// keep them now or from the custom data layers `member` of type `kind` that older ones have.
/// `domain` is the original's number for it.
#[must_use]
pub fn attribute_values<'a>(
    owner: &StructRef<'a>,
    name: &str,
    domain: i64,
    member: &str,
    kind: i64,
) -> Option<AttributeValues<'a>> {
    if let Some((at, _, single, block)) = storage_lookup(owner, name) {
        return (at == domain).then(|| AttributeValues { single, data: block.data() });
    }
    let layer = blenkernel::customdata::find_layer(owner, member, kind, Some(name))?;
    Some(AttributeValues { single: false, data: layer.block.data() })
}

/// As [`attribute_values`], of an ID as it is evaluated.
#[must_use]
pub fn evaluated_attribute<'a>(
    data: &'a IdData,
    storage: &dna::AttributeStorage,
    legacy: &dna::CustomData,
    (name, domain, kind): (&str, i64, i64),
) -> Option<AttributeValues<'a>> {
    let attributes = data.structs::<dna::Attribute>(storage.dna_attributes, storage.dna_attributes_num);
    if let Some(a) = attributes.iter().find(|a| data.string(a.name) == name) {
        let (at, single) = if a.storage_type == 0 {
            let array = data.one::<dna::AttributeArray>(a.data)?;
            (array.data, array.is_single != 0)
        } else {
            (data.one::<dna::AttributeSingle>(a.data)?.data, true)
        };
        return (i64::from(a.domain) == domain).then_some(AttributeValues { single, data: data.bytes_at(at)? });
    }
    let layers = data.structs::<dna::CustomDataLayer>(legacy.layers, legacy.totlayer);
    let layer = layers.iter().find(|l| i64::from(l.r#type) == kind && dna::str_of(&l.name) == name)?;
    Some(AttributeValues { single: false, data: data.bytes_at(layer.data)? })
}

/// Finds an attribute in `attribute_storage`: domain, type, whether it is a single value, values.
fn storage_lookup<'a>(me: &StructRef<'a>, name: &str) -> Option<(i64, i64, bool, BlockRef<'a>)> {
    let file = me.file;
    let storage = me.sub("attribute_storage")?;
    let total = usize::try_from(storage.int("dna_attributes_num")?).ok()?;
    let attrs = storage.deref("dna_attributes")?;
    let st = file.sdna.struct_by_name("Attribute")?;
    let attr = (0..total).filter_map(|i| attrs.get_as(st, i)).find(|a| {
        a.ptr("name").and_then(|p| file.resolve(a.scope, p)).is_some_and(|b| c_str(b.data()) == name.as_bytes())
    })?;
    let is_array = attr.int("storage_type")? == 0;
    let holder = if is_array { "AttributeArray" } else { "AttributeSingle" };
    let holder = attr.deref("data")?.get_as(file.sdna.struct_by_name(holder)?, 0)?;
    let single = !is_array || holder.int("is_single").unwrap_or(0) != 0;
    let data = holder.deref("data")?;
    Some((attr.int("domain")?, attr.int("data_type")?, single, data))
}

fn from_storage<'a>(me: &StructRef<'a>, name: &str) -> Option<MeshAttribute<'a>> {
    let (domain, kind, _, data) = storage_lookup(me, name)?;
    let domain = match domain {
        0 => AttrDomain::Point,
        1 => AttrDomain::Edge,
        2 => AttrDomain::Face,
        3 => AttrDomain::Corner,
        _ => return None,
    };
    let kind = match kind {
        6 => AttrType::Float2,
        9 => AttrType::ColorByte,
        10 => AttrType::ColorFloat,
        _ => return None,
    };
    make(me, domain, kind, data)
}

fn from_custom_data<'a>(me: &StructRef<'a>, name: &str) -> Option<MeshAttribute<'a>> {
    DOMAINS.iter().find_map(|(member, domain, _)| {
        [
            (CD_PROP_BYTE_COLOR, AttrType::ColorByte),
            (CD_PROP_COLOR, AttrType::ColorFloat),
            (CD_PROP_FLOAT2, AttrType::Float2),
        ]
        .iter()
        .find_map(|(cd, kind)| {
            let layer = blenkernel::customdata::find_layer(me, member, *cd, Some(name))?;
            make(me, *domain, *kind, layer.block)
        })
    })
}

fn c_str(bytes: &[u8]) -> &[u8] {
    bytes.split(|b| *b == 0).next().unwrap_or(bytes)
}

/// A `char *` member's string.
fn string_member(me: &StructRef<'_>, member: &str) -> Option<String> {
    let block = me.deref(member)?;
    let s = String::from_utf8_lossy(c_str(block.data())).into_owned();
    (!s.is_empty()).then_some(s)
}

/// The colour attribute drawn by the "Attribute" colour type: the active one, or the default
/// (`mesh_has_color_attribute`).
#[must_use]
pub fn active_color<'a>(me: &StructRef<'a>) -> Option<MeshAttribute<'a>> {
    let name = string_member(me, "active_color_attribute").or_else(|| string_member(me, "default_color_attribute"))?;
    lookup(me, &name).filter(MeshAttribute::is_color)
}

/// `Mesh::active_or_default_uv_map_name`. Files from before these names have the active layer's
/// number instead.
#[must_use]
pub fn active_uv_map<'a>(me: &StructRef<'a>) -> Option<MeshAttribute<'a>> {
    if let Some(name) =
        string_member(me, "active_uv_map_attribute").or_else(|| string_member(me, "default_uv_map_attribute"))
    {
        return lookup(me, &name).filter(MeshAttribute::is_uv_map);
    }
    let name = active_layer_name(me, "ldata", CD_PROP_FLOAT2)?;
    lookup(me, &name).filter(MeshAttribute::is_uv_map)
}

/// The name of the active layer of a type (`CustomDataLayer.active` counts from its first layer).
fn active_layer_name(me: &StructRef<'_>, member: &str, kind: i64) -> Option<String> {
    let cd = me.sub(member)?;
    let total = usize::try_from(cd.int("totlayer")?).ok()?;
    let layers = cd.deref("layers")?;
    let st = me.file.sdna.struct_by_name("CustomDataLayer")?;
    let of_kind: Vec<_> = (0..total)
        .filter_map(|i| layers.get_as(st, i))
        .filter(|l| l.int("type") == Some(kind) && !l.string("name").is_some_and(|n| n.starts_with('.')))
        .collect();
    let active = usize::try_from(of_kind.first()?.int("active").unwrap_or(0)).unwrap_or(0);
    of_kind.get(active).or_else(|| of_kind.first())?.string("name").map(|s| s.into_owned())
}

/// An attribute of an evaluated mesh by name (`AttributeAccessor::lookup`), as the extraction reads it: a
/// single value stands for the whole domain.
#[must_use]
pub fn lookup_evaluated<'a>(attrs: &'a EvaluatedAttributes, name: &str) -> Option<MeshAttribute<'a>> {
    if name.is_empty() {
        return None;
    }
    let attribute = attrs.storage.lookup(name)?;
    let domain = match attribute.domain {
        storage::AttrDomain::Point => AttrDomain::Point,
        storage::AttrDomain::Edge => AttrDomain::Edge,
        storage::AttrDomain::Face => AttrDomain::Face,
        storage::AttrDomain::Corner => AttrDomain::Corner,
        _ => return None,
    };
    let (AttrData::Array(values) | AttrData::Single(values)) = &attribute.data;
    let (kind, data): (AttrType, &[u8]) = match values {
        AttrValues::ColorByte(v) => (AttrType::ColorByte, bytemuck::cast_slice(v)),
        AttrValues::ColorFloat(v) => (AttrType::ColorFloat, bytemuck::cast_slice(v)),
        AttrValues::Float2(v) => (AttrType::Float2, bytemuck::cast_slice(v)),
        _ => return None,
    };
    Some(MeshAttribute { domain, kind, data })
}

/// `active_color` for an evaluated mesh: the active colour attribute, else the default one
/// (`mesh_has_color_attribute`).
#[must_use]
pub fn active_color_evaluated(attrs: &EvaluatedAttributes) -> Option<MeshAttribute<'_>> {
    let name = attrs.active_color.as_deref().or(attrs.default_color.as_deref())?;
    lookup_evaluated(attrs, name).filter(MeshAttribute::is_color)
}

/// `active_uv_map` for an evaluated mesh (`Mesh::active_or_default_uv_map_name`).
#[must_use]
pub fn active_uv_map_evaluated(attrs: &EvaluatedAttributes) -> Option<MeshAttribute<'_>> {
    let name = attrs.active_uv_map.as_deref().or(attrs.default_uv_map.as_deref())?;
    lookup_evaluated(attrs, name).filter(MeshAttribute::is_uv_map)
}
