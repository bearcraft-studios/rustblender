// SPDX-FileCopyrightText: 2006 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/customdata.cc (v5.3.1): the layers a BMesh carries,
// their order and names, and copying, averaging and comparing the values of elements. Not ported
// yet: the mixing modes of data transfer, and interpolating multires displacements (the original
// does that apart, in bmesh_interp.cc).

//! Custom data: the layers of values a mesh has for each vertex, edge, loop or face beyond its
//! shape. The original keeps a block of memory per element; here each layer is an array by the
//! element's place in its arena, so converting a mesh copies whole arrays.

use blenkernel::attribute_storage::{AttrType, AttrValues};
use blenlib::math_base::round_fl_to_uchar_clamp;
use blenlib::math_rotation::{expmap_to_quat, quat_to_expmap};
use blenlib::math_vector::{len_squared_v2v2, normalize_v3};
use blenlib::string_utils::uniquename;
use rayon::prelude::*;
use std::borrow::Cow;

/// `MDeformWeight`: how much a vertex belongs to a vertex group.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeformWeight {
    pub def_nr: u32,
    pub weight: f32,
}

/// `MDisps`: a corner's grid of multires displacements.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MDisps {
    pub level: i32,
    pub disps: Vec<[f32; 3]>,
    /// Hidden grid points, a bit each.
    pub hidden: Vec<u32>,
}

/// `GridPaintMask`: a corner's grid of sculpt mask values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridPaintMask {
    pub level: u32,
    pub data: Vec<f32>,
}

