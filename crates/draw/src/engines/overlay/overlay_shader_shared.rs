// SPDX-FileCopyrightText: 2016 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_shader_shared.hh and, for how the colours
// come from the theme, overlay_instance.cc (`Resources::update_theme_settings`, v5.3.1).

//! What the overlay engine's shaders and code share: the theme's colours and sizes, and the data of
//! shapes drawn many times.

use blenlib::math_color::srgb_to_linearrgb_v3;
use bytemuck::{Pod, Zeroable};
use dna::{ThemeSpace, bTheme};

/// Uniform slot of [`UniformData`] (`OVERLAY_GLOBALS_SLOT`).
pub const OVERLAY_GLOBALS_SLOT: u32 = 7;

/// Every colour the overlays use, linear.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ThemeColors {
    pub wire: [f32; 4],
    pub wire_edit: [f32; 4],
    pub active_object: [f32; 4],
    pub object_select: [f32; 4],
    pub library_select: [f32; 4],
    pub library: [f32; 4],
    pub transform: [f32; 4],
    pub light: [f32; 4],
    pub speaker: [f32; 4],
    pub camera: [f32; 4],
    pub camera_path: [f32; 4],
    pub empty: [f32; 4],
    pub vert: [f32; 4],
    pub vert_select: [f32; 4],
    pub vert_unreferenced: [f32; 4],
    pub vert_missing_data: [f32; 4],
    pub edit_mesh_active: [f32; 4],
    pub edge_select: [f32; 4],
    pub edge_mode_select: [f32; 4],
    pub edge_seam: [f32; 4],
    pub edge_sharp: [f32; 4],
    pub edge_crease: [f32; 4],
    pub edge_bweight: [f32; 4],
    pub edge_face_select: [f32; 4],
    pub edge_freestyle: [f32; 4],
    pub face: [f32; 4],
    pub face_select: [f32; 4],
    pub face_mode_select: [f32; 4],
    pub face_retopology: [f32; 4],
    pub face_freestyle: [f32; 4],
    pub gpencil_wire_edit: [f32; 4],
    pub gpencil_vertex: [f32; 4],
    pub gpencil_vertex_select: [f32; 4],
    pub normal: [f32; 4],
    pub vnormal: [f32; 4],
    pub lnormal: [f32; 4],
    pub facedot: [f32; 4],
    pub skinroot: [f32; 4],
    pub deselect: [f32; 4],
    pub outline: [f32; 4],
    pub light_no_alpha: [f32; 4],
    pub background: [f32; 4],
    pub background_gradient: [f32; 4],
    pub checker_primary: [f32; 4],
    pub checker_secondary: [f32; 4],
    pub clipping_border: [f32; 4],
    pub edit_mesh_middle: [f32; 4],
    pub handle_free: [f32; 4],
    pub handle_auto: [f32; 4],
    pub handle_vect: [f32; 4],
    pub handle_align: [f32; 4],
    pub handle_autoclamp: [f32; 4],
    pub handle_sel_free: [f32; 4],
    pub handle_sel_auto: [f32; 4],
    pub handle_sel_vect: [f32; 4],
    pub handle_sel_align: [f32; 4],
    pub handle_sel_autoclamp: [f32; 4],
    pub nurb_uline: [f32; 4],
    pub nurb_vline: [f32; 4],
    pub nurb_sel_uline: [f32; 4],
    pub nurb_sel_vline: [f32; 4],
    pub bone_pose: [f32; 4],
    pub bone_pose_active: [f32; 4],
    pub bone_pose_active_unsel: [f32; 4],
    pub bone_pose_constraint: [f32; 4],
    pub bone_pose_ik: [f32; 4],
    pub bone_pose_spline_ik: [f32; 4],
    pub bone_pose_no_target: [f32; 4],
    pub bone_solid: [f32; 4],
    pub bone_locked: [f32; 4],
    pub bone_active: [f32; 4],
    pub bone_active_unsel: [f32; 4],
    pub bone_select: [f32; 4],
    pub bone_ik_line: [f32; 4],
    pub bone_ik_line_no_target: [f32; 4],
    pub bone_ik_line_spline: [f32; 4],
    pub text: [f32; 4],
    pub text_hi: [f32; 4],
    pub bundle_solid: [f32; 4],
    pub mball_radius: [f32; 4],
    pub mball_radius_select: [f32; 4],
    pub mball_stiffness: [f32; 4],
    pub mball_stiffness_select: [f32; 4],
    pub current_frame: [f32; 4],
    pub before_frame: [f32; 4],
    pub after_frame: [f32; 4],
    pub grid: [f32; 4],
    pub grid_emphasis: [f32; 4],
    pub grid_axis_x: [f32; 4],
    pub grid_axis_y: [f32; 4],
    pub grid_axis_z: [f32; 4],
    pub face_back: [f32; 4],
    pub face_front: [f32; 4],
    pub uv_shadow: [f32; 4],
}

