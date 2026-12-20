// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Made by tools/make_dna_defaults.py from source/blender/makesdna/DNA_*.h (v5.3.1); don't edit.

//! The values the members of new structs start with (the initializers in the original's structs).
//! Members without one are zero.

use super::*;

impl DnaDefault for bAnimVizSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.path_viewflag = 6;
        s.path_sf = 1;
        s.path_ef = 250;
        s.path_bc = 10;
        s.path_ac = 10;
        s
    }
}

impl DnaDefault for bPoseChannel_Runtime {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.bone_index = -1;
        s
    }
}

impl DnaDefault for bPoseChannel {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.custom_scale_xyz = [1.0; 3];
        s.scale = [1.0; 3];
        s.quat = [1.0, 0.0, 0.0, 0.0];
        s.scale_in = [1.0; 3];
        s.scale_out = [1.0; 3];
        s.runtime = bPoseChannel_Runtime::dna_default();
        s
    }
}

impl DnaDefault for bPose {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.avs = bAnimVizSettings::dna_default();
        s
    }
}

impl DnaDefault for bAction {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.last_slot_handle = 929201141;
        s
    }
}

impl DnaDefault for ActionLayer {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.influence = 1.0;
        s
    }
}

impl DnaDefault for ActionStrip {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.data_index = -1;
        s.frame_start = f32::NEG_INFINITY;
        s.frame_end = f32::INFINITY;
        s
    }
}

impl DnaDefault for Bone {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.drawtype = -1;
        s.scale_in = [1.0; 3];
        s.scale_out = [1.0; 3];
        s
    }
}

impl DnaDefault for bArmature {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 2048;
        s.deformflag = 3;
        s.layer = 1;
        s
    }
}

impl DnaDefault for AssetMetaData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.preferred_import_method = 1;
        s
    }
}

impl DnaDefault for AssetLibraryReference {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.r#type = 1;
        s.custom_library_index = -1;
        s
    }
}

impl DnaDefault for Brush {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mtex = MTex::dna_default();
        s.mask_mtex = MTex::dna_default();
        s.ob_mode = 30;
        s.weight = 1.0;
        s.size = 70;
        s.flag = 262148;
        s.sampling_flag = 1;
        s.stroke_method = 3;
        s.input_samples = 1;
        s.spacing = 10;
        s.smooth_stroke_radius = 75;
        s.smooth_stroke_factor = 0.9;
        s.rate = 0.1;
        s.color = [1.0; 3];
        s.alpha = 1.0;
        s.tip_roundness = 1.0;
        s.tip_scale_x = 1.0;
        s.rgb = [1.0; 3];
        s.dash_ratio = 1.0;
        s.dash_samples = 20;
        s.sculpt_brush_type = 1;
        s.crease_pinch_factor = 0.5;
        s.normal_radius_factor = 0.5;
        s.area_radius_factor = 0.5;
        s.wet_paint_radius_factor = 0.5;
        s.plane_trim = 0.5;
        s.disconnected_distance_max = 0.1;
        s.automasking_boundary_edges_propagation_steps = 1;
        s.automasking_start_normal_limit = 0.34906584;
        s.automasking_start_normal_falloff = 0.25;
        s.automasking_view_normal_limit = 1.570796;
        s.automasking_view_normal_falloff = 0.25;
        s.pose_smooth_iterations = 4;
        s.pose_ik_segments = 1;
        s.cloth_mass = 1.0;
        s.cloth_damping = 0.01;
        s.cloth_sim_limit = 2.5;
        s.cloth_sim_falloff = 0.75;
        s.texture_overlay_alpha = 33;
        s.mask_overlay_alpha = 33;
        s.cursor_overlay_alpha = 33;
        s.unprojected_size = 0.1;
        s.blur_kernel_radius = 2;
        s.fill_threshold = 0.2;
        s.add_col = [1.0, 0.39, 0.39, 0.9];
        s.sub_col = [0.39, 0.39, 1.0, 0.9];
        s.stencil_pos = [256.0; 2];
        s.stencil_dimension = [256.0; 2];
        s.mask_stencil_pos = [256.0; 2];
        s.mask_stencil_dimension = [256.0; 2];
        s.automasking_cavity_factor = 1.0;
        s.unified_paint_flags = 9;
        s
    }
}

impl DnaDefault for CacheFile {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.scale = 1.0;
        s
    }
}

impl DnaDefault for CameraStereoSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.interocular_distance = 0.065;
        s.convergence_distance = 1.95;
        s.pole_merge_angle_from = 1.0471976;
        s.pole_merge_angle_to = 1.3089969;
        s
    }
}

impl DnaDefault for CameraBGImage {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.cuser = MovieClipUser::dna_default();
        s
    }
}

impl DnaDefault for CameraDOFSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.focus_distance = 10.0;
        s.aperture_fstop = 2.8;
        s.aperture_ratio = 1.0;
        s
    }
}

impl DnaDefault for Camera {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 4;
        s.passepartalpha = 0.5;
        s.clip_start = 0.1;
        s.clip_end = 1000.0;
        s.lens = 50.0;
        s.ortho_scale = 6.0;
        s.drawsize = 1.0;
        s.sensor_x = 36.0;
        s.sensor_y = 24.0;
        s.panorama_type = 2;
        s.fisheye_fov = 3.1415927;
        s.fisheye_lens = 10.5;
        s.latitude_min = -1.5707964;
        s.latitude_max = 1.5707964;
        s.longitude_min = -3.1415927;
        s.longitude_max = 3.1415927;
        s.fisheye_polynomial_k0 = -1.1735144e-05;
        s.fisheye_polynomial_k1 = -0.019988736;
        s.fisheye_polynomial_k2 = -3.3525323e-06;
        s.fisheye_polynomial_k3 = 3.0992753e-06;
        s.fisheye_polynomial_k4 = -2.6064647e-08;
        s.central_cylindrical_range_u_min = -3.1415927;
        s.central_cylindrical_range_u_max = 3.1415927;
        s.central_cylindrical_range_v_min = -1.0;
        s.central_cylindrical_range_v_max = 1.0;
        s.central_cylindrical_radius = 1.0;
        s.dof = CameraDOFSettings::dna_default();
        s.stereo = CameraStereoSettings::dna_default();
        s.composition_guide_color = [0.5, 0.5, 0.5, 1.0];
        s
    }
}

impl DnaDefault for ClothSimSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.Cvi = 1.0;
        s.gravity = [0.0, 0.0, -9.81];
        s.mass = 0.3;
        s.shear = 5.0;
        s.bending = 0.5;
        s.max_bend = 0.5;
        s.max_shear = 5.0;
        s.timescale = 1.0;
        s.time_scale = 1.0;
        s.maxgoal = 1.0;
        s.eff_force_scale = 1000.0;
        s.eff_wind_scale = 250.0;
        s.goalspring = 1.0;
        s.pressure_factor = 1.0;
        s.bending_damping = 0.5;
        s.voxel_cell_size = 0.1;
        s.stepsPerFrame = 5;
        s.flags = 512;
        s.maxspringlen = 10;
        s.presets = 2;
        s.bending_model = 1;
        s.tension = 15.0;
        s.compression = 15.0;
        s.max_tension = 15.0;
        s.max_compression = 15.0;
        s.tension_damp = 5.0;
        s.compression_damp = 5.0;
        s.shear_damp = 5.0;
        s.internal_spring_max_diversion = 0.7853982;
        s.internal_tension = 15.0;
        s.internal_compression = 15.0;
        s.max_internal_tension = 15.0;
        s.max_internal_compression = 15.0;
        s
    }
}

impl DnaDefault for ClothCollSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.epsilon = 0.015;
        s.self_friction = 5.0;
        s.friction = 5.0;
        s.selfepsilon = 0.015;
        s.flags = 2;
        s.loop_count = 2;
        s
    }
}

impl DnaDefault for CollectionObject {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.sort_index = -1;
        s.parented_sort_index = -1;
        s
    }
}

impl DnaDefault for CollectionChild {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.sort_index = -1;
        s
    }
}

impl DnaDefault for Collection {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.color_tag = -1;
        s
    }
}

impl DnaDefault for bConstraint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.enforce = 1.0;
        s
    }
}

impl DnaDefault for bConstraintTarget {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.r#type = 1;
        s
    }
}

impl DnaDefault for bTrackToConstraint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.reserved2 = 1;
        s
    }
}

impl DnaDefault for bSizeLikeConstraint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 16;
        s
    }
}

impl DnaDefault for bChildOfConstraint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 511;
        s
    }
}

impl DnaDefault for Curve {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.texspace_size = [1.0; 3];
        s.ob_type = 2;
        s.texspace_flag = 1;
        s.twist_mode = 3;
        s.smallcaps_scale = 0.75;
        s.pathlen = 100;
        s.bevresol = 4;
        s.flag = 4160;
        s.resolu = 12;
        s.resolv = 12;
        s.spacing = 1.0;
        s.linedist = 1.0;
        s.fsize = 1.0;
        s.wordspace = 1.0;
        s.ulheight = 0.05;
        s.bevfac2 = 1.0;
        s
    }
}

impl DnaDefault for CurvesGeometry {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.attributes_active_index = -1;
        s
    }
}

impl DnaDefault for Curves {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.geometry = CurvesGeometry::dna_default();
        s.surface_collision_distance = 0.005;
        s
    }
}

impl DnaDefault for FluidDomainSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.imat[0] = [1.0, 0.0, 0.0, 0.0];
        s.imat[1] = [0.0, 1.0, 0.0, 0.0];
        s.imat[2] = [0.0, 0.0, 1.0, 0.0];
        s.imat[3] = [0.0, 0.0, 0.0, 1.0];
        s.obmat[0] = [1.0, 0.0, 0.0, 0.0];
        s.obmat[1] = [0.0, 1.0, 0.0, 0.0];
        s.obmat[2] = [0.0, 0.0, 1.0, 0.0];
        s.obmat[3] = [0.0, 0.0, 0.0, 1.0];
        s.fluidmat[0] = [1.0, 0.0, 0.0, 0.0];
        s.fluidmat[1] = [0.0, 1.0, 0.0, 0.0];
        s.fluidmat[2] = [0.0, 0.0, 1.0, 0.0];
        s.fluidmat[3] = [0.0, 0.0, 0.0, 1.0];
        s.fluidmat_wt[0] = [1.0, 0.0, 0.0, 0.0];
        s.fluidmat_wt[1] = [0.0, 1.0, 0.0, 0.0];
        s.fluidmat_wt[2] = [0.0, 0.0, 1.0, 0.0];
        s.fluidmat_wt[3] = [0.0, 0.0, 0.0, 1.0];
        s.boundary_width = 1;
        s.adapt_margin = 4;
        s.adapt_threshold = 0.002;
        s.maxres = 32;
        s.solver_res = 3;
        s.flags = 776;
        s.gravity = [0.0, 0.0, -9.81];
        s.alpha = 1.0;
        s.beta = 1.0;
        s.diss_speed = 5;
        s.highres_sampling = 2;
        s.burning_rate = 0.75;
        s.flame_smoke = 1.0;
        s.flame_vorticity = 0.5;
        s.flame_ignition = 1.5;
        s.flame_max_temp = 3.0;
        s.flame_smoke_color = [0.7; 3];
        s.noise_strength = 1.0;
        s.noise_pos_scale = 2.0;
        s.noise_time_anim = 0.1;
        s.noise_scale = 2;
        s.particle_randomness = 0.1;
        s.particle_number = 2;
        s.particle_minimum = 8;
        s.particle_maximum = 16;
        s.particle_radius = 1.0;
        s.particle_band_width = 3.0;
        s.fractions_threshold = 0.05;
        s.fractions_distance = 0.5;
        s.flip_ratio = 0.97;
        s.simulation_method = 1;
        s.viscosity_value = 0.05;
        s.viscosity_base = 1.0;
        s.viscosity_exponent = 6;
        s.mesh_concave_upper = 3.5;
        s.mesh_concave_lower = 0.4;
        s.mesh_particle_radius = 2.0;
        s.mesh_smoothen_pos = 1;
        s.mesh_smoothen_neg = 1;
        s.mesh_scale = 2;
        s.particle_scale = 1;
        s.sndparticle_tau_min_wc = 2.0;
        s.sndparticle_tau_max_wc = 8.0;
        s.sndparticle_tau_min_ta = 5.0;
        s.sndparticle_tau_max_ta = 20.0;
        s.sndparticle_tau_min_k = 1.0;
        s.sndparticle_tau_max_k = 5.0;
        s.sndparticle_k_wc = 200;
        s.sndparticle_k_ta = 40;
        s.sndparticle_k_b = 0.5;
        s.sndparticle_k_d = 0.6;
        s.sndparticle_l_min = 10.0;
        s.sndparticle_l_max = 25.0;
        s.sndparticle_potential_radius = 2;
        s.sndparticle_update_radius = 2;
        s.guide_alpha = 2.0;
        s.guide_beta = 5;
        s.guide_vel_factor = 2.0;
        s.cache_frame_start = 1;
        s.cache_frame_end = 250;
        s.cache_mesh_format = 16;
        s.cache_data_format = 2;
        s.cache_particle_format = 2;
        s.cache_noise_format = 2;
        s.time_scale = 1.0;
        s.cfl_condition = 2.0;
        s.timesteps_minimum = 1;
        s.timesteps_maximum = 4;
        s.slice_per_voxel = 5.0;
        s.slice_depth = 0.5;
        s.display_thickness = 1.0;
        s.grid_scale = 1.0;
        s.vector_scale = 1.0;
        s.gridlines_upper_bound = 1.0;
        s.gridlines_range_color = [1.0, 0.0, 0.0, 1.0];
        s.vector_scale_with_magnitude = 1;
        s.vector_draw_mac_components = 7;
        s.velocity_scale = 1.0;
        s.clipping = 1e-06;
        s
    }
}

impl DnaDefault for FluidFlowSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.vel_multi = 1.0;
        s.density = 1.0;
        s.color = [0.7; 3];
        s.fuel_amount = 1.0;
        s.temperature = 1.0;
        s.surface_distance = 1.0;
        s.particle_size = 1.0;
        s.texture_size = 1.0;
        s.r#type = 1;
        s.behavior = 2;
        s.source = 1;
        s.flags = 50;
        s
    }
}