/// The layer types: number in files (`eCustomDataType`), value type, value of a new element, whether
/// a mesh may have several (then with a default name).
macro_rules! layer_types {
    ($($(#[$doc:meta])* $name:ident = $cd:literal, $t:ty, $default:expr, $defaultname:expr;)+) => {
        /// `eCustomDataType`, the types edit meshes use.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum CdType {
            $($(#[$doc])* $name = $cd,)+
        }

        impl CdType {
            /// The name a new layer gets, none for types a mesh has only one layer of
            /// (`LayerTypeInfo::defaultname`).
            #[must_use]
            pub fn default_name(self) -> Option<&'static str> {
                match self {
                    $(Self::$name => $defaultname,)+
                }
            }
        }

        /// The values of a layer, by place of the element.
        #[derive(Clone, Debug, PartialEq)]
        pub enum LayerData {
            $($name(Vec<$t>),)+
        }

        impl LayerData {
            /// No values yet.
            #[must_use]
            pub fn empty(kind: CdType) -> Self {
                match kind {
                    $(CdType::$name => Self::$name(Vec::new()),)+
                }
            }

            #[must_use]
            pub fn kind(&self) -> CdType {
                match self {
                    $(Self::$name(_) => CdType::$name,)+
                }
            }

            #[must_use]
            pub fn len(&self) -> usize {
                match self {
                    $(Self::$name(v) => v.len(),)+
                }
            }

            #[must_use]
            pub fn is_empty(&self) -> bool {
                self.len() == 0
            }

            /// Makes the layer `len` long, new places with the type's default value.
            pub fn resize(&mut self, len: usize) {
                match self {
                    $(Self::$name(v) => v.resize(len, $default),)+
                }
            }

            /// `CustomData_data_set_default_value`.
            pub fn set_default(&mut self, i: usize) {
                match self {
                    $(Self::$name(v) => {
                        if let Some(x) = v.get_mut(i) {
                            *x = $default;
                        }
                    })+
                }
            }

            /// Copies a value within the layer.
            pub fn copy(&mut self, src: usize, dst: usize) {
                match self {
                    $(Self::$name(v) => {
                        if let Some(x) = v.get(src).cloned() && let Some(y) = v.get_mut(dst) {
                            *y = x;
                        }
                    })+
                }
            }

            /// Copies a value from another layer; nothing happens when it has another type.
            pub fn copy_from(&mut self, other: &Self, src: usize, dst: usize) {
                match (self, other) {
                    $((Self::$name(v), Self::$name(o)) => {
                        if let (Some(y), Some(x)) = (v.get_mut(dst), o.get(src)) {
                            y.clone_from(x);
                        }
                    })+
                    _ => {}
                }
            }

            /// The values of some places in a new layer, in the order of `places`.
            #[must_use]
            pub fn gather(&self, places: &[usize]) -> Self {
                match self {
                    $(Self::$name(v) => {
                        Self::$name(places.par_iter().with_min_len(4096).map(|&i| v.get(i).cloned().unwrap_or($default)).collect())
                    })+
                }
            }
        }
    };
}

layer_types! {
    /// Vertex groups.
    DeformVert = 2, Vec<DeformWeight>, Vec::new(), None;
    /// The element of the original mesh.
    OrigIndex = 7, i32, -1, None;
    Normal = 8, [f32; 3], [0.0; 3], None;
    Float = 10, f32, 0.0, Some("Float");
    Int32 = 11, i32, 0, Some("Int");
    String = 12, Vec<u8>, Vec::new(), Some("String");
    /// sRGB with straight alpha.
    ColorByte = 17, [u8; 4], [255; 4], Some("Col");
    MDisps = 19, MDisps, MDisps::default(), None;
    Float4x4 = 20, [[f32; 4]; 4], IDENTITY, Some("4 by 4 Float Matrix");
    Int16_2D = 22, [i16; 2], [0; 2], Some("2D 16-Bit Integer");
    Float4 = 24, [f32; 4], [0.0; 4], Some("Float4");
    /// The vertex a shape key's point came from.
    ShapeKeyIndex = 27, i32, 0, None;
    ShapeKey = 28, [f32; 3], [0.0; 3], Some("ShapeKey");
    GridPaintMask = 35, GridPaintMask, GridPaintMask::default(), None;
    Int8 = 45, i8, 0, Some("Int8");
    Int32_2D = 46, [i32; 2], [0; 2], Some("Int 2D");
    /// Linear with premultiplied alpha.
    Color = 47, [f32; 4], [1.0; 4], Some("Color");
    Float3 = 48, [f32; 3], [0.0; 3], Some("Float3");
    Float2 = 49, [f32; 2], [0.0; 2], Some("Float2");
    Bool = 50, bool, false, Some("Boolean");
    Quaternion = 52, [f32; 4], [1.0, 0.0, 0.0, 0.0], Some("Quaternion");
}

const IDENTITY: [[f32; 4]; 4] =
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// The generic types, as attributes and as layers.
macro_rules! attribute_layers {
    ($($attr:ident = $layer:ident),+) => {
        impl CdType {
            /// `attr_type_to_custom_data_type`.
            #[must_use]
            pub fn from_attr(kind: AttrType) -> Self {
                match kind {
                    AttrType::Bool => Self::Bool,
                    $(AttrType::$attr => Self::$layer,)+
                }
            }

            /// `custom_data_type_to_attr_type`.
            #[must_use]
            pub fn to_attr(self) -> Option<AttrType> {
                match self {
                    Self::Bool => Some(AttrType::Bool),
                    $(Self::$layer => Some(AttrType::$attr),)+
                    _ => None,
                }
            }
        }

        impl LayerData {
            /// The values of an attribute.
            #[must_use]
            pub fn from_attr(values: &AttrValues<'_>) -> Self {
                match values {
                    AttrValues::Bool(v) => Self::Bool(v.iter().map(|&b| b != 0).collect()),
                    $(AttrValues::$attr(v) => Self::$layer(v.to_vec()),)+
                }
            }

            /// The values as an attribute's; `None` for types that are none.
            #[must_use]
            pub fn into_attr(self) -> Option<AttrValues<'static>> {
                match self {
                    Self::Bool(v) => Some(AttrValues::Bool(Cow::Owned(v.into_iter().map(u8::from).collect()))),
                    $(Self::$layer(v) => Some(AttrValues::$attr(Cow::Owned(v))),)+
                    _ => None,
                }
            }
        }
    };
}

attribute_layers!(
    Int8 = Int8,
    Int16_2D = Int16_2D,
    Int32 = Int32,
    Int32_2D = Int32_2D,
    Float = Float,
    Float2 = Float2,
    Float3 = Float3,
    Float4x4 = Float4x4,
    ColorByte = ColorByte,
    ColorFloat = Color,
    Quaternion = Quaternion,
    Float4 = Float4
);

/// The weighted sum of vectors, added in order.
fn weighted<const N: usize>(values: impl Iterator<Item = ([f32; N], f32)>) -> [f32; N] {
    let mut sum = [0.0; N];
    for (v, w) in values {
        for (s, x) in sum.iter_mut().zip(v) {
            *s += x * w;
        }
    }
    sum
}

/// `layerInterp_mdeformvert`: the groups of all vertices, each with its weighted sum.
fn interp_deform<'a>(sources: impl Iterator<Item = (&'a Vec<DeformWeight>, f32)>) -> Vec<DeformWeight> {
    let mut out: Vec<DeformWeight> = Vec::new();
    for (source, w) in sources {
        for dw in source {
            let weight = dw.weight * w;
            if weight == 0.0 {
                continue;
            }
            match out.iter_mut().find(|o| o.def_nr == dw.def_nr) {
                Some(o) => o.weight += weight,
                None => out.push(DeformWeight { def_nr: dw.def_nr, weight }),
            }
        }
    }
    // The original collects them in a list that grows at its front.
    out.reverse();
    for dw in &mut out {
        dw.weight = dw.weight.min(1.0);
    }
    out
}

