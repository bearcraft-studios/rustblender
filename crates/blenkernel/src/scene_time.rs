// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/scene.cc (v5.3.1): the current frame.

//! The time of a scene.

/// `BKE_scene_frame_to_ctime`: the time a frame stands for, with the scene's time stretching.
#[must_use]
pub fn scene_frame_to_ctime(scene: &dna::Scene, frame: i32) -> f32 {
    let mut ctime = frame as f32;
    ctime += scene.r.subframe;
    ctime *= scene.r.framelen;
    ctime
}

/// `BKE_scene_ctime_get`.
#[must_use]
pub fn scene_ctime_get(scene: &dna::Scene) -> f32 {
    scene_frame_to_ctime(scene, scene.r.cfra)
}

/// `BKE_scene_frame_get`: the frame with its fraction.
#[must_use]
pub fn scene_frame_get(scene: &dna::Scene) -> f32 {
    scene.r.cfra as f32 + scene.r.subframe
}

/// `BKE_scene_frame_set`.
pub fn scene_frame_set(scene: &mut dna::Scene, frame: f32) {
    let frame = f64::from(frame);
    scene.r.subframe = frame.fract() as f32;
    scene.r.cfra = frame.trunc() as i32;
}
