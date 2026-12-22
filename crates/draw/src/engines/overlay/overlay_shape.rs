// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_shape.cc (v5.3.1): the lines and
// surfaces that empties, lights, cameras, bones and the like are drawn with.
//
// All are lists of lines or of triangles here, where the original has strips and fans too, and all
// of a kind share one buffer, which the vertex shaders read themselves.

use super::overlay_shader_shared::vclass;
use bytemuck::{Pod, Zeroable};
use gpu::batch::VertexBuffer;
use gpu::vertex_format::VertexAttribute;
use gpu::{Batch, BatchBuffers, PrimType};
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::sync::Arc;

type Float2 = [f32; 2];
type Float3 = [f32; 3];

/// A vertex, and what the shader does with it (`VertexClass`, or for sticks [`stick`]).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Default)]
pub struct Vertex {
    pub pos: Float3,
    pub vclass: u32,
}

/// A vertex with a normal, for surfaces that are shaded.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Default)]
pub struct VertShaded {
    pub pos: Float3,
    pub vclass: u32,
    pub nor: Float3,
    pub _pad: f32,
}

/// A point of an outline with the ones before and after it.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Default)]
pub struct VertexTriple {
    pub pos0: Float2,
    pub pos1: Float2,
    pub pos2: Float2,
    pub _pad: Float2,
}

/// A vertex in a colour of its own (the 3D cursor).
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Default)]
pub struct VertexWithColor {
    pub pos: Float3,
    pub _pad: f32,
    pub color: [f32; 4],
}

/// `StickBoneFlag`.
pub mod stick {
    pub const COL_WIRE: u32 = 1 << 0;
    pub const COL_HEAD: u32 = 1 << 1;
    pub const COL_TAIL: u32 = 1 << 2;
    pub const COL_BONE: u32 = 1 << 3;
    pub const POS_HEAD: u32 = 1 << 4;
    pub const POS_TAIL: u32 = 1 << 5;
    pub const POS_BONE: u32 = 1 << 6;
}

const DIAMOND_NSEGMENTS: usize = 4;
const INNER_NSEGMENTS: usize = 8;
const OUTER_NSEGMENTS: usize = 10;
const CIRCLE_NSEGMENTS: usize = 32;

const BONE_BOX_VERTS: [Float3; 8] = [
    [1.0, 0.0, 1.0],
    [1.0, 0.0, -1.0],
    [-1.0, 0.0, -1.0],
    [-1.0, 0.0, 1.0],
    [1.0, 1.0, 1.0],
    [1.0, 1.0, -1.0],
    [-1.0, 1.0, -1.0],
    [-1.0, 1.0, 1.0],
];

const BONE_BOX_WIRE_LINES: [usize; 24] = [0, 1, 1, 2, 2, 3, 3, 0, 4, 5, 5, 6, 6, 7, 7, 4, 0, 4, 1, 5, 2, 6, 3, 7];

const BONE_BOX_SOLID_TRIS: [[usize; 3]; 12] = [
    [0, 2, 1],
    [0, 3, 2],
    [0, 1, 5],
    [0, 5, 4],
    [1, 2, 6],
    [1, 6, 5],
    [2, 3, 7],
    [2, 7, 6],
    [3, 0, 4],
    [3, 4, 7],
    [4, 5, 6],
    [4, 6, 7],
];

/// The corner across, the edge, the corner across: vertices of the solid box.
const BONE_BOX_WIRE_LINES_ADJACENCY: [[u32; 4]; 12] = [
    [4, 2, 0, 11],
    [0, 1, 2, 8],
    [2, 4, 1, 14],
    [1, 0, 4, 20],
    [0, 8, 11, 14],
    [2, 14, 8, 20],
    [1, 20, 14, 11],
    [4, 11, 20, 8],
    [20, 0, 11, 2],
    [11, 2, 8, 1],
    [8, 1, 14, 4],
    [14, 4, 20, 0],
];

const BONE_BOX_SOLID_NORMALS: [Float3; 12] = [
    [0.0, -1.0, 0.0],
    [0.0, -1.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 0.0, -1.0],
    [0.0, 0.0, -1.0],
    [-1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, 1.0],
    [0.0, 1.0, 0.0],
    [0.0, 1.0, 0.0],
];

const BONE_OCTAHEDRAL_VERTS: [Float3; 6] =
    [[0.0, 0.0, 0.0], [0.1, 0.1, 0.1], [0.1, 0.1, -0.1], [-0.1, 0.1, -0.1], [-0.1, 0.1, 0.1], [0.0, 1.0, 0.0]];

const BONE_OCTAHEDRAL_SOLID_TRIS: [[usize; 3]; 8] =
    [[2, 1, 0], [3, 2, 0], [4, 3, 0], [1, 4, 0], [5, 1, 2], [5, 2, 3], [5, 3, 4], [5, 4, 1]];

const BONE_OCTAHEDRAL_WIRE_LINES_ADJACENCY: [[u32; 4]; 12] = [
    [0, 1, 2, 6],
    [0, 12, 1, 6],
    [0, 3, 12, 6],
    [0, 2, 3, 6],
    [1, 6, 2, 3],
    [1, 12, 6, 3],
    [1, 0, 12, 3],
    [1, 2, 0, 3],
    [2, 0, 1, 12],
    [2, 3, 0, 12],
    [2, 6, 3, 12],
    [2, 1, 6, 12],
];

#[allow(clippy::excessive_precision)]
const BONE_OCTAHEDRAL_SOLID_NORMALS: [Float3; 8] = [
    [FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0],
    [-0.0, -FRAC_1_SQRT_2, -FRAC_1_SQRT_2],
    [-FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0],
    [0.0, -FRAC_1_SQRT_2, FRAC_1_SQRT_2],
    [0.99388373, 0.11043154, -0.0],
    [0.0, 0.11043154, -0.99388373],
    [-0.99388373, 0.11043154, 0.0],
    [0.0, 0.11043154, 0.99388373],
];

