// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/BKE_attribute_enums.hh, BKE_attribute_storage.hh,
// intern/attribute_storage.cc and the type and domain tables of intern/attribute.cc (v5.3.1).

//! Generic attributes by name, domain and type: how the original keeps everything a mesh has
//! beyond its topology (and, since 5.0, parts of that too). Values borrow from the file they were
//! read from until they are changed.

use crate::bmain::IdData;
use crate::customdata::cd;
use blenloader::{BlockRef, StructRef, cast_slice};
use std::borrow::Cow;
use std::ops::Range;

/// `AttrDomain`: what an attribute has a value for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain {
    Point = 0,
    Edge = 1,
    Face = 2,
    Corner = 3,
    Curve = 4,
    Instance = 5,
    Layer = 6,
}

impl AttrDomain {
    /// From the number a file stores.
    #[must_use]
    pub fn from_dna(v: i64) -> Option<Self> {
        [Self::Point, Self::Edge, Self::Face, Self::Corner, Self::Curve, Self::Instance, Self::Layer]
            .into_iter()
            .find(|d| *d as i64 == v)
    }
}

/// The attribute types (`AttrType`, and the older `eCustomDataType`), their numbers in files and the
/// Rust type of one value.
macro_rules! attr_types {
    ($($(#[$doc:meta])* $name:ident = $dna:literal, $cd:path, $t:ty;)+) => {
        /// `AttrType`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(i16)]
        pub enum AttrType {
            $($(#[$doc])* $name = $dna,)+
        }

        impl AttrType {
            /// From the number `Attribute::data_type` stores.
            #[must_use]
            pub fn from_dna(v: i64) -> Option<Self> {
                match v {
                    $($dna => Some(Self::$name),)+
                    _ => None,
                }
            }

            /// `custom_data_type_to_attr_type`: from an older file's layer type.
            #[must_use]
            pub fn from_custom_data(v: i64) -> Option<Self> {
                $(if v == $cd {
                    return Some(Self::$name);
                })+
                None
            }

            /// Bytes per value.
            #[must_use]
            pub fn size(self) -> usize {
                match self {
                    $(Self::$name => size_of::<$t>(),)+
                }
            }
        }

        /// The values of an attribute.
        #[derive(Clone, Debug, PartialEq)]
        pub enum AttrValues<'a> {
            $($(#[$doc])* $name(Cow<'a, [$t]>),)+
        }

        impl<'a> AttrValues<'a> {
            /// `count` values of type `kind` from a file's bytes; `None` when there are too few.
            #[must_use]
            pub fn from_bytes(kind: AttrType, bytes: &'a [u8], count: usize) -> Option<Self> {
                let bytes = bytes.get(..count.checked_mul(kind.size())?)?;
                Some(match kind {
                    $(AttrType::$name => Self::$name(cast_slice(bytes)),)+
                })
            }

            /// `count` values of zero.
            #[must_use]
            pub fn zeroed(kind: AttrType, count: usize) -> Self {
                match kind {
                    $(AttrType::$name => Self::$name(Cow::Owned(vec![<$t>::default(); count])),)+
                }
            }

            #[must_use]
            pub fn kind(&self) -> AttrType {
                match self {
                    $(Self::$name(_) => AttrType::$name,)+
                }
            }

            #[must_use]
            pub fn len(&self) -> usize {
                match self {
                    $(Self::$name(v) => v.len(),)+
                }
            }

            /// Turns the order of some values around.
            pub fn reverse_range(&mut self, range: Range<usize>) {
                match self {
                    $(Self::$name(v) => {
                        if let Some(v) = v.to_mut().get_mut(range) {
                            v.reverse();
                        }
                    })+
                }
            }

            /// `array_utils::gather`: the values of the elements `indices` gives, zeros for elements that
            /// aren't there.
            #[must_use]
            pub fn gather(&self, indices: &[i32]) -> AttrValues<'static> {
                match self {
                    $(Self::$name(v) => {
                        let at = |&i: &i32| usize::try_from(i).ok().and_then(|i| v.get(i)).copied().unwrap_or_default();
                        AttrValues::$name(indices.iter().map(at).collect::<Vec<_>>().into())
                    })+
                }
            }

            /// The bytes a file stores.
            #[must_use]
            pub fn as_bytes(&self) -> &[u8] {
                match self {
                    $(Self::$name(v) => bytemuck::cast_slice(v),)+
                }
            }
        }
    };
}

attr_types! {
    /// One byte, zero for false.
    Bool = 0, cd::PROP_BOOL, u8;
    Int8 = 1, cd::PROP_INT8, i8;
    Int16_2D = 2, cd::PROP_INT16_2D, [i16; 2];
    Int32 = 3, cd::PROP_INT32, i32;
    Int32_2D = 4, cd::PROP_INT32_2D, [i32; 2];
    Float = 5, cd::PROP_FLOAT, f32;
    Float2 = 6, cd::PROP_FLOAT2, [f32; 2];
    Float3 = 7, cd::PROP_FLOAT3, [f32; 3];
    Float4x4 = 8, cd::PROP_FLOAT4X4, [[f32; 4]; 4];
    /// sRGB with straight alpha.
    ColorByte = 9, cd::PROP_BYTE_COLOR, [u8; 4];
    /// Linear with premultiplied alpha.
    ColorFloat = 10, cd::PROP_COLOR, [f32; 4];
    /// `[w, x, y, z]`.
    Quaternion = 11, cd::PROP_QUATERNION, [f32; 4];
    Float4 = 13, cd::PROP_FLOAT4, [f32; 4];
}

impl AttrValues<'_> {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The same values, owned.
    #[must_use]
    pub fn into_owned(self) -> AttrValues<'static> {
        macro_rules! own {
            ($($name:ident)+) => {
                match self {
                    $(Self::$name(v) => AttrValues::$name(Cow::Owned(v.into_owned())),)+
                }
            };
        }
        own!(Bool Int8 Int16_2D Int32 Int32_2D Float Float2 Float3 Float4x4 ColorByte ColorFloat Quaternion Float4)
    }
}

/// How the values are kept (`AttrStorageType`).
#[derive(Clone, Debug, PartialEq)]
pub enum AttrData<'a> {
    /// One per element.
    Array(AttrValues<'a>),
    /// One that stands for every element.
    Single(AttrValues<'a>),
}

impl<'a> AttrData<'a> {
    #[must_use]
    pub fn values(&self) -> &AttrValues<'a> {
        match self {
            Self::Array(v) | Self::Single(v) => v,
        }
    }
}

/// `Attribute`.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute<'a> {
    pub name: String,
    pub domain: AttrDomain,
    pub data: AttrData<'a>,
}

impl Attribute<'_> {
    #[must_use]
    pub fn kind(&self) -> AttrType {
        self.data.values().kind()
    }
}