impl LayerData {
    /// `LayerTypeInfo::interp`: the weighted average of `src`; `None` for types that can't be averaged.
    fn interp(&mut self, src: &[usize], weights: &[f32], dst: usize) -> Option<()> {
        macro_rules! average {
            ($v:ident, $f:expr) => {{
                let f = $f;
                let value = f(&mut src.iter().zip(weights).filter_map(|(&s, &w)| $v.get(s).map(|x| (x, w))));
                if let Some(d) = $v.get_mut(dst) {
                    *d = value;
                }
            }};
        }
        match self {
            Self::DeformVert(v) => {
                let value = interp_deform(src.iter().zip(weights).filter_map(|(&s, &w)| Some((v.get(s)?, w))));
                *v.get_mut(dst)? = value;
            }
            Self::Normal(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&[f32; 3], f32)>| normalize_v3(weighted(
                    it.map(|(x, w)| (*x, w))
                ))
                .0);
            }
            Self::Float(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&f32, f32)>| it.fold(0.0f32, |s, (x, w)| s + x * w));
            }
            Self::Int32(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&i32, f32)>| it
                    .fold(0.0f32, |s, (&x, w)| s + x as f32 * w)
                    .round() as i32);
            }
            Self::ColorByte(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&[u8; 4], f32)>| weighted(
                    it.map(|(x, w)| (x.map(f32::from), w))
                )
                .map(round_fl_to_uchar_clamp));
            }
            Self::ShapeKey(v) | Self::Float3(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&[f32; 3], f32)>| weighted(it.map(|(x, w)| (*x, w))));
            }
            Self::Float4(v) | Self::Color(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&[f32; 4], f32)>| weighted(it.map(|(x, w)| (*x, w))));
            }
            Self::Float2(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&[f32; 2], f32)>| weighted(it.map(|(x, w)| (*x, w))));
            }
            Self::Bool(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&bool, f32)>| it
                    .fold(false, |s, (&x, w)| s | (x && w > 0.0)));
            }
            Self::Quaternion(v) => {
                average!(v, |it: &mut dyn Iterator<Item = (&[f32; 4], f32)>| {
                    let mut total = 0.0f32;
                    let sum = weighted(it.map(|(x, w)| {
                        total += w;
                        (quat_to_expmap(*x), w)
                    }));
                    if total > 0.0 {
                        let f = 1.0 / total;
                        expmap_to_quat(sum.map(|x| x * f))
                    } else {
                        [1.0, 0.0, 0.0, 0.0]
                    }
                });
            }
            _ => return None,
        }
        Some(())
    }

    /// `CustomData_layer_has_interp`.
    #[must_use]
    pub fn has_interp(&self) -> bool {
        matches!(
            self,
            Self::DeformVert(_)
                | Self::Normal(_)
                | Self::Float(_)
                | Self::Int32(_)
                | Self::ColorByte(_)
                | Self::ShapeKey(_)
                | Self::Float3(_)
                | Self::Float4(_)
                | Self::Color(_)
                | Self::Float2(_)
                | Self::Bool(_)
                | Self::Quaternion(_)
        )
    }

    /// `CustomData_layer_has_math`: the types the tools merge between the corners of a vertex.
    #[must_use]
    pub fn has_math(&self) -> bool {
        matches!(self, Self::ColorByte(_) | Self::Color(_) | Self::Float2(_))
    }

    /// `CustomData_data_equals`: two values are equal, nearly so for the types the tools merge.
    #[must_use]
    pub fn equals(&self, a: usize, b: usize) -> bool {
        macro_rules! same {
            ($v:ident) => {
                $v.get(a) == $v.get(b)
            };
        }
        match self {
            Self::ColorByte(v) => {
                let (Some(a), Some(b)) = (v.get(a), v.get(b)) else { return false };
                a.iter().zip(b).fold(0.0f32, |s, (&x, &y)| {
                    let d = f32::from(x) - f32::from(y);
                    s + d * d
                }) < 0.001
            }
            Self::Color(v) => {
                let (Some(a), Some(b)) = (v.get(a), v.get(b)) else { return false };
                a.iter().zip(b).fold(0.0f32, |s, (x, y)| s + (x - y) * (x - y)) < 0.001
            }
            Self::Float2(v) => {
                let (Some(&a), Some(&b)) = (v.get(a), v.get(b)) else { return false };
                len_squared_v2v2(a, b) < 0.00001
            }
            Self::DeformVert(v) => same!(v),
            Self::OrigIndex(v) | Self::Int32(v) | Self::ShapeKeyIndex(v) => same!(v),
            Self::Normal(v) | Self::ShapeKey(v) | Self::Float3(v) => same!(v),
            Self::Float(v) => same!(v),
            Self::String(v) => same!(v),
            Self::MDisps(v) => same!(v),
            Self::Float4x4(v) => same!(v),
            Self::Int16_2D(v) => same!(v),
            Self::Float4(v) | Self::Quaternion(v) => same!(v),
            Self::GridPaintMask(v) => same!(v),
            Self::Int8(v) => same!(v),
            Self::Int32_2D(v) => same!(v),
            Self::Bool(v) => same!(v),
        }
    }
}

