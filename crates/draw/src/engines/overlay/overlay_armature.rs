// SPDX-FileCopyrightText: 2019-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_armature.cc, overlay_armature.hh and the
// bones of overlay_private.hh (v5.3.1).

//! Armatures: bones as octahedra, sticks, boxes, envelopes, lines or other objects' shapes; the
//! lines between them, their axes and the limits of their rotation.
//!
//! Waiting: names as text, bones locked while painting weights, curves as shapes of bones, and
//! picking.

use super::overlay_bone::{
    ArmatureData, Bone, BoneColor, CustomShape, CustomShapeKind, PoseBone, WireColor, armature_flag, bone_draw_type,
    bone_flag, const_flag, ik_flag,
};
use super::overlay_object::empty_type;
use super::overlay_private::{
    ExtraInstanceBuf, PrimitiveBuf, Resources, ShapeInstanceBuf, State, overlay_flag, view_flag,
};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::{ExtraInstanceData, ThemeColors, linear};
use crate::engines::workbench::WorkbenchScene;
use crate::intern::draw_cache_extract::MeshBatchCache;
use crate::intern::draw_context::{ObjectRef, draw_type, object_mode};
use crate::intern::draw_pass::{Pass, SubPassId};
use crate::intern::draw_state::DrawState;
use blenlib::Float4x4;
use bytemuck::{Pod, Zeroable};
use dna::bTheme;
use gpu::{Batch, Context};

/// Size of the ends of bones (`PT_DEFAULT_RAD`).
const PT_DEFAULT_RAD: f32 = 0.05;
const WIRE_WIDTH_COMPRESSION: f32 = 16.0;
const NO_COLOR: [f32; 4] = [0.0; 4];

/// `BoneInstanceData`: a place, with two colours in the matrix's last row.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct BoneInstanceData(pub [[f32; 4]; 4]);