impl DnaDefault for FluidEffectorSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flags = 2;
        s.vel_multi = 1.0;
        s.guide_mode = 2;
        s
    }
}

impl DnaDefault for bGPDlayer {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.gcolor_prev = [0.302, 0.851, 0.302];
        s.gcolor_next = [0.25, 0.1, 1.0];
        s
    }
}

impl DnaDefault for NoiseGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 17;
        s.factor = 0.5;
        s.step = 4;
        s.seed = 1;
        s
    }
}

impl DnaDefault for SubdivGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.level = 1;
        s
    }
}

impl DnaDefault for ThickGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.thickness_fac = 1.0;
        s.thickness = 30;
        s
    }
}

impl DnaDefault for TimeGpencilModifierSegment {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.seg_start = 1;
        s.seg_end = 2;
        s.seg_repeat = 1;
        s
    }
}

impl DnaDefault for TimeGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 2;
        s.offset = 1;
        s.frame_scale = 1.0;
        s.sfra = 1;
        s.efra = 250;
        s.segments_len = 1;
        s
    }
}

impl DnaDefault for ColorGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.hsv = [0.5, 1.0, 1.0];
        s
    }
}

impl DnaDefault for OpacityGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.factor = 1.0;
        s.hardness = 1.0;
        s
    }
}

impl DnaDefault for OutlineGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 16;
        s.thickness = 1;
        s.subdiv = 3;
        s
    }
}

impl DnaDefault for ArrayGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.count = 2;
        s.flag = 256;
        s.shift = [1.0, 0.0, 0.0];
        s.seed = 1;
        s
    }
}

impl DnaDefault for BuildGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.start_frame = 1.0;
        s.end_frame = 125.0;
        s.length = 100.0;
        s.speed_fac = 1.2;
        s.speed_maxgap = 0.5;
        s
    }
}

impl DnaDefault for LatticeGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.strength = 1.0;
        s
    }
}

impl DnaDefault for LengthGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 16;
        s.start_fac = 0.1;
        s.end_fac = 0.1;
        s.overshoot_fac = 0.1;
        s.step = 4;
        s.point_density = 30.0;
        s.max_angle = 2.9670596;
        s
    }
}

impl DnaDefault for DashGpencilModifierSegment {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.dash = 2;
        s.gap = 1;
        s.radius = 1.0;
        s.opacity = 1.0;
        s.mat_nr = -1;
        s
    }
}

impl DnaDefault for DashGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.segments_len = 1;
        s
    }
}

impl DnaDefault for MirrorGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 8;
        s
    }
}

impl DnaDefault for HookGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.falloff_type = 3;
        s.parentinv[0] = [1.0, 0.0, 0.0, 0.0];
        s.parentinv[1] = [0.0, 1.0, 0.0, 0.0];
        s.parentinv[2] = [0.0, 0.0, 1.0, 0.0];
        s.parentinv[3] = [0.0, 0.0, 0.0, 1.0];
        s.force = 0.5;
        s
    }
}

impl DnaDefault for SimplifyGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.step = 1;
        s.length = 0.1;
        s.distance = 0.1;
        s
    }
}

impl DnaDefault for OffsetGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.stroke_step = 1;
        s
    }
}

impl DnaDefault for SmoothGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 1;
        s.factor = 1.0;
        s.step = 1;
        s
    }
}

impl DnaDefault for ArmatureGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.deformflag = 1;
        s
    }
}

impl DnaDefault for MultiplyGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.duplications = 3;
        s.distance = 0.1;
        s.fading_center = 0.5;
        s.fading_thickness = 0.5;
        s.fading_opacity = 0.5;
        s
    }
}

impl DnaDefault for TintGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mode = 2;
        s.factor = 0.5;
        s.radius = 1.0;
        s.rgb = [1.0; 3];
        s
    }
}

impl DnaDefault for TextureGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.uv_scale = 1.0;
        s.fill_scale = 1.0;
        s.fit_method = 1;
        s
    }
}

impl DnaDefault for WeightProxGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.dist_end = 20.0;
        s
    }
}

impl DnaDefault for WeightAngleGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.axis = 1;
        s
    }
}

impl DnaDefault for LineartGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.edge_types = 55;
        s.overscan = 0.1;
        s.shadow_camera_size = 200.0;
        s.shadow_camera_near = 0.1;
        s.shadow_camera_far = 200.0;
        s.opacity = 1.0;
        s.thickness = 25;
        s.crease_threshold = 2.443461;
        s.chaining_image_threshold = 0.001;
        s.calculation_flags = 327956;
        s.stroke_depth_offset = 0.05;
        s
    }
}

impl DnaDefault for ShrinkwrapGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.keep_dist = 0.05;
        s.shrink_opts = 1;
        s.smooth_factor = 0.05;
        s.smooth_step = 1;
        s
    }
}

impl DnaDefault for EnvelopeGpencilModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mode = 1;
        s.mat_nr = -1;
        s.thickness = 1.0;
        s.strength = 1.0;
        s.spread = 10;
        s
    }
}

impl DnaDefault for GreasePencilDrawing {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.geometry = CurvesGeometry::dna_default();
        s
    }
}

impl DnaDefault for GreasePencilLayer {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.scale = [1.0; 3];
        s
    }
}

impl DnaDefault for GreasePencilOnionSkinningSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.opacity = 0.5;
        s.mode = 1;
        s.flag = 3;
        s.filter = 31;
        s.num_frames_before = 1;
        s.num_frames_after = 1;
        s.color_before = [0.145098, 0.419608, 0.137255];
        s.color_after = [0.12549, 0.082353, 0.529412];
        s
    }
}

impl DnaDefault for GreasePencil {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.attributes_active_index = -1;
        s.flag = 1;
        s.onion_skinning_settings = GreasePencilOnionSkinningSettings::dna_default();
        s
    }
}

impl DnaDefault for Image {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.seam_margin = 8;
        s.gen_x = 1024;
        s.gen_y = 1024;
        s.gen_type = 1;
        s.aspx = 1.0;
        s.aspy = 1.0;
        s
    }
}

impl DnaDefault for Lattice {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 1;
        s.typeu = 2;
        s.typev = 2;
        s.typew = 2;
        s.actbp = -1;
        s
    }
}

impl DnaDefault for ViewLayerEEVEE {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.ambient_occlusion_distance = 10.0;
        s.denoising_pass_flags = 2;
        s
    }
}

impl DnaDefault for ViewLayer {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 5;
        s.layflag = 32767;
        s.passflag = 1;
        s.pass_alpha_threshold = 0.5;
        s.cryptomatte_flag = 8;
        s.cryptomatte_levels = 6;
        s.eevee = ViewLayerEEVEE::dna_default();
        s
    }
}

impl DnaDefault for Light {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mode = 2097153;
        s.r = 1.0;
        s.g = 1.0;
        s.b = 1.0;
        s.temperature = 6500.0;
        s.energy = 10.0;
        s.spotsize = 0.7853982;
        s.spotblend = 0.15;
        s.area_size = 0.25;
        s.area_sizey = 0.25;
        s.area_sizez = 0.25;
        s.area_spread = 3.1415927;
        s.sun_angle = 0.009180432;
        s.clipsta = 0.05;
        s.cascade_max_dist = 200.0;
        s.cascade_exponent = 0.8;
        s.cascade_fade = 0.1;
        s.cascade_count = 4;
        s.diff_fac = 1.0;
        s.spec_fac = 1.0;
        s.transmission_fac = 1.0;
        s.volume_fac = 1.0;
        s.att_dist = 40.0;
        s.shadow_filter_radius = 1.0;
        s.shadow_maximum_resolution = 0.001;
        s.shadow_jitter_overblur = 10.0;
        s.energy_deprecated = 10.0;
        s
    }
}

impl DnaDefault for LightProbe {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 2;
        s.grid_flag = 6;
        s.distinf = 2.5;
        s.distpar = 2.5;
        s.falloff = 0.2;
        s.clipsta = 0.8;
        s.clipend = 20.0;
        s.vis_bias = 1.0;
        s.vis_blur = 0.2;
        s.intensity = 1.0;
        s.grid_resolution_x = 4;
        s.grid_resolution_y = 4;
        s.grid_resolution_z = 4;
        s.grid_bake_samples = 2048;
        s.grid_surface_bias = 0.05;
        s.grid_escape_bias = 0.1;
        s.grid_normal_bias = 0.3;
        s.grid_facing_bias = 0.5;
        s.grid_validity_threshold = 0.4;
        s.grid_dilation_threshold = 0.5;
        s.grid_dilation_radius = 1.0;
        s.grid_clamp_indirect = 10.0;
        s.grid_surfel_density = 20;
        s.data_display_size = 0.1;
        s
    }
}

impl DnaDefault for FreestyleLineStyle {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.alpha = 1.0;
        s.thickness = 3.0;
        s.thickness_position = 1;
        s.thickness_ratio = 0.5;
        s.flag = 10242;
        s.caps = 1;
        s.chaining = 1;
        s.rounds = 3;
        s.split_length = 100.0;
        s.max_length = 10000.0;
        s.chain_count = 10;
        s.sort_key = 1;
        s.integration_type = 1;
        s.texstep = 1.0;
        s.panel = 1;
        s
    }
}

impl DnaDefault for MaskParent {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.id_type = 17229;
        s
    }
}

impl DnaDefault for MaskSplinePoint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.parent = MaskParent::dna_default();
        s
    }
}

impl DnaDefault for MaskSpline {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.parent = MaskParent::dna_default();
        s
    }
}

impl DnaDefault for MaskLayer {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.fill_solver = 1;
        s
    }
}

impl DnaDefault for MaterialLineArt {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mat_occlusion = 1;
        s
    }
}

impl DnaDefault for Material {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.r = 0.8;
        s.g = 0.8;
        s.b = 0.8;
        s.a = 1.0;
        s.specr = 1.0;
        s.specg = 1.0;
        s.specb = 1.0;
        s.spec = 0.5;
        s.roughness = 0.4;
        s.pr_type = 1;
        s.alpha_threshold = 0.5;
        s.blend_shadow = 1;
        s.blend_flag = 64;
        s.lineart = MaterialLineArt::dna_default();
        s
    }
}

impl DnaDefault for Mesh {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.attributes_active_index = -1;
        s.texspace_size = [1.0; 3];
        s.texspace_flag = 1;
        s.editflag = 1;
        s.flag = 16640;
        s.remesh_voxel_size = 0.1;
        s.face_sets_color_default = 1;
        s.radial_symmetry = [1; 3];
        s
    }
}

impl DnaDefault for MetaBall {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.texspace_flag = 1;
        s.texspace_size = [1.0; 3];
        s.wiresize = 0.4;
        s.rendersize = 0.2;
        s.thresh = 0.6;
        s
    }
}

impl DnaDefault for SubsurfModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.levels = 1;
        s.renderLevels = 2;
        s.flags = 20;
        s.uv_smooth = 4;
        s.quality = 3;
        s.adaptive_pixel_size = 1.0;
        s.adaptive_object_edge_length = 0.01;
        s
    }
}

impl DnaDefault for LatticeModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.strength = 1.0;
        s
    }
}

impl DnaDefault for CurveModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.defaxis = 1;
        s
    }
}

impl DnaDefault for BuildModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.start = 1.0;
        s.length = 100.0;
        s
    }
}

impl DnaDefault for ArrayModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.offset = [1.0, 0.0, 0.0];
        s.scale = [1.0, 0.0, 0.0];
        s.merge_dist = 0.01;
        s.offset_type = 2;
        s.count = 2;
        s
    }
}

impl DnaDefault for MirrorModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 72;
        s.tolerance = 0.001;
        s.bisect_threshold = 0.001;
        s.use_correct_order_on_merge = 1;
        s
    }
}

impl DnaDefault for EdgeSplitModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.split_angle = 0.5235988;
        s.flags = 6;
        s
    }
}

impl DnaDefault for BevelModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.value = 0.1;
        s.res = 1;
        s.lim_flags = 8;
        s.mat = -1;
        s.affect_type = 1;
        s.profile = 0.5;
        s.bevel_angle = 0.5235988;
        s.spread = 0.1;
        set_str(&mut s.edge_weight_name, "bevel_weight_edge");
        set_str(&mut s.vertex_weight_name, "bevel_weight_vert");
        s
    }
}

impl DnaDefault for DisplaceModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.strength = 1.0;
        s.direction = 3;
        s.midlevel = 0.5;
        s
    }
}

impl DnaDefault for UVProjectModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.projectors_num = 1;
        s.aspectx = 1.0;
        s.aspecty = 1.0;
        s.scalex = 1.0;
        s.scaley = 1.0;
        s
    }
}

impl DnaDefault for DecimateModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.percent = 1.0;
        s.angle = 0.08726646;
        s.defgrp_factor = 1.0;
        s
    }
}

impl DnaDefault for SmoothModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.fac = 0.5;
        s.flag = 14;
        s.repeat = 1;
        s
    }
}

impl DnaDefault for CastModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.fac = 0.5;
        s.flag = 46;
        s
    }
}

impl DnaDefault for WaveModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 238;
        s.height = 0.5;
        s.width = 1.5;
        s.narrow = 1.5;
        s.speed = 0.25;
        s.damp = 10.0;
        s
    }
}

impl DnaDefault for ArmatureModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.deformflag = 1;
        s
    }
}

impl DnaDefault for HookModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.falloff_type = 3;
        s.parentinv[0] = [1.0, 0.0, 0.0, 0.0];
        s.parentinv[1] = [0.0, 1.0, 0.0, 0.0];
        s.parentinv[2] = [0.0, 0.0, 1.0, 0.0];
        s.parentinv[3] = [0.0, 0.0, 0.0, 1.0];
        s.force = 1.0;
        s
    }
}

impl DnaDefault for CollisionModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.time_x = -1000.0;
        s.time_xnew = -1000.0;
        s
    }
}

impl DnaDefault for BooleanModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.double_threshold = 1e-06;
        s.operation = 2;
        s.solver = 1;
        s.flag = 2;
        s
    }
}

