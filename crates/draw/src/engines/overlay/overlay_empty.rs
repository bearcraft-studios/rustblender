// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_empty.hh (v5.3.1).

//! Empties: shapes of a few lines, or pictures.

use super::overlay_base::shapes_end_sync;
use super::overlay_object::{EmptyImage, OverlayData, empty_type};
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State, view_axis};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::ExtraInstanceData;
use crate::engines::workbench::workbench_materials::MaterialTexture;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use blenlib::Float4x4;
use gpu::{Context, ExtendMode, PrimType, SamplerState};
use std::collections::HashMap;

mod image {
    pub const DEPTH_FRONT: i64 = 1;
    pub const DEPTH_BACK: i64 = 2;
    pub const HIDE_PERSPECTIVE: i64 = 1 << 0;
    pub const HIDE_ORTHOGRAPHIC: i64 = 1 << 1;
    pub const HIDE_BACK: i64 = 1 << 2;
    pub const HIDE_FRONT: i64 = 1 << 3;
    pub const HIDE_NON_AXIS_ALIGNED: i64 = 1 << 4;
}

/// A picture to be drawn.
#[derive(Debug, Clone)]
pub(super) struct ImageDraw {
    pub(super) texture: MaterialTexture,
    pub(super) matrix: Float4x4,
    pub(super) color: [f32; 4],
    pub(super) use_alpha_blend: bool,
    pub(super) depth_set: bool,
    /// In the view of a camera, not in the world.
    pub(super) is_camera_background: bool,
    /// How far from the view, for drawing the farthest first.
    pub(super) distance: f32,
}

#[derive(Debug)]
pub struct Empties {
    pub ps: Pass,
    /// Pictures behind everything, in their place, and in front of everything.
    pub images_back_ps: Pass,
    pub images_ps: Pass,
    pub images_front_ps: Pass,
    enabled: bool,
    plain_axes: ExtraInstanceBuf,
    single_arrow: ExtraInstanceBuf,
    cube: ExtraInstanceBuf,
    circle: ExtraInstanceBuf,
    sphere: ExtraInstanceBuf,
    cone: ExtraInstanceBuf,
    arrows: ExtraInstanceBuf,
    image_frames: ExtraInstanceBuf,
    back: Vec<ImageDraw>,
    solid: Vec<ImageDraw>,
    blend: Vec<ImageDraw>,
    front: Vec<ImageDraw>,
    /// By object.
    textures: HashMap<u32, Option<MaterialTexture>>,
}

impl Default for Empties {
    fn default() -> Self {
        Self {
            ps: Pass::simple("Empties"),
            images_back_ps: Pass::simple("images_back_ps"),
            images_ps: Pass::simple("images_ps"),
            images_front_ps: Pass::simple("images_front_ps"),
            enabled: false,
            plain_axes: ShapeInstanceBuf::new("plain_axes_buf"),
            single_arrow: ShapeInstanceBuf::new("single_arrow_buf"),
            cube: ShapeInstanceBuf::new("cube_buf"),
            circle: ShapeInstanceBuf::new("circle_buf"),
            sphere: ShapeInstanceBuf::new("sphere_buf"),
            cone: ShapeInstanceBuf::new("cone_buf"),
            arrows: ShapeInstanceBuf::new("arrows_buf"),
            image_frames: ShapeInstanceBuf::new("image_buf"),
            back: Vec::new(),
            solid: Vec::new(),
            blend: Vec::new(),
            front: Vec::new(),
            textures: HashMap::new(),
        }
    }
}

/// `BKE_object_empty_image_frame_is_visible_in_view3d`
fn frame_is_visible(im: &EmptyImage, state: &State) -> bool {
    let hide = if state.is_persp { image::HIDE_PERSPECTIVE } else { image::HIDE_ORTHOGRAPHIC };
    im.visibility_flag & hide == 0
}