impl BoneInstanceData {
    #[must_use]
    pub fn new(mat: &Float4x4, bone_color: [f32; 4], hint_color: [f32; 4]) -> Self {
        // The second can be up to 2, which the width of wires needs.
        let encode = |a: f32, b: f32| {
            let (a, b) = ((a.clamp(0.0, 1.0) * 255.0) as i32, (b.clamp(0.0, 2.0) * 255.0) as i32);
            (a | b << 8) as f32
        };
        let mut m = mat.0;
        let [hr, hg, hb, ha] = hint_color;
        let [r, g, b, a] = bone_color;
        for (column, v) in m.iter_mut().zip([encode(hr, hg), encode(hb, ha), encode(r, g), encode(b, a)]) {
            column[3] = v;
        }
        Self(m)
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct BoneEnvelopeData {
    pub head_sphere: [f32; 4],
    pub tail_sphere: [f32; 4],
    pub bone_color_and_wire_width: [f32; 4],
    pub state_color: [f32; 4],
    pub x_axis: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct BoneStickData {
    pub bone_start: [f32; 4],
    pub bone_end: [f32; 4],
    pub wire_color: [f32; 4],
    pub bone_color: [f32; 4],
    pub head_color: [f32; 4],
    pub tail_color: [f32; 4],
}

/// `eArmatureDrawMode`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawMode {
    Object,
    Pose,
    Edit,
}

type BoneBuf = ShapeInstanceBuf<BoneInstanceData>;
type EnvelopeBuf = ShapeInstanceBuf<BoneEnvelopeData>;

/// `BoneBuffers`: what is drawn solid, or so that one can see through it.
#[derive(Debug)]
struct BoneBuffers {
    bbones_fill: BoneBuf,
    bbones_outline: BoneBuf,
    octahedral_fill: BoneBuf,
    octahedral_outline: BoneBuf,
    sphere_fill: BoneBuf,
    sphere_outline: BoneBuf,
    envelope_fill: EnvelopeBuf,
    envelope_outline: EnvelopeBuf,
    envelope_distance: EnvelopeBuf,
    stick: ShapeInstanceBuf<BoneStickData>,
    wire: PrimitiveBuf,
    arrows: ExtraInstanceBuf,
    dof_fill: ExtraInstanceBuf,
    dof_wire: ExtraInstanceBuf,
    relations: PrimitiveBuf,
    /// Shapes of other objects, each with where it is drawn: surfaces, their outlines, and lines.
    custom_fill: Vec<(Batch, BoneBuf)>,
    custom_outline: Vec<(Batch, BoneBuf)>,
    custom_wire: Vec<(Batch, BoneBuf)>,
    /// Lines of empties, by their kind.
    empty_wire: Vec<(i64, BoneBuf)>,
}

impl Default for BoneBuffers {
    fn default() -> Self {
        Self {
            bbones_fill: ShapeInstanceBuf::new("bbones_fill_buf"),
            bbones_outline: ShapeInstanceBuf::new("bbones_outline_buf"),
            octahedral_fill: ShapeInstanceBuf::new("octahedral_fill_buf"),
            octahedral_outline: ShapeInstanceBuf::new("octahedral_outline_buf"),
            sphere_fill: ShapeInstanceBuf::new("sphere_fill_buf"),
            sphere_outline: ShapeInstanceBuf::new("sphere_outline_buf"),
            envelope_fill: ShapeInstanceBuf::new("envelope_fill_buf"),
            envelope_outline: ShapeInstanceBuf::new("envelope_outline_buf"),
            envelope_distance: ShapeInstanceBuf::new("envelope_distance_buf"),
            stick: ShapeInstanceBuf::new("stick_buf"),
            wire: PrimitiveBuf::lines("wire_buf"),
            arrows: ShapeInstanceBuf::new("arrows_buf"),
            dof_fill: ShapeInstanceBuf::new("degrees_of_freedom_fill_buf"),
            dof_wire: ShapeInstanceBuf::new("degrees_of_freedom_wire_buf"),
            relations: PrimitiveBuf::lines("relations_buf"),
            custom_fill: Vec::new(),
            custom_outline: Vec::new(),
            custom_wire: Vec::new(),
            empty_wire: Vec::new(),
        }
    }
}

impl BoneBuffers {
    fn clear(&mut self) {
        for buf in [
            &mut self.bbones_fill,
            &mut self.bbones_outline,
            &mut self.octahedral_fill,
            &mut self.octahedral_outline,
            &mut self.sphere_fill,
            &mut self.sphere_outline,
        ] {
            buf.clear();
        }
        for buf in [&mut self.envelope_fill, &mut self.envelope_outline, &mut self.envelope_distance] {
            buf.clear();
        }
        for buf in [&mut self.arrows, &mut self.dof_fill, &mut self.dof_wire] {
            buf.clear();
        }
        self.stick.clear();
        self.wire.clear();
        self.relations.clear();
        self.custom_fill.clear();
        self.custom_outline.clear();
        self.custom_wire.clear();
        self.empty_wire.clear();
    }
}

/// Adds a bone to those with the same shape.
fn append_custom(list: &mut Vec<(Batch, BoneBuf)>, shape: &Batch, data: BoneInstanceData) {
    if let Some((_, buf)) = list.iter_mut().find(|(b, _)| b.id() == shape.id()) {
        buf.append(data);
        return;
    }
    let mut buf = ShapeInstanceBuf::new("CustomBone");
    buf.append(data);
    list.push((shape.clone(), buf));
}

#[derive(Debug)]
pub struct Armatures {
    pub ps: Pass,
    enabled: bool,
    draw_transparent: bool,
    show_relations: bool,
    show_outline: bool,
    opaque: BoneBuffers,
    transparent: BoneBuffers,
}

impl Default for Armatures {
    fn default() -> Self {
        Self {
            ps: Pass::simple("Armature"),
            enabled: false,
            draw_transparent: false,
            show_relations: false,
            show_outline: false,
            opaque: BoneBuffers::default(),
            transparent: BoneBuffers::default(),
        }
    }
}

/// `DrawContext`: how the bones of one armature are drawn.
struct DrawContext<'a> {
    ob: Float4x4,
    armature: &'a ArmatureData,
    mode: DrawMode,
    theme: &'a ThemeColors,
    raw_theme: &'a bTheme,
    buf: &'a mut BoneBuffers,
    /// The one colour of armatures in object mode, and how wide their lines are.
    const_color: Option<[f32; 4]>,
    const_wire: f32,
    do_relations: bool,
    is_filled: bool,
    /// The colours of the bone being drawn, if it has its own.
    bcolor: Option<WireColor>,
}

fn with_alpha(color: [f32; 4], alpha: f32) -> [f32; 4] {
    let [r, g, b, _] = color;
    [r, g, b, alpha]
}

fn mix4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let mut out = a;
    for (o, b) in out.iter_mut().zip(b) {
        *o = (1.0 - t) * *o + t * b;
    }
    out
}

fn xyz(v: [f32; 4]) -> [f32; 3] {
    let [x, y, z, _] = v;
    [x, y, z]
}

/// `use_bone_color`
fn own_color(color: [u8; 4], shade: i32) -> [f32; 4] {
    let shaded = color.map(|c| (i32::from(c) + shade).clamp(0, 255) as f32 / 255.0);
    linear(with_alpha(shaded, 1.0))
}

/// `bone_hint_color_shade`: much darker, for the side of a bone that is not lit.
fn hint_shade(color: [f32; 4]) -> [f32; 4] {
    with_alpha(color.map(|c| c * c * 0.1), 1.0)
}