/// A layer (`CustomDataLayer`).
#[derive(Clone, Debug, PartialEq)]
pub struct CustomDataLayer {
    pub name: String,
    /// Counted among the layers of the same type: the active one and the one used for rendering.
    pub active: usize,
    pub active_rnd: usize,
    /// The shape key of a [`CdType::ShapeKey`] layer.
    pub uid: i32,
    /// Not written to the mesh (`CD_FLAG_NOCOPY`).
    pub nocopy: bool,
    pub data: LayerData,
}

impl CustomDataLayer {
    #[must_use]
    pub fn kind(&self) -> CdType {
        self.data.kind()
    }

    /// `CD_FLAG_RUNTIME_NOINTERP`: the skin modifier's marks go back to false instead.
    fn no_interp(&self) -> bool {
        self.name == "skin_modifier_root" || self.name == "skin_modifier_loose"
    }
}

/// The layers of one kind of element (`CustomData`), ordered by type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomData {
    pub layers: Vec<CustomDataLayer>,
}

impl CustomData {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// `CustomData_get_layer_index`.
    #[must_use]
    pub fn layer_index(&self, kind: CdType) -> Option<usize> {
        self.layers.iter().position(|l| l.kind() == kind)
    }

    /// `CustomData_get_layer_index_n`: the `n`th layer of a type.
    #[must_use]
    pub fn layer_index_n(&self, kind: CdType, n: usize) -> Option<usize> {
        let i = self.layer_index(kind)? + n;
        self.layers.get(i).is_some_and(|l| l.kind() == kind).then_some(i)
    }

    /// `CustomData_get_named_layer_index`.
    #[must_use]
    pub fn named_layer_index(&self, kind: CdType, name: &str) -> Option<usize> {
        self.layers.iter().position(|l| l.kind() == kind && l.name == name)
    }

