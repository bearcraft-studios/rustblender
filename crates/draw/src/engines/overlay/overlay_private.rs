// SPDX-FileCopyrightText: 2019-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_private.hh and the parts of
// overlay_instance.cc that fill it (v5.3.1).
//
// Drawing for picking (the original's `SelectionType`) is not here yet: that comes with the
// selection engine.

//! What all overlays share: the view's settings, the colours and textures of a frame, and buffers
//! for shapes, points and lines that are drawn many times.

use super::overlay_shader_shared::{
    ExtraInstanceData, OVERLAY_GLOBALS_SLOT, OverlayPreferences, Theme, UniformData, VertexData, blend_shade, linear,
};
use super::overlay_shape::{CursorColors, ShapeCache};
use crate::engines::workbench::ViewportTextures;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_pass::{Pass, SubPassId};
use crate::intern::draw_shader_shared::DRW_CLIPPING_UBO_SLOT;
use crate::intern::draw_state::DrawState;
use blenkernel::object::ob_type;
use blenkernel::scene::DisplayScene;
use blenlib::Float4x4;
use blenloader::StructRef;
use dna::bTheme;
use gpu::texture::USAGE_GENERAL;
use gpu::{Batch, Context, FrameBuffer, PrimType, StorageVectorBuffer, Texture, UniformBuffer};

/// `View3DOverlay.flag`.
pub mod overlay_flag {
    pub const FACE_ORIENTATION: i64 = 1 << 0;
    pub const HIDE_CURSOR: i64 = 1 << 1;
    pub const BONE_SELECT: i64 = 1 << 2;
    pub const WIREFRAMES: i64 = 1 << 4;
    pub const HIDE_TEXT: i64 = 1 << 5;
    pub const HIDE_MOTION_PATHS: i64 = 1 << 6;
    pub const HIDE_BONES: i64 = 1 << 8;
    pub const HIDE_OBJECT_XTRAS: i64 = 1 << 9;
    pub const HIDE_OBJECT_ORIGINS: i64 = 1 << 10;
    pub const FADE_INACTIVE: i64 = 1 << 12;
    pub const SHOW_LIGHT_COLORS: i64 = 1 << 17;
}

/// `View3DOverlay.edit_flag`.
pub mod overlay_edit {
    pub const VERT_NORMALS: i64 = 1 << 0;
    pub const LOOP_NORMALS: i64 = 1 << 1;
    pub const FACE_NORMALS: i64 = 1 << 2;
    pub const RETOPOLOGY: i64 = 1 << 3;
    pub const WEIGHT: i64 = 1 << 4;
    pub const FACES: i64 = 1 << 6;
    pub const FACE_DOT: i64 = 1 << 7;
    pub const SEAMS: i64 = 1 << 8;
    pub const SHARP: i64 = 1 << 9;
    pub const CREASES: i64 = 1 << 10;
    pub const BWEIGHTS: i64 = 1 << 11;
    pub const FREESTYLE_EDGE: i64 = 1 << 12;
    pub const FREESTYLE_FACE: i64 = 1 << 13;
    pub const CONSTANT_SCREEN_SIZE_NORMALS: i64 = 1 << 22;
}

/// `View3D.gridflag`.
pub mod grid_flag {
    pub const FLOOR: i64 = 1 << 0;
    pub const X: i64 = 1 << 1;
    pub const Y: i64 = 1 << 2;
    pub const Z: i64 = 1 << 3;
    pub const ORTHO_GRID: i64 = 1 << 4;
}

/// `View3D.flag` and `flag2`.
pub mod view_flag {
    pub const SELECT_OUTLINE: i64 = 1 << 11;
    pub const HIDE_HELPLINES: i64 = 1 << 2;
    /// Origins of all objects, not only of selected ones.
    pub const DRAW_CENTERS: i64 = 1 << 15;
    /// In `flag2`.
    pub const HIDE_OVERLAYS: i64 = 1 << 2;
}

/// `RegionView3D.view`: whether the view looks along an axis.
pub mod view_axis {
    pub const USER: i64 = 0;
    pub const FRONT: i64 = 1;
    pub const BACK: i64 = 2;
    pub const LEFT: i64 = 3;
    pub const RIGHT: i64 = 4;
    pub const TOP: i64 = 5;
    pub const BOTTOM: i64 = 6;
}

/// `V3DShading.background_type`.
pub mod background {
    pub const THEME: i64 = 0;
    pub const WORLD: i64 = 1;
    pub const VIEWPORT: i64 = 2;
}

/// `UnitSettings.system`.
pub mod unit_system {
    pub const METRIC: i64 = 1;
    pub const IMPERIAL: i64 = 2;
}