/// A point of a closed ring by its number.
fn at<T: Copy + Default>(points: &[T], i: usize) -> T {
    points.get(i % points.len().max(1)).copied().unwrap_or_default()
}

/// `append_line_loop`. Dashed, every other line is left out.
fn line_loop(dest: &mut Vec<Vertex>, verts: &[Float2], z: f32, flag: u32, dashed: bool) {
    let step = if dashed { 2 } else { 1 };
    for i in 0..verts.len() / step {
        for j in 0..2 {
            let [x, y] = at(verts, i * step + j);
            dest.push(Vertex { pos: [x, y, z], vclass: flag });
        }
    }
}

/// `light_distance_z_get`: numbers that tell the shader which axis a distance line is on, to which
/// side, and which end this is.
fn light_distance_z(axis: char, start: bool) -> f32 {
    match (axis, start) {
        ('x', true) => 0.4,
        ('x', false) => 0.3,
        ('X', true) => 0.6,
        ('X', false) => 0.7,
        ('y', true) => 1.4,
        ('y', false) => 1.3,
        ('Y', true) => 1.6,
        ('Y', false) => 1.7,
        ('z', true) => 2.4,
        ('z', false) => 2.3,
        ('Z', true) => 2.6,
        ('Z', false) => 2.7,
        _ => 0.0,
    }
}

/// `ring_vertices`: points around a circle, or over half of one with both its ends.
fn ring(radius: f32, segments: usize, half: bool) -> Vec<Float2> {
    let full = if half { PI } else { 2.0 * PI };
    (0..segments + usize::from(half))
        .map(|i| {
            let angle = (full * i as f32) / segments as f32;
            [radius * angle.cos(), radius * angle.sin()]
        })
        .collect()
}

/// `sphere_axes_circles`: a circle around each axis.
fn sphere_axes_circles(radius: f32, flag: u32, segments: usize) -> Vec<Vertex> {
    let ring = ring(radius, segments, false);
    let mut verts = Vec::new();
    for axis in 0..3 {
        for i in 0..segments {
            for j in 0..2 {
                let [a, b] = at(&ring, i + j);
                let pos = match axis {
                    0 => [a, b, 0.0],
                    1 => [a, 0.0, b],
                    _ => [0.0, a, b],
                };
                verts.push(Vertex { pos, vclass: flag });
            }
        }
    }
    verts
}

/// `light_append_direction_line`: from where a light or probe starts to where it ends.
fn direction_line(verts: &mut Vec<Vertex>, axis: char) {
    let diamond = ring(1.2, DIAMOND_NSEGMENTS, false);
    let (start, end) = (light_distance_z(axis, true), light_distance_z(axis, false));
    verts.push(Vertex { pos: [0.0, 0.0, start], vclass: vclass::LIGHT_DIST });
    verts.push(Vertex { pos: [0.0, 0.0, end], vclass: vclass::LIGHT_DIST });
    line_loop(verts, &diamond, start, vclass::LIGHT_DIST | vclass::SCREENSPACE, false);
    line_loop(verts, &diamond, end, vclass::LIGHT_DIST | vclass::SCREENSPACE, false);
}

/// `append_sphere`, low level of detail.
fn sphere() -> Vec<VertShaded> {
    const LATITUDE: usize = 32;
    const LONGITUDE: usize = 24;
    let lat_ring = ring(1.0, LATITUDE, false);
    let lon_ring = ring(1.0, LONGITUDE, true);
    let vert = |lat: Float2, lon: Float2| {
        let pos = [lon[1] * lat[0], lon[0], lon[1] * lat[1]];
        VertShaded { pos, vclass: vclass::EMPTY_SCALED, nor: pos, _pad: 0.0 }
    };
    let mut out = Vec::new();
    for i in 0..LATITUDE {
        let (lat, next_lat) = (at(&lat_ring, i), at(&lat_ring, i + 1));
        for j in 0..LONGITUDE {
            let (lon, next_lon) = (at(&lon_ring, j), at(&lon_ring, j + 1));
            if j != 0 {
                out.extend([vert(next_lat, next_lon), vert(next_lat, lon), vert(lat, lon)]);
            }
            if j != LONGITUDE - 1 {
                out.extend([vert(lat, next_lon), vert(next_lat, next_lon), vert(lat, lon)]);
            }
        }
    }
    out
}

/// A strip of points as separate lines.
fn strip_to_lines<T: Copy>(strip: &[T]) -> Vec<T> {
    strip.windows(2).flatten().copied().collect()
}

/// A strip as triangles that all wind the same way.
fn strip_to_tris<T: Copy>(strip: &[T]) -> Vec<T> {
    strip
        .windows(3)
        .enumerate()
        .flat_map(|(i, w)| match *w {
            [a, b, c] if i % 2 == 0 => vec![a, b, c],
            [a, b, c] => vec![b, a, c],
            _ => Vec::new(),
        })
        .collect()
}

/// A fan around its first point as triangles.
fn fan_to_tris<T: Copy>(fan: &[T]) -> Vec<T> {
    let Some((&center, rest)) = fan.split_first() else { return Vec::new() };
    rest.windows(2).flat_map(|w| std::iter::once(center).chain(w.iter().copied())).collect()
}

fn flat(points: &[Float2], z: f32, flag: u32) -> Vec<Vertex> {
    points.iter().map(|&[x, y]| Vertex { pos: [x, y, z], vclass: flag }).collect()
}

/// Puts shapes of one kind of vertex into one buffer.
struct Pool<T> {
    verts: Vec<T>,
    ranges: Vec<(PrimType, u32, u32)>,
}

