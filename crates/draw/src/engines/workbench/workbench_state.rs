// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_state.cc (v5.3.1): what a frame is
// drawn with, from the shading settings of the 3D view or the scene, and when the samples
// gathered so far have to be thrown away.

use super::workbench_materials::Material;
use super::workbench_shader_shared::LightingType;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_state::DrawState;
use blenlib::Float4x4;
use blenloader::StructRef;

/// `eView3DShading_Flag`.
pub mod shading_flag {
    pub const OBJECT_OUTLINE: i64 = 1 << 0;
    pub const XRAY: i64 = 1 << 1;
    pub const SHADOW: i64 = 1 << 2;
    pub const SPECULAR_HIGHLIGHT: i64 = 1 << 4;
    pub const CAVITY: i64 = 1 << 5;
    pub const MATCAP_FLIP_X: i64 = 1 << 6;
    pub const XRAY_WIREFRAME: i64 = 1 << 8;
    pub const WORLD_ORIENTATION: i64 = 1 << 9;
    pub const BACKFACE_CULLING: i64 = 1 << 10;
    pub const DEPTH_OF_FIELD: i64 = 1 << 11;
}

/// `eV3DShadingColorType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorType {
    #[default]
    Material,
    Random,
    Single,
    Texture,
    Object,
    Vertex,
}

impl ColorType {
    #[must_use]
    pub fn from_dna(v: i64) -> Self {
        match v {
            1 => Self::Random,
            2 => Self::Single,
            3 => Self::Texture,
            4 => Self::Object,
            5 => Self::Vertex,
            _ => Self::Material,
        }
    }
}

/// `View3DShading`, as far as this engine reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewShading {
    /// The object display type of the view: wireframe, solid, material preview, rendered.
    pub shading_type: i64,
    pub light: i64,
    pub color_type: ColorType,
    pub flag: i64,
    /// World space, screen space or both.
    pub cavity_type: i64,
    pub background_type: i64,
    pub studio_light: String,
    pub matcap: String,
    pub shadow_intensity: f32,
    pub single_color: [f32; 3],
    pub studiolight_rot_z: f32,
    pub object_outline_color: [f32; 3],
    pub xray_alpha: f32,
    pub xray_alpha_wire: f32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub background_color: [f32; 3],
    pub curvature_ridge_factor: f32,
    pub curvature_valley_factor: f32,
}

impl Default for ViewShading {
    /// The defaults in DNA_view3d_types.h.
    fn default() -> Self {
        Self {
            shading_type: draw_type::SOLID,
            light: 1,
            color_type: ColorType::Material,
            flag: shading_flag::SPECULAR_HIGHLIGHT,
            cavity_type: 1,
            background_type: 0,
            studio_light: String::new(),
            matcap: String::new(),
            shadow_intensity: 0.5,
            single_color: [0.8; 3],
            studiolight_rot_z: 0.0,
            object_outline_color: [0.0; 3],
            xray_alpha: 0.5,
            xray_alpha_wire: 0.0,
            cavity_valley_factor: 1.0,
            cavity_ridge_factor: 1.0,
            background_color: [0.05; 3],
            curvature_ridge_factor: 1.0,
            curvature_valley_factor: 1.0,
        }
    }
}