/// What a 3D view (`View3D`, its region and its scene) says about overlays.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlaySettings {
    pub flag: i64,
    /// What is shown in edit mode ([`overlay_edit`]), and what is being selected
    /// (`ToolSettings.selectmode`).
    pub edit_flag: i64,
    pub select_mode: i64,
    pub normals_length: f32,
    pub normals_constant_screen_size: f32,
    pub retopology_offset: f32,
    pub weight_opacity: f32,
    /// Which vertices without a weight are marked (`ToolSettings.weightuser`).
    pub weight_user: i64,
    pub v3d_flag: i64,
    pub v3d_flag2: i64,
    pub gridflag: i64,
    /// Spacing of the floor's lines, and how many lie between two thicker ones.
    pub grid: f32,
    pub gridsubdiv: i64,
    pub wireframe_threshold: f32,
    pub wireframe_opacity: f32,
    pub fade_alpha: f32,
    pub xray_alpha_bone: f32,
    pub bone_wire_alpha: f32,
    pub clip_end: f32,
    pub lens: f32,
    /// [`view_axis`], and the distance to what the view turns around.
    pub view: i64,
    pub dist: f32,
    /// Whether the view is through the scene's camera, and that camera's object.
    pub through_camera: bool,
    pub camera: Option<u32>,
    /// Where that camera stops seeing.
    pub camera_clip_end: Option<f32>,
    /// The kind of drawing in the view ([`draw_type`]).
    pub shading_type: i64,
    /// What wires are coloured by (`V3D_SHADING_*_COLOR`).
    pub wire_color_type: i64,
    pub xray_flag: bool,
    pub xray_wire_flag: bool,
    pub xray_alpha: f32,
    pub xray_alpha_wire: f32,
    pub background_type: i64,
    pub background_color: [f32; 3],
    pub backface_culling: bool,
    /// Units of the scene.
    pub unit_system: i64,
    pub unit_scale: f32,
    /// Place of the 3D cursor, and how it is turned (a quaternion).
    pub cursor_location: [f32; 3],
    pub cursor_rotation: [f32; 4],
}

impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            flag: 0,
            edit_flag: overlay_edit::FACES
                | overlay_edit::SEAMS
                | overlay_edit::SHARP
                | overlay_edit::CREASES
                | overlay_edit::BWEIGHTS,
            select_mode: 1,
            normals_length: 0.1,
            normals_constant_screen_size: 7.0,
            retopology_offset: 0.01,
            weight_opacity: 1.0,
            weight_user: 0,
            v3d_flag: view_flag::SELECT_OUTLINE,
            v3d_flag2: 0,
            gridflag: grid_flag::FLOOR | grid_flag::X | grid_flag::Y | grid_flag::ORTHO_GRID,
            grid: 1.0,
            gridsubdiv: 10,
            wireframe_threshold: 1.0,
            wireframe_opacity: 1.0,
            fade_alpha: 0.40,
            xray_alpha_bone: 0.5,
            bone_wire_alpha: 1.0,
            clip_end: 1000.0,
            lens: 50.0,
            view: view_axis::USER,
            dist: 10.0,
            through_camera: false,
            camera: None,
            camera_clip_end: None,
            shading_type: draw_type::SOLID,
            wire_color_type: blenkernel::view3d::color_type::SINGLE,
            xray_flag: false,
            xray_wire_flag: true,
            xray_alpha: 0.5,
            xray_alpha_wire: 0.0,
            background_type: background::THEME,
            background_color: [0.05; 3],
            backface_culling: false,
            unit_system: unit_system::METRIC,
            unit_scale: 1.0,
            cursor_location: [0.0; 3],
            cursor_rotation: [1.0, 0.0, 0.0, 0.0],
        }
    }
}

impl OverlaySettings {
    /// Reads a `View3D`, its `RegionView3D` and the scene.
    #[must_use]
    pub fn read(v3d: &StructRef<'_>, rv3d: &StructRef<'_>, scene: Option<&StructRef<'_>>) -> Self {
        let d = Self::default();
        let int = |s: &StructRef<'_>, name: &str, or: i64| s.int(name).unwrap_or(or);
        let float = |s: &StructRef<'_>, name: &str, or: f32| s.float(name).unwrap_or(or);
        let mut s = d.clone();
        if let Some(o) = v3d.sub("overlay") {
            s.flag = int(&o, "flag", d.flag);
            s.edit_flag = int(&o, "edit_flag", d.edit_flag);
            s.normals_length = float(&o, "normals_length", d.normals_length);
            s.normals_constant_screen_size = float(&o, "normals_constant_screen_size", d.normals_constant_screen_size);
            s.retopology_offset = float(&o, "retopology_offset", d.retopology_offset);
            s.weight_opacity = float(&o, "weight_paint_mode_opacity", d.weight_opacity);
            s.wireframe_threshold = float(&o, "wireframe_threshold", d.wireframe_threshold);
            s.wireframe_opacity = float(&o, "wireframe_opacity", d.wireframe_opacity);
            s.fade_alpha = float(&o, "fade_alpha", d.fade_alpha);
            s.xray_alpha_bone = float(&o, "xray_alpha_bone", d.xray_alpha_bone);
            s.bone_wire_alpha = float(&o, "bone_wire_alpha", d.bone_wire_alpha);
        }
        if let Some(h) = v3d.sub("shading") {
            const BACKFACE_CULLING: i64 = 1 << 10;
            const XRAY: i64 = 1 << 1;
            const XRAY_WIREFRAME: i64 = 1 << 8;
            let flag = int(&h, "flag", 0);
            s.shading_type = int(&h, "type", d.shading_type);
            s.wire_color_type = int(&h, "wire_color_type", d.wire_color_type);
            s.xray_flag = flag & XRAY != 0;
            s.xray_wire_flag = flag & XRAY_WIREFRAME != 0;
            s.backface_culling = flag & BACKFACE_CULLING != 0;
            s.xray_alpha = float(&h, "xray_alpha", d.xray_alpha);
            s.xray_alpha_wire = float(&h, "xray_alpha_wire", d.xray_alpha_wire);
            s.background_type = int(&h, "background_type", d.background_type);
            s.background_color = h.floats::<3>("background_color").unwrap_or(d.background_color);
        }
        s.v3d_flag = int(v3d, "flag", d.v3d_flag) & 0xffff;
        s.v3d_flag2 = int(v3d, "flag2", d.v3d_flag2);
        s.gridflag = int(v3d, "gridflag", d.gridflag);
        s.grid = float(v3d, "grid", d.grid);
        s.gridsubdiv = int(v3d, "gridsubdiv", d.gridsubdiv).max(1);
        s.clip_end = v3d.float("clip_end").or_else(|| v3d.float("far")).unwrap_or(d.clip_end);
        let camera = v3d.deref("camera");
        s.camera = camera.map(|b| b.index);
        s.lens = float(v3d, "lens", d.lens);
        s.camera_clip_end = camera
            .and_then(|b| b.first())
            .filter(|ob| ob.int("type") == Some(ob_kind::CAMERA))
            .and_then(|ob| ob.deref("data"))
            .and_then(|b| b.first())
            .and_then(|cam| cam.float("clip_end").or_else(|| cam.float("clipend")));
        s.view = int(rv3d, "view", d.view);
        s.dist = float(rv3d, "dist", d.dist);
        const RV3D_CAMOB: i64 = 2;
        s.through_camera = rv3d.int("persp") == Some(RV3D_CAMOB);
        if let Some(scene) = scene {
            if let Some(u) = scene.sub("unit") {
                s.unit_system = int(&u, "system", 0);
                s.unit_scale = float(&u, "scale_length", 1.0);
            }
            if let Some(t) = scene.deref("toolsettings").and_then(|b| b.first()) {
                s.select_mode = int(&t, "selectmode", d.select_mode);
                s.weight_user = int(&t, "weightuser", d.weight_user);
            }
            if let Some(c) = scene.sub("cursor") {
                s.cursor_location = c.floats::<3>("location").unwrap_or_default();
                s.cursor_rotation = cursor_rotation(&dna::View3DCursor {
                    location: s.cursor_location,
                    rotation_quaternion: c.floats::<4>("rotation_quaternion").unwrap_or([1.0, 0.0, 0.0, 0.0]),
                    rotation_euler: c.floats::<3>("rotation_euler").unwrap_or_default(),
                    rotation_axis: c.floats::<3>("rotation_axis").unwrap_or([0.0, 1.0, 0.0]),
                    rotation_angle: c.float("rotation_angle").unwrap_or(0.0),
                    rotation_mode: c.int("rotation_mode").unwrap_or(1) as i16,
                    _pad: [0; 6],
                });
            }
        }
        s
    }

