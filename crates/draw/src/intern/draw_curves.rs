// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_curves.cc and draw_cache_impl_curves.cc (v5.3.1),
// the surface of curves objects: the control points go to the GPU, which evaluates them. What the
// original keeps in eleven buffers is packed into four here, as WebGPU promises only eight per
// stage. Attributes for materials, their length and intercept, and the batches of the edit mode
// wait for EEVEE and for editing.

use super::draw_attributes::{AttributeValues, attribute_values};
use super::draw_command::{EXPAND_INDEX_SLOT, EXPAND_POS_SLOT};
use super::until_blenkernel_curves::{
    CurveType, bezier_evaluated_offsets, catmull_rom_evaluated_num, catmull_rom_hull, knots_mode, nurbs_basis, ranges,
};
use blenkernel::customdata::cd;
use blenloader::{BlendFile, cast_slice};
use bytemuck::{Pod, Zeroable};
use gpu::batch::VertexBuffer;
use gpu::create_info::{Frequency, PushType};
use gpu::vertex_format::VertexAttribute;
use gpu::{Batch, BatchBuffers, Context, PrimType, ShaderCreateInfo};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// `OB_CURVES`.
pub const OB_CURVES: i64 = 27;
/// `CURVES_PER_THREADGROUP`.
const CURVES_PER_THREADGROUP: u32 = 64;
/// The dispatch size every device has (`GPU_max_work_group_count`).
const MAX_WORK_GROUPS: u32 = 65535;

/// `eHairType`: what a curve is drawn as, and how many faces its visible half has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CurveShape {
    /// A line, one pixel wide.
    #[default]
    Strand,
    /// The same as quads that cover the pixels the original's lines do (draw_line_lib.wgsl).
    StrandQuads,
    /// A band that faces the view.
    Strip,
    Cylinder,
}

impl CurveShape {
    #[must_use]
    pub fn from_dna(v: i64) -> Self {
        match v {
            1 => Self::Strip,
            2 => Self::Cylinder,
            _ => Self::Strand,
        }
    }

    /// `half_cylinder_face_count`.
    #[must_use]
    pub fn faces(self) -> u32 {
        match self {
            Self::Strand | Self::StrandQuads => 0,
            Self::Strip => 1,
            Self::Cylinder => 3,
        }
    }

    /// What to draw `segments` lines of hair with: quads, unless there are more than
    /// `quad_lines_max`.
    #[must_use]
    pub fn with_quads(self, segments: u32, quad_lines_max: u32) -> Self {
        if self == Self::Strand && segments <= quad_lines_max { Self::StrandQuads } else { self }
    }

    /// What each segment is drawn with: the primitives of the original's strip that start in it.
    #[must_use]
    pub fn expand(self) -> (PrimType, u32) {
        match self {
            Self::Strand => (PrimType::Lines, 1),
            Self::StrandQuads | Self::Strip => (PrimType::Tris, 2),
            Self::Cylinder => (PrimType::Tris, 9),
        }
    }
}

/// What a shader that draws curves with draw_curves_lib.wgsl is described by.
#[must_use]
pub fn curves_vertex(info: ShaderCreateInfo, shape: CurveShape) -> ShaderCreateInfo {
    let faces = shape.faces();
    // Vertices of the strip for each step along the curve.
    let per_segment = if faces < 2 { faces + 1 } else { (faces + 1) * 2 + 1 };
    let (corners, define) = match shape {
        CurveShape::Strand | CurveShape::StrandQuads => (2, "CURVES_STRAND"),
        CurveShape::Strip => (3, "CURVES_STRIP"),
        CurveShape::Cylinder => (3, "CURVES_CYLINDER"),
    };
    let info = if shape == CurveShape::StrandQuads { info.define("CURVES_STRAND_QUADS") } else { info };
    info.storage(EXPAND_POS_SLOT, "curves_pos_rad", "array<vec4<f32>>", Frequency::Batch)
        .storage(EXPAND_INDEX_SLOT, "curves_indirection", "array<i32>", Frequency::Batch)
        .constant("CURVES_FACES", "u32", faces.to_string())
        .constant("CURVES_VERTEX_PER_SEGMENT", "u32", per_segment.to_string())
        .constant("CURVES_CORNERS", "u32", corners.to_string())
        .define("CURVES_VERTEX")
        .define(define)
}