/// Sizes in pixels.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ThemeSizes {
    pub pixel: f32,
    pub object_center: f32,
    pub light_center: f32,
    pub light_circle: f32,
    pub light_circle_shadow: f32,
    pub vert: f32,
    pub edge: f32,
    pub face_dot: f32,
    pub checker: f32,
    pub vertex_gpencil: f32,
    pub _pad1: f32,
    pub _pad2: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct UniformData {
    pub colors: ThemeColors,
    pub sizes: ThemeSizes,
    pub size_viewport: [f32; 2],
    pub size_viewport_inv: [f32; 2],
    pub fresnel_mix_edit: f32,
    pub pixel_fac: f32,
    pub backface_culling: u32,
    pub _pad1: f32,
}

/// A theme of one's own.
#[derive(Clone)]
pub struct Theme(pub Box<bTheme>);

impl std::fmt::Debug for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Some 3,000 numbers are of no help.
        f.write_str("Theme")
    }
}

impl std::ops::Deref for Theme {
    type Target = bTheme;

    fn deref(&self) -> &bTheme {
        &self.0
    }
}

/// What the overlays take from the preferences besides the theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayPreferences {
    /// `U.pixelsize`.
    pub pixelsize: f32,
    /// `U.widget_unit`: the size of a button.
    pub widget_unit: f32,
    /// `USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE`.
    pub smooth_wire: bool,
    /// The same for edges in edit mode (`USER_GPU_FLAG_NO_EDIT_MODE_SMOOTH_WIRE` off).
    pub smooth_edit_wire: bool,
    /// `USER_GPU_FLAG_FRESNEL_EDIT`.
    pub fresnel_edit: bool,
}

impl Default for OverlayPreferences {
    fn default() -> Self {
        Self { pixelsize: 1.0, widget_unit: 20.0, smooth_wire: true, smooth_edit_wire: true, fresnel_edit: false }
    }
}

impl OverlayPreferences {
    /// The defaults on a display with this many pixels to one of the interface.
    #[must_use]
    pub fn of_pixelsize(pixelsize: f32) -> Self {
        Self { pixelsize, widget_unit: (18.0 * pixelsize).round() + 2.0 * pixelsize, ..Self::default() }
    }
}

/// A colour of the theme, in display values 0..255.
pub type Rgba8 = [u8; 4];

fn floats(c: Rgba8) -> [f32; 4] {
    c.map(|v| f32::from(v) / 255.0)
}

/// `get_color_shade_alpha_4fv`: every part moved by an offset.
fn shade_alpha(c: Rgba8, offset: i32, alpha_offset: i32) -> [f32; 4] {
    let [r, g, b, a] = c.map(i32::from);
    [r + offset, g + offset, b + offset, a + alpha_offset].map(|v| v.clamp(0, 255) as f32 / 255.0)
}

/// `get_color_shade_4fv`.
fn shade(c: Rgba8, offset: i32) -> [f32; 4] {
    shade_alpha(c, offset, 0)
}

/// `get_color_blend_shade_4fv`: a mix of two, then moved by an offset.
#[must_use]
pub fn blend_shade(a: Rgba8, b: Rgba8, fac: f32, offset: i32) -> [f32; 4] {
    let mix = |x: u8, y: u8| ((1.0 - fac) * f32::from(x) + fac * f32::from(y)).floor() as i32;
    let ([ar, ag, ab, aa], [br, bg, bb, ba]) = (a, b);
    let color = |x: u8, y: u8| (offset + mix(x, y)).clamp(0, 255) as f32 / 255.0;
    [color(ar, br), color(ag, bg), color(ab, bb), mix(aa, ba).clamp(0, 255) as f32 / 255.0]
}