    /// The settings of a running view. `tools` are those of the original scene, which the evaluated one
    /// shares with it.
    #[must_use]
    pub fn of(
        v3d: &dna::View3D,
        rv3d: &dna::RegionView3D,
        display: &DisplayScene,
        tools: Option<&dna::ToolSettings>,
    ) -> Self {
        const BACKFACE_CULLING: i16 = 1 << 10;
        const XRAY: i16 = 1 << 1;
        const XRAY_WIREFRAME: i16 = 1 << 8;
        const RV3D_CAMOB: u8 = 2;
        let d = Self::default();
        let (o, h) = (&v3d.overlay, &v3d.shading);
        let scene = display.scene_eval();
        let camera = display.evaluated_id(v3d.camera);
        let lens_of = |ob: &dna::Object| display.evaluated_id(ob.data)?.data.own::<dna::Camera>();
        let camera_data = camera
            .and_then(|c| c.data.own::<dna::Object>())
            .filter(|ob| i64::from(ob.r#type) == ob_kind::CAMERA)
            .and_then(lens_of);
        Self {
            flag: i64::from(o.flag),
            edit_flag: i64::from(o.edit_flag),
            select_mode: tools.map_or(d.select_mode, |t| i64::from(t.selectmode)),
            normals_length: o.normals_length,
            normals_constant_screen_size: o.normals_constant_screen_size,
            retopology_offset: o.retopology_offset,
            weight_opacity: o.weight_paint_mode_opacity,
            weight_user: tools.map_or(d.weight_user, |t| i64::from(t.weightuser)),
            v3d_flag: i64::from(v3d.flag) & 0xffff,
            v3d_flag2: i64::from(v3d.flag2),
            gridflag: i64::from(v3d.gridflag),
            grid: v3d.grid,
            gridsubdiv: i64::from(v3d.gridsubdiv).max(1),
            wireframe_threshold: o.wireframe_threshold,
            wireframe_opacity: o.wireframe_opacity,
            fade_alpha: o.fade_alpha,
            xray_alpha_bone: o.xray_alpha_bone,
            bone_wire_alpha: o.bone_wire_alpha,
            clip_end: v3d.clip_end,
            lens: v3d.lens,
            view: i64::from(rv3d.view),
            dist: rv3d.dist,
            through_camera: rv3d.persp == RV3D_CAMOB,
            camera: camera.and_then(|c| c.block),
            camera_clip_end: camera_data.map(|c| c.clip_end),
            shading_type: i64::from(h.r#type),
            wire_color_type: i64::from(h.wire_color_type),
            xray_flag: h.flag & XRAY != 0,
            xray_wire_flag: h.flag & XRAY_WIREFRAME != 0,
            xray_alpha: h.xray_alpha,
            xray_alpha_wire: h.xray_alpha_wire,
            background_type: i64::from(h.background_type),
            background_color: h.background_color,
            backface_culling: h.flag & BACKFACE_CULLING != 0,
            unit_system: scene.map_or(d.unit_system, |s| i64::from(s.unit.system)),
            unit_scale: scene.map_or(d.unit_scale, |s| s.unit.scale_length),
            cursor_location: scene.map_or(d.cursor_location, |s| s.cursor.location),
            cursor_rotation: scene.map_or(d.cursor_rotation, |s| cursor_rotation(&s.cursor)),
        }
    }

    /// The settings for a view that has been moved since they were read: whether it is along an
    /// axis or through the scene's camera, which the original keeps with the view, is found out
    /// from its matrices.
    #[must_use]
    pub fn for_view(&self, viewmat: &Float4x4, winmat: &Float4x4, size: (u32, u32), camera: Option<&Float4x4>) -> Self {
        let mut s = self.clone();
        let [wx, _, _, w] = winmat.0;
        let is_persp = w[3] == 0.0;
        let through_camera =
            camera.map(blenkernel::view3d::viewmatrix_from_object).is_some_and(|m| m.compare(viewmat, 1.0e-5));
        s.through_camera = through_camera && s.camera.is_some();
        s.view = if is_persp || s.through_camera { view_axis::USER } else { axis_of_view(viewmat) };
        if !is_persp {
            // `BKE_camera_params_from_view3d` the other way round.
            const SENSOR: f32 = 36.0;
            const ZOOM: f32 = 2.0;
            let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
            s.dist = (2.0 / wx[0]) * (w.max(h) / w) / ZOOM * s.lens / SENSOR;
        }
        s
    }

    /// Whether the original would let the view's surfaces be seen through, and by how much.
    #[must_use]
    pub fn xray(&self) -> (bool, f32) {
        let (flag, alpha) = if self.shading_type == draw_type::WIRE {
            (self.xray_wire_flag, self.xray_alpha_wire)
        } else {
            (self.xray_flag, self.xray_alpha)
        };
        // `XRAY_ACTIVE` and `XRAY_ALPHA`.
        let active = flag && alpha < 1.0 && self.shading_type < draw_type::MATERIAL;
        (active, if active { alpha } else { 1.0 })
    }
}

/// Which axis a view looks along, if it does (`ED_view3d_quat_to_axis_view`): with the window's
/// sides along the others.
fn axis_of_view(viewmat: &Float4x4) -> i64 {
    // Where the viewer is, for each.
    const VIEWS: [(i64, [f32; 3]); 6] = [
        (view_axis::FRONT, [0.0, -1.0, 0.0]),
        (view_axis::BACK, [0.0, 1.0, 0.0]),
        (view_axis::LEFT, [-1.0, 0.0, 0.0]),
        (view_axis::RIGHT, [1.0, 0.0, 0.0]),
        (view_axis::TOP, [0.0, 0.0, 1.0]),
        (view_axis::BOTTOM, [0.0, 0.0, -1.0]),
    ];
    const LIMIT: f32 = 1.0 - 1.0e-6;
    let [x, y, z, _] = viewmat.0;
    let (up, to_viewer) = ([x[1], y[1], z[1]], [x[2], y[2], z[2]]);
    if up.iter().all(|c| c.abs() < LIMIT) {
        return view_axis::USER;
    }
    let found = VIEWS.iter().find(|(_, axis)| blenlib::dot_v3(*axis, to_viewer) > LIMIT);
    found.map_or(view_axis::USER, |(view, _)| *view)
}

/// `View3DCursor::rotation`.
fn cursor_rotation(c: &dna::View3DCursor) -> [f32; 4] {
    const ROT_MODE_AXISANGLE: i16 = -1;
    const ROT_MODE_QUAT: i16 = 0;
    match c.rotation_mode {
        ROT_MODE_QUAT => c.rotation_quaternion,
        ROT_MODE_AXISANGLE => {
            let half = c.rotation_angle * 0.5;
            let [x, y, z] = blenlib::normalize_v3(c.rotation_axis).0.map(|v| v * half.sin());
            [half.cos(), x, y, z]
        }
        mode => {
            let m = blenlib::math_rotation::eulo_to_mat3(c.rotation_euler, i32::from(mode));
            blenlib::math_rotation::mat3_to_quat(&m)
        }
    }
}

/// `overlay::State`: the view being drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub settings: OverlaySettings,
    pub prefs: OverlayPreferences,
    pub viewmat: Float4x4,
    pub viewinv: Float4x4,
    pub winmat: Float4x4,
    pub is_persp: bool,
    pub size: (u32, u32),
    /// The world's colour, for views that show it behind everything.
    pub world_color: Option<[f32; 3]>,
    pub hide_overlays: bool,
    pub is_wireframe_mode: bool,
    /// Set for pictures made from a view, which leave out what only helps the user.
    pub is_viewport_image_render: bool,
    pub xray_enabled: bool,
    pub xray_enabled_and_not_wire: bool,
    /// X-ray is switched on, even if it shows surfaces as they are.
    pub xray_flag_enabled: bool,
    pub xray_opacity: f32,
    pub show_text: bool,
    pub clipping_plane_count: u32,
    /// Off to leave what nothing covers transparent.
    pub draw_background: bool,
    /// The active object and its mode.
    pub active_object: Option<(u32, i64)>,
    pub is_paint_mode: bool,
}

impl State {
    /// `Instance::init`.
    #[must_use]
    pub fn new(
        settings: &OverlaySettings,
        prefs: &OverlayPreferences,
        viewmat: &Float4x4,
        winmat: &Float4x4,
        size: (u32, u32),
        world_color: Option<[f32; 3]>,
    ) -> Self {
        let (xray_enabled, xray_opacity) = settings.xray();
        let hide_overlays = settings.v3d_flag2 & view_flag::HIDE_OVERLAYS != 0;
        let mut settings = settings.clone();
        if hide_overlays {
            settings.v3d_flag = 0;
            settings.gridflag = 0;
            settings.flag = overlay_flag::HIDE_TEXT
                | overlay_flag::HIDE_MOTION_PATHS
                | overlay_flag::HIDE_BONES
                | overlay_flag::HIDE_OBJECT_XTRAS
                | overlay_flag::HIDE_OBJECT_ORIGINS;
        }
        let [.., w] = winmat.0;
        Self {
            prefs: *prefs,
            viewmat: *viewmat,
            viewinv: viewmat.inverted().unwrap_or(Float4x4::IDENTITY),
            winmat: *winmat,
            is_persp: w[3] == 0.0,
            size,
            world_color,
            hide_overlays,
            is_wireframe_mode: settings.shading_type == draw_type::WIRE,
            is_viewport_image_render: false,
            xray_enabled,
            xray_enabled_and_not_wire: xray_enabled && settings.shading_type > draw_type::WIRE,
            xray_flag_enabled: if settings.shading_type == draw_type::WIRE {
                settings.xray_wire_flag
            } else {
                settings.xray_flag
            },
            xray_opacity,
            show_text: settings.flag & overlay_flag::HIDE_TEXT == 0,
            clipping_plane_count: 0,
            draw_background: true,
            active_object: None,
            is_paint_mode: false,
            settings,
        }
    }

    #[must_use]
    pub fn has(&self, flag: i64) -> bool {
        self.settings.flag & flag != 0
    }

    #[must_use]
    pub fn show_extras(&self) -> bool {
        !self.has(overlay_flag::HIDE_OBJECT_XTRAS)
    }

    /// What passes add to their state for the view's clip planes.
    #[must_use]
    pub fn clip_state(&self) -> DrawState {
        if self.clipping_plane_count == 0 { DrawState::NO_DRAW } else { DrawState::CLIP_PLANES }
    }

    #[must_use]
    pub fn is_solid(&self) -> bool {
        self.xray_opacity == 1.0
    }

    /// Where the view is, and which way it looks (towards the viewer, as `viewinv`'s third axis).
    #[must_use]
    pub fn camera(&self) -> ([f32; 3], [f32; 3]) {
        let xyz = |v: [f32; 4]| [v[0], v[1], v[2]];
        let [_, _, z, w] = self.viewinv.0;
        (xyz(w), xyz(z))
    }
}

/// Which colour an object's lines have (`object_wire_theme_id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireTheme {
    Wire,
    WireEdit,
    Active,
    Select,
    Speaker,
    Camera,
    Empty,
    Light,
}

/// `Resources`: what a frame is drawn with.
#[derive(Debug)]
pub struct Resources {
    pub globals_buf: UniformBuffer<UniformData>,
    pub clip_planes_buf: UniformBuffer<[[f32; 4]; 6]>,
    pub shapes: ShapeCache,
    /// A depth that hides nothing, for shaders that may have to read none.
    pub dummy_depth_tx: Texture,
    /// The colours of weights from 0 to 1.
    pub weight_ramp_tx: Texture,
    /// The theme's colours and sizes before the view's are added.
    theme_base: UniformData,
    /// For mixes that are made from display values.
    theme: Theme,
    prefs: OverlayPreferences,
    pub textures: Option<FrameTextures>,
}

/// The textures of a frame (`Resources::acquire`).
#[derive(Debug, Clone)]
pub struct FrameTextures {
    pub size: (u32, u32),
    pub line: Texture,
    pub overlay: Texture,
    /// What the passes over the whole view write, merged with the picture in the end.
    pub color_overlay: Texture,
    pub color_render: Texture,
    pub depth: Texture,
    pub depth_in_front: Texture,
    /// The depth overlays are tested with and write to: the engines', or with X-ray their own.
    pub depth_target: Texture,
    pub depth_target_in_front: Texture,
}

impl FrameTextures {
    fn new(ctx: &Context, vt: &ViewportTextures, xray: bool) -> Self {
        let make = |label, format| Texture::new_2d(&ctx.device, label, format, vt.size, USAGE_GENERAL, 1);
        let srgb = wgpu::TextureFormat::Rgba8UnormSrgb;
        let (depth_target, depth_target_in_front) = if xray {
            (
                make("overlay.xray_depth", ctx.caps.depth_stencil),
                make("overlay.xray_depth_in_front", ctx.caps.depth_stencil),
            )
        } else {
            (vt.depth.clone(), vt.depth_in_front.clone())
        };
        Self {
            size: vt.size,
            line: make("overlay.line", wgpu::TextureFormat::Rg8Unorm),
            overlay: make("overlay.color", srgb),
            color_overlay: make("dtxl.color_overlay", srgb),
            color_render: vt.color.clone(),
            depth: vt.depth.clone(),
            depth_in_front: vt.depth_in_front.clone(),
            depth_target,
            depth_target_in_front,
        }
    }