impl DnaDefault for MeshDeformModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.gridsize = 5;
        s.bindmat[0] = [1.0, 0.0, 0.0, 0.0];
        s.bindmat[1] = [0.0, 1.0, 0.0, 0.0];
        s.bindmat[2] = [0.0, 0.0, 1.0, 0.0];
        s.bindmat[3] = [0.0, 0.0, 0.0, 1.0];
        s
    }
}

impl DnaDefault for ParticleInstanceModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.psys = 1;
        s.flag = 57;
        s.axis = 2;
        s.position = 1.0;
        s.particle_amount = 1.0;
        s
    }
}

impl DnaDefault for ExplodeModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 56;
        s
    }
}

impl DnaDefault for MultiresModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flags = 5;
        s.quality = 4;
        s.uv_smooth = 4;
        s
    }
}

impl DnaDefault for ShrinkwrapModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.shrinkOpts = 1;
        s
    }
}

impl DnaDefault for SimpleDeformModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.factor = 0.7853982;
        s.limit = [0.0, 1.0];
        s.mode = 1;
        s
    }
}

impl DnaDefault for SolidifyModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.offset = 0.01;
        s.offset_fac = -1.0;
        s.nonmanifold_offset_mode = 2;
        s.flag = 1;
        s.merge_tolerance = 0.0001;
        s
    }
}

impl DnaDefault for ScrewModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.steps = 16;
        s.render_steps = 16;
        s.iter = 1;
        s.angle = 6.2831855;
        s.merge_dist = 0.01;
        s.flag = 32;
        s.axis = 2;
        s
    }
}

impl DnaDefault for OceanModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.resolution = 7;
        s.viewport_resolution = 7;
        s.spatial_size = 50;
        s.wind_velocity = 30.0;
        s.damp = 0.5;
        s.smallest_wave = 0.01;
        s.depth = 200.0;
        s.wave_scale = 1.0;
        s.chop_amount = 1.0;
        s.time = 1.0;
        s.fetch_jonswap = 120.0;
        s.bakestart = 1;
        s.bakeend = 250;
        s.repeat_x = 1;
        s.repeat_y = 1;
        s.size = 1.0;
        s.foam_fade = 0.98;
        s
    }
}

impl DnaDefault for WarpModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.strength = 1.0;
        s.falloff_radius = 1.0;
        s.falloff_type = 3;
        s
    }
}

impl DnaDefault for WeightVGEditModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.add_threshold = 0.01;
        s.rem_threshold = 0.01;
        s.mask_constant = 1.0;
        s.mask_tex_use_channel = 1;
        s
    }
}

impl DnaDefault for WeightVGMixModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mix_mode = 1;
        s.mix_set = 5;
        s.mask_constant = 1.0;
        s.mask_tex_use_channel = 1;
        s
    }
}

impl DnaDefault for WeightVGProximityModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.proximity_mode = 1;
        s.proximity_flags = 1;
        s.mask_constant = 1.0;
        s.mask_tex_use_channel = 1;
        s.max_dist = 1.0;
        s
    }
}

impl DnaDefault for DynamicPaintModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.r#type = 1;
        s
    }
}

impl DnaDefault for RemeshModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.threshold = 1.0;
        s.scale = 0.9;
        s.hermite_num = 1.0;
        s.depth = 4;
        s.flag = 1;
        s.mode = 3;
        s.voxel_size = 0.1;
        s
    }
}

impl DnaDefault for SkinModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.symmetry_axes = 1;
        s
    }
}

impl DnaDefault for TriangulateModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.quad_method = 3;
        s.min_vertices = 4;
        s
    }
}

impl DnaDefault for LaplacianSmoothModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.lambda = 0.01;
        s.lambda_border = 0.01;
        s.flag = 62;
        s.repeat = 1;
        s
    }
}

impl DnaDefault for CorrectiveSmoothModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.lambda = 0.5;
        s.scale = 1.0;
        s.repeat = 5;
        s
    }
}

impl DnaDefault for UVWarpModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.axis_v = 1;
        s.center = [0.5; 2];
        s.scale = [1.0; 2];
        s
    }
}

impl DnaDefault for MeshCacheModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.r#type = 1;
        s.forward_axis = 1;
        s.up_axis = 2;
        s.interp = 1;
        s.factor = 1.0;
        s.frame_scale = 1.0;
        s
    }
}

impl DnaDefault for LaplacianDeformModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.repeat = 1;
        s
    }
}

impl DnaDefault for WireframeModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.offset = 0.02;
        s.crease_weight = 1.0;
        s.flag = 10;
        s
    }
}

impl DnaDefault for WeldModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.merge_dist = 0.001;
        s
    }
}

impl DnaDefault for DataTransferModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.vmap_mode = 16777488;
        s.emap_mode = 33554720;
        s.lmap_mode = 67111312;
        s.pmap_mode = 134218112;
        s.map_max_distance = 1.0;
        s.layers_select_src = [-2, -2, -2, -2, 0];
        s.layers_select_dst = [-2, -2, -2, -2, 0];
        s.flags = 1;
        s
    }
}

impl DnaDefault for NormalEditModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mix_factor = 1.0;
        s.mix_limit = 3.1415927;
        s
    }
}

impl DnaDefault for MeshSeqCacheModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.read_flag = 63;
        s.velocity_scale = 1.0;
        s
    }
}

impl DnaDefault for SurfaceDeformModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.falloff = 4.0;
        s.strength = 1.0;
        s
    }
}

impl DnaDefault for WeightedNormalModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.weight = 50;
        s.thresh = 0.01;
        s
    }
}

impl DnaDefault for NodesModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.bake_target = 1;
        s
    }
}

impl DnaDefault for GreasePencilOpacityModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.color_mode = 2;
        s.color_factor = 1.0;
        s.hardness_factor = 1.0;
        s
    }
}

impl DnaDefault for GreasePencilSubdivModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.level = 1;
        s
    }
}

impl DnaDefault for GreasePencilColorModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.color_mode = 2;
        s.hsv = [0.5, 1.0, 1.0];
        s
    }
}

impl DnaDefault for GreasePencilTintModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.color_mode = 2;
        s.factor = 0.5;
        s.radius = 1.0;
        s.color = [1.0; 3];
        s
    }
}

impl DnaDefault for GreasePencilSmoothModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 1;
        s.factor = 1.0;
        s.step = 1;
        s
    }
}

impl DnaDefault for GreasePencilOffsetModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.stroke_step = 1;
        s
    }
}

impl DnaDefault for GreasePencilNoiseModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 17;
        s.factor = 0.5;
        s.step = 4;
        s.seed = 1;
        s
    }
}

impl DnaDefault for GreasePencilMirrorModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 1;
        s
    }
}

impl DnaDefault for GreasePencilThickModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.thickness_fac = 1.0;
        s.thickness = 0.02;
        s
    }
}

impl DnaDefault for GreasePencilLatticeModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.strength = 1.0;
        s
    }
}

impl DnaDefault for GreasePencilDashModifierSegment {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        set_str(&mut s.name, "Segment");
        s.dash = 2;
        s.gap = 1;
        s.radius = 1.0;
        s.opacity = 1.0;
        s.mat_nr = -1;
        s
    }
}

impl DnaDefault for GreasePencilMultiModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.duplications = 3;
        s.distance = 0.1;
        s.fading_center = 0.5;
        s.fading_thickness = 0.5;
        s.fading_opacity = 0.5;
        s
    }
}

impl DnaDefault for GreasePencilLengthModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 16;
        s.start_fac = 0.1;
        s.end_fac = 0.1;
        s.overshoot_fac = 0.1;
        s.step = 4;
        s.point_density = 30.0;
        s.max_angle = 2.9670596;
        s
    }
}

impl DnaDefault for GreasePencilWeightAngleModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.axis = 1;
        s
    }
}

impl DnaDefault for GreasePencilArrayModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.count = 2;
        s.flag = 256;
        s.shift = [1.0, 0.0, 0.0];
        s.seed = 1;
        s
    }
}

impl DnaDefault for GreasePencilWeightProximityModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.dist_end = 20.0;
        s
    }
}

impl DnaDefault for GreasePencilHookModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.falloff_type = 3;
        s.parentinv[0] = [1.0, 0.0, 0.0, 0.0];
        s.parentinv[1] = [0.0, 1.0, 0.0, 0.0];
        s.parentinv[2] = [0.0, 0.0, 1.0, 0.0];
        s.parentinv[3] = [0.0, 0.0, 0.0, 1.0];
        s.force = 0.5;
        s
    }
}

impl DnaDefault for GreasePencilLineartModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.edge_types = 55;
        s.overscan = 0.1;
        s.shadow_camera_size = 200.0;
        s.shadow_camera_near = 0.1;
        s.shadow_camera_far = 200.0;
        s.opacity = 1.0;
        s.radius = 0.0025;
        s.thickness_legacy = 25;
        s.crease_threshold = 2.443461;
        s.chaining_image_threshold = 0.001;
        s.calculation_flags = 327956;
        s.stroke_depth_offset = 0.05;
        s
    }
}

impl DnaDefault for GreasePencilArmatureModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.deformflag = 1;
        s
    }
}

impl DnaDefault for GreasePencilTimeModifierSegment {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        set_str(&mut s.name, "Segment");
        s.segment_start = 1;
        s.segment_end = 2;
        s.segment_repeat = 1;
        s
    }
}

impl DnaDefault for GreasePencilTimeModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 1;
        s.offset = 1;
        s.frame_scale = 1.0;
        s.sfra = 1;
        s.efra = 250;
        s.segments_num = 1;
        s
    }
}

impl DnaDefault for GreasePencilEnvelopeModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mode = 1;
        s.mat_nr = -1;
        s.thickness = 1.0;
        s.strength = 1.0;
        s.spread = 10;
        s
    }
}

impl DnaDefault for GreasePencilOutlineModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 1;
        s.thickness = 1;
        s.subdiv = 3;
        s
    }
}

impl DnaDefault for GreasePencilShrinkwrapModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.keep_dist = 0.05;
        s.shrink_opts = 1;
        s.smooth_factor = 0.05;
        s.smooth_step = 1;
        s
    }
}

impl DnaDefault for GreasePencilBuildModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.start_frame = 1.0;
        s.end_frame = 125.0;
        s.length = 100.0;
        s.speed_fac = 1.2;
        s.speed_maxgap = 0.5;
        s
    }
}

impl DnaDefault for GreasePencilSimplifyModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.step = 1;
        s.length = 0.1;
        s.distance = 0.1;
        s
    }
}

impl DnaDefault for GreasePencilTextureModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.uv_scale = 1.0;
        s.fill_scale = 1.0;
        s.fit_method = 1;
        s
    }
}

impl DnaDefault for MovieClipUser {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.framenr = 1;
        s
    }
}

impl DnaDefault for MovieClipProxy {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.quality = 50;
        s.build_size_flag = 1;
        s
    }
}

impl DnaDefault for MovieClip_RuntimeGPUTexture {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.user = MovieClipUser::dna_default();
        s
    }
}

impl DnaDefault for MovieClip {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.aspx = 1.0;
        s.aspy = 1.0;
        s.proxy = MovieClipProxy::dna_default();
        s.start_frame = 1;
        s
    }
}

impl DnaDefault for MovieClipScopes {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.track_preview_height = 120;
        s
    }
}

impl DnaDefault for NodeImageFile {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.im_format = ImageFormatData::dna_default();
        s
    }
}

impl DnaDefault for NodeCompositorFileOutputItem {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.format = ImageFormatData::dna_default();
        s
    }
}

impl DnaDefault for NodeCompositorFileOutput {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.format = ImageFormatData::dna_default();
        s
    }
}

impl DnaDefault for NodeImageMultiFileSocket {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.format = ImageFormatData::dna_default();
        s
    }
}

impl DnaDefault for NodeDefocus {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.no_zbuf = 1;
        s
    }
}

impl DnaDefault for NodeTexSky {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.sun_direction = [0.0, 0.0, 1.0];
        s
    }
}

impl DnaDefault for NodeShaderNormalMap {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.base = 1;
        s
    }
}

impl DnaDefault for NodeCryptomatte_Runtime {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.add = [1.0; 3];
        s.remove = [1.0; 3];
        s
    }
}

impl DnaDefault for NodeCryptomatte {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.runtime = NodeCryptomatte_Runtime::dna_default();
        s
    }
}

impl DnaDefault for NodeInputVector {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.dimensions = 3;
        s
    }
}

impl DnaDefault for NodeInputIntVector {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.dimensions = 3;
        s
    }
}

impl DnaDefault for NodeInputString {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.textbox_state = TextboxState::dna_default();
        s
    }
}

impl DnaDefault for NodeComment {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.textbox_state_node = TextboxState::dna_default();
        s.textbox_state_panel = TextboxState::dna_default();
        s
    }
}

impl DnaDefault for ObjectLineArt {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.crease_threshold = 2.443461;
        s
    }
}

impl DnaDefault for Object {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.parent_bone_head_tail_factor = 1.0;
        s.avs = bAnimVizSettings::dna_default();
        s.scale = [1.0; 3];
        s.dscale = [1.0; 3];
        s.quat = [1.0, 0.0, 0.0, 0.0];
        s.dquat = [1.0, 0.0, 0.0, 0.0];
        s.rotAxis = [0.0, 1.0, 0.0];
        s.drotAxis = [0.0, 1.0, 0.0];
        s.parentinv[0] = [1.0, 0.0, 0.0, 0.0];
        s.parentinv[1] = [0.0, 1.0, 0.0, 0.0];
        s.parentinv[2] = [0.0, 0.0, 1.0, 0.0];
        s.parentinv[3] = [0.0, 0.0, 0.0, 1.0];
        s.constinv[0] = [1.0, 0.0, 0.0, 0.0];
        s.constinv[1] = [0.0, 1.0, 0.0, 0.0];
        s.constinv[2] = [0.0, 0.0, 1.0, 0.0];
        s.constinv[3] = [0.0, 0.0, 0.0, 1.0];
        s.flag = 2048;
        s.protectflag = 1024;
        s.trackflag = 1;
        s.upflag = 2;
        s.duplicator_visibility_flag = 3;
        s.col_group = 1;
        s.col_mask = 65535;
        s.rotmode = 1;
        s.dt = 5;
        s.empty_drawtype = 2;
        s.empty_drawsize = 1.0;
        s.instance_faces_scale = 1.0;
        s.color = [1.0; 4];
        s.ima_ofs = [-0.5; 2];
        s.shadow_terminator_geometry_offset = 0.1;
        s.lineart = ObjectLineArt::dna_default();
        s
    }
}

