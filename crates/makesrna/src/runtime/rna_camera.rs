// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_camera.cc (v5.3.1), the RNA_RUNTIME half, with
// BKE_camera_sensor_size (blenkernel/intern/camera.cc), focallength_to_fov and
// fov_to_focallength (blenlib/intern/math_rotation_c.cc). Background images are made by
// blenkernel, not here yet.

//! Cameras.

use crate::consts::CAMERA_SENSOR_FIT_VERT;
use dna::Camera;
use rna::{Data, Func, PointerRna, PropRef, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

fn focallength_to_fov(focal_length: f32, sensor: f32) -> f32 {
    2.0 * ((sensor / 2.0) / focal_length).atan()
}

fn fov_to_focallength(hfov: f32, sensor: f32) -> f32 {
    (sensor / 2.0) / (hfov * 0.5).tan()
}

/// `BKE_camera_sensor_size`.
fn sensor_size(c: &Camera) -> f32 {
    if i32::from(c.sensor_fit) == CAMERA_SENSOR_FIT_VERT { c.sensor_y } else { c.sensor_x }
}

fn camera<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a Camera> {
    r.id(p)
}

/// What a string of its own in a struct holds.
fn own_string(r: &Rna, p: &PointerRna, offset: usize) -> Res<Vec<u8>> {
    let main = r.main()?;
    Ok(match main.follow(p.owner_id.ok_or(RnaError::NoData)?.offset(offset))? {
        Some(at) => main.c_str(at)?.to_vec(),
        None => Vec::new(),
    })
}

/// `rna_Camera_update`.
fn update(r: &mut Rna, p: &PointerRna, _prop: PropRef) -> Res<()> {
    r.id_tag_update(p.owner_id.ok_or(RnaError::NoData)?, 0);
    Ok(())
}

/// `rna_Camera_dependency_update`.
fn dependency_update(r: &mut Rna, p: &PointerRna, prop: PropRef) -> Res<()> {
    r.relations_tag_update();
    update(r, p, prop)
}

/// `rna_Camera_background_image_path`.
fn background_image_path(r: &Rna, p: &PointerRna) -> Res<Option<String>> {
    let main = r.main()?;
    let Data::Dna(bgpic) = p.data else { return Ok(None) };
    let list = p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(Camera, bg_images));
    let mut at = main.follow(list)?;
    let mut index = 0;
    while let Some(image) = at {
        if image == bgpic {
            return Ok(Some(format!("background_images[{index}]")));
        }
        index += 1;
        at = main.follow(image)?;
    }
    Ok(None)
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_Camera_angle_get",
        Func::FloatGet(|r, p| {
            let c = camera(r, p)?;
            Ok(focallength_to_fov(c.lens, sensor_size(c)))
        }),
    ),
    (
        "rna_Camera_angle_set",
        Func::FloatSet(|r, p, v| {
            let c: &mut Camera = r.id_mut(p)?;
            c.lens = fov_to_focallength(v, sensor_size(c));
            Ok(())
        }),
    ),
    ("rna_Camera_angle_x_get", Func::FloatGet(|r, p| camera(r, p).map(|c| focallength_to_fov(c.lens, c.sensor_x)))),
    (
        "rna_Camera_angle_x_set",
        Func::FloatSet(|r, p, v| {
            let c: &mut Camera = r.id_mut(p)?;
            c.lens = fov_to_focallength(v, c.sensor_x);
            Ok(())
        }),
    ),
    ("rna_Camera_angle_y_get", Func::FloatGet(|r, p| camera(r, p).map(|c| focallength_to_fov(c.lens, c.sensor_y)))),
    (
        "rna_Camera_angle_y_set",
        Func::FloatSet(|r, p, v| {
            let c: &mut Camera = r.id_mut(p)?;
            c.lens = fov_to_focallength(v, c.sensor_y);
            Ok(())
        }),
    ),
    ("rna_Camera_custom_bytecode_get", Func::StringGet(|r, p| own_string(r, p, offset_of!(Camera, custom_bytecode)))),
    ("rna_Camera_update", Func::Update(update)),
    ("rna_Camera_dependency_update", Func::Update(dependency_update)),
    ("rna_Camera_background_image_path", Func::StructPath(background_image_path)),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