    /// The engines' picture, for what goes below all of it.
    #[must_use]
    pub fn render_fb(&self) -> FrameBuffer {
        FrameBuffer::new("render_fb", self.size).color(&self.color_render)
    }

    /// Colour and lines, with depth.
    #[must_use]
    pub fn overlay_line_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_line_fb", self.size).depth(&self.depth_target).color(&self.overlay).color(&self.line)
    }

    #[must_use]
    pub fn overlay_line_in_front_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_line_in_front_fb", self.size)
            .depth(&self.depth_target_in_front)
            .color(&self.overlay)
            .color(&self.line)
    }

    #[must_use]
    pub fn overlay_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_fb", self.size).depth(&self.depth_target).color(&self.overlay)
    }

    #[must_use]
    pub fn overlay_in_front_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_in_front_fb", self.size).depth(&self.depth_target_in_front).color(&self.overlay)
    }

    #[must_use]
    pub fn overlay_line_only_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_line_only_fb", self.size).color(&self.overlay).color(&self.line)
    }

    #[must_use]
    pub fn overlay_color_only_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_color_only_fb", self.size).color(&self.overlay)
    }

    #[must_use]
    pub fn overlay_output_color_only_fb(&self) -> FrameBuffer {
        FrameBuffer::new("overlay_output_color_only_fb", self.size).color(&self.color_overlay)
    }
}