impl DnaDefault for ParticleSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 33152;
        s.from = 1;
        s.phystype = 1;
        s.rotmode = 2;
        s.avemode = 1;
        s.draw_size = 0.1;
        s.draw_as = 10;
        s.ren_as = 1;
        s.draw_col = 1;
        s.draw_step = 2;
        s.ren_step = 3;
        s.hair_step = 5;
        s.keys_step = 5;
        s.adapt_angle = 5;
        s.adapt_pix = 3;
        s.disp = 100;
        s.omat = 1;
        s.integrator = 1;
        s.kink_axis = 2;
        s.bb_uv_split = 1;
        s.bb_size = [1.0; 2];
        s.color_vec_max = 1.0;
        s.sta = 1.0;
        s.end = 200.0;
        s.lifetime = 50.0;
        s.timetweak = 1.0;
        s.courant_target = 0.2;
        s.jitfac = 1.0;
        s.totpart = 1000;
        s.grid_res = 10;
        s.normfac = 1.0;
        s.mass = 1.0;
        s.size = 0.05;
        s.child_percent = 10;
        s.child_render_percent = 100;
        s.childsize = 1.0;
        s.childrad = 0.2;
        s.kink_amp = 0.2;
        s.kink_freq = 2.0;
        s.kink_amp_clump = 1.0;
        s.kink_extra_steps = 4;
        s.rough1_size = 1.0;
        s.rough2_size = 1.0;
        s.rough_end_shape = 1.0;
        s.clength = 1.0;
        s.draw_line = [0.5, 0.0];
        s.path_end = 1.0;
        s.keyed_loops = 1;
        s.clump_noise_size = 1.0;
        s.shape_flag = 1;
        s.rad_root = 1.0;
        s.rad_scale = 0.01;
        s
    }
}

impl DnaDefault for PointCloud {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.attributes_active_index = -1;
        s
    }
}

impl DnaDefault for FFMpegCodecData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.audio_bitrate = 192;
        s.audio_mixrate = 48000;
        s.audio_channels = 2;
        s.audio_volume = 1.0;
        s.custom_constant_rate_factor = 23;
        s
    }
}

impl DnaDefault for AudioData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.speed_of_sound = 343.3;
        s.doppler_factor = 1.0;
        s.distance_model = 2;
        s.flag = 2;
        s.volume = 1.0;
        s
    }
}

impl DnaDefault for ImageFormatData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.imtype = 17;
        s.depth = 2;
        s.color_mode = 32;
        s.quality = 90;
        s.compress = 15;
        s.exr_flag = 1;
        s
    }
}

impl DnaDefault for BakeData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.im_format = ImageFormatData::dna_default();
        set_str(&mut s.filepath, "//");
        s.width = 512;
        s.height = 512;
        s.margin = 16;
        s.flag = 1;
        s.pass_filter = -1;
        s.normal_swizzle = [0, 1, 2];
        s.normal_space = 3;
        s.displacement_space = 2;
        s
    }
}

impl DnaDefault for RenderData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.im_format = ImageFormatData::dna_default();
        s.ffcodecdata = FFMpegCodecData::dna_default();
        s.cfra = 1;
        s.sfra = 1;
        s.efra = 250;
        s.images = 100;
        s.framapto = 100;
        s.threads = 1;
        s.framelen = 1.0;
        s.frame_step = 1;
        s.size = 100;
        s.xsch = 1920;
        s.ysch = 1080;
        s.tilex = 256;
        s.tiley = 256;
        s.scemode = 4194385;
        s.mode = 268435456;
        s.frs_sec = 24;
        s.border.xmax = 1.0;
        s.border.ymax = 1.0;
        s.xasp = 1.0;
        s.yasp = 1.0;
        s.ppm_factor = 72.0;
        s.ppm_base = 0.0254;
        s.frs_sec_base = 1.0;
        s.gauss = 1.5;
        s.color_mgt_flag = 1;
        s.dither_intensity = 1.0;
        set_str(&mut s.pic, "//");
        s.stamp = 9503;
        s.stamp_font_id = 12;
        s.fg_stamp = [0.8, 0.8, 0.8, 1.0];
        s.bg_stamp = [0.0, 0.0, 0.0, 0.25];
        s.seq_prev_type = 3;
        s.simplify_subsurf = 6;
        s.simplify_particles = 1.0;
        s.simplify_volumes = 1.0;
        s.line_thickness_mode = 1;
        s.unit_line_thickness = 1.0;
        s.anisotropic_filter = 2;
        s.bake = BakeData::dna_default();
        s.motion_blur_shutter = 0.5;
        s.compositor_device = 1;
        s.compositor_cache_flags = 1;
        s.compositor_denoise_preview_quality = 1;
        s.time_jump_delta = 1.0;
        s.time_jump_unit = 1;
        s
    }
}

impl DnaDefault for UnifiedPaintSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.unprojected_size = 0.58;
        s.alpha = 0.5;
        s.weight = 0.5;
        s.secondary_color = [1.0; 3];
        s.secondary_rgb = [1.0; 3];
        s.input_samples = 1;
        s
    }
}

impl DnaDefault for MeshAutomaskingSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.boundary_edges_propagation_steps = 1;
        s.cavity_blur_steps = 2;
        s.cavity_factor = 0.5;
        s.start_normal_limit = 0.34906584;
        s.start_normal_falloff = 0.25;
        s.view_normal_limit = 1.570796;
        s.view_normal_falloff = 0.25;
        s
    }
}

impl DnaDefault for Paint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flags = 1;
        s.symmetry_flags = 8;
        s.tile_offset = [1.0; 3];
        s.unified_paint_settings = UnifiedPaintSettings::dna_default();
        s
    }
}

impl DnaDefault for ImagePaintSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s.seam_bleed = 2;
        s.normal_angle = 80;
        s.clone_alpha = 0.5;
        s
    }
}

impl DnaDefault for ParticleBrushData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.size = 50;
        s.step = 10;
        s.count = 10;
        s.strength = 0.5;
        s
    }
}

impl DnaDefault for ParticleEditSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 263;
        s.totrekey = 5;
        s.totaddkey = 5;
        s.brush = core::array::from_fn(|_| ParticleBrushData::dna_default());
        s.emitterdist = 0.25;
        s.selectmode = 1;
        s.draw_step = 2;
        s.fade_frames = 2;
        s
    }
}

impl DnaDefault for Sculpt {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s.flags = 6144;
        s.detail_size = 12.0;
        s.constant_detail = 3.0;
        s.detail_percent = 25.0;
        s.automasking_boundary_edges_propagation_steps = 1;
        s.automasking_start_normal_limit = 0.34906584;
        s.automasking_start_normal_falloff = 0.25;
        s.automasking_view_normal_limit = 1.570796;
        s.automasking_view_normal_falloff = 0.25;
        s
    }
}

impl DnaDefault for CurvesSculpt {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s
    }
}

impl DnaDefault for UvSculpt {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.size = 100;
        s.strength = 1.0;
        s.curve_distance_falloff_preset = 1;
        s
    }
}

impl DnaDefault for GpPaint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s
    }
}

impl DnaDefault for GpVertexPaint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s
    }
}

impl DnaDefault for GpSculptPaint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s
    }
}

impl DnaDefault for GpWeightPaint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s
    }
}

impl DnaDefault for VPaint {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.paint = Paint::dna_default();
        s
    }
}

impl DnaDefault for GP_Sculpt_Guide {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.spacing = 20.0;
        s
    }
}

impl DnaDefault for GP_Sculpt_Settings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.guide = GP_Sculpt_Guide::dna_default();
        s
    }
}

impl DnaDefault for CurvePaintSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.curve_type = 1;
        s.flag = 1;
        s.error_threshold = 8;
        s.radius_max = 1.0;
        s.corner_angle = 1.2217305;
        s
    }
}

impl DnaDefault for MeshStatVis {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.overhang_axis = 5;
        s.overhang_max = 0.7853982;
        s.thickness_max = 0.1;
        s.thickness_samples = 1;
        s.distort_min = 0.08726646;
        s.distort_max = 0.7853982;
        s.sharp_min = 1.5707964;
        s.sharp_max = 3.1415927;
        s
    }
}

impl DnaDefault for SequencerToolSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.ripple_flag = 11;
        s.pivot_point = 3;
        s
    }
}

impl DnaDefault for ToolSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.uvsculpt = UvSculpt::dna_default();
        s.vgroup_weight = 1.0;
        s.doublimit = 0.001;
        s.object_flag = 1;
        s.selectmode = 1;
        s.unwrapper = 1;
        s.uvcalc_flag = 4;
        s.uv_flag = 1;
        s.uv_selectmode = 1;
        s.uvcalc_margin = 0.001;
        s.uvcalc_iterations = 10;
        s.uvcalc_weight_factor = 1.0;
        set_str(&mut s.uvcalc_weight_group, "uv_importance");
        s.gpencil_v3d_align = 1;
        s.gpencil_v2d_align = 1;
        s.annotate_v3d_align = 33;
        s.annotate_thickness = 3;
        s.gp_sculpt = GP_Sculpt_Settings::dna_default();
        s.imapaint = ImagePaintSettings::dna_default();
        s.particle = ParticleEditSettings::dna_default();
        s.proportional_size = 1.0;
        s.select_thresh = 0.01;
        s.autokey_mode = 3;
        s.transform_pivot_point = 3;
        s.snap_node_mode = 128;
        s.snap_mode = 256;
        s.snap_uv_mode = 256;
        s.snap_anim_mode = 1;
        s.snap_playhead_mode = 24;
        s.snap_flag = 768;
        s.snap_flag_seq = 1;
        s.snap_flag_anim = 1;
        s.snap_transform_mode_flag = 1;
        s.snap_face_nearest_steps = 1;
        s.auto_normalize = 1;
        s.multipaint = 1;
        s.weightuser = 1;
        s.unified_paint_settings = UnifiedPaintSettings::dna_default();
        s.curve_paint_settings = CurvePaintSettings::dna_default();
        s.statvis = MeshStatVis::dna_default();
        s.snap_mode_tools = 2111;
        s.plane_axis = 2;
        s.snap_angle_increment_2d = 0.08726646;
        s.snap_angle_increment_2d_precision = 0.017453292;
        s.snap_angle_increment_3d = 0.08726646;
        s.snap_angle_increment_3d_precision = 0.017453292;
        s.snap_step_seconds = 1;
        s.snap_step_frames = 2;
        s.playhead_snap_distance = 20;
        s.fix_to_cam_flag = 7;
        s
    }
}

impl DnaDefault for PhysicsSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.gravity = [0.0, 0.0, -9.81];
        s.flag = 1;
        s
    }
}

impl DnaDefault for DisplaySafeAreas {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.title = [0.1, 0.05];
        s.action = [0.035; 2];
        s.title_center = [0.175, 0.05];
        s.action_center = [0.15, 0.05];
        s
    }
}

impl DnaDefault for SceneDisplay {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.light_direction = [0.57735026; 3];
        s.shadow_shift = 0.1;
        s.matcap_ssao_distance = 0.2;
        s.matcap_ssao_attenuation = 1.0;
        s.matcap_ssao_samples = 16;
        s.viewport_aa = 1;
        s.render_aa = 8;
        s.shading = View3DShading::dna_default();
        s
    }
}

impl DnaDefault for RaytraceEEVEE {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.screen_trace_quality = 0.25;
        s.screen_trace_thickness = 0.1;
        s.trace_max_roughness = 0.5;
        s.resolution_scale = 2;
        s.flag = 3;
        s.denoise_stages = 7;
        s.backface_radiance_scale = 0.25;
        s
    }
}

impl DnaDefault for SceneEEVEE {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.gi_diffuse_bounces = 3;
        s.gi_cubemap_resolution = 512;
        s.gi_visibility_resolution = 32;
        s.gi_irradiance_pool_size = 16;
        s.taa_samples = 16;
        s.taa_render_samples = 64;
        s.volumetric_start = 0.1;
        s.volumetric_end = 100.0;
        s.volumetric_tile_size = 8;
        s.volumetric_samples = 64;
        s.volumetric_sample_distribution = 0.8;
        s.volumetric_shadow_samples = 16;
        s.volumetric_ray_depth = 16;
        s.fast_gi_bias = 0.05;
        s.fast_gi_resolution = 2;
        s.fast_gi_step_count = 8;
        s.fast_gi_ray_count = 2;
        s.fast_gi_quality = 0.25;
        s.fast_gi_thickness_near = 0.1;
        s.bokeh_overblur = 5.0;
        s.bokeh_max_size = 100.0;
        s.bokeh_threshold = 1.0;
        s.bokeh_neighbor_max = 10.0;
        s.motion_blur_max = 32;
        s.motion_blur_steps = 1;
        s.motion_blur_depth_scale = 100.0;
        s.shadow_pool_size = 512;
        s.shadow_ray_count = 1;
        s.shadow_step_count = 6;
        s.shadow_resolution_scale = 1.0;
        s.clamp_surface_indirect = 10.0;
        s.direct_light_intensity = 1.0;
        s.indirect_light_intensity = 1.0;
        s.ray_tracing_method = 1;
        s.ray_tracing_options = RaytraceEEVEE::dna_default();
        s.overscan = 3.0;
        s.light_threshold = 0.01;
        s
    }
}

impl DnaDefault for SceneGpencil {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.smaa_threshold = 1.0;
        s.smaa_threshold_render = 0.25;
        s.aa_samples = 8;
        s.motion_blur_steps = 8;
        s
    }
}

impl DnaDefault for SceneCompositorEffect {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flags = 11;
        s.ui_panel_data_expansion = 1;
        s
    }
}