/// `AttributeStorage`: attributes in the order they were added, each name once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeStorage<'a> {
    attributes: Vec<Attribute<'a>>,
}

impl<'a> AttributeStorage<'a> {
    /// `AttributeStorage::lookup`.
    #[must_use]
    pub fn lookup(&self, name: &str) -> Option<&Attribute<'a>> {
        self.attributes.iter().find(|a| a.name == name)
    }

    #[must_use]
    pub fn lookup_mut(&mut self, name: &str) -> Option<&mut Attribute<'a>> {
        self.attributes.iter_mut().find(|a| a.name == name)
    }

    /// `AttributeStorage::add`; `false` (and nothing changes) when the name is taken.
    pub fn add(&mut self, attribute: Attribute<'a>) -> bool {
        let new = self.lookup(&attribute.name).is_none();
        if new {
            self.attributes.push(attribute);
        }
        new
    }

    /// `AttributeStorage::remove`.
    pub fn remove(&mut self, name: &str) -> Option<Attribute<'a>> {
        let i = self.attributes.iter().position(|a| a.name == name)?;
        Some(self.attributes.remove(i))
    }

    /// `AttributeStorage::rename`; `false` when there is none of that name or the new one is taken.
    pub fn rename(&mut self, old_name: &str, new_name: &str) -> bool {
        if self.lookup(new_name).is_some() {
            return false;
        }
        self.lookup_mut(old_name).map(|a| new_name.clone_into(&mut a.name)).is_some()
    }

    /// `AttributeStorage::unique_name_calc`: `name`, or `name.001` and so on when it is taken.
    #[must_use]
    pub fn unique_name(&self, name: &str) -> String {
        blenlib::string_utils::uniquename(name, '.', |n| self.lookup(n).is_some())
    }

    pub fn iter(&self) -> impl Iterator<Item = &Attribute<'a>> {
        self.attributes.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Attribute<'a>> {
        self.attributes.iter_mut()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.attributes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.attributes.is_empty()
    }

    /// Every generic attribute of a mesh in a file: from the `AttributeStorage` (5.0 on) and from the
    /// typed layers of the four `CustomData` (before that, and for what is still there). `sizes` are
    /// the numbers of points, edges, faces and corners.
    #[must_use]
    pub fn read_mesh(mesh: BlockRef<'a>, sizes: [usize; 4]) -> Self {
        let mut out = Self::default();
        let Some(me) = mesh.first() else { return out };
        out.read_storage(&me, &sizes);
        let layers = [
            ("vdata", AttrDomain::Point),
            ("edata", AttrDomain::Edge),
            ("pdata", AttrDomain::Face),
            ("ldata", AttrDomain::Corner),
        ];
        for ((member, domain), count) in layers.into_iter().zip(sizes) {
            out.read_custom_data(&me, member, domain, count);
        }
        out
    }

    /// The same of a `CurvesGeometry`.
    #[must_use]
    pub fn read_curves(geometry: &StructRef<'a>, points_num: usize, curves_num: usize) -> Self {
        let mut out = Self::default();
        out.read_storage(geometry, &[points_num, 0, 0, 0, curves_num]);
        out.read_custom_data(geometry, "point_data", AttrDomain::Point, points_num);
        out.read_custom_data(geometry, "curve_data", AttrDomain::Curve, curves_num);
        out
    }

    /// `AttributeStorage::blend_read`; `sizes` by the numbers of the domains.
    fn read_storage(&mut self, owner: &StructRef<'a>, sizes: &[usize]) -> Option<()> {
        let storage = owner.sub("attribute_storage")?;
        let total = usize::try_from(storage.int("dna_attributes_num")?).ok()?;
        let attrs = storage.deref("dna_attributes")?;
        let find = |name: &str| owner.file.sdna.struct_by_name(name);
        let (attr_st, array_st, single_st) = (find("Attribute")?, find("AttributeArray")?, find("AttributeSingle")?);
        for i in 0..total.min(attrs.count()) {
            let read = || -> Option<Attribute<'a>> {
                let attr = attrs.get_as(attr_st, i)?;
                let raw = attr.deref("name")?.data();
                let name = String::from_utf8_lossy(raw.split(|&c| c == 0).next()?).into_owned();
                let domain = AttrDomain::from_dna(attr.int("domain")?)?;
                let kind = AttrType::from_dna(attr.int("data_type")?)?;
                let count = sizes.get(domain as usize).copied()?;
                let holder = attr.deref("data")?;
                let single = |block: BlockRef<'a>| AttrValues::from_bytes(kind, block.data(), 1).map(AttrData::Single);
                let data = if attr.int("storage_type")? == 0 {
                    let array = holder.get_as(array_st, 0)?;
                    if array.int("is_single").unwrap_or(0) != 0 {
                        single(array.deref("data")?)?
                    } else if count == 0 {
                        AttrData::Array(AttrValues::zeroed(kind, 0))
                    } else {
                        AttrData::Array(AttrValues::from_bytes(kind, array.deref("data")?.data(), count)?)
                    }
                } else {
                    single(holder.get_as(single_st, 0)?.deref("data")?)?
                };
                Some(Attribute { name, domain, data })
            };
            if let Some(a) = read() {
                self.add(a);
            }
        }
        Some(())
    }

    /// The attributes of a mesh of the running program.
    #[must_use]
    pub fn of_mesh(data: &'a IdData) -> Self {
        let mut out = Self::default();
        let Some(me) = data.own::<dna::Mesh>().filter(|_| &data.code == b"ME") else { return out };
        let sizes = [me.verts_num, me.edges_num, me.faces_num, me.corners_num];
        let storage = &me.attribute_storage;
        for a in data.structs::<dna::Attribute>(storage.dna_attributes, storage.dna_attributes_num) {
            let read = || -> Option<Attribute<'a>> {
                let domain = AttrDomain::from_dna(i64::from(a.domain))?;
                let kind = AttrType::from_dna(i64::from(a.data_type))?;
                let count = usize::try_from(*sizes.get(domain as usize)?).ok()?;
                let values = |at, count| AttrValues::from_bytes(kind, data.bytes_at(at)?, count);
                let values = if a.storage_type == 0 {
                    let array = data.one::<dna::AttributeArray>(a.data)?;
                    if array.is_single != 0 {
                        AttrData::Single(values(array.data, 1)?)
                    } else if count == 0 {
                        AttrData::Array(AttrValues::zeroed(kind, 0))
                    } else {
                        AttrData::Array(values(array.data, count)?)
                    }
                } else {
                    AttrData::Single(values(data.one::<dna::AttributeSingle>(a.data)?.data, 1)?)
                };
                Some(Attribute { name: data.string(a.name).into_owned(), domain, data: values })
            };
            if let Some(a) = read() {
                out.add(a);
            }
        }
        out
    }

    /// The generic layers of one `CustomData`.
    fn read_custom_data(
        &mut self,
        owner: &StructRef<'a>,
        member: &str,
        domain: AttrDomain,
        count: usize,
    ) -> Option<()> {
        let cdata = owner.sub(member)?;
        let total = usize::try_from(cdata.int("totlayer")?).ok()?;
        let layers = cdata.deref("layers")?;
        let st = owner.file.sdna.struct_by_name("CustomDataLayer")?;
        for layer in (0..total).map_while(|i| layers.get_as(st, i)) {
            let read = || -> Option<Attribute<'a>> {
                let kind = AttrType::from_custom_data(layer.int("type")?)?;
                let values = AttrValues::from_bytes(kind, layer.deref("data")?.data(), count)?;
                Some(Attribute { name: layer.string("name")?.into_owned(), domain, data: AttrData::Array(values) })
            };
            if let Some(a) = read() {
                self.add(a);
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attr(name: &str, values: AttrValues<'static>) -> Attribute<'static> {
        Attribute { name: name.into(), domain: AttrDomain::Face, data: AttrData::Array(values) }
    }

    #[test]
    fn names_are_unique() {
        let mut s = AttributeStorage::default();
        assert!(s.add(attr("a", AttrValues::zeroed(AttrType::Float3, 4))));
        assert!(s.add(attr("b", AttrValues::Int32(vec![1, 2].into()))));
        assert!(!s.add(attr("a", AttrValues::zeroed(AttrType::Bool, 4))));
        assert!(!s.rename("a", "b") && !s.rename("x", "y") && s.rename("b", "c"));
        assert_eq!((s.unique_name("a"), s.unique_name("b")), ("a.001".into(), "b".into()));
        let c = s.remove("c").unwrap();
        assert_eq!((c.kind(), c.data.values().as_bytes()), (AttrType::Int32, &[1u8, 0, 0, 0, 2, 0, 0, 0][..]));
        assert!(s.lookup("c").is_none() && s.len() == 1);
    }

    #[test]
    fn values_are_moved() {
        let mut v = AttrValues::Float2(vec![[0.0, 1.0], [2.0, 3.0], [4.0, 5.0]].into());
        v.reverse_range(1..3);
        assert_eq!(v, AttrValues::Float2(vec![[0.0, 1.0], [4.0, 5.0], [2.0, 3.0]].into()));
        v.reverse_range(2..9);
        assert_eq!(
            v.gather(&[2, 2, -1, 7]),
            AttrValues::Float2(vec![[2.0, 3.0], [2.0, 3.0], [0.0; 2], [0.0; 2]].into())
        );
    }

    /// The numbers files store, and the sizes of the values.
    #[test]
    fn numbers_in_files() {
        for (dna, custom_data, size) in [(0, 50, 1), (3, 11, 4), (7, 48, 12), (8, 20, 64), (9, 17, 4), (13, 24, 16)] {
            let t = AttrType::from_dna(dna).unwrap();
            assert_eq!((t as i64, AttrType::from_custom_data(custom_data), t.size()), (dna, Some(t), size));
        }
        // Strings are not attributes of meshes; a vertex struct is no attribute.
        assert!(AttrType::from_dna(12).is_none() && AttrType::from_custom_data(0).is_none());
        assert!(AttrValues::from_bytes(AttrType::Float, &[0; 7], 2).is_none());
        assert_eq!(AttrDomain::from_dna(3), Some(AttrDomain::Corner));
    }
}