impl ViewShading {
    #[must_use]
    pub fn read(s: &StructRef<'_>) -> Self {
        let d = Self::default();
        let float = |n: &str, or: f32| s.float(n).unwrap_or(or);
        let text = |n: &str| s.string(n).map(|x| x.into_owned()).unwrap_or_default();
        Self {
            shading_type: s.int("type").unwrap_or(d.shading_type),
            light: s.int("light").unwrap_or(d.light),
            color_type: s.int("color_type").map_or(d.color_type, ColorType::from_dna),
            flag: s.int("flag").unwrap_or(d.flag),
            cavity_type: s.int("cavity_type").unwrap_or(d.cavity_type),
            background_type: s.int("background_type").unwrap_or(d.background_type),
            studio_light: text("studio_light"),
            matcap: text("matcap"),
            shadow_intensity: float("shadow_intensity", d.shadow_intensity),
            single_color: s.floats::<3>("single_color").unwrap_or(d.single_color),
            studiolight_rot_z: float("studiolight_rot_z", d.studiolight_rot_z),
            object_outline_color: s.floats::<3>("object_outline_color").unwrap_or(d.object_outline_color),
            xray_alpha: float("xray_alpha", d.xray_alpha),
            xray_alpha_wire: float("xray_alpha_wire", d.xray_alpha_wire),
            cavity_valley_factor: float("cavity_valley_factor", d.cavity_valley_factor),
            cavity_ridge_factor: float("cavity_ridge_factor", d.cavity_ridge_factor),
            background_color: s.floats::<3>("background_color").unwrap_or(d.background_color),
            curvature_ridge_factor: float("curvature_ridge_factor", d.curvature_ridge_factor),
            curvature_valley_factor: float("curvature_valley_factor", d.curvature_valley_factor),
        }
    }

    /// The shading of a running view, or of an evaluated scene's display settings.
    #[must_use]
    pub fn of(s: &dna::View3DShading) -> Self {
        Self {
            shading_type: i64::from(s.r#type),
            light: i64::from(s.light),
            color_type: ColorType::from_dna(i64::from(s.color_type)),
            flag: i64::from(s.flag),
            cavity_type: i64::from(s.cavity_type),
            background_type: i64::from(s.background_type),
            studio_light: dna::str_of(&s.studio_light).into_owned(),
            matcap: dna::str_of(&s.matcap).into_owned(),
            shadow_intensity: s.shadow_intensity,
            single_color: s.single_color,
            studiolight_rot_z: s.studiolight_rot_z,
            object_outline_color: s.object_outline_color,
            xray_alpha: s.xray_alpha,
            xray_alpha_wire: s.xray_alpha_wire,
            cavity_valley_factor: s.cavity_valley_factor,
            cavity_ridge_factor: s.cavity_ridge_factor,
            background_color: s.background_color,
            curvature_ridge_factor: s.curvature_ridge_factor,
            curvature_valley_factor: s.curvature_valley_factor,
        }
    }

    /// `SHADING_XRAY_ENABLED`.
    fn xray_enabled(&self) -> bool {
        let (flag, alpha) = self.xray();
        self.flag & flag != 0 && alpha < 1.0
    }

    fn xray(&self) -> (i64, f32) {
        if self.shading_type == draw_type::WIRE {
            (shading_flag::XRAY_WIREFRAME, self.xray_alpha_wire)
        } else {
            (shading_flag::XRAY, self.xray_alpha)
        }
    }
}

/// `SceneDisplay`: the solid mode settings of the scene, and the ones all views share.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneDisplay {
    pub light_direction: [f32; 3],
    pub shadow_shift: f32,
    pub shadow_focus: f32,
    pub matcap_ssao_distance: f32,
    pub matcap_ssao_attenuation: f32,
    pub matcap_ssao_samples: i64,
    /// Samples of a rendered view and of a render; 0 is no anti-aliasing.
    pub viewport_aa: i64,
    pub render_aa: i64,
    pub shading: ViewShading,
}

impl Default for SceneDisplay {
    fn default() -> Self {
        let s = 1.0 / 3.0f32.sqrt();
        Self {
            light_direction: [s, s, s],
            shadow_shift: 0.1,
            shadow_focus: 0.0,
            matcap_ssao_distance: 0.2,
            matcap_ssao_attenuation: 1.0,
            matcap_ssao_samples: 16,
            viewport_aa: 1,
            render_aa: 8,
            shading: ViewShading::default(),
        }
    }
}