impl DnaDefault for Scene {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.cursor = View3DCursor::dna_default();
        s.safe_areas = DisplaySafeAreas::dna_default();
        s.r = RenderData::dna_default();
        s.audio = AudioData::dna_default();
        s.physics_settings = PhysicsSettings::dna_default();
        s.simulation_frame_start = 1;
        s.simulation_frame_end = 250;
        s.display = SceneDisplay::dna_default();
        s.eevee = SceneEEVEE::dna_default();
        s.grease_pencil_settings = SceneGpencil::dna_default();
        s
    }
}

impl DnaDefault for TextboxState {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.visible_lines = 3;
        s
    }
}

impl DnaDefault for uiTextboxStateLink {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.state = TextboxState::dna_default();
        s
    }
}

impl DnaDefault for AssetShelfSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.asset_library_reference = AssetLibraryReference::dna_default();
        s
    }
}

impl DnaDefault for AssetShelf {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.settings = AssetShelfSettings::dna_default();
        s
    }
}

impl DnaDefault for StripTransform {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.filter = -1;
        s
    }
}

impl DnaDefault for StripColorBalance {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.lift = [1.0; 3];
        s.gamma = [1.0; 3];
        s.gain = [1.0; 3];
        s.slope = [1.0; 3];
        s.offset = [1.0; 3];
        s.power = [1.0; 3];
        s
    }
}

impl DnaDefault for Strip {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.color_tag = -1;
        s
    }
}

impl DnaDefault for TextVars {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.space_line = 1.0;
        s.abs_space_line = 1.0;
        s.textbox_state = TextboxState::dna_default();
        s
    }
}

impl DnaDefault for ColorBalanceModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.color_balance = StripColorBalance::dna_default();
        s
    }
}

impl DnaDefault for WhiteBalanceModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.white_value = [1.0; 3];
        s
    }
}

impl DnaDefault for SequencerTonemapModifierData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.key = 0.18;
        s.offset = 1.0;
        s.gamma = 1.0;
        s.adaptation = 1.0;
        s.r#type = 1;
        s
    }
}

impl DnaDefault for SpaceOutliner {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.sort_method = 2;
        s
    }
}

impl DnaDefault for SequencerPreviewOverlay {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.composition_guide_color = [0.5, 0.5, 0.5, 1.0];
        s
    }
}

impl DnaDefault for SpaceSeq {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.view = 1;
        s.preview_overlay = SequencerPreviewOverlay::dna_default();
        s
    }
}

impl DnaDefault for MaskSpaceInfo {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.draw_flag = 4;
        s.blend_factor = 0.7;
        s
    }
}

impl DnaDefault for FileAssetSelectParams {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.asset_library_ref = AssetLibraryReference::dna_default();
        s
    }
}

impl DnaDefault for SpaceImage {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mask_info = MaskSpaceInfo::dna_default();
        s
    }
}

impl DnaDefault for SpaceNode {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.texfrom = 1;
        s
    }
}

impl DnaDefault for SpaceClipOverlay {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 3;
        s
    }
}

impl DnaDefault for SpaceClip {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.spacetype = 20;
        s.zoom = 1.0;
        s.user = MovieClipUser::dna_default();
        s.scopes = MovieClipScopes::dna_default();
        s.flag = 53265;
        s.path_length = 20;
        s.stabmat[0] = [1.0, 0.0, 0.0, 0.0];
        s.stabmat[1] = [0.0, 1.0, 0.0, 0.0];
        s.stabmat[2] = [0.0, 0.0, 1.0, 0.0];
        s.stabmat[3] = [0.0, 0.0, 0.0, 1.0];
        s.unistabmat[0] = [1.0, 0.0, 0.0, 0.0];
        s.unistabmat[1] = [0.0, 1.0, 0.0, 0.0];
        s.unistabmat[2] = [0.0, 0.0, 1.0, 0.0];
        s.unistabmat[3] = [0.0, 0.0, 0.0, 1.0];
        s.around = 3;
        s.mask_info = MaskSpaceInfo::dna_default();
        s.overlay = SpaceClipOverlay::dna_default();
        s
    }
}

impl DnaDefault for Speaker {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.volume_max = 1.0;
        s.distance_max = 3.4028234663852886e+38;
        s.distance_reference = 1.0;
        s.attenuation = 1.0;
        s.cone_angle_outer = 360.0;
        s.cone_angle_inner = 360.0;
        s.cone_volume_outer = 1.0;
        s.volume = 1.0;
        s.pitch = 1.0;
        s
    }
}

impl DnaDefault for MTex {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.projx = 1;
        s.projy = 2;
        s.projz = 3;
        s.size = [1.0; 3];
        s.random_angle = 6.2831855;
        s.r = 1.0;
        s.b = 1.0;
        s.k = 1.0;
        s.def_var = 1.0;
        s.colfac = 1.0;
        s.alphafac = 1.0;
        s.timefac = 1.0;
        s.lengthfac = 1.0;
        s.clumpfac = 1.0;
        s.dampfac = 1.0;
        s.kinkfac = 1.0;
        s.kinkampfac = 1.0;
        s.roughfac = 1.0;
        s.padensfac = 1.0;
        s.gravityfac = 1.0;
        s.lifefac = 1.0;
        s.sizefac = 1.0;
        s.ivelfac = 1.0;
        s.fieldfac = 1.0;
        s.twistfac = 1.0;
        s
    }
}

impl DnaDefault for Tex {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.noisesize = 0.25;
        s.turbul = 5.0;
        s.bright = 1.0;
        s.contrast = 1.0;
        s.saturation = 1.0;
        s.rfac = 1.0;
        s.gfac = 1.0;
        s.bfac = 1.0;
        s.filtersize = 1.0;
        s.mg_H = 1.0;
        s.mg_lacunarity = 2.0;
        s.mg_octaves = 2.0;
        s.mg_offset = 1.0;
        s.mg_gain = 1.0;
        s.dist_amount = 1.0;
        s.ns_outscale = 1.0;
        s.vn_w1 = 1.0;
        s.vn_mexp = 2.5;
        s.noisedepth = 2;
        s.imaflag = 3;
        s.flag = 1032;
        s.r#type = 8;
        s.cropxmax = 1.0;
        s.cropymax = 1.0;
        s.xrepeat = 1;
        s.yrepeat = 1;
        s.extend = 3;
        s.sfra = 1;
        s.nabla = 0.025;
        s
    }
}

impl DnaDefault for bUserAssetLibrary {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.import_method = 3;
        s.flag = 1;
        s
    }
}

impl DnaDefault for SolidLight {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.col = [0.8, 0.8, 0.8, 0.0];
        s.spec = [0.8, 0.8, 0.8, 0.0];
        s.vec = [0.0, 0.0, 1.0, 0.0];
        s
    }
}

impl DnaDefault for WalkNavigation {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.mouse_speed = 1.0;
        s.walk_speed = 2.5;
        s.walk_speed_factor = 5.0;
        s.view_height = 1.6;
        s.jump_height = 0.4;
        s.teleport_time = 0.2;
        s
    }
}

impl DnaDefault for XrNavigation {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.vignette_intensity = 70.0;
        s.turn_speed = 1.0471976;
        s.turn_amount = 0.5235988;
        s.flag = 1;
        s
    }
}

impl DnaDefault for UserDef_FileSpaceData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.display_type = 1;
        s.sort_type = 1;
        s.thumbnail_size = 96;
        s.details_flags = 3;
        s.flag = 8;
        s.filter_id = 4396972769279;
        s
    }
}

impl DnaDefault for UserDef_TempWinBounds {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.file.xmin = 100.0;
        s.file.xmax = 1160.0;
        s.file.ymin = 350.0;
        s.file.ymax = 950.0;
        s.userpref.xmin = 100.0;
        s.userpref.xmax = 940.0;
        s.userpref.ymin = 350.0;
        s.userpref.ymax = 900.0;
        s.image.xmin = 50.0;
        s.image.xmax = 1360.0;
        s.image.ymin = 50.0;
        s.image.ymax = 830.0;
        s.graph.xmin = 50.0;
        s.graph.xmax = 950.0;
        s.graph.ymin = 200.0;
        s.graph.ymax = 780.0;
        s.info.xmin = 100.0;
        s.info.xmax = 1000.0;
        s.info.ymin = 300.0;
        s.info.ymax = 880.0;
        s.project.xmin = 100.0;
        s.project.xmax = 800.0;
        s.project.ymin = 500.0;
        s.project.ymax = 850.0;
        s.outliner.xmin = 100.0;
        s.outliner.xmax = 550.0;
        s.outliner.ymin = 350.0;
        s.outliner.ymax = 800.0;
        s
    }
}

impl DnaDefault for UserDef_Experimental {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.use_remote_asset_libraries = 1;
        s
    }
}

impl DnaDefault for UserDef {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 292587521;
        s.dupflag = 980543;
        s.pref_flag = 3;
        s.savetime = 2;
        set_str(&mut s.fontdir, "//");
        set_str(&mut s.renderdir, "//");
        set_str(&mut s.textudir, "//");
        set_str(&mut s.sounddir, "//");
        s.v2d_min_gridsize = 45;
        s.versions = 1;
        s.dbl_click_time = 350;
        s.border_width = 2;
        s.uiflag = 1093024888;
        s.uiflag2 = 2;
        s.gpu_flag = 12;
        s.viewzoom = 2;
        s.language = 1;
        s.mixbufsize = 2048;
        s.audiorate = 48000;
        s.audioformat = 36;
        s.audiochannels = 2;
        s.ui_scale = 1.0;
        s.pixelsize = 1.0;
        s.scrollback = 256;
        s.node_margin = 40;
        s.node_preview_res = 120;
        s.transopts = 263;
        s.menuthreshold1 = 5;
        s.menuthreshold2 = 2;
        set_str(&mut s.keyconfigstr, "Blender");
        s.network_timeout = 10;
        s.network_connection_limit = 5;
        s.asset_flag = 1;
        s.undosteps = 32;
        s.gp_manhattandist = 1;
        s.gp_euclideandist = 2;
        s.gp_eraser = 25;
        s.light_param = core::array::from_fn(|_| SolidLight::dna_default());
        s.gizmo_flag = 1;
        s.gizmo_size = 75;
        s.gizmo_size_navigate_v3d = 80;
        s.lookdev_sphere_size = 150;
        s.vbotimeout = 120;
        s.vbocollectrate = 60;
        s.textimeout = 120;
        s.texcollectrate = 60;
        s.memcachelimit = 4096;
        s.nodes_stack_limit = 100;
        s.pad_rot_angle = 15.0;
        s.rvisize = 25;
        s.rvibright = 8;
        s.recent_files = 200;
        s.smooth_viewtx = 200;
        s.auto_smoothing_new = 1;
        s.ipo_new = 2;
        s.keyhandles_new = 4;
        s.gpu_backend = 2;
        s.playback_fps_samples = 8;
        s.anisotropic_filter = 2;
        s.pressure_threshold_max = 1.0;
        s.ndof_translation_sensitivity = 4.0;
        s.ndof_rotation_sensitivity = 4.0;
        s.ndof_flag = 720956;
        s.glalphaclip = 0.004;
        s.autokey_mode = 2;
        s.keying_flag = 11;
        s.key_insert_channels = 23;
        s.animation_flag = 4;
        s.view_rotate_sensitivity_turntable = 0.006981317;
        s.view_rotate_sensitivity_trackball = 1.0;
        s.gpencil_new_layer_col = [0.38, 0.61, 0.78, 0.9];
        s.drag_threshold_mouse = 3;
        s.drag_threshold_tablet = 10;
        s.drag_threshold = 30;
        s.move_threshold = 2;
        s.fcu_inactive_alpha = 0.25;
        s.pie_tap_timeout = 20;
        s.pie_animation_timeout = 6;
        s.pie_menu_radius = 100;
        s.pie_menu_threshold = 12;
        s.sequencer_editor_flag = 2;
        s.viewport_aa = 8;
        s.render_display_type = 3;
        s.filebrowser_display_type = 1;
        s.preferences_display_type = 1;
        s.sequencer_default_strip_length = 1.0;
        s.sequencer_proxy_setup = 1;
        s.collection_instance_empty_size = 1.0;
        s.file_preview_type = 1;
        s.statusbar_flag = 40;
        s.walk_navigation = WalkNavigation::dna_default();
        s.xr_navigation = XrNavigation::dna_default();
        s.file_space_data = UserDef_FileSpaceData::dna_default();
        s.stored_bounds = UserDef_TempWinBounds::dna_default();
        s.experimental = UserDef_Experimental::dna_default();
        s
    }
}

impl DnaDefault for View3DCursor {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.rotation_quaternion = [1.0, 0.0, 0.0, 0.0];
        s.rotation_axis = [0.0, 1.0, 0.0];
        s.rotation_mode = 1;
        s
    }
}

impl DnaDefault for View3DShading {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.r#type = 3;
        s.prev_type = 3;
        s.flag = 12560;
        s.light = 1;
        s.cavity_type = 1;
        s.wire_color_type = 2;
        s.shadow_intensity = 0.5;
        s.single_color = [0.8; 3];
        s.studiolight_intensity = 1.0;
        s.xray_alpha = 0.5;
        s.xray_alpha_wire = 0.5;
        s.cavity_valley_factor = 1.0;
        s.cavity_ridge_factor = 1.0;
        s.background_color = [0.05; 3];
        s.curvature_ridge_factor = 1.0;
        s.curvature_valley_factor = 1.0;
        s.render_pass = 1;
        s
    }
}

impl DnaDefault for View3DOverlay {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.flag = 57344;
        s.edit_flag = 16192;
        s.normals_length = 0.1;
        s.normals_constant_screen_size = 7.0;
        s.texture_paint_mode_opacity = 1.0;
        s.vertex_paint_mode_opacity = 1.0;
        s.weight_paint_mode_opacity = 1.0;
        s.sculpt_mode_mask_opacity = 0.75;
        s.sculpt_mode_face_sets_opacity = 1.0;
        s.viewer_attribute_opacity = 1.0;
        s.xray_alpha_bone = 0.5;
        s.bone_wire_alpha = 1.0;
        s.fade_alpha = 0.4;
        s.wireframe_threshold = 1.0;
        s.wireframe_opacity = 1.0;
        s.retopology_offset = 0.01;
        s.gpencil_paper_opacity = 0.5;
        s.gpencil_grid_opacity = 0.9;
        s.gpencil_grid_color = [0.5; 3];
        s.gpencil_grid_scale = [1.0; 2];
        s.gpencil_grid_subdivisions = 4;
        s.gpencil_vertex_paint_opacity = 1.0;
        s
    }
}