/// `srgb_to_linearrgb_v4`.
#[must_use]
pub fn linear(c: [f32; 4]) -> [f32; 4] {
    let [r, g, b, a] = c;
    let [r, g, b] = srgb_to_linearrgb_v3([r, g, b]);
    [r, g, b, a]
}

impl UniformData {
    /// `Resources::update_theme_settings` for a 3D view; what changes with the view (its size and
    /// the size of a pixel) is left for later.
    #[must_use]
    pub fn from_theme(theme: &bTheme, prefs: &OverlayPreferences) -> Self {
        let ts: &ThemeSpace = &theme.space_view3d;
        let (tui, curves) = (&theme.tui, &theme.common.curves);
        let mut gb = Self::zeroed();
        let c = &mut gb.colors;
        c.wire = floats(ts.wire);
        c.wire_edit = floats(ts.wire_edit);
        c.active_object = floats(ts.active);
        c.object_select = floats(ts.select);
        c.library_select = floats([0x88, 0xFF, 0xFF, 155]);
        c.library = floats([0x55, 0xCC, 0xCC, 155]);
        c.transform = floats(ts.transform);
        c.light = floats(ts.lamp);
        c.speaker = floats(ts.speaker);
        c.camera = floats(ts.camera);
        c.camera_path = floats(ts.camera_path);
        c.empty = floats(ts.empty);
        c.vert = floats(ts.vertex);
        c.vert_select = floats(ts.vertex_select);
        c.vert_unreferenced = floats(ts.vertex_unreferenced);
        c.vert_missing_data = floats([0xB0, 0x00, 0xB0, 0xFF]);
        c.edit_mesh_active = floats(ts.editmesh_active);
        c.edge_select = floats(ts.edge_select);
        c.edge_mode_select = floats(ts.edge_mode_select);
        c.gpencil_wire_edit = floats(ts.gp_wire_edit);
        c.gpencil_vertex = floats(ts.gp_vertex);
        c.gpencil_vertex_select = floats(ts.gp_vertex_select);
        c.edge_seam = floats(ts.seam);
        c.edge_sharp = floats(ts.sharp);
        c.edge_crease = floats(ts.crease);
        c.edge_bweight = floats(ts.bevel);
        c.face = floats(ts.face);
        c.face_select = floats(ts.face_select);
        c.face_mode_select = floats(ts.face_mode_select);
        c.face_retopology = floats(ts.face_retopology);
        c.face_back = floats(ts.face_back);
        c.face_front = floats(ts.face_front);
        c.normal = floats(ts.normal);
        c.vnormal = floats(ts.vertex_normal);
        c.lnormal = floats(ts.loop_normal);
        c.facedot = floats(ts.face_select);
        c.facedot[3] = 1.0;
        c.skinroot = floats(ts.skin_root);
        c.background = floats(ts.back);
        c.background_gradient = floats(ts.back_grad);
        c.checker_primary = floats(tui.transparent_checker_primary);
        c.checker_secondary = floats(tui.transparent_checker_secondary);
        gb.sizes.checker = f32::from(tui.transparent_checker_size);
        gb.fresnel_mix_edit = if prefs.fresnel_edit { 1.0 } else { 0.0 };
        c.clipping_border = floats(ts.clipping_border_3d);
        let middle = |a: f32, b: f32| a * (1.0 - 0.35) + b * 0.35;
        let ([sr, sg, sb, sa], [wr, wg, wb, wa]) = (c.vert_select, c.wire_edit);
        // Drop some saturation.
        let grey = (middle(sr, wr) + middle(sg, wg) + middle(sb, wb)) * 0.3333;
        c.edit_mesh_middle = [grey, grey, grey, middle(sa, wa)];
        c.edge_freestyle = floats(ts.freestyle);
        c.edge_freestyle[3] = 1.0;
        c.face_freestyle = floats(ts.freestyle);
        c.text = floats(tui.panel_text);
        c.text_hi = floats(ts.text_hi);
        c.bone_pose = floats(ts.bone_pose);
        c.bone_pose_active = floats(ts.bone_pose_active);
        c.bone_active = shade(ts.edge_select, 60);
        c.bone_select = shade(ts.edge_select, -20);
        c.bone_pose_active_unsel = blend_shade(ts.wire, ts.bone_pose, 0.15, 0);
        c.bone_active_unsel = blend_shade(ts.wire_edit, ts.edge_select, 0.15, 0);
        // `get_color_blend_shade_3fv` leaves the opacity as it was, zero.
        c.bone_active_unsel[3] = 0.0;
        c.bone_pose_no_target = floats([255, 150, 0, 80]);
        c.bone_pose_ik = floats([255, 255, 0, 80]);
        c.bone_pose_spline_ik = floats([200, 255, 0, 80]);
        c.bone_pose_constraint = floats([0, 255, 120, 80]);
        c.bone_solid = floats(ts.bone_solid);
        c.bone_locked = floats(ts.bone_locked_weight);
        c.bone_ik_line = [0.8, 0.8, 0.0, 1.0];
        c.bone_ik_line_no_target = [0.8, 0.5, 0.2, 1.0];
        c.bone_ik_line_spline = [0.8, 0.8, 0.2, 1.0];
        c.handle_free = floats(curves.handle_free);
        c.handle_auto = floats(curves.handle_auto);
        c.handle_vect = floats(curves.handle_vect);
        c.handle_align = floats(curves.handle_align);
        c.handle_autoclamp = floats(curves.handle_auto_clamped);
        c.handle_sel_free = floats(curves.handle_sel_free);
        c.handle_sel_auto = floats(curves.handle_sel_auto);
        c.handle_sel_vect = floats(curves.handle_sel_vect);
        c.handle_sel_align = floats(curves.handle_sel_align);
        c.handle_sel_autoclamp = floats(curves.handle_sel_auto_clamped);
        c.nurb_uline = floats(ts.nurb_uline);
        c.nurb_vline = floats(ts.nurb_vline);
        c.nurb_sel_uline = floats(ts.nurb_sel_uline);
        c.nurb_sel_vline = floats(ts.nurb_sel_vline);
        c.current_frame = floats(theme.common.anim.playhead);
        c.before_frame = floats(ts.before_current_frame);
        c.after_frame = floats(ts.after_current_frame);
        c.mball_radius = floats([0xA0, 0x30, 0x30, 0xFF]);
        c.mball_radius_select = floats([0xF0, 0xA0, 0xA0, 0xFF]);
        c.mball_stiffness = floats([0x30, 0xA0, 0x30, 0xFF]);
        c.mball_stiffness_select = floats([0xA0, 0xF0, 0xA0, 0xFF]);
        c.grid = shade(ts.grid, 10);
        // Division lines are lighter than the others on a dark background, else darker.
        let sum = |c: [f32; 4]| c.iter().take(3).sum::<f32>();
        let is_bg_darker = sum(c.grid) + 0.12 > sum(c.background);
        c.grid_emphasis = shade(ts.grid_major, if is_bg_darker { 20 } else { -10 });
        let axis_offset = ((ts.grid_axis_brightness * 2.0 - 1.0) * 255.0) as i32;
        c.grid_axis_x = blend_shade(ts.grid, tui.xaxis, 0.85, axis_offset);
        c.grid_axis_y = blend_shade(ts.grid, tui.yaxis, 0.85, axis_offset);
        c.grid_axis_z = blend_shade(ts.grid, tui.zaxis, 0.85, axis_offset);
        c.deselect = shade_alpha(ts.transform, 0, -80);
        c.outline = shade_alpha(ts.wire, 0, -30);
        c.light_no_alpha = shade_alpha(ts.lamp, 0, 255);
        c.uv_shadow = floats(ts.uv_shadow);
        for c in bytemuck::cast_slice_mut::<ThemeColors, [f32; 4]>(std::slice::from_mut(c)) {
            *c = linear(*c);
        }
        let s = &mut gb.sizes;
        s.pixel = 1.0;
        s.object_center = f32::from(ts.obcenter_dia) + 1.0;
        s.light_center = f32::from(ts.obcenter_dia) + 1.5;
        s.light_circle = 9.0;
        s.light_circle_shadow = s.light_circle + 3.0;
        s.vert = (f32::from(ts.vertex_size) * std::f32::consts::SQRT_2 / 2.0).max(1.0);
        s.vertex_gpencil = f32::from(ts.gp_vertex_size);
        s.face_dot = f32::from(ts.facedot_size);
        s.edge = f32::from(ts.edge_width).max(1.0) / 2.0;
        for v in bytemuck::cast_slice_mut::<ThemeSizes, f32>(std::slice::from_mut(s)) {
            *v *= prefs.pixelsize;
        }
        gb.pixel_fac = 1.0;
        gb
    }
}