    /// `CustomData_get_active_layer_index`.
    #[must_use]
    pub fn active_layer_index(&self, kind: CdType) -> Option<usize> {
        let i = self.layer_index(kind)?;
        Some(i + self.layers.get(i)?.active)
    }

    /// `CustomData_get_render_layer_index`.
    #[must_use]
    pub fn render_layer_index(&self, kind: CdType) -> Option<usize> {
        let i = self.layer_index(kind)?;
        Some(i + self.layers.get(i)?.active_rnd)
    }

    /// `CustomData_number_of_layers`.
    #[must_use]
    pub fn number_of_layers(&self, kind: CdType) -> usize {
        self.layers.iter().filter(|l| l.kind() == kind).count()
    }

    /// `CustomData_has_layer`.
    #[must_use]
    pub fn has_layer(&self, kind: CdType) -> bool {
        self.layer_index(kind).is_some()
    }

    /// `CustomData_set_layer_active`.
    pub fn set_layer_active(&mut self, kind: CdType, n: usize) {
        self.layers.iter_mut().filter(|l| l.kind() == kind).for_each(|l| l.active = n);
    }

    /// `CustomData_set_layer_render`.
    pub fn set_layer_render(&mut self, kind: CdType, n: usize) {
        self.layers.iter_mut().filter(|l| l.kind() == kind).for_each(|l| l.active_rnd = n);
    }

    /// `CustomData_add_layer_named`: a layer of default values for `len` places, after the others of
    /// its type and with a name no other has. Its index.
    pub fn add_layer(&mut self, kind: CdType, name: &str, len: usize) -> usize {
        if kind.default_name().is_none()
            && let Some(i) = self.layer_index(kind)
        {
            return i;
        }
        let index = self.layers.iter().rposition(|l| l.kind() <= kind).map_or(0, |i| i + 1);
        let mut name = if name.is_empty() { kind.default_name().unwrap_or("") } else { name }.to_owned();
        if kind.default_name().is_some() {
            // Attributes share their names between all types.
            let taken = |n: &str| {
                self.layers.iter().any(|l| {
                    l.name == n && (l.kind() == kind || (kind.to_attr().is_some() && l.kind().to_attr().is_some()))
                })
            };
            if taken(&name) {
                name = uniquename(&name, '.', taken);
            }
        }
        let before = index.checked_sub(1).and_then(|i| self.layers.get(i)).filter(|l| l.kind() == kind);
        let (active, active_rnd) = before.map_or((0, 0), |l| (l.active, l.active_rnd));
        let mut data = LayerData::empty(kind);
        data.resize(len);
        self.layers.insert(index, CustomDataLayer { name, active, active_rnd, uid: 0, nocopy: false, data });
        index
    }

    /// `CustomData_free_layer`.
    pub fn free_layer(&mut self, index: usize) -> bool {
        let Some(kind) = self.layers.get(index).map(CustomDataLayer::kind) else { return false };
        let n = self.layer_index(kind).map_or(0, |first| index - first);
        self.layers.remove(index);
        let n = n.max(1);
        for l in self.layers.iter_mut().filter(|l| l.kind() == kind) {
            if l.active >= n {
                l.active -= 1;
            }
            if l.active_rnd >= n {
                l.active_rnd -= 1;
            }
        }
        true
    }

    /// `CustomData_merge_layout`: adds the layers of `source` whose type passes `keep` and that aren't
    /// there yet. Whether any was.
    pub fn merge_layout(&mut self, source: &Self, keep: impl Fn(CdType) -> bool, len: usize) -> bool {
        let mut changed = false;
        let first_of_type = |layer: &CustomDataLayer| {
            source
                .layer_index(layer.kind())
                .and_then(|i| source.layers.get(i))
                .map_or((0, 0), |l| (l.active, l.active_rnd))
        };
        for layer in &source.layers {
            let kind = layer.kind();
            if layer.nocopy
                || !keep(kind)
                || (kind.default_name().is_none() && self.has_layer(kind))
                || self.named_layer_index(kind, &layer.name).is_some()
            {
                continue;
            }
            let i = self.add_layer(kind, &layer.name, len);
            if let Some(new) = self.layers.get_mut(i) {
                new.uid = layer.uid;
                (new.active, new.active_rnd) = first_of_type(layer);
            }
            changed = true;
        }
        changed
    }