impl DrawContext<'_> {
    /// `set_ctx_bcolor`
    fn set_bcolor(&mut self, bone: &Bone) {
        let has_colors = self.const_color.is_none() && self.armature.flag & armature_flag::COL_CUSTOM != 0;
        self.bcolor = match bone.color {
            BoneColor::Custom(c) if has_colors => Some(c),
            BoneColor::Theme(n) if has_colors => self.raw_theme.tarm.get(n.wrapping_sub(1)).map(|c| WireColor {
                solid: c.solid,
                select: c.select,
                active: c.active,
                constraints: c.flag & 1 != 0,
            }),
            _ => None,
        };
    }

    /// `get_pchan_color_wire`
    fn state_color(&self, flag: i64) -> [f32; 4] {
        let is_active = flag & bone_flag::DRAW_ACTIVE != 0;
        let is_selected = flag & bone_flag::SELECTED != 0;
        if let Some(c) = self.bcolor {
            return match (is_active, is_selected) {
                (true, true) => own_color(c.active, 0),
                (true, false) => own_color(c.active, -80),
                (false, true) => own_color(c.select, 0),
                (false, false) => own_color(c.solid, -50),
            };
        }
        let t = self.theme;
        let (edit, pose) = match (is_active, is_selected) {
            (true, true) => (t.bone_active, t.bone_pose_active),
            (true, false) => (t.bone_active_unsel, t.bone_pose_active_unsel),
            (false, true) => (t.bone_select, t.bone_pose),
            (false, false) => (t.wire_edit, t.wire),
        };
        if self.mode == DrawMode::Edit { edit } else { pose }
    }

    /// `get_bone_solid_color`
    fn solid_color(&self) -> [f32; 4] {
        self.bcolor.map_or(self.theme.bone_solid, |c| own_color(c.solid, 0))
    }

    /// `get_bone_solid_with_consts_color`: half the colour of its constraints.
    fn solid_color_with_constraints(&self, bone: &Bone) -> [f32; 4] {
        let solid = self.solid_color();
        let t = self.theme;
        let colors = [
            (const_flag::HAS_NO_TARGET, t.bone_pose_no_target),
            (const_flag::HAS_IK, t.bone_pose_ik),
            (const_flag::HAS_SPLINEIK, t.bone_pose_spline_ik),
            (const_flag::HAS_CONST, t.bone_pose_constraint),
        ];
        let constflag = bone.pose.as_ref().map_or(0, |p| p.constflag);
        match colors.iter().find(|(flag, _)| constflag & flag != 0) {
            Some((_, color)) if self.mode == DrawMode::Pose && self.bcolor.is_none_or(|c| c.constraints) => {
                mix4(solid, *color, 0.5)
            }
            _ => solid,
        }
    }

    /// `get_bone_wire_thickness`
    fn wire_thickness(&self, flag: i64) -> f32 {
        if self.const_color.is_some() {
            self.const_wire
        } else if flag & (bone_flag::DRAW_ACTIVE | bone_flag::SELECTED) != 0 {
            2.0
        } else {
            1.0
        }
    }

    /// `get_bone_wire_color`, with the width for opacity.
    fn wire_color(&self, flag: i64) -> [f32; 4] {
        with_alpha(self.const_color.unwrap_or_else(|| self.state_color(flag)), self.wire_thickness(flag))
    }

    /// The dark side of something in this colour (`get_bone_hint_color`).
    fn hint_color(&self, color: [f32; 4]) -> [f32; 4] {
        hint_shade(if self.const_color.is_some() { self.theme.bone_solid } else { color })
    }

    /// `drw_shgroup_bone_sphere`, in the world.
    fn sphere(&mut self, mat: &Float4x4, color: [f32; 4], hint: [f32; 4], outline: [f32; 4]) {
        if self.is_filled {
            self.buf.sphere_fill.append(BoneInstanceData::new(mat, color, hint));
        }
        if outline[3] > 0.0 {
            self.buf.sphere_outline.append(BoneInstanceData::new(mat, outline, NO_COLOR));
        }
    }

    /// The spheres at a bone's ends in the world, and the tip of its x axis.
    fn spheres(&self, mat: &Float4x4, rad_head: f32, rad_tail: f32) -> ([f32; 4], [f32; 4], [f32; 3]) {
        let m = self.ob.mul(mat);
        let scale = self.ob.to_3x3().to_scale();
        let at = |p: [f32; 3], r: f32| {
            let [x, y, z] = m.transform_point(p);
            [x, y, z, r * scale]
        };
        (at([0.0; 3], rad_head), at([0.0, 1.0, 0.0], rad_tail), m.transform_point([1.0, 0.0, 0.0]))
    }

    /// `drw_shgroup_bone_envelope`. A radius below zero leaves that end out.
    fn envelope(&mut self, mat: &Float4x4, colors: [[f32; 4]; 3], rad_head: f32, rad_tail: f32) {
        let [color, hint, outline] = colors;
        let (head, tail, [x, y, z]) = self.spheres(mat, rad_head, rad_tail);
        let ball = |s: [f32; 4]| Float4x4::from_scale([s[3] / PT_DEFAULT_RAD; 3]).with_location(xyz(s));
        if head[3] < 0.0 || tail[3] < 0.0 {
            self.sphere(&ball(if head[3] < 0.0 { tail } else { head }), color, hint, outline);
            return;
        }
        let len = blenlib::len_v3(blenlib::sub_v3(xyz(tail), xyz(head)));
        let (fac_head, fac_tail) = ((len - head[3]) / len, (len - tail[3]) / len);
        if len > (tail[3] + head[3]) + 1e-8 {
            // Only what is between the ends, whose spheres are drawn on their own.
            let data = BoneEnvelopeData {
                head_sphere: mix4(tail, head, fac_head),
                tail_sphere: mix4(head, tail, fac_tail),
                bone_color_and_wire_width: with_alpha(color, 0.0),
                state_color: with_alpha(hint, 0.0),
                // The original gives the point itself here, and for the distance its direction.
                x_axis: [x, y, z, 0.0],
            };
            if self.is_filled {
                self.buf.envelope_fill.append(data);
            }
            if outline[3] > 0.0 {
                let data = BoneEnvelopeData { bone_color_and_wire_width: outline, state_color: NO_COLOR, ..data };
                self.buf.envelope_outline.append(data);
            }
        } else {
            // The ends touch: one sphere between them.
            let fac = fac_head.max(1.0 - fac_tail).clamp(0.0, 1.0);
            self.sphere(&ball(mix4(tail, head, fac)), color, hint, outline);
        }
    }

    /// `drw_shgroup_bone_envelope_distance`
    fn envelope_distance(&mut self, mat: &Float4x4, rad_head: f32, rad_tail: f32, distance: f32) {
        if self.mode == DrawMode::Object {
            return;
        }
        let (head, tail, x_tip) = self.spheres(mat, rad_head + distance, rad_tail + distance);
        let [x, y, z] = blenlib::sub_v3(x_tip, xyz(head));
        self.buf.envelope_distance.append(BoneEnvelopeData {
            head_sphere: head,
            tail_sphere: tail,
            bone_color_and_wire_width: NO_COLOR,
            state_color: NO_COLOR,
            x_axis: [x, y, z, 0.0],
        });
    }

    /// `draw_points`: the ends of a bone.
    fn points(&mut self, bone: &Bone, flag: i64, mat: &Float4x4, solid: [f32; 4]) {
        let base = self.const_color.unwrap_or(self.theme.vert);
        let (mut root, mut tip) = (base, base);
        match self.mode {
            DrawMode::Edit => {
                if bone.flag & bone_flag::ROOTSEL != 0 {
                    root = self.theme.vert_select;
                }
                if bone.flag & bone_flag::TIPSEL != 0 {
                    tip = self.theme.vert_select;
                }
            }
            DrawMode::Pose => (root, tip) = (self.wire_color(flag), self.wire_color(flag)),
            DrawMode::Object => {}
        }
        let width = self.wire_thickness(flag);
        let (root, tip) = (with_alpha(root, width), with_alpha(tip, width));
        let (root, tip) = ([solid, self.hint_color(root), root], [solid, self.hint_color(tip), tip]);
        // The original looks at the armature's kind of drawing here, not at the bone's own.
        let is_envelope = self.armature.drawtype == bone_draw_type::ENVELOPE;
        const IGNORE: f32 = -1.0;
        if bone.parent.is_none() || flag & bone_flag::CONNECTED == 0 {
            if is_envelope {
                self.envelope(mat, root, bone.rad_head, IGNORE);
            } else {
                let [color, hint, outline] = root;
                self.sphere(&self.ob.mul(mat), color, hint, outline);
            }
        }
        if is_envelope {
            self.envelope(mat, tip, IGNORE, bone.rad_tail);
        } else {
            let [color, hint, outline] = tip;
            self.sphere(&self.ob.mul(&mat.translated([0.0, 1.0, 0.0])), color, hint, outline);
        }
    }

    /// `bone_draw_octa`
    fn octahedron(&mut self, bone: &Bone, flag: i64, mat: &Float4x4) {
        let solid = self.solid_color_with_constraints(bone);
        let wire = self.wire_color(flag);
        let m = self.ob.mul(mat);
        if self.is_filled {
            self.buf.octahedral_fill.append(BoneInstanceData::new(&m, solid, self.hint_color(wire)));
        }
        if wire[3] > 0.0 {
            self.buf.octahedral_outline.append(BoneInstanceData::new(&m, wire, NO_COLOR));
        }
        self.points(bone, flag, mat, solid);
    }

    /// `bone_draw_line`
    fn stick(&mut self, bone: &Bone, flag: i64, mat: &Float4x4) {
        let solid = self.solid_color_with_constraints(bone);
        let m = self.ob.mul(mat);
        let at = |p: [f32; 3]| {
            let [x, y, z] = m.transform_point(p);
            [x, y, z, 0.0]
        };
        let mut data = BoneStickData {
            bone_start: at([0.0; 3]),
            bone_end: at([0.0, 1.0, 0.0]),
            wire_color: self.wire_color(flag),
            bone_color: solid,
            head_color: NO_COLOR,
            tail_color: solid,
        };
        if let Some(color) = self.const_color {
            data.wire_color = NO_COLOR;
            (data.bone_color, data.head_color, data.tail_color) = (color, color, color);
        } else {
            let picked = |end: i64| self.mode == DrawMode::Edit && bone.flag & end != 0;
            if picked(bone_flag::TIPSEL) {
                data.tail_color = self.theme.vert_select;
            }
            if bone.parent.is_none() || flag & bone_flag::CONNECTED == 0 {
                data.head_color = if picked(bone_flag::ROOTSEL) { self.theme.vert_select } else { solid };
            }
        }
        self.buf.stick.append(data);
    }

    /// The boxes a bendy bone is made of (`draw_bone_update_disp_matrix_bbone`), in the world.
    fn bbone_matrices(&self, bone: &Bone) -> Vec<Float4x4> {
        let length = bone.length / bone.segments as f32;
        let [x, z] = bone.width;
        let size = Float4x4::from_scale([x, length, z]);
        let segment = |i: usize| bone.mat.translated([0.0, length * i as f32, 0.0]).mul(&size);
        (0..bone.segments).map(|i| self.ob.mul(&segment(i))).collect()
    }

    /// `bone_draw_b_bone`
    fn box_bone(&mut self, bone: &Bone, flag: i64, mat: &Float4x4) {
        let solid = self.solid_color_with_constraints(bone);
        let wire = self.wire_color(flag);
        let hint = self.hint_color(wire);
        for m in self.bbone_matrices(bone) {
            if self.is_filled {
                self.buf.bbones_fill.append(BoneInstanceData::new(&m, solid, hint));
            }
            if wire[3] > 0.0 {
                self.buf.bbones_outline.append(BoneInstanceData::new(&m, wire, NO_COLOR));
            }
        }
        if self.mode == DrawMode::Edit {
            self.points(bone, flag, mat, solid);
        }
    }

    /// `bone_draw_envelope`
    fn envelope_bone(&mut self, bone: &Bone, flag: i64, mat: &Float4x4) {
        let solid = self.solid_color_with_constraints(bone);
        let wire = self.wire_color(flag);
        let parent = bone.parent.filter(|_| flag & bone_flag::CONNECTED != 0);
        let rad_head = parent.and_then(|p| self.armature.bones.get(p)).map_or(bone.rad_head, |p| p.rad_tail);
        let ends = if self.mode == DrawMode::Edit { bone_flag::ROOTSEL | bone_flag::TIPSEL } else { 0 };
        if flag & bone_flag::NO_DEFORM == 0 && flag & (bone_flag::SELECTED | ends) != 0 {
            self.envelope_distance(mat, rad_head, bone.rad_tail, bone.dist);
        }
        self.envelope(mat, [solid, self.hint_color(wire), wire], rad_head, bone.rad_tail);
        self.points(bone, flag, mat, solid);
    }

    /// `bone_draw_wire`
    fn wire_bone(&mut self, bone: &Bone, flag: i64, mat: &Float4x4) {
        let wire = self.wire_color(flag);
        for m in self.bbone_matrices(bone) {
            self.buf.wire.line(m.transform_point([0.0; 3]), m.transform_point([0.0, 1.0, 0.0]), wire);
        }
        if self.mode == DrawMode::Edit {
            let solid = self.solid_color_with_constraints(bone);
            self.points(bone, flag, mat, solid);
        }
    }

    /// `bone_draw_custom_shape`
    fn custom_shape(&mut self, flag: i64, shape: &CustomShape, mesh: Option<&MeshBatchCache>) {
        let wire = self.wire_color(flag);
        let m = self.ob.mul(&shape.mat);
        let wide = with_alpha(wire, shape.wire_width / WIRE_WIDTH_COMPRESSION);
        match shape.kind {
            CustomShapeKind::Empty { drawtype, drawsize } => {
                let m = m.mul(&Float4x4::from_scale([drawsize; 3]));
                let data = BoneInstanceData::new(&m, wide, with_alpha(wire, 1.0));
                if let Some((_, buf)) = self.buf.empty_wire.iter_mut().find(|(kind, _)| *kind == drawtype) {
                    buf.append(data);
                } else {
                    let mut buf = ShapeInstanceBuf::new("CustomBoneEmpty");
                    buf.append(data);
                    self.buf.empty_wire.push((drawtype, buf));
                }
            }
            CustomShapeKind::Mesh(_) => {
                let Some(mesh) = mesh else { return };
                let lines = BoneInstanceData::new(&m, wide, wire);
                if let Some(loose) = &mesh.loose_edges {
                    append_custom(&mut self.buf.custom_wire, loose, lines);
                }
                if flag & bone_flag::DRAWWIRE != 0 {
                    if let Some(wires) = &mesh.wires {
                        append_custom(&mut self.buf.custom_wire, wires, lines);
                    }
                    return;
                }
                if let Some(surface) = mesh.surface.as_ref().filter(|_| self.is_filled) {
                    let data = BoneInstanceData::new(&m, self.solid_color(), self.hint_color(wire));
                    append_custom(&mut self.buf.custom_fill, surface, data);
                }
                if let Some(edges) = &mesh.edge_detection {
                    append_custom(&mut self.buf.custom_outline, edges, BoneInstanceData::new(&m, wire, NO_COLOR));
                }
            }
        }
    }

    /// `draw_axes`
    fn axes(&mut self, bone: &Bone, flag: i64, mat: &Float4x4) {
        // How much of the colour the axes have instead of their own is in its opacity.
        let color = match self.const_color {
            Some(c) => with_alpha(c, 1.0),
            None if flag & bone_flag::SELECTED != 0 => with_alpha(self.theme.text_hi, 0.1),
            None => with_alpha(self.theme.text, 0.65),
        };
        // A custom shape's axes are in `custom_tx`'s pose (or its own) scaled by the bone's length, not
        // by the shape's scale (#65640).
        let custom_axes = bone.pose.as_ref().and_then(|p| p.custom_axes);
        let space = match custom_axes.filter(|_| self.armature.flag & armature_flag::NO_CUSTOM == 0) {
            Some(m) => m.rescaled([bone.length; 3]),
            None => *mat,
        };
        // Their middle is at the bone's end, or as far from it as the armature says.
        let m = self.ob.mul(&space.translated([0.0, self.armature.axes_position - 1.0, 0.0]));
        self.buf.arrows.append(ExtraInstanceData::new(&m.translated([0.0, 1.0, 0.0]), color, 0.25));
    }

    /// `drw_shgroup_bone_relationship_lines_ex`
    fn relation(&mut self, start: [f32; 3], end: [f32; 3], color: [f32; 4]) {
        let (start, end) = (self.ob.transform_point(start), self.ob.transform_point(end));
        self.buf.relations.line(end, start, color);
    }

    /// `draw_bone_relations`. Lines of inverse kinematics that only a running transformation has are
    /// not here.
    fn relations(&mut self, bone: &Bone, flag: i64) {
        let Some(parent) = bone.parent.and_then(|p| self.armature.bones.get(p)) else { return };
        if !self.do_relations {
            return;
        }
        let is_shown = bone.pose.as_ref().is_none_or(|p| p.show_relation);
        if flag & bone_flag::CONNECTED == 0 && is_shown {
            let from_head = self.armature.flag & armature_flag::DRAW_RELATION_FROM_HEAD != 0;
            self.relation(bone.head, if from_head { parent.head } else { parent.tail }, self.theme.wire);
        }
        let Some(pose) = bone.pose.as_ref().filter(|_| self.mode == DrawMode::Pose) else { return };
        if flag & bone_flag::SELECTED == 0 {
            return;
        }
        for line in &pose.ik_lines {
            let color = if line.is_spline {
                self.theme.bone_ik_line_spline
            } else if pose.constflag & const_flag::HAS_NO_TARGET != 0 {
                self.theme.bone_ik_line_no_target
            } else {
                self.theme.bone_ik_line
            };
            self.relation(line.start, line.end, color);
        }
    }

    /// `draw_bone_degrees_of_freedom`
    fn degrees_of_freedom(&mut self, pose: &PoseBone) {
        let ([min_x, _, min_z], [max_x, _, max_z]) = (pose.limitmin, pose.limitmax);
        let [min_x, min_z, max_x, max_z] = [min_x, min_z, max_x, max_z].map(|a| (a * 0.5).sin());
        let m = self.ob.mul(&pose.limit_space);
        let mut wire = |color: [f32; 4], angles: [f32; 4]| {
            self.buf.dof_wire.append(ExtraInstanceData::with_angles(&m, color, angles));
        };
        let (x, z) = (pose.ikflag & ik_flag::XLIMIT != 0, pose.ikflag & ik_flag::ZLIMIT != 0);
        if x && z {
            wire([0.0, 0.0, 0.0, 1.0], [min_x, min_z, max_x, max_z]);
        }
        if x {
            wire([1.0, 0.0, 0.0, 1.0], [min_x, 0.0, max_x, 0.0]);
        }
        if z {
            wire([0.0, 0.0, 1.0, 1.0], [0.0, min_z, 0.0, max_z]);
        }
        if x && z {
            let angles = [min_x, min_z, max_x, max_z];
            self.buf.dof_fill.append(ExtraInstanceData::with_angles(&m, [0.25; 4], angles));
        }
    }

    /// `draw_armature_pose` and `draw_armature_edit`
    fn draw(&mut self, scene: &WorkbenchScene<'_>) {
        let armature = self.armature;
        for bone in armature.bones.iter().filter(|b| b.is_visible) {
            let mut flag = bone.flag & !bone_flag::DRAW_ACTIVE;
            if bone.parent.and_then(|p| armature.bones.get(p)).is_some_and(|p| !p.is_visible) {
                flag &= !bone_flag::CONNECTED;
            }
            if bone.is_active {
                flag |= bone_flag::DRAW_ACTIVE;
            }
            self.set_bcolor(bone);
            self.relations(bone, flag);
            // `draw_bone_update_disp_matrix_default`
            let mat = bone.mat.rescaled([bone.length; 3]);
            let custom = bone.pose.as_ref().and_then(|p| p.custom.as_ref());
            let custom = custom.filter(|_| armature.flag & armature_flag::NO_CUSTOM == 0);
            let defined = bone.drawtype == bone_draw_type::ARMATURE_DEFINED;
            match (custom, if defined { armature.drawtype } else { bone.drawtype }) {
                (Some(shape), _) => {
                    let mesh = match shape.kind {
                        CustomShapeKind::Mesh(m) => scene.meshes.get(&m),
                        CustomShapeKind::Empty { .. } => None,
                    };
                    self.custom_shape(flag, shape, mesh);
                }
                (None, bone_draw_type::STICK) => self.stick(bone, flag, &mat),
                (None, bone_draw_type::B_BONE) => self.box_bone(bone, flag, &mat),
                (None, bone_draw_type::ENVELOPE) => self.envelope_bone(bone, flag, &mat),
                (None, bone_draw_type::WIRE) => self.wire_bone(bone, flag, &mat),
                (None, _) => self.octahedron(bone, flag, &mat),
            }
            if self.do_relations
                && self.mode == DrawMode::Pose
                && flag & bone_flag::SELECTED != 0
                && let Some(pose) = &bone.pose
            {
                self.degrees_of_freedom(pose);
            }
            if armature.flag & armature_flag::DRAWAXES != 0 {
                self.axes(bone, flag, &mat);
            }
        }
    }
}