const WEIGHT_RAMP_LEN: u32 = 256;

/// The colours of weights (`Instance::ensure_weight_ramp_texture`), without a ramp of the user's.
fn weight_ramp() -> Vec<u8> {
    let color = |i: u32| {
        let weight = i as f32 / 255.0;
        const GAMMA: f32 = 1.5;
        let hsv = [(2.0 / 3.0) * (1.0 - weight), 1.0, (0.5 + 0.5 * weight).powf(GAMMA)];
        let [r, g, b] =
            blenlib::math_color::hsv_to_rgb(hsv).map(|c| (c.powf(1.0 / GAMMA).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        [r, g, b, 255]
    };
    (0..WEIGHT_RAMP_LEN).flat_map(color).collect()
}

impl Resources {
    #[must_use]
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, theme: &bTheme, prefs: &OverlayPreferences) -> Option<Self> {
        let colors = cursor_colors(theme);
        let usage = gpu::texture::USAGE_SHADER_READ | wgpu::TextureUsages::COPY_DST;
        let dummy_depth_tx = Texture::new_2d(device, "dummy_depth", wgpu::TextureFormat::R32Float, (1, 1), usage, 1);
        dummy_depth_tx.update(queue, 0, &1.0f32.to_le_bytes());
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let weight_ramp_tx = Texture::new_2d(device, "weight_ramp", format, (WEIGHT_RAMP_LEN, 1), usage, 1);
        weight_ramp_tx.update(queue, 0, &weight_ramp());
        Some(Self {
            globals_buf: UniformBuffer::new(device, "overlay globals"),
            clip_planes_buf: UniformBuffer::new(device, "overlay clip planes"),
            shapes: ShapeCache::new(device, &colors)?,
            dummy_depth_tx,
            weight_ramp_tx,
            theme_base: UniformData::from_theme(theme, prefs),
            theme: Theme(Box::new(*theme)),
            prefs: *prefs,
            textures: None,
        })
    }

    #[must_use]
    pub fn theme(&self) -> &UniformData {
        &self.globals_buf
    }

    /// `update_theme_settings`, what depends on the view.
    pub fn update(&mut self, ctx: &Context, state: &State) {
        if self.prefs != state.prefs {
            self.theme_base = UniformData::from_theme(&self.theme, &state.prefs);
            self.prefs = state.prefs;
        }
        let mut gb = self.theme_base;
        gb.pixel_fac = pixel_size(state);
        gb.size_viewport = [state.size.0 as f32, state.size.1 as f32];
        gb.size_viewport_inv = gb.size_viewport.map(|s| 1.0 / s);
        gb.backface_culling =
            u32::from(state.settings.shading_type == draw_type::SOLID && state.settings.backface_culling);
        if *self.globals_buf != gb {
            *self.globals_buf = gb;
            self.globals_buf.push_update(&ctx.queue);
        }
    }

    /// Makes or keeps the frame's textures.
    pub fn acquire(&mut self, ctx: &Context, vt: &ViewportTextures, state: &State) -> FrameTextures {
        let fits = self.textures.as_ref().is_some_and(|t| {
            t.size == vt.size
                && t.color_render.view == vt.color.view
                && (t.depth_target.view != t.depth.view) == state.xray_enabled
        });
        if !fits {
            self.textures = None;
        }
        self.textures.get_or_insert_with(|| FrameTextures::new(ctx, vt, state.xray_enabled)).clone()
    }

    /// Binds what every overlay's shader may read.
    pub fn bind(&self, pass: &mut Pass, sub: SubPassId) {
        pass.bind_uniform(sub, OVERLAY_GLOBALS_SLOT, self.globals_buf.buffer());
        pass.bind_uniform(sub, DRW_CLIPPING_UBO_SLOT, self.clip_planes_buf.buffer());
    }

    #[must_use]
    pub fn object_wire_theme(&self, ob: &ObjectRef) -> WireTheme {
        const BASE_SELECTED_COLORS: [WireTheme; 2] = [WireTheme::Select, WireTheme::Active];
        if ob.is_in_edit_mode() {
            return WireTheme::WireEdit;
        }
        if ob.is_selected {
            let [select, active] = BASE_SELECTED_COLORS;
            return if ob.is_active { active } else { select };
        }
        match ob.ob_type {
            ob_kind::LAMP => WireTheme::Light,
            ob_kind::SPEAKER => WireTheme::Speaker,
            ob_kind::CAMERA => WireTheme::Camera,
            ob_kind::LIGHTPROBE | ob_kind::EMPTY => WireTheme::Empty,
            _ => WireTheme::Wire,
        }
    }

    /// `object_wire_color`, linear.
    #[must_use]
    pub fn object_wire_color(&self, ob: &ObjectRef) -> [f32; 4] {
        let c = &self.theme_base.colors;
        match self.object_wire_theme(ob) {
            WireTheme::Wire => c.wire,
            WireTheme::WireEdit => c.wire_edit,
            WireTheme::Active => c.active_object,
            WireTheme::Select => c.object_select,
            WireTheme::Speaker => c.speaker,
            WireTheme::Camera => c.camera,
            WireTheme::Empty => c.empty,
            WireTheme::Light => c.light,
        }
    }

    /// The same as the theme has it, in display values.
    #[must_use]
    pub fn object_wire_color_bytes(&self, ob: &ObjectRef) -> [u8; 4] {
        let ts = &self.theme.space_view3d;
        match self.object_wire_theme(ob) {
            WireTheme::Wire => ts.wire,
            WireTheme::WireEdit => ts.wire_edit,
            WireTheme::Active => ts.active,
            WireTheme::Select => ts.select,
            WireTheme::Speaker => ts.speaker,
            WireTheme::Camera => ts.camera,
            WireTheme::Empty => ts.empty,
            WireTheme::Light => ts.lamp,
        }
    }

    /// The theme's colours of words, and of words that stand out.
    #[must_use]
    pub fn text_colors(&self) -> ([u8; 4], [u8; 4]) {
        let ts = &self.theme.space_view3d;
        (self.theme.tui.panel_text, ts.text_hi)
    }

    /// `object_background_blend_color`: an object's line colour half way to the background, for
    /// parts that are less important. Display values, as in the original.
    #[must_use]
    pub fn object_background_blend_color(&self, ob: &ObjectRef) -> [f32; 4] {
        blend_shade(self.object_wire_color_bytes(ob), self.theme.space_view3d.back, 0.5, 0)
    }

    /// `background_color_get`: display values.
    #[must_use]
    pub fn background_color(&self, state: &State) -> [f32; 4] {
        match (state.settings.background_type, state.world_color) {
            (background::WORLD, Some([r, g, b])) => [r, g, b, 0.0],
            (background::VIEWPORT, _) => {
                let [r, g, b] = state.settings.background_color;
                [r, g, b, 1.0]
            }
            _ => self.theme.space_view3d.back.map(|v| f32::from(v) / 255.0),
        }
    }

    /// The theme's kind of background (`TH_BACKGROUND_TYPE`).
    #[must_use]
    pub fn theme_background_type(&self) -> u8 {
        self.theme.space_view3d.background_type
    }

    /// The theme as it is in the preferences.
    #[must_use]
    pub fn raw_theme(&self) -> &bTheme {
        &self.theme
    }

    /// How wide outlines are (`TH_OUTLINE_WIDTH`).
    #[must_use]
    pub fn theme_outline_width(&self) -> f32 {
        f32::from(self.theme.space_view3d.outline_width)
    }

    /// A colour of the grid mixed for the 3D view's axis lines, linear.
    #[must_use]
    pub fn axis_color(&self, axis: usize) -> [f32; 4] {
        let tui = &self.theme.tui;
        let c = [tui.xaxis, tui.yaxis, tui.zaxis].get(axis).copied().unwrap_or_default();
        linear(c.map(|v| f32::from(v) / 255.0))
    }
}

/// Object types, the original's numbers.
pub mod ob_kind {
    pub use super::ob_type::MESH;
    pub const EMPTY: i64 = 0;
    pub const CURVES_LEGACY: i64 = 2;
    pub const SURF: i64 = 3;
    pub const FONT: i64 = 4;
    pub const MBALL: i64 = 5;
    pub const LAMP: i64 = 10;
    pub const CAMERA: i64 = 11;
    pub const SPEAKER: i64 = 12;
    pub const LIGHTPROBE: i64 = 13;
    pub const LATTICE: i64 = 22;
    pub const ARMATURE: i64 = 25;
    pub const CURVES: i64 = 27;
    pub const POINTCLOUD: i64 = 28;
    pub const VOLUME: i64 = 29;
    pub const GREASE_PENCIL: i64 = 30;
}

/// `view3d_winmatrix`'s `rv3d->pixsize`: the size of a pixel one unit away from the view, or
/// anywhere in a view without perspective.
#[must_use]
pub fn pixel_size(state: &State) -> f32 {
    let persmat = state.winmat.mul(&state.viewmat);
    let [x, y, z, _] = persmat.0;
    // The larger of the two directions' scales.
    let v1 = [x[0], y[0], z[0]];
    let v2 = [x[1], y[1], z[1]];
    let len_px = 2.0 / blenlib::dot_v3(v1, v1).min(blenlib::dot_v3(v2, v2)).sqrt();
    len_px / state.size.0.max(state.size.1) as f32
}

fn cursor_colors(theme: &bTheme) -> CursorColors {
    let ts = &theme.space_view3d;
    let tui = &theme.tui;
    let rgb = |c: [f32; 4]| [c[0], c[1], c[2]];
    let plain = |c: [u8; 4]| rgb(c.map(|v| f32::from(v) / 255.0));
    let axes = [tui.xaxis, tui.yaxis, tui.zaxis];
    CursorColors {
        positive: axes.map(plain),
        negative: axes.map(|c| rgb(blend_shade(c, [255; 4], 0.25, -60))),
        inner: plain(ts.view_overlay),
    }
}

/// `ShapeInstanceBuf`: a shape drawn at many places.
#[derive(Debug)]
pub struct ShapeInstanceBuf<T: bytemuck::Pod> {
    pub data_buf: StorageVectorBuffer<T>,
}

/// Storage slots of the overlays' shaders: what is drawn many times, and the vertices of a shape
/// (the slot expanded batches are read from).
pub const DATA_SLOT: u32 = 0;

impl<T: bytemuck::Pod> ShapeInstanceBuf<T> {
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        Self { data_buf: StorageVectorBuffer::new(name) }
    }

    pub fn clear(&mut self) {
        self.data_buf.clear();
    }

    pub fn append(&mut self, data: T) {
        self.data_buf.append(data);
    }

    /// Draws `shape` for every item. Lines become quads (see overlay_common.wgsl).
    pub fn end_sync(&mut self, ctx: &Context, pass: &mut Pass, sub: SubPassId, shape: &Batch) {
        let n = self.data_buf.as_slice().len() as u32;
        if n == 0 {
            return;
        }
        self.data_buf.push_update(&ctx.device, &ctx.queue);
        if let Some(b) = self.data_buf.buffer() {
            pass.bind_storage(sub, DATA_SLOT, b);
        }
        let count = if shape.prim == PrimType::Tris { 1 } else { 2 };
        pass.draw_shape(sub, shape, (PrimType::Tris, count), n);
    }
}