/// A shape drawn at a place, in a colour. The numbers shapes need besides are in the matrix's last
/// row.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ExtraInstanceData {
    pub color: [f32; 4],
    pub object_to_world: [[f32; 4]; 4],
}

impl ExtraInstanceData {
    #[must_use]
    pub fn new(object_to_world: &blenlib::Float4x4, color: [f32; 4], draw_size: f32) -> Self {
        let mut m = object_to_world.0;
        m[3][3] = draw_size;
        Self { color, object_to_world: m }
    }

    #[must_use]
    pub fn with_color(self, color: [f32; 4]) -> Self {
        Self { color, ..self }
    }

    /// For degrees of freedom: the angles a joint may take.
    #[must_use]
    pub fn with_angles(object_to_world: &blenlib::Float4x4, color: [f32; 4], angles: [f32; 4]) -> Self {
        let mut m = object_to_world.0;
        for (column, a) in m.iter_mut().zip(angles) {
            column[3] = a;
        }
        Self { color, object_to_world: m }
    }
}

/// A point or the end of a line.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct VertexData {
    pub pos: [f32; 4],
    pub color: [f32; 4],
}

/// `VertexClass`: where a vertex of a shape goes, besides its place.
pub mod vclass {
    pub const NONE: u32 = 0;
    pub const LIGHT_AREA_SHAPE: u32 = 1 << 0;
    pub const LIGHT_SPOT_SHAPE: u32 = 1 << 1;
    pub const LIGHT_SPOT_BLEND: u32 = 1 << 2;
    pub const LIGHT_SPOT_CONE: u32 = 1 << 3;
    pub const LIGHT_DIST: u32 = 1 << 4;
    pub const CAMERA_FRAME: u32 = 1 << 5;
    pub const CAMERA_DIST: u32 = 1 << 6;
    pub const CAMERA_VOLUME: u32 = 1 << 7;
    pub const SCREENSPACE: u32 = 1 << 8;
    pub const SCREENALIGNED: u32 = 1 << 9;
    pub const EMPTY_SCALED: u32 = 1 << 10;
    pub const EMPTY_AXES: u32 = 1 << 11;
    pub const EMPTY_AXES_NAME: u32 = 1 << 12;
    pub const EMPTY_AXES_SHADOW: u32 = 1 << 13;
    pub const EMPTY_SIZE: u32 = 1 << 14;
}