impl SceneDisplay {
    #[must_use]
    pub fn of(s: &dna::SceneDisplay) -> Self {
        Self {
            light_direction: s.light_direction,
            shadow_shift: s.shadow_shift,
            shadow_focus: s.shadow_focus,
            matcap_ssao_distance: s.matcap_ssao_distance,
            matcap_ssao_attenuation: s.matcap_ssao_attenuation,
            matcap_ssao_samples: i64::from(s.matcap_ssao_samples).max(1),
            viewport_aa: i64::from(s.viewport_aa),
            render_aa: i64::from(s.render_aa),
            shading: ViewShading::of(&s.shading),
        }
    }
}

/// What depth of field needs of a camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraDof {
    pub enabled: bool,
    pub fstop: f32,
    /// `BKE_camera_sensor_size`.
    pub sensor: f32,
    /// `BKE_camera_object_dof_distance`.
    pub focus_distance: f32,
    pub lens: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub blades: f32,
    pub rotation: f32,
    pub ratio: f32,
}

impl CameraDof {
    /// Reads the evaluated data of a camera whose object is at `world`. `object_world` gives the place of
    /// the object it focuses on. A focus on a bone waits for armatures: its object is used.
    #[must_use]
    pub fn read(cam: &dna::Camera, world: &Float4x4, object_world: &dyn Fn(dna::Ptr) -> Option<Float4x4>) -> Self {
        const CAM_DOF_ENABLED: i16 = 1;
        let dof = &cam.dof;
        let focus_distance = match object_world(dof.focus_object) {
            Some(target) => {
                let [_, _, z, _] = world.0;
                let view_dir = blenlib::normalize_v3([z[0], z[1], z[2]]).0;
                blenlib::dot_v3(view_dir, blenlib::sub_v3(world.location(), target.location())).abs()
            }
            None => dof.focus_distance,
        };
        Self {
            enabled: dof.flag & CAM_DOF_ENABLED != 0,
            fstop: dof.aperture_fstop,
            sensor: blenkernel::camera::sensor_size(i64::from(cam.sensor_fit), cam.sensor_x, cam.sensor_y),
            focus_distance: focus_distance.max(1e-5),
            lens: cam.lens,
            clip_start: cam.clip_start,
            clip_end: cam.clip_end,
            blades: dof.aperture_blades as f32,
            rotation: dof.aperture_rotation,
            ratio: 1.0 / dof.aperture_ratio,
        }
    }
}

/// What the engine is asked to draw (`DRWContext` and the parts of the scene it reads).
#[derive(Debug, Clone)]
pub struct DrawInput {
    pub viewmat: Float4x4,
    /// Depth -1..1.
    pub winmat: Float4x4,
    pub size: (u32, u32),
    /// The view's own shading. `None` draws with the scene's, as renders and views in the
    /// "rendered" and "material preview" modes do.
    pub view_shading: Option<ViewShading>,
    pub display: SceneDisplay,
    /// The world's colour, the background of a render.
    pub world_color: Option<[f32; 3]>,
    /// The render leaves its background transparent.
    pub film_transparent: bool,
    /// All samples at once and final, instead of one per frame.
    pub is_scene_render: bool,
    pub camera: Option<CameraDof>,
    /// Planes that cut the view off, normals inside (`rv3d->clip`).
    pub clip_planes: Vec<[f32; 4]>,
    /// The preferences' viewport samples (`U.viewport_aa`).
    pub viewport_aa: i64,
    /// The view is being moved, or an animation played: one sample a frame.
    pub is_navigating: bool,
    /// Pixels per interface pixel (`U.pixelsize`).
    pub pixelsize: f32,
    /// Changes whenever anything in the scene does.
    pub scene_update: u64,
}