impl DnaDefault for View3D {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.spacetype = 1;
        s.bundle_size = 0.2;
        s.bundle_drawtype = 2;
        s.scenelock = 1;
        s.gp_flag = 4;
        s.flag = 2048;
        s.flag2 = 786584;
        s.lens = 50.0;
        s.grid = 1.0;
        s.clip_start = 0.01;
        s.clip_end = 1000.0;
        s.gridflag = 23;
        s.gridlines = 16;
        s.gridsubdiv = 10;
        s.vertex_opacity = 1.0;
        s.stereo3d_flag = 2;
        s.stereo3d_camera = 2;
        s.stereo3d_volume_alpha = 0.05;
        s.stereo3d_convergence_alpha = 0.15;
        s.shading = View3DShading::dna_default();
        s.overlay = View3DOverlay::dna_default();
        s
    }
}

impl DnaDefault for VolumeDisplay {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.density = 1.0;
        s.wireframe_type = 2;
        s.slice_depth = 0.5;
        s
    }
}

impl DnaDefault for VolumeRender {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.clipping = 0.001;
        s
    }
}

impl DnaDefault for Volume {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.frame_start = 1;
        s.render = VolumeRender::dna_default();
        s.display = VolumeDisplay::dna_default();
        s.velocity_scale = 1.0;
        s
    }
}

impl DnaDefault for wmXrData {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.session_settings = XrSessionSettings::dna_default();
        s
    }
}

impl DnaDefault for wmWindowManager {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.xr = wmXrData::dna_default();
        s
    }
}

impl DnaDefault for WorkSpace {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.asset_library_ref = AssetLibraryReference::dna_default();
        s
    }
}

impl DnaDefault for World {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.horr = 0.05;
        s.horg = 0.05;
        s.horb = 0.05;
        s.flag = 16;
        s.miststa = 5.0;
        s.mistdist = 25.0;
        s.aodist = 10.0;
        s.aoenergy = 1.0;
        s.probe_resolution = 10;
        s.sun_threshold = 10.0;
        s.sun_angle = 0.009180432;
        s.sun_shadow_maximum_resolution = 0.001;
        s.sun_shadow_jitter_overblur = 10.0;
        s.sun_shadow_filter_radius = 1.0;
        s
    }
}

impl DnaDefault for XrSessionSettings {
    fn dna_default() -> Self {
        let mut s = Self::zeroed();
        s.shading = View3DShading::dna_default();
        s.viewfinder_scale = 1.0;
        s.viewfinder_passepartout_overscan = 0.5;
        s.viewfinder_passepartout_opacity = 0.5;
        s.view_scale = 1.0;
        s
    }
}