/// `OVERLAY_GridBits`.
pub mod grid_bits {
    pub const SHOW_GRID: i32 = 1 << 0;
    pub const SHOW_AXES: i32 = 1 << 1;
    pub const AXIS_X: i32 = 1 << 2;
    pub const AXIS_Y: i32 = 1 << 3;
    pub const AXIS_Z: i32 = 1 << 4;
    pub const PLANE_XY: i32 = 1 << 5;
    pub const PLANE_XZ: i32 = 1 << 6;
    pub const PLANE_YZ: i32 = 1 << 7;
    pub const GRID_ALIGNED: i32 = 1 << 8;
    pub const GRID_SIMA: i32 = 1 << 9;
    pub const GRID_CAMERA: i32 = 1 << 10;
    pub const GRID_OVER_IMAGE: i32 = 1 << 11;
    pub const GRID_BEHIND_GEOMETRY: i32 = 1 << 12;
}

pub const OVERLAY_GRID_STEPS_LEN: usize = 8;
pub const OVERLAY_GRID_STEPS_DRAW: u32 = 3;
pub const OVERLAY_GRID_ITER_LEN: u32 = 4;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct GridData {
    pub steps: [[f32; 4]; OVERLAY_GRID_STEPS_LEN],
    pub offset: [f32; 2],
    pub clip_rect: [f32; 2],
    pub level: f32,
    pub num_lines: u32,
    pub _pad: [u32; 2],
}

/// `OVERLAY_BackgroundType`.
pub mod background_type {
    pub const SOLID: i32 = 0;
    pub const GRADIENT: i32 = 1;
    pub const CHECKER: i32 = 2;
    pub const RADIAL: i32 = 3;
}