impl<T: Pod> Pool<T> {
    fn new() -> Self {
        Self { verts: Vec::new(), ranges: Vec::new() }
    }

    /// Adds a shape; gives its number.
    fn add(&mut self, prim: PrimType, verts: Vec<T>) -> usize {
        // Shaders count lines and triangles from the start of the buffer.
        self.verts.resize(self.verts.len().next_multiple_of(6), T::zeroed());
        self.ranges.push((prim, self.verts.len() as u32, verts.len() as u32));
        self.verts.extend(verts);
        self.ranges.len() - 1
    }

    fn upload(self, device: &wgpu::Device, label: &str) -> Vec<Batch> {
        let buffer = gpu::uploads::buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::cast_slice(&self.verts),
                usage: wgpu::BufferUsages::STORAGE,
            },
        );
        let attribute = VertexAttribute::new("pos", wgpu::VertexFormat::Float32x4);
        let buffers = BatchBuffers::new(vec![VertexBuffer { buffer, attribute }], None);
        self.ranges.iter().map(|(prim, first, len)| Batch::new(*prim, buffers.clone(), *first, *len)).collect()
    }
}

macro_rules! shapes {
    ($($(#[$doc:meta])* $name:ident,)+) => {
        /// Number of a shape of plain vertices.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(non_camel_case_types)]
        enum ShapeId { $($name,)+ }

        /// `ShapeCache`.
        #[derive(Debug, Clone)]
        pub struct ShapeCache {
            $($(#[$doc])* pub $name: Batch,)+
            pub bone_box: Batch,
            pub bone_octahedron: Batch,
            pub sphere_low_detail: Batch,
            /// Edges of the two above with the corners across them (lines with adjacency).
            pub bone_box_wire: Batch,
            pub bone_octahedron_wire: Batch,
            pub bone_envelope_wire: Batch,
            pub cursor_circle: Batch,
            pub cursor_lines: Batch,
        }

        impl ShapeId {
            const ALL: &'static [ShapeId] = &[$(ShapeId::$name,)+];
        }

        impl ShapeCache {
            fn from_batches(
                plain: &[Batch], bone_box: Batch, bone_octahedron: Batch, sphere_low_detail: Batch,
                bone_box_wire: Batch, bone_octahedron_wire: Batch, bone_envelope_wire: Batch,
                cursor_circle: Batch, cursor_lines: Batch,
            ) -> Option<Self> {
                Some(Self {
                    $($name: plain.get(ShapeId::$name as usize)?.clone(),)+
                    bone_box, bone_octahedron, sphere_low_detail, bone_box_wire, bone_octahedron_wire,
                    bone_envelope_wire, cursor_circle, cursor_lines,
                })
            }
        }
    };
}

shapes! {
    bone_envelope,
    bone_sphere,
    bone_sphere_wire,
    /// Of [`stick`] flags.
    bone_stick,
    bone_degrees_of_freedom,
    bone_degrees_of_freedom_wire,
    quad_wire,
    quad_solid,
    plain_axes,
    single_arrow,
    cube,
    cube_solid,
    circle,
    empty_sphere,
    empty_cone,
    cylinder,
    capsule_body,
    capsule_cap,
    arrows,
    metaball_wire_circle,
    speaker,
    camera_distances,
    camera_frame,
    camera_tria_wire,
    camera_tria,
    camera_volume,
    camera_volume_wire,
    ground_line,
    image_quad,
    light_icon_outer_lines,
    light_icon_inner_lines,
    light_icon_sun_rays,
    light_point_lines,
    light_sun_lines,
    light_spot_lines,
    light_area_disk_lines,
    light_area_square_lines,
    light_spot_volume,
    field_force,
    field_wind,
    field_vortex,
    field_curve,
    field_sphere_limit,
    field_tube_limit,
    field_cone_limit,
    lightprobe_cube,
    lightprobe_planar,
    lightprobe_grid,
    grid,
}

fn v(pos: Float3, flag: u32) -> Vertex {
    Vertex { pos, vclass: flag }
}

/// `sinf(angle)`, `cosf(angle)`: the circle of the bones, which starts at the top.
fn circle_pt(angle: f32) -> Float2 {
    [angle.sin(), angle.cos()]
}

fn bone_envelope() -> Vec<Vertex> {
    const RES: usize = 24;
    let (lon_inc, lat_inc) = (2.0 * PI / RES as f32, PI / RES as f32);
    let co = |lat: f32, lon: f32| v([lat.sin() * lon.cos(), lat.sin() * lon.sin(), lat.cos()], vclass::NONE);
    let mut strip = Vec::new();
    // The bands are one strip, as in the original: the poles of neighbours meet.
    let mut lon = 0.0f32;
    for _ in 0..RES {
        let mut lat = 0.0f32;
        for _ in 0..RES {
            strip.extend([co(lat, lon), co(lat, lon + lon_inc)]);
            lat += lat_inc;
        }
        strip.extend([co(PI, lon), co(PI, lon + lon_inc)]);
        lon += lon_inc;
    }
    strip_to_tris(&strip)
}

fn bone_stick() -> Vec<Vertex> {
    use stick::{COL_BONE, COL_HEAD, COL_TAIL, COL_WIRE, POS_BONE, POS_HEAD, POS_TAIL};
    let bone = COL_BONE | POS_BONE;
    let (head, tail) = (bone | POS_HEAD | COL_HEAD, bone | POS_TAIL | COL_TAIL);
    let strip = [
        v([0.0, 1.0, 0.0], head | COL_WIRE),
        v([0.0, 1.0, 0.0], tail | COL_WIRE),
        v([0.0, 0.0, 0.0], head),
        v([0.0, 0.0, 0.0], tail),
        v([0.0, -1.0, 0.0], head | COL_WIRE),
        v([0.0, -1.0, 0.0], tail | COL_WIRE),
    ];
    let mut verts: Vec<Vertex> = strip.windows(3).flatten().copied().collect();
    const RES: usize = 12;
    let ring = ring(2.0, RES, false);
    for a in 0..RES {
        let ([x1, y1], [x2, y2]) = (at(&ring, a), at(&ring, a + 1));
        for flag in [POS_HEAD | COL_HEAD, POS_TAIL | COL_TAIL] {
            verts.extend([
                v([0.0, 0.0, 0.0], flag),
                v([x1, y1, 0.0], flag | COL_WIRE),
                v([x2, y2, 0.0], flag | COL_WIRE),
            ]);
        }
    }
    verts
}

fn bone_degrees_of_freedom() -> Vec<Vertex> {
    const RES: usize = 16;
    let mut verts = Vec::new();
    for quarter in 0..4 {
        let vert = |x: f32, y: f32| {
            let (x, y) = (if quarter % 2 == 0 { -x } else { x }, if quarter < 2 { -y } else { y });
            v([x, y, 0.0], vclass::NONE)
        };
        let mut prev_z = 0.0;
        for i in 1..RES {
            let z = (FRAC_PI_2 * i as f32 / (RES - 1) as f32).sin();
            let mut prev_x = 0.0;
            for j in 1..=RES - i {
                let x = (FRAC_PI_2 * j as f32 / (RES - 1) as f32).sin();
                if j == RES - i {
                    verts.extend([vert(prev_x, z), vert(prev_x, prev_z), vert(x, prev_z)]);
                } else {
                    verts.extend([vert(x, z), vert(x, prev_z), vert(prev_x, z)]);
                    verts.extend([vert(x, prev_z), vert(prev_x, prev_z), vert(prev_x, z)]);
                }
                prev_x = x;
            }
            prev_z = z;
        }
    }
    verts
}

fn single_arrow() -> Vec<Vertex> {
    let mut p: [Float3; 3] = [[0.0, 0.0, 1.0], [0.035, 0.035, 0.75], [-0.035, 0.035, 0.75]];
    let mut verts = Vec::new();
    for side in 0..4 {
        let [tip, a, b] = &mut p;
        if side % 2 == 1 {
            a[0] = -a[0];
            b[1] = -b[1];
        } else {
            a[1] = -a[1];
            b[0] = -b[0];
        }
        verts.extend([*tip, *a, *a, *b].map(|pos| v(pos, vclass::EMPTY_SCALED)));
    }
    verts.push(v([0.0, 0.0, 0.0], vclass::EMPTY_SCALED));
    verts.push(v([0.0, 0.0, 0.75], vclass::EMPTY_SCALED));
    verts
}

fn arrows() -> Vec<Vertex> {
    let x_name: &[Float2] = &[[0.9, 1.0], [-1.0, -1.0], [-0.9, 1.0], [1.0, -1.0]];
    let y_name: &[Float2] = &[[-1.0, 1.0], [0.0, -0.1], [1.0, 1.0], [0.0, -0.1], [0.0, -0.1], [0.0, -1.0]];
    let z_name: &[Float2] = &[
        [-0.95, 1.00],
        [0.95, 1.00],
        [0.95, 1.00],
        [0.95, 0.90],
        [0.95, 0.90],
        [-1.00, -0.90],
        [-1.00, -0.90],
        [-1.00, -1.00],
        [-1.00, -1.00],
        [1.00, -1.00],
    ];
    let names = [(x_name, [0.0215, 0.025]), (y_name, [0.0175, 0.025]), (z_name, [0.02, 0.025])];
    let marker: [Float2; 8] =
        [[-1.0, 0.0], [0.0, 1.0], [0.0, 1.0], [1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, -1.0], [-1.0, 0.0]];
    let mut verts = Vec::new();
    for (axis, (name, [sx, sy])) in names.into_iter().enumerate() {
        let flag = vclass::EMPTY_AXES | vclass::SCREENALIGNED;
        // The whole part is the axis, the rest how far past its end.
        let on_axis = axis as f32 + 1e-8;
        verts.push(v([0.0, 0.0, 0.0], vclass::NONE));
        verts.push(v([0.0, 0.0, on_axis], flag));
        const LAYERS: usize = 6;
        for j in 1..=LAYERS {
            let size = (4.0 * j as f32) / LAYERS as f32;
            verts.extend(marker.map(|[x, y]| v([x * 0.007 * size, y * 0.007 * size, on_axis], flag)));
        }
        let flag = flag | vclass::EMPTY_AXES_NAME;
        verts.extend(name.iter().map(|&[x, y]| v([x * sx * 4.0, y * sy * 4.0, on_axis + 0.25], flag)));
    }
    verts
}

fn speaker() -> Vec<Vertex> {
    const SEGMENTS: usize = 16;
    let (bottom_r, bottom_z, step_z) = (0.5, -0.125, 0.25);
    let diamond = ring(bottom_r, 4, false);
    let outer = ring(bottom_r, SEGMENTS, false);
    let inner: Vec<Float2> = outer.iter().map(|p| p.map(|c| c * 0.5)).collect();
    let mut verts = Vec::new();
    line_loop(&mut verts, &outer, bottom_z, vclass::NONE, false);
    for j in 1..3 {
        line_loop(&mut verts, &inner, step_z * j as f32 + bottom_z, vclass::NONE, false);
    }
    for [x, y] in diamond {
        let second = [x * 0.5, y * 0.5, bottom_z + step_z];
        let third = [x * 0.5, y * 0.5, bottom_z + step_z + step_z];
        verts.extend([[x, y, bottom_z], second, second, third].map(|p| v(p, vclass::NONE)));
    }
    verts
}

fn camera_distances() -> Vec<Vertex> {
    let diamond = ring(1.5, 5, false);
    let flag = vclass::CAMERA_DIST;
    let mut verts = vec![v([0.0, 0.0, 0.0], flag), v([0.0, 0.0, 1.0], flag)];
    line_loop(&mut verts, &diamond, 0.0, flag | vclass::SCREENSPACE, false);
    line_loop(&mut verts, &diamond, 1.0, flag | vclass::SCREENSPACE, false);
    // The cross at the focus distance.
    verts.extend([[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].map(|[x, y]| v([x, y, 2.0], flag)));
    verts
}

fn camera_frame() -> Vec<Vertex> {
    let rect = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
    let mut verts = Vec::new();
    line_loop(&mut verts, &rect, 1.0, vclass::CAMERA_FRAME, false);
    for [x, y] in rect {
        verts.extend([v([x, y, 1.0], vclass::CAMERA_FRAME), v([x, y, 0.0], vclass::CAMERA_FRAME)]);
    }
    verts
}

fn light_spot_lines() -> Vec<Vertex> {
    let circle = ring(1.0, CIRCLE_NSEGMENTS, false);
    let mut verts = Vec::new();
    // The light's size, its cone and where it starts to fade.
    line_loop(&mut verts, &circle, 0.0, vclass::SCREENALIGNED | vclass::LIGHT_AREA_SHAPE, false);
    line_loop(&mut verts, &circle, 0.0, vclass::LIGHT_SPOT_SHAPE, false);
    line_loop(&mut verts, &circle, 0.0, vclass::LIGHT_SPOT_SHAPE | vclass::LIGHT_SPOT_BLEND, false);
    for [x, y] in circle {
        verts.push(v([0.0, 0.0, 0.0], vclass::NONE));
        verts.push(v([x, y, -1.0], vclass::LIGHT_SPOT_SHAPE | vclass::LIGHT_SPOT_CONE));
    }
    direction_line(&mut verts, 'z');
    verts
}

/// The ends of tube and cone limits with four dashed lines between them.
fn field_limit(is_cone: bool) -> Vec<Vertex> {
    const STIPPLE: usize = 32;
    let circle = ring(1.0, 32, false);
    let mut verts = Vec::new();
    for i in 0..2 {
        line_loop(&mut verts, &circle, i as f32 * 2.0 - 1.0, vclass::EMPTY_SIZE, true);
    }
    for [x, y] in ring(1.0, 4, false) {
        for i in 0..STIPPLE {
            let z = (i as f32 / STIPPLE as f32) * 2.0 - 1.0;
            let wide = if is_cone { z } else { 1.0 };
            verts.push(v([y * wide, x * wide, z], vclass::EMPTY_SIZE));
        }
    }
    verts
}

const SIN_PI_3: f32 = 0.866_025_4;
const COS_PI_3: f32 = 0.5;

/// The outline of a cube seen from a corner, for the icons of light probes.
fn probe_hexagon() -> [Float2; 6] {
    [
        [0.0, 1.0],
        [SIN_PI_3, COS_PI_3],
        [SIN_PI_3, -COS_PI_3],
        [0.0, -1.0],
        [-SIN_PI_3, -COS_PI_3],
        [-SIN_PI_3, COS_PI_3],
    ]
    .map(|p| p.map(|c| c * 14.0))
}

fn lightprobe(is_grid: bool) -> Vec<Vertex> {
    let flag = vclass::SCREENSPACE;
    let points = probe_hexagon();
    let mut verts = Vec::new();
    line_loop(&mut verts, &points, 0.0, flag, false);
    if is_grid {
        // Lines across the middle of the faces.
        for i in 0..6 {
            let tr = at(&points, (i / 2) * 2 + 1).map(|c| c * -0.5);
            for end in [at(&points, i), at(&points, i + 1)] {
                verts.push(v([end[0] + tr[0], end[1] + tr[1], 0.0], flag));
            }
        }
    }
    for i in 0..3 {
        let [x, y] = at(&points, i * 2 + 1);
        verts.extend([v([x, y, 0.0], flag), v([0.0, 0.0, 0.0], flag)]);
    }
    for axis in ['z', 'Z', 'y', 'Y', 'x', 'X'] {
        direction_line(&mut verts, axis);
    }
    verts
}

/// The vertices of a shape: what it is made of, and whether of lines or triangles.
fn build(id: ShapeId) -> (PrimType, Vec<Vertex>) {
    use PrimType::{Lines, Tris};
    use ShapeId as S;
    let scaled = vclass::EMPTY_SCALED;
    let mut verts = Vec::new();
    match id {
        S::bone_envelope => (Tris, bone_envelope()),
        S::bone_sphere | S::bone_sphere_wire => {
            let mut fan = flat(&ring(0.05, 64, false), 0.0, scaled);
            fan.extend(fan.first().copied());
            if id == S::bone_sphere { (Tris, fan_to_tris(&fan)) } else { (Lines, strip_to_lines(&fan)) }
        }
        S::bone_stick => (Tris, bone_stick()),
        S::bone_degrees_of_freedom => (Tris, bone_degrees_of_freedom()),
        S::bone_degrees_of_freedom_wire => {
            let mut strip = flat(&ring(1.0, 64, false), 0.0, vclass::NONE);
            strip.extend(strip.first().copied());
            (Lines, strip_to_lines(&strip))
        }
        S::quad_wire => {
            line_loop(&mut verts, &[[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]], 0.0, scaled, false);
            (Lines, verts)
        }
        S::quad_solid => {
            (Tris, strip_to_tris(&flat(&[[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]], 0.0, scaled)))
        }
        S::plain_axes => {
            let ends = [
                [0.0, -1.0, 0.0],
                [0.0, 1.0, 0.0],
                [-1.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, -1.0],
                [0.0, 0.0, 1.0],
            ];
            (Lines, ends.map(|p| v(p, scaled)).to_vec())
        }
        S::single_arrow => (Lines, single_arrow()),
        S::cube => {
            let corner = |i: usize| {
                let [x, y, z] = at(&BONE_BOX_VERTS, i);
                v([x, y * 2.0 - 1.0, z], scaled)
            };
            (Lines, BONE_BOX_WIRE_LINES.map(corner).to_vec())
        }
        S::cube_solid => {
            // `GPU_batch_unit_cube`
            let corner = |i: &usize| {
                let [x, y, z] = at(&BONE_BOX_VERTS, *i);
                v([x, y * 2.0 - 1.0, z], vclass::NONE)
            };
            (Tris, BONE_BOX_SOLID_TRIS.iter().flatten().map(corner).collect())
        }
        S::circle => {
            let ring = ring(1.0, 64, false);
            for a in 0..=64 {
                for [x, z] in [at(&ring, a), at(&ring, a + 1)] {
                    verts.push(v([x, 0.0, z], scaled));
                }
            }
            (Lines, verts)
        }
        S::empty_sphere => (Lines, sphere_axes_circles(1.0, scaled, 32)),
        S::empty_cone => {
            let ring = ring(1.0, 8, false);
            for i in 0..8 {
                let ([x, z], [nx, nz]) = (at(&ring, i), at(&ring, i + 1));
                // To the tip, then along the base.
                verts.extend([[x, 0.0, z], [0.0, 2.0, 0.0], [x, 0.0, z], [nx, 0.0, nz]].map(|p| v(p, scaled)));
            }
            (Lines, verts)
        }
        S::cylinder => {
            let ring = ring(1.0, 12, false);
            line_loop(&mut verts, &ring, 1.0, scaled, false);
            line_loop(&mut verts, &ring, -1.0, scaled, false);
            for [x, y] in ring {
                verts.extend([v([x, y, 1.0], scaled), v([x, y, -1.0], scaled)]);
            }
            (Lines, verts)
        }
        S::capsule_body => {
            for [x, y] in ring(1.0, 4, false) {
                verts.extend([v([x, y, 1.0], vclass::NONE), v([x, y, 0.0], vclass::NONE)]);
            }
            (Lines, verts)
        }
        S::capsule_cap => {
            let ring = ring(1.0, 24, false);
            line_loop(&mut verts, &ring, 0.0, vclass::NONE, false);
            for i in 0..12 {
                let ([x, y], [nx, ny]) = (at(&ring, i), at(&ring, i + 1));
                verts.extend([[x, 0.0, y], [nx, 0.0, ny], [0.0, x, y], [0.0, nx, ny]].map(|p| v(p, vclass::NONE)));
            }
            (Lines, verts)
        }
        S::arrows => (Lines, arrows()),
        S::metaball_wire_circle => {
            let mut strip = flat(&ring(1.0, 64, false), 0.0, vclass::SCREENALIGNED);
            strip.extend(strip.first().copied());
            (Lines, strip_to_lines(&strip))
        }
        S::speaker => (Lines, speaker()),
        S::camera_distances => (Lines, camera_distances()),
        S::camera_frame => (Lines, camera_frame()),
        S::camera_tria_wire => {
            line_loop(&mut verts, &[[-1.0, 1.0], [1.0, 1.0], [0.0, 0.0]], 1.0, vclass::CAMERA_FRAME, false);
            (Lines, verts)
        }
        S::camera_tria => (Tris, flat(&[[-1.0, 1.0], [1.0, 1.0], [0.0, 0.0]], 1.0, vclass::CAMERA_FRAME)),
        S::camera_volume | S::camera_volume_wire => {
            let corner = |i: usize| {
                let [x, y, z] = at(&BONE_BOX_VERTS, i);
                v([z, x, y], vclass::CAMERA_FRAME | vclass::CAMERA_VOLUME)
            };
            if id == S::camera_volume {
                (Tris, BONE_BOX_SOLID_TRIS.iter().flatten().map(|i| corner(*i)).collect())
            } else {
                (Lines, BONE_BOX_WIRE_LINES.map(corner).to_vec())
            }
        }
        S::ground_line => {
            line_loop(&mut verts, &ring(1.35, DIAMOND_NSEGMENTS, false), 0.0, vclass::NONE, false);
            // The ground point, then the light.
            verts.extend([v([0.0, 0.0, 1.0], vclass::NONE), v([0.0, 0.0, 0.0], vclass::NONE)]);
            (Lines, verts)
        }
        S::image_quad => {
            (Tris, strip_to_tris(&flat(&[[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]], 0.75, vclass::NONE)))
        }
        S::light_icon_outer_lines => {
            line_loop(&mut verts, &ring(9.0 * 1.33, OUTER_NSEGMENTS * 2, false), 0.0, vclass::SCREENSPACE, true);
            (Lines, verts)
        }
        S::light_icon_inner_lines => {
            line_loop(&mut verts, &ring(9.0 * 0.3, DIAMOND_NSEGMENTS, false), 0.0, vclass::SCREENSPACE, false);
            line_loop(&mut verts, &ring(9.0, INNER_NSEGMENTS * 2, false), 0.0, vclass::SCREENSPACE, true);
            (Lines, verts)
        }
        S::light_icon_sun_rays => {
            for [x, y] in ring(9.0, 8, false) {
                verts.extend([1.6, 1.9, 2.2, 2.5].map(|s| v([x * s, y * s, 0.0], vclass::SCREENSPACE)));
            }
            (Lines, verts)
        }
        S::light_point_lines => {
            let flag = vclass::SCREENALIGNED | vclass::LIGHT_AREA_SHAPE;
            line_loop(&mut verts, &ring(1.0, CIRCLE_NSEGMENTS, false), 0.0, flag, false);
            (Lines, verts)
        }
        S::light_sun_lines => (Lines, vec![v([0.0, 0.0, 0.0], vclass::NONE), v([0.0, 0.0, -20.0], vclass::NONE)]),
        S::light_spot_lines => (Lines, light_spot_lines()),
        S::light_area_disk_lines => {
            line_loop(&mut verts, &ring(0.5, CIRCLE_NSEGMENTS, false), 0.0, vclass::LIGHT_AREA_SHAPE, false);
            direction_line(&mut verts, 'z');
            (Lines, verts)
        }
        S::light_area_square_lines => {
            let rect = [[-0.5, -0.5], [-0.5, 0.5], [0.5, 0.5], [0.5, -0.5]];
            line_loop(&mut verts, &rect, 0.0, vclass::LIGHT_AREA_SHAPE, false);
            direction_line(&mut verts, 'z');
            (Lines, verts)
        }
        S::light_spot_volume => {
            verts.push(v([0.0, 0.0, 0.0], vclass::NONE));
            for i in 0..=CIRCLE_NSEGMENTS {
                let angle = (2.0 * PI * i as f32) / CIRCLE_NSEGMENTS as f32;
                verts.push(v([(-angle).sin(), (-angle).cos(), -1.0], vclass::LIGHT_SPOT_SHAPE));
            }
            (Tris, fan_to_tris(&verts))
        }
        S::field_force => {
            let mut ring = ring(1.0, 32, false);
            let flag = vclass::EMPTY_SIZE | vclass::SCREENALIGNED;
            line_loop(&mut verts, &ring, 0.0, flag, false);
            for scale in [2.0, 0.75] {
                ring.iter_mut().flatten().for_each(|c| *c *= scale);
                line_loop(&mut verts, &ring, 0.0, flag, false);
            }
            (Lines, verts)
        }
        S::field_wind => {
            let ring = ring(1.0, 32, false);
            for i in 0..4 {
                line_loop(&mut verts, &ring, 0.05 * i as f32, vclass::EMPTY_SIZE, false);
            }
            (Lines, verts)
        }
        S::field_vortex => {
            const SPIRAL: usize = 32;
            let ring = ring(1.0, SPIRAL, false);
            let strip: Vec<Vertex> = (0..=SPIRAL * 2)
                .map(|i| {
                    let r = (i as f32 - SPIRAL as f32) / SPIRAL as f32;
                    let [x, y] = at(&ring, SPIRAL.abs_diff(i));
                    v([y * r, x * r, 0.0], vclass::EMPTY_SIZE)
                })
                .collect();
            (Lines, strip_to_lines(&strip))
        }
        S::field_curve => {
            let flag = vclass::EMPTY_SIZE | vclass::SCREENALIGNED;
            line_loop(&mut verts, &ring(1.0, 32, false), 0.0, flag, false);
            (Lines, verts)
        }
        S::field_sphere_limit => {
            let flag = vclass::EMPTY_SIZE | vclass::SCREENALIGNED;
            line_loop(&mut verts, &ring(1.0, 64, false), 0.0, flag, true);
            (Lines, verts)
        }
        S::field_tube_limit => (Lines, field_limit(false)),
        S::field_cone_limit => (Lines, field_limit(true)),
        S::lightprobe_cube => (Lines, lightprobe(false)),
        S::lightprobe_planar => {
            let rhombus = [[0.0, 0.5], [SIN_PI_3, 0.0], [0.0, -0.5], [-SIN_PI_3, 0.0]].map(|p| p.map(|c| c * 20.0));
            line_loop(&mut verts, &rhombus, 0.0, vclass::SCREENSPACE, false);
            (Lines, verts)
        }
        S::lightprobe_grid => (Lines, lightprobe(true)),
        S::grid => {
            const RES: usize = 8;
            let step = |i: usize| -1.0 + (i * 2) as f32 / RES as f32;
            for x in 0..RES {
                for y in 0..RES {
                    let corner = |dx: usize, dy: usize| v([step(x + dx), step(y + dy), 0.0], vclass::NONE);
                    verts.extend([corner(0, 0), corner(1, 0), corner(0, 1)]);
                    verts.extend([corner(0, 1), corner(1, 0), corner(1, 1)]);
                }
            }
            (Tris, verts)
        }
    }
}

/// Solid bones: a vertex per corner with its face's normal.
fn shaded(verts: &[Float3], tris: &[[usize; 3]], normals: &[Float3]) -> Vec<VertShaded> {
    let corner = |(i, n): (&usize, Float3)| VertShaded { pos: at(verts, *i), vclass: vclass::NONE, nor: n, _pad: 0.0 };
    tris.iter().zip(normals).flat_map(|(t, n)| t.iter().map(move |i| (i, *n))).map(corner).collect()
}

/// The outline of an envelope bone's circle, as lines between points that know their neighbours.
fn envelope_wire() -> Vec<VertexTriple> {
    const RES: i32 = 64;
    let pt = |a: i32| circle_pt((2.0 * PI * a as f32) / RES as f32);
    let strip: Vec<VertexTriple> =
        (0..=RES).map(|a| VertexTriple { pos0: pt(a - 2), pos1: pt(a - 1), pos2: pt(a), _pad: [0.0; 2] }).collect();
    strip_to_lines(&strip)
}

/// The colours of the 3D cursor's lines: each axis towards its positive and its negative side, and
/// the colour between. Display values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CursorColors {
    pub positive: [Float3; 3],
    pub negative: [Float3; 3],
    pub inner: Float3,
}

fn cursor_lines(colors: &CursorColors) -> Vec<VertexWithColor> {
    let (outer_limit, color_limit, inner_limit) = (1.0, 0.85, 0.25);
    let mut verts = Vec::new();
    for (i, (positive, negative)) in colors.positive.iter().zip(&colors.negative).enumerate() {
        for (side, color) in [(1.0, positive), (-1.0, negative)] {
            for (along, [r, g, b]) in
                [(outer_limit, *color), (color_limit, *color), (color_limit, colors.inner), (inner_limit, colors.inner)]
            {
                let mut pos = [0.0; 3];
                if let Some(c) = pos.get_mut(i) {
                    *c = along * side;
                }
                verts.push(VertexWithColor { pos, _pad: 0.0, color: [r, g, b, 1.0] });
            }
        }
    }
    verts
}

fn cursor_circle() -> Vec<VertexWithColor> {
    const SEGMENTS: usize = 12;
    let strip: Vec<VertexWithColor> = (0..=SEGMENTS)
        .map(|i| {
            let angle = 2.0 * PI * (i as f32 / SEGMENTS as f32);
            let color = if i % 2 == 0 { [1.0; 4] } else { [1.0, 0.0, 0.0, 1.0] };
            VertexWithColor { pos: [0.5 * angle.cos(), 0.5 * angle.sin(), 0.0], _pad: 0.0, color }
        })
        .collect();
    strip_to_lines(&strip)
}

impl ShapeCache {
    /// Makes all shapes. `None` never happens: every shape of the list is built.
    #[must_use]
    pub fn new(device: &wgpu::Device, cursor: &CursorColors) -> Option<Self> {
        let mut plain = Pool::new();
        for id in ShapeId::ALL {
            let (prim, verts) = build(*id);
            plain.add(prim, verts);
        }
        let plain = plain.upload(device, "overlay shapes");

        let mut solid = Pool::new();
        solid.add(PrimType::Tris, shaded(&BONE_BOX_VERTS, &BONE_BOX_SOLID_TRIS, &BONE_BOX_SOLID_NORMALS));
        solid.add(
            PrimType::Tris,
            shaded(&BONE_OCTAHEDRAL_VERTS, &BONE_OCTAHEDRAL_SOLID_TRIS, &BONE_OCTAHEDRAL_SOLID_NORMALS),
        );
        solid.add(PrimType::Tris, sphere());
        let solid = solid.upload(device, "overlay solid shapes");
        let [bone_box, bone_octahedron, sphere_low_detail] = solid.as_slice() else { return None };

        // Outlines of the solid bones: their corners again, by number.
        let adjacency = |solid: &Batch, lines: &[[u32; 4]]| {
            let index: Vec<u32> = lines.iter().flatten().map(|i| i + solid.first).collect();
            let elem = gpu::uploads::buffer_init(
                device,
                &wgpu::util::BufferInitDescriptor {
                    label: Some("overlay bone edges"),
                    contents: bytemuck::cast_slice(&index),
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDEX,
                },
            );
            let buffers: Arc<BatchBuffers> = BatchBuffers::new(solid.buffers.verts.clone(), Some(elem));
            Batch::new(PrimType::LinesAdjacency, buffers, 0, index.len() as u32)
        };
        let box_wire = adjacency(bone_box, &BONE_BOX_WIRE_LINES_ADJACENCY);
        let octahedron_wire = adjacency(bone_octahedron, &BONE_OCTAHEDRAL_WIRE_LINES_ADJACENCY);

        let mut envelope = Pool::new();
        envelope.add(PrimType::Lines, envelope_wire());
        let envelope = envelope.upload(device, "overlay envelope outline");
        let mut coloured = Pool::new();
        coloured.add(PrimType::Lines, cursor_circle());
        coloured.add(PrimType::Lines, cursor_lines(cursor));
        let coloured = coloured.upload(device, "overlay cursor");
        let ([envelope_wire], [circle, lines]) = (envelope.as_slice(), coloured.as_slice()) else { return None };
        Self::from_batches(
            &plain,
            bone_box.clone(),
            bone_octahedron.clone(),
            sphere_low_detail.clone(),
            box_wire,
            octahedron_wire,
            envelope_wire.clone(),
            circle.clone(),
            lines.clone(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_is_whole_lines_or_triangles() {
        for id in ShapeId::ALL {
            let (prim, verts) = build(*id);
            let n = if prim == PrimType::Lines { 2 } else { 3 };
            assert!(!verts.is_empty() && verts.len().is_multiple_of(n), "{id:?}: {} vertices", verts.len());
            assert!(verts.iter().flat_map(|v| v.pos).all(f32::is_finite), "{id:?}");
        }
    }

    #[test]
    fn shapes_of_a_pool_start_at_whole_lines_and_triangles() {
        let mut pool = Pool::new();
        pool.add(PrimType::Tris, vec![1u32; 3]);
        pool.add(PrimType::Lines, vec![2; 2]);
        pool.add(PrimType::Tris, vec![3; 3]);
        assert_eq!(pool.ranges, [(PrimType::Tris, 0, 3), (PrimType::Lines, 6, 2), (PrimType::Tris, 12, 3)]);
        assert_eq!(pool.verts[12..], [3, 3, 3]);
    }

    #[test]
    fn strips_and_fans_fall_apart_into_whole_parts() {
        assert_eq!(strip_to_lines(&[1, 2, 3]), [1, 2, 2, 3]);
        assert_eq!(strip_to_tris(&[1, 2, 3, 4]), [1, 2, 3, 3, 2, 4]);
        assert_eq!(fan_to_tris(&[0, 1, 2, 3]), [0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn adjacency_names_corners_of_the_solid() {
        let solid = shaded(&BONE_OCTAHEDRAL_VERTS, &BONE_OCTAHEDRAL_SOLID_TRIS, &BONE_OCTAHEDRAL_SOLID_NORMALS);
        assert_eq!(solid.len(), 24);
        assert!(BONE_OCTAHEDRAL_WIRE_LINES_ADJACENCY.iter().flatten().all(|i| (*i as usize) < solid.len()));
        assert!(BONE_BOX_WIRE_LINES_ADJACENCY.iter().flatten().all(|i| *i < 36));
    }
}