pub type ExtraInstanceBuf = ShapeInstanceBuf<ExtraInstanceData>;

/// `LinePrimitiveBuf` and `PointPrimitiveBuf`: lines or points in world space.
#[derive(Debug)]
pub struct PrimitiveBuf {
    data_buf: StorageVectorBuffer<VertexData>,
    color_id: i32,
    /// Vertices each is drawn with.
    corners: u32,
    /// Points it is made of.
    points: u32,
}

impl PrimitiveBuf {
    #[must_use]
    pub fn lines(name: &'static str) -> Self {
        Self { data_buf: StorageVectorBuffer::new(name), color_id: 0, corners: 6, points: 2 }
    }

    #[must_use]
    pub fn points(name: &'static str) -> Self {
        Self { data_buf: StorageVectorBuffer::new(name), color_id: 0, corners: 6, points: 1 }
    }

    pub fn clear(&mut self) {
        self.data_buf.clear();
        self.color_id = 0;
    }

    fn push(&mut self, p: [f32; 3], color: [f32; 4]) {
        self.data_buf.append(VertexData { pos: [p[0], p[1], p[2], 0.0], color });
    }

    pub fn line(&mut self, start: [f32; 3], end: [f32; 3], color: [f32; 4]) {
        self.push(start, color);
        self.push(end, color);
    }