    /// Makes room for the element at `place`.
    #[inline]
    fn ensure(&mut self, place: usize) {
        for l in &mut self.layers {
            if l.data.len() <= place {
                l.data.resize(place + 1);
            }
        }
    }

    /// The same layers without any values.
    #[must_use]
    pub fn empty_copy(&self) -> Self {
        let empty = |l: &CustomDataLayer| CustomDataLayer {
            name: l.name.clone(),
            data: LayerData::empty(l.kind()),
            active: l.active,
            active_rnd: l.active_rnd,
            uid: l.uid,
            nocopy: l.nocopy,
        };
        Self { layers: self.layers.iter().map(empty).collect() }
    }

    /// `CustomData_has_math`: some layer is of a type the tools merge.
    #[must_use]
    pub fn has_math(&self) -> bool {
        self.layers.iter().any(|l| l.data.has_math())
    }

    /// `CustomData_bmesh_set_default`: the values of a new element.
    pub fn set_default(&mut self, place: usize) {
        self.ensure(place);
        for l in &mut self.layers {
            l.data.set_default(place);
        }
    }

    /// `CustomData_bmesh_copy_block`.
    pub fn copy_block(&mut self, src: usize, dst: usize) {
        if self.layers.is_empty() {
            return;
        }
        self.ensure(dst.max(src));
        for l in &mut self.layers {
            l.data.copy(src, dst);
        }
    }

    /// `CustomData_bmesh_copy_block` between meshes: layers are matched by type and name, what `other`
    /// doesn't have gets its default value. `map` is [`Self::copy_map`]'s.
    pub fn copy_block_from(&mut self, other: &Self, map: &[Option<usize>], src: usize, dst: usize) {
        self.ensure(dst);
        for (l, from) in self.layers.iter_mut().zip(map) {
            match from.and_then(|i| other.layers.get(i)) {
                Some(o) => l.data.copy_from(&o.data, src, dst),
                None => l.data.set_default(dst),
            }
        }
    }

    /// `CustomData_bmesh_copy_map_calc`: for each of our layers the one of `src` it is copied from.
    #[must_use]
    pub fn copy_map(&self, src: &Self) -> Vec<Option<usize>> {
        self.layers.iter().map(|l| src.named_layer_index(l.kind(), &l.name)).collect()
    }

    /// `CustomData_bmesh_interp`: averages the values of `src` into `dst`; without weights all count the
    /// same.
    pub fn interp(&mut self, src: &[usize], weights: Option<&[f32]>, dst: usize) {
        if src.is_empty() || self.layers.is_empty() {
            return;
        }
        self.ensure(src.iter().copied().max().unwrap_or(0).max(dst));
        let default_weights;
        let weights = match weights {
            Some(w) => w,
            None => {
                default_weights = vec![1.0 / src.len() as f32; src.len()];
                &default_weights
            }
        };
        for n in 0..self.layers.len() {
            self.interp_n(n, src, weights, dst);
        }
    }

    /// `CustomData_bmesh_interp_n`: [`Self::interp`] for one layer.
    pub fn interp_n(&mut self, layer: usize, src: &[usize], weights: &[f32], dst: usize) {
        let Some(l) = self.layers.get_mut(layer) else { return };
        if l.no_interp() && l.data.has_interp() {
            l.data.set_default(dst);
        } else {
            l.data.interp(src, weights, dst);
        }
    }

    /// Moves every element's values to another place: `to` gives the new place of each element.
    pub(crate) fn permute(&mut self, moves: &[(usize, usize)]) {
        for l in &mut self.layers {
            let from: Vec<usize> = moves.iter().map(|m| m.0).collect();
            let values = l.data.gather(&from);
            for (i, &(_, to)) in moves.iter().enumerate() {
                if l.data.len() <= to {
                    l.data.resize(to + 1);
                }
                l.data.copy_from(&values, i, to);
            }
        }
    }
}