/// `SceneState`.
#[derive(Debug, Clone, Default)]
pub struct SceneState {
    pub shading: ViewShading,
    pub lighting_type: LightingType,
    pub resolution: (u32, u32),
    pub xray_mode: bool,
    pub cull_state: DrawState,
    pub clip_planes: Vec<[f32; 4]>,
    pub background_color: [f32; 4],
    pub draw_cavity: bool,
    pub draw_curvature: bool,
    pub draw_shadows: bool,
    pub draw_outline: bool,
    pub draw_dof: bool,
    pub draw_aa: bool,
    pub draw_object_id: bool,
    /// The sample drawn now, of how many.
    pub sample: u32,
    pub samples_len: u32,
    /// All samples are drawn and nothing changed since.
    pub render_finished: bool,
    pub material_override: Material,
    pub material_attribute_color: Material,
    view_projection: Option<Float4x4>,
    display: SceneDisplay,
    camera: Option<CameraDof>,
    scene_update: u64,
    reset_taa_next_sample: bool,
}

impl SceneState {
    /// Works out what this frame draws with.
    pub fn init(&mut self, input: &DrawInput) {
        let mut reset_taa = self.reset_taa_next_sample || input.scene_update != self.scene_update;
        self.scene_update = input.scene_update;
        self.reset_taa_next_sample = false;
        if self.resolution != input.size {
            self.resolution = input.size;
            reset_taa = true;
        }
        let is_render_mode = input.view_shading.is_none();
        let mut shading = input.view_shading.clone().unwrap_or_else(|| input.display.shading.clone());
        self.cull_state =
            if shading.flag & shading_flag::BACKFACE_CULLING != 0 { DrawState::CULL_BACK } else { DrawState::NO_DRAW };
        if self.clip_planes != input.clip_planes {
            self.clip_planes.clone_from(&input.clip_planes);
            reset_taa = true;
        }

        if shading.shading_type < draw_type::SOLID {
            shading.light = 0;
            shading.color_type = ColorType::Object;
            shading.xray_alpha = 0.0;
        } else if shading.xray_enabled() {
            shading.xray_alpha = shading.xray().1;
        } else {
            shading.xray_alpha = 1.0;
        }
        self.xray_mode = shading.xray_alpha != 1.0;
        if self.xray_mode {
            // Options that transparency does not support.
            shading.flag &= !(shading_flag::SHADOW | shading_flag::CAVITY | shading_flag::DEPTH_OF_FIELD);
        }
        if shading != self.shading || input.display != self.display || input.camera != self.camera {
            reset_taa = true;
        }
        self.display.clone_from(&input.display);
        self.camera = input.camera;
        self.lighting_type = LightingType::from_v3d(shading.light);
        self.material_override = Material::from_color(shading.single_color);
        self.material_attribute_color = Material::from_color([-1.0; 3]);

        self.background_color = [0.0; 4];
        if is_render_mode && !input.film_transparent {
            const BACKGROUND_VIEWPORT: i64 = 2;
            let color = if shading.background_type == BACKGROUND_VIEWPORT {
                Some(shading.background_color)
            } else {
                input.world_color
            };
            if let Some([r, g, b]) = color {
                self.background_color = [r, g, b, 1.0];
            }
        }
        let matrix = input.winmat.mul(&input.viewmat);
        if Some(matrix) != self.view_projection {
            self.view_projection = Some(matrix);
            reset_taa = true;
        }
        if input.is_navigating {
            reset_taa = true;
            self.reset_taa_next_sample = true;
        }

        let mut samples_len = if input.is_scene_render {
            input.display.render_aa
        } else if is_render_mode {
            input.display.viewport_aa
        } else {
            input.viewport_aa
        };
        if input.is_navigating {
            samples_len = samples_len.min(1);
        }
        // No samples means no anti-aliasing.
        self.draw_aa = samples_len > 0;
        let samples_len = samples_len.max(1) as u32;
        if self.samples_len != samples_len {
            self.samples_len = samples_len;
            reset_taa = true;
        }

        let flag = |f: i64| shading.flag & f != 0;
        self.draw_cavity = flag(shading_flag::CAVITY) && matches!(shading.cavity_type, 0 | 2);
        self.draw_curvature = flag(shading_flag::CAVITY) && matches!(shading.cavity_type, 1 | 2);
        self.draw_shadows = flag(shading_flag::SHADOW);
        self.draw_outline = flag(shading_flag::OBJECT_OUTLINE);
        self.draw_dof = input.camera.is_some_and(|c| c.enabled) && flag(shading_flag::DEPTH_OF_FIELD);
        self.draw_object_id = self.draw_outline || self.draw_curvature;
        self.shading = shading;

        if reset_taa || self.samples_len <= 1 {
            self.sample = 0;
        } else {
            self.sample += 1;
        }
        self.render_finished = self.sample >= self.samples_len && self.samples_len > 1;
    }
}