    pub fn line_with_colors(&mut self, start: [f32; 3], color_a: [f32; 4], end: [f32; 3], color_b: [f32; 4]) {
        self.push(start, color_a);
        self.push(end, color_b);
    }

    pub fn point(&mut self, position: [f32; 3], color: [f32; 4]) {
        self.push(position, color);
    }

    /// Lines in the one colour the shader knows by number (`TH_CAMERA_PATH`), not dashed.
    pub fn line_with_color_id(&mut self, start: [f32; 3], end: [f32; 3], color_id: i32) {
        self.color_id = color_id;
        self.line(start, end, [0.0; 4]);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data_buf.as_slice().is_empty()
    }

    pub fn end_sync(&mut self, ctx: &Context, pass: &mut Pass, sub: SubPassId) {
        let n = self.data_buf.as_slice().len() as u32 / self.points;
        if n == 0 {
            return;
        }
        self.data_buf.push_update(&ctx.device, &ctx.queue);
        if let Some(b) = self.data_buf.buffer() {
            pass.bind_storage(sub, DATA_SLOT, b);
        }
        pass.push_constant(sub, "colorid", self.color_id);
        pass.draw_procedural(sub, PrimType::Tris, 1, n * self.corners);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blenkernel::view3d::viewmatrix_from_rv3d;

    #[test]
    fn a_moved_view_knows_where_it_looks() {
        let settings = OverlaySettings { camera: Some(1), ..OverlaySettings::default() };
        // The original's view quaternion for "front" (view3d_utils.cc), and one of no axis.
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let front = viewmatrix_from_rv3d([h, -h, 0.0, 0.0], 12.0, [0.0; 3], 0);
        let x = 12.0 * 36.0 / 50.0;
        let mut ortho = Float4x4::IDENTITY;
        ortho.0[0][0] = 1.0 / x;
        ortho.0[1][1] = 2.0 / x;
        let s = settings.for_view(&front, &ortho, (960, 480), None);
        assert_eq!(s.view, view_axis::FRONT);
        assert!((s.dist - 12.0).abs() < 1e-4, "{}", s.dist);
        assert!(!s.through_camera);
        let tilted = viewmatrix_from_rv3d([0.9, -0.3, 0.1, 0.3], 12.0, [0.0; 3], 0);
        let camera = tilted.inverted().unwrap_or(Float4x4::IDENTITY);
        let s = settings.for_view(&tilted, &ortho, (960, 480), Some(&camera));
        assert_eq!(s.view, view_axis::USER);
        assert!(s.through_camera);
    }
}
