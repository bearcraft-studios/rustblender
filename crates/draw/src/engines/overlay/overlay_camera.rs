// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_camera.hh, and `BKE_camera_view_frame_ex`
// from source/blender/blenkernel/intern/camera.cc (v5.3.1).

//! Cameras: their frame, which way is up, and how far they see. Pictures behind what a camera
//! sees, its film's reconstructed points and the two eyes of stereo renders follow later.

use super::overlay_empty::{ImageDraw, images_end_sync};
use super::overlay_object::{CameraData, CameraImage, OverlayData};
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::ExtraInstanceData;
use crate::engines::workbench::workbench_materials::MaterialTexture;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use blenlib::Float4x4;
use gpu::Context;
use std::collections::HashMap;

const CAM_SHOWLIMITS: i64 = 1 << 0;
const CAM_SHOWMIST: i64 = 1 << 1;
const SENSOR_FIT_AUTO: i64 = 0;
const SENSOR_FIT_VERT: i64 = 2;

/// What of the scene shows on its cameras: the shape of a render, and the world's mist.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraScene {
    /// Width and height, each times the pixels' aspect.
    pub aspect: [f32; 2],
    /// Where mist starts, and how deep it is.
    pub mist: Option<[f32; 2]>,
}

impl Default for CameraScene {
    fn default() -> Self {
        Self { aspect: [1920.0, 1080.0], mist: None }
    }
}

#[derive(Debug)]
pub struct Cameras {
    /// Pictures behind everything, behind what is rendered, and in front.
    pub background_ps: Pass,
    pub background_scene_ps: Pass,
    pub foreground_ps: Pass,
    background: Vec<ImageDraw>,
    background_scene: Vec<ImageDraw>,
    foreground: Vec<ImageDraw>,
    /// By object.
    textures: HashMap<u32, Vec<MaterialTexture>>,
    pub ps: Pass,
    enabled: bool,
    distances: ExtraInstanceBuf,
    frame: ExtraInstanceBuf,
    tria: ExtraInstanceBuf,
    tria_wire: ExtraInstanceBuf,
}

impl Default for Cameras {
    fn default() -> Self {
        Self {
            ps: Pass::simple("Cameras"),
            enabled: false,
            distances: ShapeInstanceBuf::new("camera_distances_buf"),
            frame: ShapeInstanceBuf::new("camera_frame_buf"),
            background_ps: Pass::simple("background_ps"),
            background_scene_ps: Pass::simple("background_scene_ps"),
            foreground_ps: Pass::simple("foreground_ps"),
            background: Vec::new(),
            background_scene: Vec::new(),
            foreground: Vec::new(),
            textures: HashMap::new(),
            tria: ShapeInstanceBuf::new("camera_tria_buf"),
            tria_wire: ShapeInstanceBuf::new("camera_tria_wire_buf"),
        }
    }
}

/// `BKE_camera_view_frame_ex`: the corners of a camera's frame, and how big it is drawn.
#[must_use]
pub fn view_frame(cam: &CameraData, aspect: [f32; 2], do_clip: bool, scale: [f32; 3]) -> ([[f32; 3]; 4], f32) {
    let ([ax, ay], [sx, sy, sz], [shift_x, shift_y]) = (aspect, scale, cam.shift);
    let is_vertical = if cam.sensor_fit == SENSOR_FIT_AUTO { ax < ay } else { cam.sensor_fit == SENSOR_FIT_VERT };
    let [asp_x, asp_y] = if is_vertical { [ax / ay, 1.0] } else { [1.0, ay / ax] };
    let (half, depth, drawsize) = if cam.is_ortho {
        (0.5 * cam.ortho_scale, -cam.drawsize * sz, 0.5 * cam.ortho_scale)
    } else {
        let [sensor_x, sensor_y] = cam.sensor;
        let half_sensor = 0.5 * if cam.sensor_fit == SENSOR_FIT_VERT { sensor_y } else { sensor_x };
        // A fixed size, as deep as that makes it.
        let size = (cam.drawsize / 2.0) / ((sx + sy + sz) / 3.0);
        (size, size * cam.lens / -half_sensor * sz, size)
    };
    let (fac_x, fac_y) = (half * asp_x * sx, half * asp_y * sy);
    let (off_x, off_y) = (shift_x * half * 2.0 * sx, shift_y * half * 2.0 * sy);
    let mut corners = [
        [off_x + fac_x, off_y + fac_y, depth],
        [off_x + fac_x, off_y - fac_y, depth],
        [off_x - fac_x, off_y - fac_y, depth],
        [off_x - fac_x, off_y + fac_y, depth],
    ];
    if do_clip {
        // Not behind the near plane.
        let fac = ((cam.clip_start + 0.1) / -depth) * sz;
        for [x, y, z] in &mut corners {
            *z *= fac;
            if !cam.is_ortho {
                *x *= fac;
                *y *= fac;
            }
        }
    }
    (corners, drawsize)
}