impl Armatures {
    pub fn begin_sync(&mut self, state: &State) {
        let s = &state.settings;
        self.enabled = !state.has(overlay_flag::HIDE_BONES);
        self.draw_transparent = s.shading_type == draw_type::WIRE || state.xray_flag_enabled;
        self.show_relations = s.v3d_flag & view_flag::HIDE_HELPLINES == 0;
        self.show_outline = s.v3d_flag & view_flag::SELECT_OUTLINE != 0;
        self.ps.init();
        self.opaque.clear();
        self.transparent.clear();
    }

    /// `object_sync` and `edit_object_sync`
    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources, state: &State, scene: &WorkbenchScene<'_>) {
        let Some(armature) = ob.overlay.armature.as_deref() else { return };
        if !self.enabled || ob.dt == draw_type::BOUNDBOX {
            return;
        }
        let active_mode = state.active_object.map_or(0, |(_, mode)| mode);
        let is_pose = active_mode & object_mode::POSE != 0 && (ob.is_active || ob.mode & object_mode::POSE != 0);
        let mode = if ob.is_in_edit_mode() {
            DrawMode::Edit
        } else if is_pose {
            DrawMode::Pose
        } else {
            DrawMode::Object
        };
        // `create_draw_context`
        let is_edit_or_pose = mode != DrawMode::Object;
        let draw_as_wire = ob.dt < draw_type::SOLID;
        let is_transparent = self.draw_transparent || (draw_as_wire && is_edit_or_pose);
        let is_filled = (!self.draw_transparent && !draw_as_wire) || is_edit_or_pose;
        let const_wire = if ob.is_selected && self.show_outline {
            1.5
        } else if !is_filled || is_transparent {
            1.0
        } else {
            0.0
        };
        let mut ctx = DrawContext {
            ob: ob.object_to_world,
            armature,
            mode,
            theme: &res.theme().colors,
            raw_theme: res.raw_theme(),
            buf: if is_transparent { &mut self.transparent } else { &mut self.opaque },
            const_color: (!is_edit_or_pose).then(|| res.object_wire_color(ob)),
            const_wire,
            do_relations: self.show_relations && is_edit_or_pose,
            is_filled,
            bcolor: None,
        };
        ctx.draw(scene);
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        res.bind(&mut self.ps, Pass::ROOT);
        draw_buffers(ctx, &mut self.ps, res, state, &mut self.opaque, false);
        // Over the others, where one can look through them.
        draw_buffers(ctx, &mut self.ps, res, state, &mut self.transparent, true);
    }
}