/// `BKE_object_empty_image_data_is_visible_in_view3d`
fn data_is_visible(im: &EmptyImage, ob: &ObjectRef, state: &State) -> bool {
    let has = |flag: i64| im.visibility_flag & flag != 0;
    let [_, _, [zx, zy, zz, _], [x, y, z, _]] = ob.object_to_world.0;
    let (camera, view_z) = state.camera();
    if has(image::HIDE_BACK) || has(image::HIDE_FRONT) {
        let (dot, eps) = if state.is_persp {
            (blenlib::dot_v3([zx, zy, zz], blenlib::sub_v3(camera, [x, y, z])), 0.0)
        } else {
            (blenlib::dot_v3([zx, zy, zz], view_z), 1e-5)
        };
        if (has(image::HIDE_BACK) && dot < eps) || (has(image::HIDE_FRONT) && dot > -eps) {
            return false;
        }
    }
    if has(image::HIDE_NON_AXIS_ALIGNED) {
        let (ob_z, _) = blenlib::normalize_v3([zx, zy, zz]);
        let along = blenlib::dot_v3(ob_z, view_z) / blenlib::dot_v3(view_z, view_z);
        let proj = blenlib::sub_v3(ob_z, blenlib::mul_v3_fl(view_z, along));
        if blenlib::dot_v3(proj, proj) > 1e-5 {
            return false;
        }
    }
    true
}

/// `calc_image_aspect`
fn image_aspect(size: [f32; 2], pixel: [f32; 2]) -> [f32; 2] {
    let ([w, h], [px, py]) = (size, pixel);
    let (sx, sy) = if px > py { (1.0, py / px) } else { (px / py, 1.0) };
    let (w, h) = (w * sx, h * sy);
    if w > h { [1.0, h / w] } else { [w / h, 1.0] }
}

impl Empties {
    pub fn begin_sync(&mut self, state: &State) {
        self.enabled = state.show_extras();
        for ps in [&mut self.ps, &mut self.images_back_ps, &mut self.images_ps, &mut self.images_front_ps] {
            ps.init();
        }
        for buf in [
            &mut self.plain_axes,
            &mut self.single_arrow,
            &mut self.cube,
            &mut self.circle,
            &mut self.sphere,
            &mut self.cone,
            &mut self.arrows,
            &mut self.image_frames,
        ] {
            buf.clear();
        }
        for list in [&mut self.back, &mut self.solid, &mut self.blend, &mut self.front] {
            list.clear();
        }
    }

    /// Forgets the pictures of a scene that is gone.
    pub fn forget_images(&mut self) {
        self.textures.clear();
    }

    pub fn object_sync(&mut self, ctx: &Context, ob: &ObjectRef, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        if let OverlayData::EmptyImage(im) = &ob.overlay.data {
            self.image_sync(ctx, ob, im, res, state);
            return;
        }
        let data = ExtraInstanceData::new(&ob.object_to_world, res.object_wire_color(ob), ob.overlay.empty_drawsize);
        let buf = match ob.overlay.empty_drawtype {
            empty_type::PLAIN_AXES => &mut self.plain_axes,
            empty_type::SINGLE_ARROW => &mut self.single_arrow,
            empty_type::CUBE => &mut self.cube,
            empty_type::CIRCLE => &mut self.circle,
            empty_type::SPHERE => &mut self.sphere,
            empty_type::CONE => &mut self.cone,
            empty_type::ARROWS => &mut self.arrows,
            _ => return,
        };
        buf.append(data);
    }