/// `ObjectState`: how one object is coloured, and whether it casts a shadow. Sculpt and paint
/// modes, which have their say in this too, wait for those modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectState {
    pub color_type: ColorType,
    pub draw_shadow: bool,
    pub use_per_material_batches: bool,
}

impl ObjectState {
    #[must_use]
    pub fn new(state: &SceneState, ob: &ObjectRef, has_color: bool, has_uv: bool) -> Self {
        use crate::intern::draw_context::draw_extra::DRAW_NO_SHADOW_CAST;
        let color_type = match state.shading.color_type {
            ColorType::Texture if !has_uv || ob.dt < draw_type::TEXTURE => ColorType::Material,
            ColorType::Vertex if !has_color => ColorType::Material,
            c => c,
        };
        Self {
            color_type,
            draw_shadow: state.draw_shadows && ob.dtx & DRAW_NO_SHADOW_CAST == 0,
            use_per_material_batches: matches!(color_type, ColorType::Texture | ColorType::Material),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> DrawInput {
        DrawInput {
            viewmat: Float4x4::IDENTITY,
            winmat: Float4x4::IDENTITY,
            size: (64, 32),
            view_shading: Some(ViewShading::default()),
            display: SceneDisplay::default(),
            world_color: None,
            film_transparent: false,
            is_scene_render: false,
            camera: None,
            clip_planes: Vec::new(),
            viewport_aa: 8,
            is_navigating: false,
            pixelsize: 1.0,
            scene_update: 1,
        }
    }

    #[test]
    fn samples_gather_until_something_changes() {
        let mut s = SceneState::default();
        let mut i = input();
        for n in 0..8 {
            s.init(&i);
            assert_eq!((s.sample, s.render_finished), (n, false));
        }
        s.init(&i);
        assert!(s.render_finished);
        i.viewmat = Float4x4::from_cols([[0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0; 4]]);
        s.init(&i);
        assert_eq!((s.sample, s.render_finished), (0, false));
        // Moving the view draws one sample a frame, and starts over when it stops.
        i.is_navigating = true;
        s.init(&i);
        assert_eq!((s.sample, s.samples_len), (0, 1));
        i.is_navigating = false;
        s.init(&i);
        assert_eq!((s.sample, s.samples_len), (0, 8));
        s.init(&i);
        assert_eq!(s.sample, 1);
    }

    #[test]
    fn xray_turns_off_what_it_cannot_draw() {
        let mut s = SceneState::default();
        let mut i = input();
        if let Some(v) = &mut i.view_shading {
            v.flag |= shading_flag::XRAY | shading_flag::SHADOW | shading_flag::CAVITY;
        }
        s.init(&i);
        assert!(s.xray_mode && !s.draw_shadows && !s.draw_curvature);
        assert_eq!(s.shading.xray_alpha, 0.5);
        if let Some(v) = &mut i.view_shading {
            v.xray_alpha = 1.0;
        }
        s.init(&i);
        assert!(!s.xray_mode && s.draw_shadows && s.draw_curvature);
    }
}