/// One curve, as the shaders read it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable, Default)]
pub struct CurveInfo {
    pub points_start: i32,
    pub points_len: i32,
    /// The evaluated points, with the place to close the curve if any curve is closed.
    pub evaluated_start: i32,
    pub evaluated_len: i32,
    pub kind: u32,
    /// Points per segment, or the order of a NURBS curve.
    pub resolution: u32,
    pub cyclic: u32,
    /// Where the curve's Bezier offsets or NURBS weights start in `aux`; -1 for no weights.
    pub aux_start: i32,
}

/// A curves data block's control points, and how to evaluate them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurvesData {
    pub infos: Vec<CurveInfo>,
    /// Position and radius of the control points.
    pub points: Vec<[f32; 4]>,
    /// For each control point its left handle with its NURBS weight, then its right handle.
    pub extra: Vec<[f32; 4]>,
    /// Integers: Bezier offsets; per NURBS curve first control points and then weights as floats.
    pub aux: Vec<i32>,
    pub evaluated_points: u32,
    pub has_cyclic: bool,
    pub bounds: Option<([f32; 3], [f32; 3])>,
}

/// `AttrDomain`, in the files' numbers.
const POINT: i64 = 0;
const CURVE: i64 = 4;
/// `CD_PROP_INT8`.
const PROP_INT8: i64 = 45;