/// Draws one set of bones, in the original's order.
fn draw_buffers(
    ctx: &Context,
    ps: &mut Pass,
    res: &Resources,
    state: &State,
    b: &mut BoneBuffers,
    is_transparent: bool,
) {
    let s = &res.shapes;
    let base = DrawState::WRITE_COLOR | DrawState::DEPTH_LESS_EQUAL | state.clip_state();
    let solid = base | DrawState::WRITE_DEPTH;
    let lines = solid | DrawState::BLEND_ALPHA;
    // What one sees through hides nothing.
    let fill = if is_transparent { base | DrawState::BLEND_ALPHA } else { solid };
    let added = base | DrawState::BLEND_ADD;
    let alpha = |a: f32| if is_transparent { a } else { 1.0 };
    let sub = |ps: &mut Pass, name: &'static str, pass_state: DrawState, alpha: f32| -> Option<SubPassId> {
        let shader = ctx.shaders.get(name, || shaders::armature(name))?;
        let sub = ps.sub(Pass::ROOT, name);
        ps.state_set(sub, pass_state);
        ps.shader_set(sub, &shader);
        ps.push_constant(sub, "alpha", alpha);
        Some(sub)
    };

    if let Some(id) = sub(ps, "overlay_armature_envelope_solid", added | DrawState::CULL_FRONT, 1.0) {
        ps.push_constant(id, "is_distance", true);
        b.envelope_distance.end_sync(ctx, ps, id, &s.bone_envelope);
    }
    if let Some(id) = sub(ps, "overlay_armature_dof_solid", added, 1.0) {
        b.dof_fill.end_sync(ctx, ps, id, &s.bone_degrees_of_freedom);
    }
    if let Some(id) = sub(ps, "overlay_armature_sphere_solid", fill, alpha(0.4)) {
        b.sphere_fill.end_sync(ctx, ps, id, &s.bone_sphere);
    }
    if let Some(id) = sub(ps, "overlay_armature_shape_solid", fill, alpha(0.6)) {
        b.octahedral_fill.end_sync(ctx, ps, id, &s.bone_octahedron);
        b.bbones_fill.end_sync(ctx, ps, id, &s.bone_box);
    }
    if let Some(id) = sub(ps, "overlay_armature_shape_solid_mesh", fill, alpha(0.6)) {
        for (shape, buf) in &mut b.custom_fill {
            buf.end_sync(ctx, ps, id, shape);
        }
    }
    if let Some(id) = sub(ps, "overlay_armature_sphere_outline", solid, 1.0) {
        b.sphere_outline.end_sync(ctx, ps, id, &s.bone_sphere_wire);
    }
    if let Some(id) = sub(ps, "overlay_armature_shape_outline", solid, 1.0) {
        b.octahedral_outline.end_sync(ctx, ps, id, &s.bone_octahedron_wire);
        b.bbones_outline.end_sync(ctx, ps, id, &s.bone_box_wire);
    }
    if let Some(id) = sub(ps, "overlay_armature_shape_outline_mesh", solid, 1.0) {
        for (shape, buf) in &mut b.custom_outline {
            buf.end_sync(ctx, ps, id, shape);
        }
    }
    if let Some(id) = sub(ps, "overlay_armature_shape_wire", lines, 1.0) {
        ps.push_constant(id, "do_smooth_wire", state.prefs.smooth_wire);
        for (kind, buf) in &mut b.empty_wire {
            let shape = match *kind {
                empty_type::SINGLE_ARROW => &s.single_arrow,
                empty_type::CUBE => &s.cube,
                empty_type::CIRCLE => &s.circle,
                empty_type::SPHERE => &s.empty_sphere,
                empty_type::CONE => &s.empty_cone,
                empty_type::ARROWS => &s.arrows,
                _ => &s.plain_axes,
            };
            ps.push_constant(id, "use_arrow_drawing", *kind == empty_type::ARROWS);
            buf.end_sync(ctx, ps, id, shape);
        }
    }
    if let Some(id) = sub(ps, "overlay_armature_shape_wire_mesh", lines, 1.0) {
        ps.push_constant(id, "do_smooth_wire", state.prefs.smooth_wire);
        ps.push_constant(id, "use_arrow_drawing", false);
        for (shape, buf) in &mut b.custom_wire {
            buf.end_sync(ctx, ps, id, shape);
        }
    }
    if let Some(id) = sub(ps, "overlay_armature_dof_wire", lines, 1.0) {
        b.dof_wire.end_sync(ctx, ps, id, &s.bone_degrees_of_freedom_wire);
    }
    if let Some(id) = sub(ps, "overlay_armature_stick", lines, 1.0) {
        b.stick.end_sync(ctx, ps, id, &s.bone_stick);
    }
    if let Some(id) = sub(ps, "overlay_armature_envelope_solid", fill | DrawState::CULL_BACK, alpha(0.6)) {
        ps.push_constant(id, "is_distance", false);
        b.envelope_fill.end_sync(ctx, ps, id, &s.bone_envelope);
    }
    if let Some(id) = sub(ps, "overlay_armature_envelope_outline", solid, 1.0) {
        b.envelope_outline.end_sync(ctx, ps, id, &s.bone_envelope_wire);
    }
    if let Some(id) = sub(ps, "overlay_armature_wire", solid, 1.0) {
        b.wire.end_sync(ctx, ps, id);
    }
    if let Some(shader) = ctx.shaders.get("overlay_extra", shaders::extra_shape) {
        let id = ps.sub(Pass::ROOT, "arrow");
        ps.state_set(id, solid);
        ps.shader_set(id, &shader);
        b.arrows.end_sync(ctx, ps, id, &s.arrows);
    }
    if let Some(shader) = ctx.shaders.get("overlay_extra_wire", shaders::extra_wire) {
        let id = ps.sub(Pass::ROOT, "relations");
        ps.state_set(id, solid);
        ps.shader_set(id, &shader);
        b.relations.end_sync(ctx, ps, id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_survive_the_matrix() {
        let data = BoneInstanceData::new(&Float4x4::IDENTITY, [1.0, 0.5, 0.25, 2.0], [0.0, 0.1, 1.0, 1.0]);
        let [x, y, z, w] = data.0.map(|column| column[3] as i32);
        assert_eq!([x & 0xff, x >> 8, y & 0xff, y >> 8], [0, 25, 255, 255]);
        assert_eq!([z & 0xff, z >> 8, w & 0xff, w >> 8], [255, 127, 63, 510]);
    }
}