    fn image_sync(&mut self, ctx: &Context, ob: &ObjectRef, im: &EmptyImage, res: &Resources, state: &State) {
        if !frame_is_visible(im, state) {
            return;
        }
        let size = im.image.as_ref().map_or([1.0, 1.0], |i| [i.width.max(1) as f32, i.height.max(1) as f32]);
        let [ax, ay] = image_aspect(size, im.aspect);
        let half = 0.5 * ob.overlay.empty_drawsize;
        let mut m = ob.object_to_world.0;
        let [x, y, _, w] = &mut m;
        x.iter_mut().take(3).for_each(|c| *c *= ax * half);
        y.iter_mut().take(3).for_each(|c| *c *= ay * half);
        let [ox, oy] = im.offset.map(|o| o * 2.0 + 1.0);
        for ((c, x), y) in w.iter_mut().zip(*x).zip(*y).take(3) {
            *c += x * ox + y * oy;
        }
        let matrix = Float4x4(m);
        self.image_frames.append(ExtraInstanceData::new(&matrix, res.object_wire_color(ob), 1.0));

        let [.., alpha] = ob.color;
        if !data_is_visible(im, ob, state) || (alpha <= 0.0 && im.use_alpha_blend) {
            return;
        }
        let upload = || im.image.as_ref().map(|i| i.upload(&ctx.device, &ctx.queue));
        let Some(texture) = self.textures.entry(ob.object).or_insert_with(upload).clone() else { return };
        let (camera, forward) = state.camera();
        let [.., [x, y, z, _]] = matrix.0;
        let draw = ImageDraw {
            texture,
            matrix,
            color: ob.color,
            use_alpha_blend: im.use_alpha_blend,
            depth_set: im.depth_mode != 0,
            is_camera_background: false,
            distance: -blenlib::dot_v3(forward, blenlib::sub_v3(camera, [x, y, z])),
        };
        match im.depth_mode {
            _ if ob.is_in_front() => self.front.push(draw),
            image::DEPTH_BACK => self.back.push(draw),
            image::DEPTH_FRONT => self.front.push(draw),
            _ if im.use_alpha_blend => self.blend.push(draw),
            _ => self.solid.push(draw),
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        let s = &res.shapes;
        let mut shapes = [
            (&mut self.plain_axes, &s.plain_axes),
            (&mut self.single_arrow, &s.single_arrow),
            (&mut self.cube, &s.cube),
            (&mut self.circle, &s.circle),
            (&mut self.sphere, &s.empty_sphere),
            (&mut self.cone, &s.empty_cone),
            (&mut self.arrows, &s.arrows),
            (&mut self.image_frames, &s.quad_wire),
        ];
        shapes_end_sync(ctx, &mut self.ps, res, state, &mut shapes);

        let solid = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS;
        let front = DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_PREMUL;
        let tested = front | DrawState::DEPTH_LESS_EQUAL;
        images_end_sync(ctx, res, state, &mut self.back, &mut self.images_back_ps, tested, false);
        images_end_sync(ctx, res, state, &mut self.solid, &mut self.images_ps, solid, true);
        images_end_sync(ctx, res, state, &mut self.blend, &mut self.images_ps, tested, true);
        images_end_sync(ctx, res, state, &mut self.front, &mut self.images_front_ps, front, true);
    }
}

/// Draws pictures, the farthest first; `depth_bias` brings them a little nearer.
pub(super) fn images_end_sync(
    ctx: &Context,
    res: &Resources,
    state: &State,
    list: &mut [ImageDraw],
    ps: &mut Pass,
    pass_state: DrawState,
    depth_bias: bool,
) {
    if list.is_empty() {
        return;
    }
    let Some(shader) = ctx.shaders.get("overlay_image", shaders::image_plane) else { return };
    list.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    let winmat = if depth_bias { winmat_polygon_offset(state, -1.0) } else { state.winmat };
    for im in list {
        let sub = ps.sub(Pass::ROOT, "image");
        ps.state_set(sub, pass_state | state.clip_state());
        ps.shader_set(sub, &shader);
        res.bind(ps, sub);
        // Images repeat, as every texture made of one does: their edges have some of the other side.
        let repeat = ExtendMode::Repeat;
        let sampler = SamplerState { linear: true, extend_x: repeat, extend_yz: repeat, ..SamplerState::DEFAULT };
        ps.bind_texture(sub, 0, &im.texture.texture.sampled, sampler);
        ps.push_constant(sub, "model_matrix", im.matrix.0);
        ps.push_constant(sub, "image_winmat", winmat.0);
        ps.push_constant(sub, "ucolor", im.color);
        ps.push_constant(sub, "depth_set", im.depth_set);
        ps.push_constant(sub, "img_premultiplied", im.texture.premultiplied);
        ps.push_constant(sub, "img_alpha_blend", im.use_alpha_blend);
        ps.push_constant(sub, "is_camera_background", im.is_camera_background);
        ps.draw_procedural(sub, PrimType::Tris, 1, 6);
    }
}

/// `GPU_polygon_offset_calc`, with the distance `View::OffsetData` gives it.
#[must_use]
pub fn polygon_offset(state: &State, dist: f32) -> f32 {
    let [x, y, _, w] = state.winmat.0;
    let dist = dist * 0.5;
    if w[3] > 0.5 {
        // Through a camera the view's own distance says nothing.
        let from_camera = state.settings.through_camera && state.settings.view == view_axis::USER;
        let view_dist = if from_camera { 1.0 / x[0].abs().max(y[1].abs()) } else { state.settings.dist };
        return 0.00001 * dist * view_dist;
    }
    w[2] * -0.0025 * dist
}

/// `View::OffsetData::winmat_polygon_offset`
#[must_use]
pub fn winmat_polygon_offset(state: &State, offset: f32) -> Float4x4 {
    let mut m = state.winmat.0;
    m[3][2] -= polygon_offset(state, offset);
    Float4x4(m)
}