/// Puts a frame where `VCLASS_CAMERA_FRAME` finds it.
fn set_frame(data: &mut ExtraInstanceData, corner: [f32; 2], center: [f32; 2], depth: f32) {
    let [x, y, z, w] = &mut data.object_to_world;
    x[3] = corner[0];
    y[3] = corner[1];
    z[3] = center[0];
    w[3] = center[1];
    data.color[3] = depth;
}

/// `CameraBGImage.flag`
mod bg_flag {
    pub const FOREGROUND: i64 = 1 << 4;
    pub const CAMERA_ASPECT: i64 = 1 << 5;
    pub const CAMERA_CROP: i64 = 1 << 6;
    pub const FLIP_X: i64 = 1 << 7;
    pub const FLIP_Y: i64 = 1 << 8;
}

/// `image_camera_background_matrix_get`: where in a camera's view one of its pictures is.
fn background_matrix(cam: &CameraData, im: &CameraImage, aspect: [f32; 2]) -> Float4x4 {
    let has = |flag: i64| im.flag & flag != 0;
    let ([c0, c1, c2, c3], _) = view_frame(&CameraData { drawsize: 1.0, ..cam.clone() }, aspect, false, [1.0; 3]);
    let (width, height) = ((c0[0] - c3[0]).abs(), (c0[1] - c1[1]).abs());
    let cam_aspect = width / height;
    let is_wider = im.aspect > cam_aspect;
    let [mut sx, mut sy] = if !has(bg_flag::CAMERA_CROP | bg_flag::CAMERA_ASPECT) {
        [width, height]
    } else if has(bg_flag::CAMERA_CROP) == is_wider {
        // As high as the frame, else as wide.
        [height * im.aspect, height]
    } else {
        [width, width / im.aspect]
    };
    let [mut x, mut y] = im.offset.map(|o| if cam.is_ortho { o * cam.ortho_scale } else { o });
    // As it was in version 2.80.
    x *= cam_aspect.min(1.0);
    y /= cam_aspect.max(1.0) * (im.aspect / cam_aspect);
    // The quad goes from -1 to 1.
    sx *= 0.5 * im.scale * if has(bg_flag::FLIP_X) { -1.0 } else { 1.0 };
    sy *= 0.5 * im.scale * if has(bg_flag::FLIP_Y) { -1.0 } else { 1.0 };
    x += (c0[0] + c2[0]) * 0.5;
    y += (c0[1] + c2[1]) * 0.5;
    let (sin, cos) = (-im.rotation).sin_cos();
    let (right, up) = ([cos * sx, sin * sx, 0.0, 0.0], [-sin * sy, cos * sy, 0.0, 0.0]);
    Float4x4([right, up, [0.0, 0.0, 1.0, 0.0], [x, y, c0[2], 1.0]])
}

impl Cameras {
    /// Forgets the pictures of a scene that is gone.
    pub fn forget_images(&mut self) {
        self.textures.clear();
    }

    /// `object_sync_images`: the pictures of the camera the view looks through.
    fn images_sync(&mut self, ctx: &Context, ob: &ObjectRef, cam: &CameraData, aspect: [f32; 2]) {
        if cam.images.is_empty() {
            return;
        }
        let upload = || cam.images.iter().map(|i| i.image.upload(&ctx.device, &ctx.queue)).collect::<Vec<_>>();
        let textures = self.textures.entry(ob.object).or_insert_with(upload);
        for (im, texture) in cam.images.iter().zip(textures) {
            let draw = ImageDraw {
                texture: texture.clone(),
                matrix: background_matrix(cam, im, aspect),
                // Not quite opaque, so that pictures in front and behind are blended alike.
                color: [1.0, 1.0, 1.0, im.alpha.min(0.999_999)],
                use_alpha_blend: true,
                depth_set: true,
                is_camera_background: true,
                // In their own order.
                distance: 0.0,
            };
            match (im.flag & bg_flag::FOREGROUND != 0, im.view_as_render) {
                (true, _) => self.foreground.push(draw),
                (false, true) => self.background_scene.push(draw),
                (false, false) => self.background.push(draw),
            }
        }
    }

    pub fn begin_sync(&mut self, state: &State) {
        self.enabled = state.show_extras();
        for ps in [&mut self.ps, &mut self.background_ps, &mut self.background_scene_ps, &mut self.foreground_ps] {
            ps.init();
        }
        for list in [&mut self.background, &mut self.background_scene, &mut self.foreground] {
            list.clear();
        }
        self.distances.clear();
        self.frame.clear();
        self.tria.clear();
        self.tria_wire.clear();
    }