// All zeros.
impl DnaDefault for IDPropertyUIData {}
impl DnaDefault for IDPropertyUIDataEnumItem {}
impl DnaDefault for IDPropertyUIDataInt {}
impl DnaDefault for IDPropertyUIDataBool {}
impl DnaDefault for IDPropertyUIDataFloat {}
impl DnaDefault for IDPropertyUIDataString {}
impl DnaDefault for IDPropertyUIDataID {}
impl DnaDefault for IDPropertyData {}
impl DnaDefault for IDProperty {}
impl DnaDefault for IDOverrideLibraryPropertyOperation {}
impl DnaDefault for IDOverrideLibraryProperty {}
impl DnaDefault for IDOverrideLibrary {}
impl DnaDefault for IDHash {}
impl DnaDefault for ID {}
impl DnaDefault for Library {}
impl DnaDefault for LibraryWeakReference {}
impl DnaDefault for PreviewImage {}
impl DnaDefault for bMotionPathVert {}
impl DnaDefault for bMotionPath {}
impl DnaDefault for bPoseChannel_BBoneSegmentBoundary {}
impl DnaDefault for bIKParam {}
impl DnaDefault for bItasc {}
impl DnaDefault for bActionGroup {}
impl DnaDefault for bDopeSheet {}
impl DnaDefault for SpaceAction_Runtime {}
impl DnaDefault for SpaceActionOverlays {}
impl DnaDefault for SpaceAction {}
impl DnaDefault for ActionSlot {}
impl DnaDefault for ActionStripKeyframeData {}
impl DnaDefault for ActionChannelbag {}
impl DnaDefault for FModifier {}
impl DnaDefault for FMod_Generator {}
impl DnaDefault for FMod_FunctionGenerator {}
impl DnaDefault for FCM_EnvelopeData {}
impl DnaDefault for FMod_Envelope {}
impl DnaDefault for FMod_Cycles {}
impl DnaDefault for FMod_Limits {}
impl DnaDefault for FMod_Noise {}
impl DnaDefault for FMod_Stepped {}
impl DnaDefault for FMod_Smooth {}
impl DnaDefault for DriverTarget {}
impl DnaDefault for DriverVar {}
impl DnaDefault for ChannelDriver {}
impl DnaDefault for FPoint {}
impl DnaDefault for FCurve {}
impl DnaDefault for NlaStrip {}
impl DnaDefault for NlaTrack {}
impl DnaDefault for KS_Path {}
impl DnaDefault for KeyingSet {}
impl DnaDefault for AnimOverride {}
impl DnaDefault for AnimData {}
impl DnaDefault for IdAdtTemplate {}
impl DnaDefault for BoneColor {}
impl DnaDefault for Bone_Runtime {}
impl DnaDefault for BoneCollection {}
impl DnaDefault for BoneCollectionMember {}
impl DnaDefault for BoneCollectionReference {}
impl DnaDefault for AssetTag {}
impl DnaDefault for AssetWeakReference {}
impl DnaDefault for AssetCatalogPathLink {}
impl DnaDefault for AttributeArray {}
impl DnaDefault for AttributeSingle {}
impl DnaDefault for Attribute {}
impl DnaDefault for AttributeStorage {}
impl DnaDefault for BoidRule {}
impl DnaDefault for BoidRuleGoalAvoid {}
impl DnaDefault for BoidRuleAvoidCollision {}
impl DnaDefault for BoidRuleFollowLeader {}
impl DnaDefault for BoidRuleAverageSpeed {}
impl DnaDefault for BoidRuleFight {}
impl DnaDefault for BoidData {}
impl DnaDefault for BoidState {}
impl DnaDefault for BoidSettings {}
impl DnaDefault for BrushGpencilSettings {}
impl DnaDefault for BrushCurvesSculptSettings {}
impl DnaDefault for PaletteColor {}
impl DnaDefault for Palette {}
impl DnaDefault for PaintCurvePoint {}
impl DnaDefault for PaintCurve {}
impl DnaDefault for CacheObjectPath {}
impl DnaDefault for CacheFileLayer {}
impl DnaDefault for Camera_Runtime {}
impl DnaDefault for CollectionLightLinking {}
impl DnaDefault for CollectionImport {}
impl DnaDefault for CollectionExport {}
impl DnaDefault for CurveMapPoint {}
impl DnaDefault for CurveMap {}
impl DnaDefault for CurveMapping {}
impl DnaDefault for Histogram {}
impl DnaDefault for Scopes {}
impl DnaDefault for ColorManagedViewSettings {}
impl DnaDefault for ColorManagedDisplaySettings {}
impl DnaDefault for ColorManagedColorspaceSettings {}
impl DnaDefault for CBData {}
impl DnaDefault for ColorBand {}
impl DnaDefault for bKinematicConstraint {}
impl DnaDefault for bSplineIKConstraint {}
impl DnaDefault for bArmatureConstraint {}
impl DnaDefault for bRotateLikeConstraint {}
impl DnaDefault for bLocateLikeConstraint {}
impl DnaDefault for bSameVolumeConstraint {}
impl DnaDefault for bTransLikeConstraint {}
impl DnaDefault for bMinMaxConstraint {}
impl DnaDefault for bActionConstraint {}
impl DnaDefault for bLockTrackConstraint {}
impl DnaDefault for bDampTrackConstraint {}
impl DnaDefault for bFollowPathConstraint {}
impl DnaDefault for bStretchToConstraint {}
impl DnaDefault for bRigidBodyJointConstraint {}
impl DnaDefault for bClampToConstraint {}
impl DnaDefault for bTransformConstraint {}
impl DnaDefault for bPivotConstraint {}
impl DnaDefault for bLocLimitConstraint {}
impl DnaDefault for bRotLimitConstraint {}
impl DnaDefault for bSizeLimitConstraint {}
impl DnaDefault for bDistLimitConstraint {}
impl DnaDefault for bShrinkwrapConstraint {}
impl DnaDefault for bFollowTrackConstraint {}
impl DnaDefault for bCameraSolverConstraint {}
impl DnaDefault for bObjectSolverConstraint {}
impl DnaDefault for bTransformCacheConstraint {}
impl DnaDefault for bGeometryAttributeConstraint {}
impl DnaDefault for BezTriple {}
impl DnaDefault for BPoint {}
impl DnaDefault for Nurb {}
impl DnaDefault for CharInfo {}
impl DnaDefault for TextBox {}
impl DnaDefault for CurveProfilePoint {}
impl DnaDefault for CurveProfile {}
impl DnaDefault for CustomDataLayer {}
impl DnaDefault for CustomDataExternal {}
impl DnaDefault for CustomData {}
impl DnaDefault for CustomData_MeshMasks {}
impl DnaDefault for DynamicPaintSurface {}
impl DnaDefault for DynamicPaintCanvasSettings {}
impl DnaDefault for DynamicPaintBrushSettings {}
impl DnaDefault for Effect {}
impl DnaDefault for BuildEff {}
impl DnaDefault for PartEff {}
impl DnaDefault for WaveEff {}
impl DnaDefault for FileGlobal {}
impl DnaDefault for FreestyleLineSet {}
impl DnaDefault for FreestyleModuleConfig {}
impl DnaDefault for FreestyleConfig {}
impl DnaDefault for bGPDspoint {}
impl DnaDefault for bGPDtriangle {}
impl DnaDefault for bGPDpalettecolor {}
impl DnaDefault for bGPDpalette {}
impl DnaDefault for bGPDcurve_point {}
impl DnaDefault for bGPDcurve {}
impl DnaDefault for bGPDstroke_Runtime {}
impl DnaDefault for bGPDstroke {}
impl DnaDefault for bGPDframe_Runtime {}
impl DnaDefault for bGPDframe {}
impl DnaDefault for bGPDlayer_Mask {}
impl DnaDefault for bGPDlayer_Runtime {}
impl DnaDefault for bGPdata_Runtime {}
impl DnaDefault for bGPgrid {}
impl DnaDefault for bGPdata {}
impl DnaDefault for GPUDOFSettings {}
impl DnaDefault for GpencilModifierData {}
impl DnaDefault for GreasePencilDrawingBase {}
impl DnaDefault for GreasePencilDrawingReference {}
impl DnaDefault for GreasePencilFrame {}
impl DnaDefault for GreasePencilLayerFramesMapStorage {}
impl DnaDefault for GreasePencilLayerMask {}
impl DnaDefault for GreasePencilLayerTreeNode {}
impl DnaDefault for GreasePencilLayerTreeGroup {}
impl DnaDefault for ImageUser {}
impl DnaDefault for ImageAnim {}
impl DnaDefault for ImageView {}
impl DnaDefault for ImagePackedFile {}
impl DnaDefault for RenderSlot {}
impl DnaDefault for ImageTile_Runtime {}
impl DnaDefault for ImageTile {}
impl DnaDefault for KeyBlock {}
impl DnaDefault for Key {}
impl DnaDefault for Base {}
impl DnaDefault for LayerCollection {}
impl DnaDefault for ViewLayerAOV {}
impl DnaDefault for ViewLayerLightgroup {}
impl DnaDefault for LightgroupMembership {}
impl DnaDefault for LightProbeCache {}
impl DnaDefault for LightGridCache {}
impl DnaDefault for LightCacheTexture {}
impl DnaDefault for LightCache {}
impl DnaDefault for LightProbeBakingData {}
impl DnaDefault for LightProbeIrradianceData {}
impl DnaDefault for LightProbeVisibilityData {}
impl DnaDefault for LightProbeConnectivityData {}
impl DnaDefault for LightProbeBlockData {}
impl DnaDefault for LightProbeGridCacheFrame {}
impl DnaDefault for LightProbeObjectCache {}
impl DnaDefault for LineStyleModifier {}
impl DnaDefault for LineStyleColorModifier_AlongStroke {}
impl DnaDefault for LineStyleAlphaModifier_AlongStroke {}
impl DnaDefault for LineStyleThicknessModifier_AlongStroke {}
impl DnaDefault for LineStyleColorModifier_DistanceFromCamera {}
impl DnaDefault for LineStyleAlphaModifier_DistanceFromCamera {}
impl DnaDefault for LineStyleThicknessModifier_DistanceFromCamera {}
impl DnaDefault for LineStyleColorModifier_DistanceFromObject {}
impl DnaDefault for LineStyleAlphaModifier_DistanceFromObject {}
impl DnaDefault for LineStyleThicknessModifier_DistanceFromObject {}
impl DnaDefault for LineStyleColorModifier_Curvature_3D {}
impl DnaDefault for LineStyleAlphaModifier_Curvature_3D {}
impl DnaDefault for LineStyleThicknessModifier_Curvature_3D {}
impl DnaDefault for LineStyleColorModifier_Noise {}
impl DnaDefault for LineStyleAlphaModifier_Noise {}
impl DnaDefault for LineStyleThicknessModifier_Noise {}
impl DnaDefault for LineStyleColorModifier_CreaseAngle {}
impl DnaDefault for LineStyleAlphaModifier_CreaseAngle {}
impl DnaDefault for LineStyleThicknessModifier_CreaseAngle {}
impl DnaDefault for LineStyleColorModifier_Tangent {}
impl DnaDefault for LineStyleAlphaModifier_Tangent {}
impl DnaDefault for LineStyleThicknessModifier_Tangent {}
impl DnaDefault for LineStyleColorModifier_Material {}
impl DnaDefault for LineStyleAlphaModifier_Material {}
impl DnaDefault for LineStyleThicknessModifier_Material {}
impl DnaDefault for LineStyleGeometryModifier_Sampling {}
impl DnaDefault for LineStyleGeometryModifier_BezierCurve {}
impl DnaDefault for LineStyleGeometryModifier_SinusDisplacement {}
impl DnaDefault for LineStyleGeometryModifier_SpatialNoise {}
impl DnaDefault for LineStyleGeometryModifier_PerlinNoise1D {}
impl DnaDefault for LineStyleGeometryModifier_PerlinNoise2D {}
impl DnaDefault for LineStyleGeometryModifier_BackboneStretcher {}
impl DnaDefault for LineStyleGeometryModifier_TipRemover {}
impl DnaDefault for LineStyleGeometryModifier_Polygonalization {}
impl DnaDefault for LineStyleGeometryModifier_GuidingLines {}
impl DnaDefault for LineStyleGeometryModifier_Blueprint {}
impl DnaDefault for LineStyleGeometryModifier_2DOffset {}
impl DnaDefault for LineStyleGeometryModifier_2DTransform {}
impl DnaDefault for LineStyleGeometryModifier_Simplification {}
impl DnaDefault for LineStyleThicknessModifier_Calligraphy {}
impl DnaDefault for Link {}
impl DnaDefault for LinkData {}
impl DnaDefault for ListBase {}
impl DnaDefault for Mask_Runtime {}
impl DnaDefault for Mask {}
impl DnaDefault for MaskSplinePointUW {}
impl DnaDefault for MaskLayerShape {}
impl DnaDefault for TexPaintSlot {}
impl DnaDefault for MaterialGPencilStyle {}
impl DnaDefault for TFace {}
impl DnaDefault for MSelect {}
impl DnaDefault for MFloatProperty {}
impl DnaDefault for MIntProperty {}
impl DnaDefault for MStringProperty {}
impl DnaDefault for MBoolProperty {}
impl DnaDefault for MInt8Property {}
impl DnaDefault for MDeformWeight {}
impl DnaDefault for MDeformVert {}
impl DnaDefault for MVertSkin {}
impl DnaDefault for MLoopCol {}
impl DnaDefault for MPropCol {}
impl DnaDefault for MDisps {}
impl DnaDefault for GridPaintMask {}
impl DnaDefault for FreestyleEdge {}
impl DnaDefault for FreestyleFace {}
impl DnaDefault for MEdge {}
impl DnaDefault for MPoly {}
impl DnaDefault for MLoopUV {}
impl DnaDefault for MVert {}
impl DnaDefault for MLoop {}
impl DnaDefault for MFace {}
impl DnaDefault for MTFace {}
impl DnaDefault for MCol {}
impl DnaDefault for MRecast {}
impl DnaDefault for MetaElem {}
impl DnaDefault for ModifierData {}
impl DnaDefault for MappingInfoModifierData {}
impl DnaDefault for MaskModifierData {}
impl DnaDefault for FluidModifierData {}
impl DnaDefault for SoftbodyModifierData {}
impl DnaDefault for ClothModifierData {}
impl DnaDefault for SurfaceModifierData_Runtime {}
impl DnaDefault for SurfaceModifierData {}
impl DnaDefault for MDefInfluence {}
impl DnaDefault for MDefCell {}
impl DnaDefault for ParticleSystemModifierData {}
impl DnaDefault for FluidsimModifierData {}
impl DnaDefault for SmokeModifierData {}
impl DnaDefault for ShapeKeyModifierData {}
impl DnaDefault for CorrectiveSmoothDeltaCache {}
impl DnaDefault for SDefBind {}
impl DnaDefault for SDefVert {}
impl DnaDefault for NodesModifierSettings {}
impl DnaDefault for NodesModifierDataBlock {}
impl DnaDefault for NodesModifierBakeFile {}
impl DnaDefault for NodesModifierPackedBake {}
impl DnaDefault for NodesModifierBake {}
impl DnaDefault for MeshToVolumeModifierData {}
impl DnaDefault for VolumeDisplaceModifierData {}
impl DnaDefault for VolumeToMeshModifierData {}
impl DnaDefault for GreasePencilModifierInfluenceData {}
impl DnaDefault for GreasePencilDashModifierData {}
impl DnaDefault for MovieClip_Runtime {}
impl DnaDefault for bActionModifier {}
impl DnaDefault for bActionStrip {}
impl DnaDefault for bNodeTreeInterfaceItem {}
impl DnaDefault for bNodeTreeInterfaceSocket {}
impl DnaDefault for bNodeTreeInterfacePanel {}
impl DnaDefault for bNodeTreeInterface {}
impl DnaDefault for bNodeStack {}
impl DnaDefault for bNodeSocket {}
impl DnaDefault for bNodePanelState {}
impl DnaDefault for bNode {}
impl DnaDefault for bNodeInstanceKey {}
impl DnaDefault for bNodeLink {}
impl DnaDefault for bNestedNodePath {}
impl DnaDefault for bNestedNodeRef {}
impl DnaDefault for bNodeTree {}
impl DnaDefault for bNodeSocketValueInt {}
impl DnaDefault for bNodeSocketValueFloat {}
impl DnaDefault for bNodeSocketValueBoolean {}
impl DnaDefault for bNodeSocketValueVector {}
impl DnaDefault for bNodeSocketValueIntVector {}
impl DnaDefault for bNodeSocketValueRotation {}
impl DnaDefault for bNodeSocketValueRGBA {}
impl DnaDefault for bNodeSocketValueString {}
impl DnaDefault for bNodeSocketValueObject {}
impl DnaDefault for bNodeSocketValueImage {}
impl DnaDefault for bNodeSocketValueCollection {}
impl DnaDefault for bNodeSocketValueTexture {}
impl DnaDefault for bNodeSocketValueMaterial {}
impl DnaDefault for bNodeSocketValueFont {}
impl DnaDefault for bNodeSocketValueScene {}
impl DnaDefault for bNodeSocketValueText {}
impl DnaDefault for bNodeSocketValueMask {}
impl DnaDefault for bNodeSocketValueSound {}
impl DnaDefault for bNodeSocketValueMenu {}
impl DnaDefault for GeometryNodeAssetTraits {}
impl DnaDefault for CompositorNodeAssetTraits {}
impl DnaDefault for NodeFrame {}
impl DnaDefault for NodeReroute {}
impl DnaDefault for NodeImplicitConversion {}
impl DnaDefault for NodeImageAnim {}
impl DnaDefault for ColorCorrectionData {}
impl DnaDefault for NodeColorCorrection {}
impl DnaDefault for NodeBokehImage {}
impl DnaDefault for NodeBoxMask {}
impl DnaDefault for NodeEllipseMask {}
impl DnaDefault for NodeImageLayer {}
impl DnaDefault for NodeBlurData {}
impl DnaDefault for NodeDBlurData {}
impl DnaDefault for NodeBilateralBlurData {}
impl DnaDefault for NodeKuwaharaData {}
impl DnaDefault for NodeAntiAliasingData {}
impl DnaDefault for NodeHueSat {}
impl DnaDefault for NodeChroma {}
impl DnaDefault for NodeTwoXYs {}
impl DnaDefault for NodeTwoFloats {}
impl DnaDefault for NodeVertexCol {}
impl DnaDefault for NodeCMPCombSepColor {}
impl DnaDefault for NodeScriptDict {}
impl DnaDefault for NodeGlare {}
impl DnaDefault for NodeTonemap {}
impl DnaDefault for NodeLensDist {}
impl DnaDefault for NodeColorBalance {}
impl DnaDefault for NodeColorspill {}
impl DnaDefault for NodeConvertColorSpace {}
impl DnaDefault for NodeConvertToDisplay {}
impl DnaDefault for NodeDilateErode {}
impl DnaDefault for NodeMask {}
impl DnaDefault for NodeSetAlpha {}
impl DnaDefault for NodeTexBase {}
impl DnaDefault for NodeTexImage {}
impl DnaDefault for NodeTexChecker {}
impl DnaDefault for NodeTexBrick {}
impl DnaDefault for NodeTexEnvironment {}
impl DnaDefault for NodeTexGabor {}
impl DnaDefault for NodeTexGradient {}
impl DnaDefault for NodeTexNoise {}
impl DnaDefault for NodeTexVoronoi {}
impl DnaDefault for NodeTexMusgrave {}
impl DnaDefault for NodeTexWave {}
impl DnaDefault for NodeTexMagic {}
impl DnaDefault for NodeShaderAttribute {}
impl DnaDefault for NodeShaderVectTransform {}
impl DnaDefault for NodeShaderPrincipled {}
impl DnaDefault for NodeShaderHairPrincipled {}
impl DnaDefault for TexNodeOutput {}
impl DnaDefault for NodeKeyingScreenData {}
impl DnaDefault for NodeKeyingData {}
impl DnaDefault for NodeTrackPosData {}
impl DnaDefault for NodeTransformData {}
impl DnaDefault for NodeTranslateData {}
impl DnaDefault for NodeRotateData {}
impl DnaDefault for NodeScaleData {}
impl DnaDefault for NodeCornerPinData {}
impl DnaDefault for NodeDisplaceData {}
impl DnaDefault for NodeMapUVData {}
impl DnaDefault for NodePlaneTrackDeformData {}
impl DnaDefault for NodeShaderScript {}
impl DnaDefault for NodeShaderTangent {}
impl DnaDefault for NodeRadialTiling {}
impl DnaDefault for NodeShaderUVMap {}
impl DnaDefault for NodeShaderVertexColor {}
impl DnaDefault for NodeShaderTexIES {}
impl DnaDefault for NodeShaderOutputAOV {}
impl DnaDefault for NodeSunBeams {}
impl DnaDefault for CryptomatteEntry {}
impl DnaDefault for CryptomatteLayer {}
impl DnaDefault for NodeDenoise {}
impl DnaDefault for NodeMapRange {}
impl DnaDefault for NodeRandomValue {}
impl DnaDefault for NodeAccumulateField {}
impl DnaDefault for NodeInputBool {}
impl DnaDefault for NodeInputInt {}
impl DnaDefault for NodeInputMenu {}
impl DnaDefault for NodeInputRotation {}
impl DnaDefault for NodeInputColor {}
impl DnaDefault for NodeGeometryExtrudeMesh {}
impl DnaDefault for NodeGeometryObjectInfo {}
impl DnaDefault for NodeGeometryPointsToVolume {}
impl DnaDefault for NodeGeometryCollectionInfo {}
impl DnaDefault for NodeGeometryProximity {}
impl DnaDefault for NodeGeometryVolumeToMesh {}
impl DnaDefault for NodeGeometryMeshToVolume {}
impl DnaDefault for NodeGeometrySubdivisionSurface {}
impl DnaDefault for NodeGeometryMeshCircle {}
impl DnaDefault for NodeGeometryMeshCylinder {}
impl DnaDefault for NodeGeometryMeshCone {}
impl DnaDefault for NodeGeometryMergeByDistance {}
impl DnaDefault for NodeGeometryMeshLine {}
impl DnaDefault for NodeSwitch {}
impl DnaDefault for NodeEnumItem {}
impl DnaDefault for NodeEnumDefinition {}
impl DnaDefault for NodeMenuSwitch {}
impl DnaDefault for NodeGeometryCurveSplineType {}
impl DnaDefault for NodeGeometrySetCurveHandlePositions {}
impl DnaDefault for NodeGeometryCurveSetHandles {}
impl DnaDefault for NodeGeometryCurveSelectHandles {}
impl DnaDefault for NodeGeometryCurvePrimitiveArc {}
impl DnaDefault for NodeGeometryCurvePrimitiveLine {}
impl DnaDefault for NodeGeometryCurvePrimitiveBezierSegment {}
impl DnaDefault for NodeGeometryCurvePrimitiveCircle {}
impl DnaDefault for NodeGeometryCurvePrimitiveQuad {}
impl DnaDefault for NodeGeometryCurveResample {}
impl DnaDefault for NodeGeometryCurveFillet {}
impl DnaDefault for NodeGeometryCurveTrim {}
impl DnaDefault for NodeGeometryCurveToPoints {}
impl DnaDefault for NodeGeometryCurveSample {}
impl DnaDefault for NodeGeometryTransferAttribute {}
impl DnaDefault for NodeGeometrySampleIndex {}
impl DnaDefault for NodeRaycastSampleAttributeItem {}
impl DnaDefault for NodeGeometryRaycast {}
impl DnaDefault for NodeShaderRaycast {}
impl DnaDefault for NodeGeometryCurveFill {}
impl DnaDefault for NodeGeometryMeshToPoints {}
impl DnaDefault for NodeGeometryAttributeCaptureItem {}
impl DnaDefault for NodeGeometryAttributeCapture {}
impl DnaDefault for NodeGeometryStoreNamedAttribute {}
impl DnaDefault for NodeGeometryInputNamedAttribute {}
impl DnaDefault for NodeGeometryStringToCurves {}
impl DnaDefault for NodeGeometryDeleteGeometry {}
impl DnaDefault for NodeGeometryDuplicateElements {}
impl DnaDefault for NodeGeometryMergeLayers {}
impl DnaDefault for NodeGeometrySeparateGeometry {}
impl DnaDefault for NodeGeometryImageTexture {}
impl DnaDefault for NodeGeometryViewerItem {}
impl DnaDefault for NodeGeometryViewer {}
impl DnaDefault for NodeGeometryUVUnwrap {}
impl DnaDefault for NodeSimulationItem {}
impl DnaDefault for NodeGeometrySimulationInput {}
impl DnaDefault for NodeGeometrySimulationOutput {}
impl DnaDefault for NodeRepeatItem {}
impl DnaDefault for NodeGeometryRepeatInput {}
impl DnaDefault for NodeGeometryRepeatOutput {}
impl DnaDefault for NodeGeometryForeachGeometryElementInput {}
impl DnaDefault for NodeForeachGeometryElementInputItem {}
impl DnaDefault for NodeForeachGeometryElementMainItem {}
impl DnaDefault for NodeForeachGeometryElementGenerationItem {}
impl DnaDefault for NodeForeachGeometryElementInputItems {}
impl DnaDefault for NodeForeachGeometryElementMainItems {}
impl DnaDefault for NodeForeachGeometryElementGenerationItems {}
impl DnaDefault for NodeGeometryForeachGeometryElementOutput {}
impl DnaDefault for NodeClosureInput {}
impl DnaDefault for NodeClosureInputItem {}
impl DnaDefault for NodeClosureOutputItem {}
impl DnaDefault for NodeClosureInputItems {}
impl DnaDefault for NodeClosureOutputItems {}
impl DnaDefault for NodeClosureOutput {}
impl DnaDefault for NodeEvaluateClosureInputItem {}
impl DnaDefault for NodeEvaluateClosureOutputItem {}
impl DnaDefault for NodeEvaluateClosureInputItems {}
impl DnaDefault for NodeEvaluateClosureOutputItems {}
impl DnaDefault for NodeEvaluateClosure {}
impl DnaDefault for IndexSwitchItem {}
impl DnaDefault for NodeIndexSwitch {}
impl DnaDefault for CombineListItem {}
impl DnaDefault for NodeCombineList {}
impl DnaDefault for GeometryNodeFieldToGridItem {}
impl DnaDefault for GeometryNodeFieldToGrid {}
impl DnaDefault for GeometryNodeFieldToListItem {}
impl DnaDefault for GeometryNodeFieldToList {}
impl DnaDefault for GeometryNodeClosureToListItem {}
impl DnaDefault for GeometryNodeClosureToList {}
impl DnaDefault for NodeGeometryDistributePointsInVolume {}
impl DnaDefault for NodeGeometryRasterizePointsItem {}
impl DnaDefault for NodeGeometryRasterizePoints {}
impl DnaDefault for NodeFunctionCompare {}
impl DnaDefault for NodeCombSepColor {}
impl DnaDefault for NodeShaderMix {}
impl DnaDefault for NodeGeometryLinearGizmo {}
impl DnaDefault for NodeGeometryDialGizmo {}
impl DnaDefault for NodeGeometryTransformGizmo {}
impl DnaDefault for NodeGeometryBakeItem {}
impl DnaDefault for NodeGeometryBake {}
impl DnaDefault for NodeCombineBundleItem {}
impl DnaDefault for NodeCombineBundle {}
impl DnaDefault for NodeSeparateBundleItem {}
impl DnaDefault for NodeSeparateBundle {}
impl DnaDefault for NodeFunctionFormatStringItem {}
impl DnaDefault for NodeFunctionFormatString {}
impl DnaDefault for NodeGeometryListGetItem {}
impl DnaDefault for NodeGetBundleItem {}
impl DnaDefault for NodeStoreBundleItem {}
impl DnaDefault for FluidVertexVelocity {}
impl DnaDefault for FluidsimSettings {}
impl DnaDefault for PartDeflect {}
impl DnaDefault for EffectorWeights {}
impl DnaDefault for SBVertex {}
impl DnaDefault for SoftBody_Shared {}
impl DnaDefault for SoftBody {}
impl DnaDefault for bDeformGroup {}
impl DnaDefault for bFaceMap {}
impl DnaDefault for BoundBox {}
impl DnaDefault for LightLinkingRuntime {}
impl DnaDefault for LightLinking {}
impl DnaDefault for ObHook {}
impl DnaDefault for TreeStoreElem {}
impl DnaDefault for TreeStore {}
impl DnaDefault for PackedFile {}
impl DnaDefault for HairKey {}
impl DnaDefault for ParticleKey {}
impl DnaDefault for BoidParticle {}
impl DnaDefault for ParticleSpring {}
impl DnaDefault for ChildParticle {}
impl DnaDefault for ParticleTarget {}
impl DnaDefault for ParticleDupliWeight {}
impl DnaDefault for ParticleData {}
impl DnaDefault for SPHFluidSettings {}
impl DnaDefault for ParticleSystem {}
impl DnaDefault for PTCacheExtra {}
impl DnaDefault for PTCacheMem {}
impl DnaDefault for PointCache {}
impl DnaDefault for RigidBodyWorld_Shared {}
impl DnaDefault for RigidBodyWorld {}
impl DnaDefault for RigidBodyOb {}
impl DnaDefault for RigidBodyCon {}
impl DnaDefault for SceneRenderLayer {}
impl DnaDefault for SceneRenderView {}
impl DnaDefault for Stereo3dFormat {}
impl DnaDefault for TimeMarker {}
impl DnaDefault for NamedBrushAssetReference {}
impl DnaDefault for ToolSystemBrushBindings {}
impl DnaDefault for PaintModeSettings {}
impl DnaDefault for GP_Interpolate_Settings {}
impl DnaDefault for UnitSettings {}
impl DnaDefault for SceneHydra {}
impl DnaDefault for TransformOrientationSlot {}
impl DnaDefault for bScreen {}
impl DnaDefault for ScrVert {}
impl DnaDefault for ScrEdge {}
impl DnaDefault for ScrAreaMap {}
impl DnaDefault for LayoutPanelState {}
impl DnaDefault for Panel {}
impl DnaDefault for PanelCategoryStack {}
impl DnaDefault for uiList {}
impl DnaDefault for uiViewState {}
impl DnaDefault for uiViewStateLink {}
impl DnaDefault for TransformOrientation {}
impl DnaDefault for uiPreview {}
impl DnaDefault for ScrGlobalAreaData {}
impl DnaDefault for ScrArea_Runtime {}
impl DnaDefault for ScrArea {}
impl DnaDefault for ARegion {}
impl DnaDefault for RegionAssetShelf {}
impl DnaDefault for FileHandler {}
impl DnaDefault for StripElem {}
impl DnaDefault for StripCrop {}
impl DnaDefault for StripProxy {}
impl DnaDefault for StripData {}
impl DnaDefault for SeqRetimingKey {}
impl DnaDefault for MetaStack {}
impl DnaDefault for SeqTimelineChannel {}
impl DnaDefault for StripConnection {}
impl DnaDefault for Editing {}
impl DnaDefault for WipeVars {}
impl DnaDefault for GlowVars {}
impl DnaDefault for TransformVarsLegacy {}
impl DnaDefault for SolidColorVars {}
impl DnaDefault for SpeedControlVars {}
impl DnaDefault for GaussianBlurVars {}
impl DnaDefault for ColorMixVars {}
impl DnaDefault for CompositorEffectVars {}
impl DnaDefault for StripModifierData {}
impl DnaDefault for CurvesModifierData {}
impl DnaDefault for HueCorrectModifierData {}
impl DnaDefault for BrightContrastModifierData {}
impl DnaDefault for SequencerMaskModifierData {}
impl DnaDefault for SequencerCompositorModifierData {}
impl DnaDefault for EQCurveMappingData {}
impl DnaDefault for SoundEqualizerModifierData {}
impl DnaDefault for PitchModifierData {}
impl DnaDefault for EchoModifierData {}
impl DnaDefault for SessionUID {}
impl DnaDefault for ShaderFxData {}
impl DnaDefault for ShaderFxData_Runtime {}
impl DnaDefault for BlurShaderFxData {}
impl DnaDefault for ColorizeShaderFxData {}
impl DnaDefault for FlipShaderFxData {}
impl DnaDefault for GlowShaderFxData {}
impl DnaDefault for PixelShaderFxData {}
impl DnaDefault for RimShaderFxData {}
impl DnaDefault for ShadowShaderFxData {}
impl DnaDefault for SwirlShaderFxData {}
impl DnaDefault for WaveShaderFxData {}
impl DnaDefault for bSound {}
impl DnaDefault for SpaceLink {}
impl DnaDefault for SpaceInfo {}
impl DnaDefault for SpaceProperties {}
impl DnaDefault for SpaceGraph_Runtime {}
impl DnaDefault for SpaceGraph {}
impl DnaDefault for SpaceNla {}
impl DnaDefault for SequencerTimelineOverlay {}
impl DnaDefault for SequencerCacheOverlay {}
impl DnaDefault for FileSelectParams {}
impl DnaDefault for FileFolderHistory {}
impl DnaDefault for SpaceFile {}
impl DnaDefault for SpaceImageOverlay {}
impl DnaDefault for SpaceText {}
impl DnaDefault for Script {}
impl DnaDefault for SpaceScript {}
impl DnaDefault for bNodeTreePath {}
impl DnaDefault for SpaceNodeOverlay {}
impl DnaDefault for ConsoleLine {}
impl DnaDefault for SpaceConsole {}
impl DnaDefault for SpaceUserPref {}
impl DnaDefault for SpaceTopBar {}
impl DnaDefault for SpaceStatusBar {}
impl DnaDefault for SpreadsheetColumnID {}
impl DnaDefault for SpreadsheetColumn {}
impl DnaDefault for SpreadsheetInstanceID {}
impl DnaDefault for SpreadsheetTableID {}
impl DnaDefault for SpreadsheetBundlePathElem {}
impl DnaDefault for SpreadsheetBundleTreeViewPath {}
impl DnaDefault for SpreadsheetTableIDGeometry {}
impl DnaDefault for SpreadsheetTable {}
impl DnaDefault for SpaceSpreadsheet {}
impl DnaDefault for SpreadsheetRowFilter {}
impl DnaDefault for SpaceProject {}
impl DnaDefault for TextLine {}
impl DnaDefault for Text {}
impl DnaDefault for Tex_Runtime {}
impl DnaDefault for TexMapping {}
impl DnaDefault for ColorMapping {}
impl DnaDefault for uiFontStyle {}
impl DnaDefault for uiStyle {}
impl DnaDefault for ThemeRegionsAssetShelf {}
impl DnaDefault for ThemeRegionsChannels {}
impl DnaDefault for ThemeRegionsScrubbing {}
impl DnaDefault for ThemeRegionsSidebars {}
impl DnaDefault for ThemeRegions {}
impl DnaDefault for ThemeCommonAnim {}
impl DnaDefault for ThemeCommonCurves {}
impl DnaDefault for ThemeCommon {}
impl DnaDefault for uiWidgetColors {}
impl DnaDefault for uiWidgetStateColors {}
impl DnaDefault for ThemeUI {}
impl DnaDefault for ThemeSpace {}
impl DnaDefault for ThemeWireColor {}
impl DnaDefault for ThemeCollectionColor {}
impl DnaDefault for ThemeStripColor {}
impl DnaDefault for bTheme {}
impl DnaDefault for MovieReconstructedCamera {}
impl DnaDefault for MovieTrackingCamera {}
impl DnaDefault for MovieTrackingMarker {}
impl DnaDefault for MovieTrackingTrack {}
impl DnaDefault for MovieTrackingPlaneMarker {}
impl DnaDefault for MovieTrackingPlaneTrack {}
impl DnaDefault for MovieTrackingSettings {}
impl DnaDefault for MovieTrackingStabilization {}
impl DnaDefault for MovieTrackingReconstruction {}
impl DnaDefault for MovieTrackingObject {}
impl DnaDefault for MovieTrackingStats {}
impl DnaDefault for MovieTrackingDopesheetChannel {}
impl DnaDefault for MovieTrackingDopesheetCoverageSegment {}
impl DnaDefault for MovieTrackingDopesheet {}
impl DnaDefault for MovieTracking {}
impl DnaDefault for bAddon {}
impl DnaDefault for bPathCompare {}
impl DnaDefault for bUserMenu {}
impl DnaDefault for bUserMenuItem {}
impl DnaDefault for bUserMenuItem_Op {}
impl DnaDefault for bUserMenuItem_Menu {}
impl DnaDefault for bUserMenuItem_Prop {}
impl DnaDefault for bUserExtensionRepo {}
impl DnaDefault for UserDef_Runtime {}
impl DnaDefault for UserDef_SpaceData {}
impl DnaDefault for bUserScriptDirectory {}
impl DnaDefault for bUserAssetShelfSettings {}
impl DnaDefault for bUUID {}
impl DnaDefault for vec2s {}
impl DnaDefault for vec2f {}
impl DnaDefault for vec2i {}
impl DnaDefault for vec3i {}
impl DnaDefault for vec3f {}
impl DnaDefault for vec4f {}
impl DnaDefault for mat4x4f {}
impl DnaDefault for rcti {}
impl DnaDefault for rctf {}
impl DnaDefault for DualQuat {}
impl DnaDefault for VFont {}
impl DnaDefault for View2D {}
impl DnaDefault for RegionView3D {}
impl DnaDefault for View3D_Runtime {}
impl DnaDefault for ViewerPathElem {}
impl DnaDefault for IDViewerPathElem {}
impl DnaDefault for ModifierViewerPathElem {}
impl DnaDefault for GroupNodeViewerPathElem {}
impl DnaDefault for SimulationZoneViewerPathElem {}
impl DnaDefault for RepeatZoneViewerPathElem {}
impl DnaDefault for ForeachGeometryElementZoneViewerPathElem {}
impl DnaDefault for ViewerNodeViewerPathElem {}
impl DnaDefault for EvaluateClosureNodeViewerPathElem {}
impl DnaDefault for ViewerPath {}
impl DnaDefault for wmWindow {}
impl DnaDefault for wmKeyMapItem {}
impl DnaDefault for wmKeyMapDiffItem {}
impl DnaDefault for wmKeyMap {}
impl DnaDefault for wmKeyConfigPref {}
impl DnaDefault for wmKeyConfig {}
impl DnaDefault for wmOperator {}
impl DnaDefault for bToolRef {}
impl DnaDefault for WorkSpaceLayout {}
impl DnaDefault for wmOwnerID {}
impl DnaDefault for WorkSpaceDataRelation {}
impl DnaDefault for WorkSpaceInstanceHook {}
impl DnaDefault for XrComponentPath {}
impl DnaDefault for XrActionMapBinding {}
impl DnaDefault for XrUserPath {}
impl DnaDefault for XrActionMapItem {}
impl DnaDefault for XrActionMap {}