impl CurvesData {
    /// Reads curves block `data`. `None` for other data.
    #[must_use]
    pub fn read(file: &BlendFile, data: u32) -> Option<Self> {
        let block = file.block(data).filter(|b| b.bhead().code_str() == "CV")?;
        let geometry = block.first()?.sub("geometry")?;
        let count = |names: [&str; 2]| names.iter().find_map(|n| geometry.int(n)).and_then(|n| usize::try_from(n).ok());
        let points_num = count(["point_num", "point_size"])?;
        let curves_num = count(["curve_num", "curve_size"])?;
        if curves_num == 0 || points_num == 0 {
            return Some(Self::default());
        }
        let offsets = cast_slice::<i32>(geometry.deref("curve_offsets")?.data());
        let curves = ranges(offsets.get(..curves_num + 1)?);
        let curve_layers = if geometry.has("curve_data_legacy") { "curve_data_legacy" } else { "curve_data" };
        let per_point = |kind: i64, name: &str| attribute_values(&geometry, name, POINT, "point_data", kind);
        let per_curve = |kind: i64, name: &str| attribute_values(&geometry, name, CURVE, curve_layers, kind);
        let positions = per_point(cd::PROP_FLOAT3, "position")?;
        let radii = per_point(cd::PROP_FLOAT, "radius");
        let types = per_curve(PROP_INT8, "curve_type");
        let resolutions = per_curve(cd::PROP_INT32, "resolution");
        let cyclics = per_curve(cd::PROP_BOOL, "cyclic");
        let (left, right) = (per_point(cd::PROP_FLOAT3, "handle_left"), per_point(cd::PROP_FLOAT3, "handle_right"));
        let (types_left, types_right) =
            (per_point(PROP_INT8, "handle_type_left"), per_point(PROP_INT8, "handle_type_right"));
        let orders = per_curve(PROP_INT8, "nurbs_order");
        let modes = per_curve(PROP_INT8, "knots_mode");
        let weights = per_point(cd::PROP_FLOAT, "nurbs_weight");
        let custom_knots = geometry.deref("custom_knots").map(|b| cast_slice::<f32>(b.data()));
        let byte =
            |v: &Option<AttributeValues<'_>>, i: usize, d: i8| v.as_ref().and_then(|v| v.get::<i8>(i)).unwrap_or(d);

        let mut d = Self::default();
        let position = |i: usize| positions.get::<[f32; 3]>(i).unwrap_or_default();
        d.points = (0..points_num)
            .map(|i| {
                let [x, y, z] = position(i);
                [x, y, z, radii.as_ref().and_then(|r| r.get::<f32>(i)).unwrap_or(0.01)]
            })
            .collect();
        let kind_of = |c: usize| CurveType::from_dna(byte(&types, c, 0));
        let cyclic_of = |c: usize| byte(&cyclics, c, 0) != 0;
        d.has_cyclic = (0..curves_num).any(cyclic_of);
        let needs_extra = (0..curves_num).any(|c| match kind_of(c) {
            CurveType::Bezier => true,
            CurveType::Nurbs => weights.is_some(),
            _ => false,
        });
        if needs_extra {
            d.extra = (0..points_num)
                .flat_map(|i| {
                    let handle = |h: &Option<AttributeValues<'_>>| {
                        h.as_ref().and_then(|h| h.get::<[f32; 3]>(i)).unwrap_or_else(|| position(i))
                    };
                    let ([lx, ly, lz], [rx, ry, rz]) = (handle(&left), handle(&right));
                    let w = weights.as_ref().and_then(|w| w.get::<f32>(i)).unwrap_or(1.0);
                    [[lx, ly, lz, w], [rx, ry, rz, 0.0]]
                })
                .collect();
        }
        let (mut evaluated, mut custom_at) = (0usize, 0usize);
        for (c, points) in curves.iter().enumerate() {
            let (kind, cyclic) = (kind_of(c), cyclic_of(c));
            let resolution = resolutions.as_ref().and_then(|r| r.get::<i32>(c)).unwrap_or(12).max(0) as usize;
            let mut info = CurveInfo {
                points_start: points.start as i32,
                points_len: points.len() as i32,
                kind: kind as u32,
                resolution: resolution.max(1) as u32,
                cyclic: u32::from(cyclic),
                aux_start: -1,
                ..CurveInfo::default()
            };
            let n = match kind {
                CurveType::CatmullRom => catmull_rom_evaluated_num(points.len(), cyclic, resolution),
                CurveType::Poly => points.len(),
                CurveType::Bezier => {
                    let handle_types = |t: &Option<AttributeValues<'_>>| -> Vec<i8> {
                        points.clone().map(|i| byte(t, i, 0)).collect()
                    };
                    info.aux_start = d.aux.len() as i32;
                    let (left, right) = (handle_types(&types_left), handle_types(&types_right));
                    bezier_evaluated_offsets(&left, &right, cyclic, resolution, &mut d.aux);
                    d.aux.last().copied().unwrap_or(0).max(0) as usize
                }
                CurveType::Nurbs => {
                    let (order, mode) = (byte(&orders, c, 4).max(0) as usize, byte(&modes, c, 0));
                    info.resolution = order as u32;
                    let own = if mode == knots_mode::CUSTOM { points.len() + order } else { 0 };
                    let custom = custom_knots.as_deref().and_then(|k| k.get(custom_at..custom_at + own)).unwrap_or(&[]);
                    custom_at += own;
                    match nurbs_basis(points.len(), order, cyclic, mode, resolution, custom) {
                        Some(b) => {
                            info.aux_start = d.aux.len() as i32;
                            d.aux.extend_from_slice(&b.start_indices);
                            d.aux.extend(b.weights.iter().map(|w| w.to_bits() as i32));
                            b.start_indices.len()
                        }
                        None => points.len(),
                    }
                }
            };
            info.evaluated_start = evaluated as i32;
            let padded = n + usize::from(d.has_cyclic);
            info.evaluated_len = padded as i32;
            evaluated += padded;
            d.infos.push(info);
        }
        d.evaluated_points = u32::try_from(evaluated).ok()?;
        d.bounds = d.hull();
        Some(d)
    }

    /// A box around everything the curves are evaluated to.
    fn hull(&self) -> Option<([f32; 3], [f32; 3])> {
        let mut bounds: Option<([f32; 3], [f32; 3])> = None;
        let mut radius = 0.0f32;
        let mut add = |p: [f32; 4]| {
            let [x, y, z, r] = p;
            radius = radius.max(r);
            let p = [x, y, z];
            let (lo, hi) = bounds.get_or_insert((p, p));
            for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(p) {
                *l = l.min(v);
                *h = h.max(v);
            }
        };
        for c in &self.infos {
            let range = c.points_start as usize..(c.points_start + c.points_len) as usize;
            let points = self.points.get(range.clone())?;
            points.iter().for_each(|p| add(*p));
            if c.kind == CurveType::CatmullRom as u32 {
                let n = points.len() as i64;
                let at = |i: i64| {
                    let i = if c.cyclic != 0 { i.rem_euclid(n) } else { i.clamp(0, n - 1) };
                    points.get(i as usize).copied().unwrap_or_default()
                };
                for i in 0..n {
                    catmull_rom_hull([at(i - 1), at(i), at(i + 1), at(i + 2)]).into_iter().for_each(&mut add);
                }
            } else if c.kind == CurveType::Bezier as u32 {
                for [x, y, z, _] in self.extra.get(range.start * 2..range.end * 2).unwrap_or(&[]) {
                    add([*x, *y, *z, 0.0]);
                }
            }
        }
        let (lo, hi) = bounds?;
        Some((lo.map(|v| v - radius), hi.map(|v| v + radius)))
    }

    /// Points of the strip that all curves are drawn as: one more per curve in lines and bands, to
    /// end it; one less in cylinders, which are made of segments.
    fn indirection_len(&self, is_ribbon: bool) -> u32 {
        let curves = self.infos.len() as u32;
        if is_ribbon { self.evaluated_points + curves } else { self.evaluated_points.saturating_sub(curves) }
    }

    /// Puts the control points on the GPU and makes room for what it evaluates them to.
    #[must_use]
    pub fn upload(&self, device: &wgpu::Device) -> CurvesEvalCache {
        let input = |label: &str, bytes: &[u8]| {
            let empty = [0u8; 16];
            gpu::uploads::buffer_init(
                device,
                &wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents: if bytes.is_empty() { &empty } else { bytes },
                    usage: wgpu::BufferUsages::STORAGE,
                },
            )
        };
        let output = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: size.max(16),
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | usage,
                mapped_at_creation: false,
            })
        };
        let evaluated = output("curves evaluated", u64::from(self.evaluated_points) * 16, wgpu::BufferUsages::VERTEX);
        let batch = |is_ribbon: bool| {
            let len = self.indirection_len(is_ribbon);
            let index = output("curves indirection", u64::from(len) * 4, wgpu::BufferUsages::INDEX);
            let attribute = VertexAttribute::new("pos", wgpu::VertexFormat::Float32x4).alias("pos_rad");
            let vertex = VertexBuffer { buffer: evaluated.clone(), attribute };
            (len > 0).then(|| Batch::new(PrimType::Points, BatchBuffers::new(vec![vertex], Some(index)), 0, len))
        };
        CurvesEvalCache {
            ribbon: batch(true),
            cylinder: batch(false),
            evaluated,
            infos: input("curves", bytemuck::cast_slice(&self.infos)),
            points: input("curve points", bytemuck::cast_slice(&self.points)),
            extra: input("curve handles", bytemuck::cast_slice(&self.extra)),
            aux: input("curve offsets", bytemuck::cast_slice(&self.aux)),
            curves: self.infos.len() as u32,
            has_cyclic: self.has_cyclic,
            bounds: self.bounds,
            is_evaluated: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// `CurvesEvalCache`: curves on the GPU.
#[derive(Debug, Clone)]
pub struct CurvesEvalCache {
    /// The strip for lines and bands, and the one for cylinders. Their index buffer says for each
    /// point of the strip which curve it belongs to.
    ribbon: Option<Batch>,
    cylinder: Option<Batch>,
    /// Positions and radii.
    pub evaluated: wgpu::Buffer,
    infos: wgpu::Buffer,
    points: wgpu::Buffer,
    extra: wgpu::Buffer,
    aux: wgpu::Buffer,
    curves: u32,
    has_cyclic: bool,
    pub bounds: Option<([f32; 3], [f32; 3])>,
    is_evaluated: Arc<AtomicBool>,
}

const WGSL: &str = "draw_curves_interpolation.wgsl";

#[must_use]
pub fn interpolate_info() -> ShaderCreateInfo {
    ShaderCreateInfo::new("draw_curves_interpolate_position")
        .compute(WGSL, "evaluate_curve")
        .define("INTERPOLATE")
        .storage(0, "curves_buf", "array<CurveInfo>", Frequency::Pass)
        .storage(1, "points_buf", "array<vec4<f32>>", Frequency::Pass)
        .storage(2, "extra_buf", "array<vec4<f32>>", Frequency::Pass)
        .storage(3, "aux_buf", "array<i32>", Frequency::Pass)
        .storage_write(4, "evaluated_buf", "array<vec4<f32>>")
        .push_constant("curves_start", PushType::I32, 0)
        .push_constant("curves_count", PushType::I32, 0)
        .push_constant("use_cyclic", PushType::I32, 0)
}

#[must_use]
pub fn topology_info() -> ShaderCreateInfo {
    ShaderCreateInfo::new("draw_curves_topology")
        .compute(WGSL, "eval_topology")
        .storage(0, "curves_buf", "array<CurveInfo>", Frequency::Pass)
        .storage_write(1, "indirection_buf", "array<i32>")
        .push_constant("curves_start", PushType::I32, 0)
        .push_constant("curves_count", PushType::I32, 0)
        .push_constant("use_cyclic", PushType::I32, 0)
        .push_constant("is_ribbon_topology", PushType::I32, 0)
}

impl CurvesEvalCache {
    /// Lines its strands are drawn with, at most.
    #[must_use]
    pub fn segments(&self) -> u32 {
        self.ribbon.as_ref().map_or(0, |b| b.len)
    }

    /// `batch_get`: the strip to draw.
    #[must_use]
    pub fn batch(&self, shape: CurveShape) -> Option<&Batch> {
        if shape == CurveShape::Cylinder { self.cylinder.as_ref() } else { self.ribbon.as_ref() }
    }

    /// `ensure_positions` and `indirection_buf_get`: evaluates the curves the first time.
    pub fn ensure_evaluated(&self, ctx: &mut Context) {
        if self.curves == 0 || self.is_evaluated.swap(true, Ordering::Relaxed) {
            return;
        }
        let Some(interpolate) = ctx.shaders.get("draw_curves_interpolate_position", interpolate_info) else { return };
        let Some(topology) = ctx.shaders.get("draw_curves_topology", topology_info) else { return };
        ctx.unbind_all();
        for (slot, b) in [&self.infos, &self.points, &self.extra, &self.aux, &self.evaluated].into_iter().enumerate() {
            ctx.bind_storage(slot as u32, b);
        }
        self.dispatch(ctx, &interpolate);
        for (batch, is_ribbon) in [(&self.ribbon, 1i32), (&self.cylinder, 0)] {
            let Some(index) = batch.as_ref().and_then(|b| b.buffers.elem.clone()) else { continue };
            ctx.unbind_all();
            ctx.bind_storage(0, &self.infos);
            ctx.bind_storage(1, &index);
            ctx.push_constant(&topology, "is_ribbon_topology", &is_ribbon.to_ne_bytes());
            self.dispatch(ctx, &topology);
        }
        ctx.unbind_all();
    }

    /// `CurvesModule::dispatch`.
    fn dispatch(&self, ctx: &mut Context, shader: &gpu::Shader) {
        ctx.push_constant(shader, "use_cyclic", &i32::from(self.has_cyclic).to_ne_bytes());
        let per_call = MAX_WORK_GROUPS * CURVES_PER_THREADGROUP;
        let mut start = 0;
        while start < self.curves {
            let n = (self.curves - start).min(per_call);
            ctx.push_constant(shader, "curves_start", &(start as i32).to_ne_bytes());
            ctx.push_constant(shader, "curves_count", &(n as i32).to_ne_bytes());
            ctx.compute_dispatch(shader, n.div_ceil(CURVES_PER_THREADGROUP), 1, 1);
            start += n;
        }
    }
}