/// Typed access to a layer by its index, as the original's `BM_ELEM_CD_GET_FLOAT` and its kin. A
/// missing layer or value reads as zero.
macro_rules! typed_access {
    ($($get:ident $set:ident $variant:ident $t:ty;)+) => {
        impl CustomData {
            $(
                #[inline]
                #[must_use]
                pub fn $get(&self, layer: usize, place: usize) -> $t {
                    match self.layers.get(layer).map(|l| &l.data) {
                        Some(LayerData::$variant(v)) => v.get(place).copied().unwrap_or_default(),
                        _ => Default::default(),
                    }
                }

                #[inline]
                pub fn $set(&mut self, layer: usize, place: usize, value: $t) {
                    if let Some(l) = self.layers.get_mut(layer) {
                        if l.data.len() <= place {
                            l.data.resize(place + 1);
                        }
                        if let LayerData::$variant(v) = &mut l.data && let Some(x) = v.get_mut(place) {
                            *x = value;
                        }
                    }
                }
            )+
        }
    };
}

typed_access! {
    get_float set_float Float f32;
    get_int set_int Int32 i32;
    get_bool set_bool Bool bool;
    get_float2 set_float2 Float2 [f32; 2];
    get_float3 set_float3 Float3 [f32; 3];
    get_shape_key set_shape_key ShapeKey [f32; 3];
    get_shape_key_index set_shape_key_index ShapeKeyIndex i32;
    get_orig_index set_orig_index OrigIndex i32;
}

/// `BKE_uv_map_pin_name_get`: the name of the layer that says which corners of a UV map are pinned.
#[must_use]
pub fn uv_map_pin_name(uv_map: &str) -> String {
    format!(".pn.{uv_map}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_keep_their_type_order_and_names() {
        let mut cd = CustomData::default();
        cd.add_layer(CdType::Float2, "UVMap", 2);
        cd.add_layer(CdType::Float, "weight", 2);
        cd.add_layer(CdType::Float2, "UVMap", 2);
        cd.add_layer(CdType::Bool, "weight", 2);
        cd.add_layer(CdType::OrigIndex, "", 2);
        cd.add_layer(CdType::OrigIndex, "", 2);
        let names: Vec<&str> = cd.layers.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["", "weight", "UVMap", "UVMap.001", "weight.001"]);
        cd.set_layer_active(CdType::Float2, 1);
        assert_eq!(cd.active_layer_index(CdType::Float2), Some(3));
        assert!(cd.free_layer(2));
        assert_eq!((cd.active_layer_index(CdType::Float2), cd.number_of_layers(CdType::Float2)), (Some(2), 1));
    }

    #[test]
    fn values_are_averaged_by_type() {
        let mut cd = CustomData::default();
        let (f, i) = (cd.add_layer(CdType::Float, "f", 3), cd.add_layer(CdType::Int32, "i", 3));
        let b = cd.add_layer(CdType::Bool, "b", 3);
        (0..2).for_each(|p| {
            cd.set_float(f, p, p as f32);
            cd.set_int(i, p, 5 * p as i32);
            cd.set_bool(b, p, p == 0);
        });
        cd.interp(&[0, 1], Some(&[0.25, 0.75]), 2);
        assert_eq!((cd.get_float(f, 2), cd.get_int(i, 2), cd.get_bool(b, 2)), (0.75, 4, true));
        cd.interp(&[0, 1], None, 0);
        assert_eq!((cd.get_float(f, 0), cd.get_int(i, 0)), (0.5, 3));
    }

    #[test]
    fn vertex_groups_are_merged_by_group() {
        let dw = |def_nr, weight| DeformWeight { def_nr, weight };
        let mut cd = CustomData::default();
        cd.add_layer(CdType::DeformVert, "", 0);
        cd.layers[0].data = LayerData::DeformVert(vec![vec![dw(0, 1.0), dw(2, 0.5)], vec![dw(2, 1.0)], vec![]]);
        cd.interp(&[0, 1], Some(&[0.5, 0.5]), 2);
        let LayerData::DeformVert(v) = &cd.layers[0].data else { panic!() };
        assert_eq!(v[2], [dw(2, 0.75), dw(0, 0.5)]);
    }
}