    /// `object_sync_extras`
    pub fn object_sync(&mut self, ctx: &Context, ob: &ObjectRef, res: &Resources, state: &State, scene: &CameraScene) {
        let OverlayData::Camera(cam) = &ob.overlay.data else { return };
        // These do not depend on the extras being shown.
        if state.settings.camera == Some(ob.object) && state.settings.through_camera {
            self.images_sync(ctx, ob, cam, scene.aspect);
        }
        if !self.enabled {
            return;
        }
        let [ax, ay, az, _] = ob.object_to_world.0;
        let [x, y, z] = [ax, ay, az].map(|[a, b, c, _]| blenlib::len_v3([a, b, c]));
        if x == 0.0 || y == 0.0 || z == 0.0 {
            return;
        }
        let matrix: Float4x4 = ob.object_to_world.normalized_axes();
        let mut data = ExtraInstanceData::new(&matrix, res.object_wire_color(ob), 1.0);
        let is_active = state.settings.camera == Some(ob.object);
        let is_camera_view = is_active && state.settings.through_camera;

        let (corners, drawsize) = view_frame(cam, scene.aspect, is_camera_view, [1.0 / x, 1.0 / y, 1.0 / z]);
        // As the shader wants them: one unit away.
        let [c0, _, c2, _] = corners.map(|[cx, cy, cz]| {
            let depth = cz * z;
            [cx * x / depth.abs(), cy * y / depth.abs(), depth]
        });
        let center = [(c0[0] + c2[0]) * 0.5, (c0[1] + c2[1]) * 0.5];
        let corner = [c0[0] - center[0], c0[1] - center[1]];
        let depth = c0[2];
        set_frame(&mut data, corner, center, depth);
        if is_camera_view {
            // The frame is drawn with the view's border there; pictures made from a view have none.
            if !state.is_viewport_image_render {
                data.color[3] = -depth;
                self.frame.append(data);
            }
        } else {
            self.frame.append(data);
            // The triangle that shows which way is up.
            let size = 0.7 * drawsize / depth.abs();
            let margin = 0.1 * drawsize / depth.abs();
            set_frame(&mut data, [-size, -size], [center[0], center[1] + corner[1] + margin + size], depth);
            if is_active { self.tria.append(data) } else { self.tria_wire.append(data) }
        }

        if cam.flag & CAM_SHOWLIMITS != 0 {
            let [x, y, z, w] = &mut data.object_to_world;
            x.iter_mut().take(3).for_each(|c| *c *= cam.drawsize);
            y.iter_mut().take(3).for_each(|c| *c *= cam.drawsize);
            x[3] = if is_active { 3.0 } else { 2.0 };
            z[3] = cam.clip_start;
            w[3] = cam.clip_end;
            data.color[3] = -cam.focus_distance;
            self.distances.append(data);
        }
        if let Some([start, depth]) = scene.mist.filter(|_| cam.flag & CAM_SHOWMIST != 0) {
            let [x, _, z, w] = &mut data.object_to_world;
            x[3] = if is_active { 1.0 } else { 0.0 };
            z[3] = start;
            w[3] = start + depth;
            // No cross for the focus here.
            data.color[3] = 1.0;
            self.distances.append(data);
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        let over = DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_PREMUL;
        let under = DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_UNDER_PREMUL;
        images_end_sync(ctx, res, state, &mut self.background, &mut self.background_ps, over, true);
        images_end_sync(ctx, res, state, &mut self.background_scene, &mut self.background_scene_ps, under, true);
        images_end_sync(ctx, res, state, &mut self.foreground, &mut self.foreground_ps, over, true);
        if !self.enabled {
            return;
        }
        let s = &res.shapes;
        let pass_state =
            DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL | state.clip_state();
        res.bind(&mut self.ps, Pass::ROOT);
        self.ps.state_set(Pass::ROOT, pass_state);
        let (Some(lines), Some(tris)) = (
            ctx.shaders.get("overlay_extra", shaders::extra_shape),
            ctx.shaders.get("overlay_extra_tris", shaders::extra_shape_tris),
        ) else {
            return;
        };
        let sub = self.ps.sub(Pass::ROOT, "camera_shapes");
        self.ps.shader_set(sub, &lines);
        self.distances.end_sync(ctx, &mut self.ps, sub, &s.camera_distances);
        self.frame.end_sync(ctx, &mut self.ps, sub, &s.camera_frame);
        let sub = self.ps.sub(Pass::ROOT, "camera_tria");
        self.ps.shader_set(sub, &tris);
        self.tria.end_sync(ctx, &mut self.ps, sub, &s.camera_tria);
        let sub = self.ps.sub(Pass::ROOT, "camera_tria_wire");
        self.ps.shader_set(sub, &lines);
        self.tria_wire.end_sync(ctx, &mut self.ps, sub, &s.camera_tria_wire);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_has_the_shape_of_the_render() {
        let cam =
            CameraData { lens: 50.0, drawsize: 1.0, sensor: [36.0, 24.0], clip_start: 0.1, ..CameraData::default() };
        let ([a, _, c, _], size) = view_frame(&cam, [1920.0, 1080.0], false, [1.0; 3]);
        assert_eq!(size, 0.5);
        assert_eq!([a[0] - c[0], a[1] - c[1]], [1.0, 0.5625]);
        // As far away as the lens makes it.
        assert!((a[2] + 0.5 * 50.0 / 18.0).abs() < 1e-6);
        let ([a, ..], _) = view_frame(&cam, [1920.0, 1080.0], true, [1.0; 3]);
        assert!((a[2] + 0.2).abs() < 1e-6);
    }
}
