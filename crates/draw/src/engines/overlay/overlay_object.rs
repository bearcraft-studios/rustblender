// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// The distance of a camera's focus is ported from source/blender/blenkernel/intern/camera.cc
// (v5.3.1).

//! What the overlays need to know of objects, from the evaluated objects and their evaluated data.
//! **Seams:** constraints' targets only where they are whole objects; images as they are in the file.

use super::overlay_bone::ArmatureData;
use super::overlay_lattice::LatticeData;
use crate::engines::workbench::workbench_materials::MaterialImage;
use blenkernel::DisplayScene;
use blenkernel::bmain::IdData;
use blenkernel::constraint::{Constraint, ConstraintData};
use blenkernel::id_read::IdReader;
use blenkernel::scene::{DisplayObject, EvaluatedId};
use dna::Ptr;

/// `Object.empty_drawtype`.
pub mod empty_type {
    pub const ARROWS: i64 = 1;
    pub const PLAIN_AXES: i64 = 2;
    pub const CIRCLE: i64 = 3;
    pub const SINGLE_ARROW: i64 = 4;
    pub const CUBE: i64 = 5;
    pub const SPHERE: i64 = 6;
    pub const CONE: i64 = 7;
    pub const IMAGE: i64 = 8;
}

/// `Object.boundtype`.
pub mod bound_type {
    pub const BOX: i64 = 0;
    pub const SPHERE: i64 = 1;
    pub const CYLINDER: i64 = 2;
    pub const CONE: i64 = 3;
    pub const CAPSULE: i64 = 7;
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightData {
    pub kind: i64,
    pub color: [f32; 3],
    pub att_dist: f32,
    pub clipsta: f32,
    pub radius: f32,
    pub spotsize: f32,
    pub spotblend: f32,
    pub show_cone: bool,
    pub area_shape: i64,
    pub area_size: [f32; 2],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightProbeData {
    pub kind: i64,
    pub flag: i64,
    pub attenuation_type: i64,
    pub parallax_type: i64,
    pub distinf: f32,
    pub distpar: f32,
    pub falloff: f32,
    pub clipsta: f32,
    pub clipend: f32,
    pub grid_resolution: [i64; 3],
    pub grid_surfel_density: i64,
}

/// A picture behind or in front of what a camera sees (`CameraBGImage`).
#[derive(Debug, Clone, PartialEq)]
pub struct CameraImage {
    pub image: MaterialImage,
    /// Width by height, with the shape of a pixel.
    pub aspect: f32,
    /// `IMA_VIEW_AS_RENDER`
    pub view_as_render: bool,
    pub offset: [f32; 2],
    pub scale: f32,
    pub rotation: f32,
    pub alpha: f32,
    pub flag: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CameraData {
    pub is_ortho: bool,
    pub flag: i64,
    pub clip_start: f32,
    pub clip_end: f32,
    pub lens: f32,
    pub ortho_scale: f32,
    pub drawsize: f32,
    pub sensor: [f32; 2],
    pub shift: [f32; 2],
    pub sensor_fit: i64,
    /// `BKE_camera_object_dof_distance`.
    pub focus_distance: f32,
    /// Those that are shown.
    pub images: Vec<CameraImage>,
}

/// An empty that shows an image.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmptyImage {
    /// `None` when there is no image, or one that cannot be read.
    pub image: Option<MaterialImage>,
    /// The image's shape of a pixel.
    pub aspect: [f32; 2],
    /// Where in the image the object's origin is.
    pub offset: [f32; 2],
    pub depth_mode: i64,
    pub visibility_flag: i64,
    pub use_alpha_blend: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ForceFieldData {
    pub forcefield: i64,
    pub falloff: i64,
    pub flag: i64,
    pub strength: f32,
    pub maxdist: f32,
    pub mindist: f32,
    pub maxrad: f32,
    pub minrad: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum OverlayData {
    #[default]
    None,
    Light(LightData),
    LightProbe(LightProbeData),
    Camera(CameraData),
    EmptyImage(Box<EmptyImage>),
    Lattice(Box<LatticeData>),
}

/// What an object has for the overlays besides what every engine uses.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OverlayObject {
    /// Something of it is what another object is (a parent, a target, what a camera focuses on, the shape of
    /// a bone), so it is read again when any of them changes.
    pub shows_others: bool,
    /// The images it shows, as they were when they were read.
    pub images: Vec<(Ptr, EvaluatedId)>,
    pub empty_drawtype: i64,
    pub empty_drawsize: f32,
    pub boundtype: i64,
    /// Middle and half size of the texture space, for objects that show it.
    pub texspace: Option<([f32; 3], [f32; 3])>,
    /// Where the line to the parent ends.
    pub parent_origin: Option<[f32; 3]>,
    /// Where the lines to constraints' targets end.
    pub constraint_targets: Vec<[f32; 3]>,
    pub field: Option<ForceFieldData>,
    /// The collision shape of a rigid body (`RigidBodyOb.shape`).
    pub rigidbody_shape: Option<i64>,
    pub data: OverlayData,
    pub armature: Option<Box<ArmatureData>>,
    /// Whether modifiers that are not shown on the cage change the mesh in edit mode.
    pub has_edit_cage: bool,
}

fn location(scene: &DisplayScene, object: Ptr) -> Option<[f32; 3]> {
    let (m, _) = scene.object_world(scene.evaluated_id(object)?.block)?;
    let [.., [x, y, z, _]] = m.0;
    Some([x, y, z])
}

fn read_light(la: &dna::Light) -> LightData {
    const LA_SHOW_CONE: i32 = 1 << 17;
    LightData {
        kind: i64::from(la.r#type),
        color: [la.r, la.g, la.b],
        att_dist: la.att_dist,
        clipsta: la.clipsta,
        radius: la.radius,
        spotsize: la.spotsize,
        spotblend: la.spotblend,
        show_cone: la.mode & LA_SHOW_CONE != 0,
        area_shape: i64::from(la.area_shape),
        area_size: [la.area_size, la.area_sizey],
    }
}

fn read_probe(prb: &dna::LightProbe) -> LightProbeData {
    LightProbeData {
        kind: i64::from(prb.r#type),
        flag: i64::from(prb.flag),
        attenuation_type: i64::from(prb.attenuation_type),
        parallax_type: i64::from(prb.parallax_type),
        distinf: prb.distinf,
        distpar: prb.distpar,
        falloff: prb.falloff,
        clipsta: prb.clipsta,
        clipend: prb.clipend,
        grid_resolution: [prb.grid_resolution_x, prb.grid_resolution_y, prb.grid_resolution_z].map(i64::from),
        grid_surfel_density: i64::from(prb.grid_surfel_density),
    }
}

/// An image's pixels, its shape of a pixel, and its flags.
fn read_image(scene: &DisplayScene, image: Ptr) -> Option<(Option<MaterialImage>, [f32; 2], i64)> {
    let data = &scene.evaluated_id(image)?.data;
    let ima = data.own::<dna::Image>().filter(|_| &data.code == b"IM")?;
    let pixel = [ima.aspx, ima.aspy].map(|a| if a > 0.0 { a } else { 1.0 });
    Some((MaterialImage::read(data), pixel, i64::from(ima.flag)))
}

/// The images of a camera. Movie clips wait for their reader.
fn read_camera_images(scene: &DisplayScene, data: &IdData, cam: &dna::Camera) -> Vec<CameraImage> {
    const SHOW_BG_IMAGE: i16 = 1 << 10;
    const DISABLED: i16 = 1 << 3;
    const SOURCE_IMAGE: i16 = 0;
    const VIEW_AS_RENDER: i64 = 1 << 11;
    if cam.flag & SHOW_BG_IMAGE == 0 {
        return Vec::new();
    }
    let read = |bg: &dna::CameraBGImage| {
        if bg.flag & DISABLED != 0 || bg.source != SOURCE_IMAGE {
            return None;
        }
        let (image, [aspx, aspy], flag) = read_image(scene, bg.ima)?;
        let image = image?;
        let aspect = (image.width.max(1) as f32 * aspx) / (image.height.max(1) as f32 * aspy);
        Some(CameraImage {
            image,
            aspect,
            view_as_render: flag & VIEW_AS_RENDER != 0,
            offset: bg.offset,
            scale: bg.scale,
            rotation: bg.rotation,
            alpha: bg.alpha,
            flag: i64::from(bg.flag),
        })
    };
    data.list::<dna::CameraBGImage>(cam.bg_images).filter_map(|(_, bg)| read(bg)).collect()
}

/// Whether the mesh that is edited differs from the one that is shown (`mesh_has_edit_cage`): when a
/// modifier works in edit mode after the last one that is shown on the cage. **Until modifiers are
/// evaluated here** every modifier is taken for one that can do both.
fn has_edit_cage(data: &IdData, ob: &dna::Object) -> bool {
    const REALTIME: u32 = 1 << 0;
    const EDIT_MODE: u32 = 1 << 2;
    const ON_CAGE: u32 = 1 << 3;
    let modes = data.list::<dna::ModifierData>(ob.modifiers).map(|(_, md)| md.mode);
    let last = modes.filter(|m| m & (REALTIME | EDIT_MODE) == REALTIME | EDIT_MODE).last();
    last.is_some_and(|m| m & ON_CAGE == 0)
}

fn read_camera(data: &IdData, cam: &dna::Camera, scene: &DisplayScene, o: &DisplayObject) -> CameraData {
    const CAM_ORTHO: u8 = 1;
    let focus_distance = match location(scene, cam.dof.focus_object) {
        Some(to) => {
            let [_, _, [zx, zy, zz, _], [x, y, z, _]] = o.world.0;
            let (view_dir, _) = blenlib::normalize_v3([zx, zy, zz]);
            blenlib::dot_v3(view_dir, blenlib::sub_v3([x, y, z], to)).abs()
        }
        None => cam.dof.focus_distance,
    };
    CameraData {
        is_ortho: cam.r#type == CAM_ORTHO,
        flag: i64::from(cam.flag),
        clip_start: cam.clip_start,
        clip_end: cam.clip_end,
        lens: cam.lens,
        ortho_scale: cam.ortho_scale,
        drawsize: cam.drawsize,
        sensor: [cam.sensor_x, cam.sensor_y],
        shift: [cam.shiftx, cam.shifty],
        sensor_fit: i64::from(cam.sensor_fit),
        focus_distance: focus_distance.max(1e-5),
        images: read_camera_images(scene, data, cam),
    }
}

fn read_empty_image(scene: &DisplayScene, ob: &dna::Object) -> EmptyImage {
    const USE_ALPHA_BLEND: u8 = 1 << 0;
    let (image, aspect, _) = read_image(scene, ob.data).unwrap_or((None, [1.0; 2], 0));
    EmptyImage {
        image,
        aspect,
        offset: ob.ima_ofs,
        depth_mode: i64::from(ob.empty_image_depth),
        visibility_flag: i64::from(ob.empty_image_visibility_flag),
        use_alpha_blend: ob.empty_image_flag & USE_ALPHA_BLEND != 0,
    }
}

/// The places constraints' lines go to, for those whose panel is open and whose target is an
/// object. Targets within objects (bones, groups of vertices) wait for `get_target_matrix`.
fn constraint_targets(data: &IdData, ob: &dna::Object, scene: &DisplayScene) -> Vec<[f32; 3]> {
    let reader = IdReader::of(data);
    let mut out = Vec::new();
    for (_, con) in data.list::<dna::bConstraint>(ob.constraints) {
        if con.ui_expand_flag & 1 == 0 {
            continue;
        }
        let con = Constraint::read(&reader, con);
        // These point at a place on their target.
        if matches!(con.data, ConstraintData::Shrinkwrap(_) | ConstraintData::GeometryAttribute(_)) {
            continue;
        }
        out.extend(con.targets().iter().filter(|t| t.subtarget.is_empty()).filter_map(|t| location(scene, t.tar)));
    }
    out
}

/// Where the texture space of an object's data is, and its size.
fn texture_space(d: &IdData) -> Option<([f32; 3], [f32; 3])> {
    match &d.code {
        b"ME" => d.own::<dna::Mesh>().map(|d| (d.texspace_location, d.texspace_size)),
        b"CU" => d.own::<dna::Curve>().map(|d| (d.texspace_location, d.texspace_size)),
        b"MB" => d.own::<dna::MetaBall>().map(|d| (d.texspace_location, d.texspace_size)),
        _ => None,
    }
}

fn read_field(pd: &dna::PartDeflect) -> ForceFieldData {
    ForceFieldData {
        forcefield: i64::from(pd.forcefield),
        falloff: i64::from(pd.falloff),
        flag: i64::from(pd.flag),
        strength: pd.f_strength,
        maxdist: pd.maxdist,
        mindist: pd.mindist,
        maxrad: pd.maxrad,
        minrad: pd.minrad,
    }
}

impl OverlayObject {
    #[must_use]
    pub fn read(scene: &DisplayScene, o: &DisplayObject) -> Self {
        let Some(ob_data) = o.ob.as_ref().map(|e| &e.data) else { return Self::default() };
        let Some(ob) = ob_data.own::<dna::Object>() else { return Self::default() };
        let data = o.ob_data.as_ref().map(|e| &e.data);
        const EMPTY: i64 = 0;
        const OB_TEXSPACE: i16 = 1 << 2;
        const ARMATURE: i64 = 25;
        const OB_MODE_EDIT: i32 = 1 << 0;
        let empty_drawtype = i64::from(ob.empty_drawtype);
        // Only parents that are shown get a line.
        let is_shown = |p: &&EvaluatedId| p.block.is_some_and(|b| scene.shown_objects.contains(&b));
        let parent = scene.evaluated_id(ob.parent).filter(is_shown);
        let armature = data.filter(|_| o.kind == ARMATURE).map(|arm| {
            let is_edit = ob.mode & OB_MODE_EDIT != 0;
            Box::new(ArmatureData::read(scene, ob_data, arm, is_edit, o.pose.as_deref()))
        });
        let camera = data.and_then(IdData::own::<dna::Camera>);
        let is_image = o.kind == EMPTY && empty_drawtype == empty_type::IMAGE;
        let shown_data = data.and_then(|d| match &d.code {
            b"LA" => d.own().map(|la| OverlayData::Light(read_light(la))),
            b"LP" => d.own().map(|prb| OverlayData::LightProbe(read_probe(prb))),
            b"CA" => d.own().map(|cam| OverlayData::Camera(read_camera(d, cam, scene, o))),
            b"LT" => d.own().map(|lt| OverlayData::Lattice(Box::new(LatticeData::read(d, lt)))),
            _ => None,
        });
        let backgrounds = data.zip(camera).into_iter();
        let backgrounds =
            backgrounds.flat_map(|(d, c)| d.list::<dna::CameraBGImage>(c.bg_images).map(|(_, bg)| bg.ima));
        let shown_images = backgrounds.chain(is_image.then_some(ob.data));
        Self {
            images: shown_images.filter_map(|i| Some((i, scene.evaluated_id(i)?.clone()))).collect(),
            shows_others: !ob.parent.is_null()
                || !ob.constraints.first_.is_null()
                || camera.is_some_and(|c| !c.dof.focus_object.is_null())
                || armature.as_ref().is_some_and(|a| a.has_shapes()),
            has_edit_cage: has_edit_cage(ob_data, ob),
            armature,
            empty_drawtype,
            empty_drawsize: ob.empty_drawsize,
            boundtype: i64::from(ob.boundtype),
            texspace: data.filter(|_| ob.dtx & OB_TEXSPACE != 0).and_then(texture_space),
            parent_origin: parent.and_then(|_| location(scene, ob.parent)),
            constraint_targets: constraint_targets(ob_data, ob, scene),
            field: ob_data.one::<dna::PartDeflect>(ob.pd).filter(|pd| pd.forcefield != 0).map(read_field),
            rigidbody_shape: ob_data.one::<dna::RigidBodyOb>(ob.rigidbody_object).map(|rb| i64::from(rb.shape)),
            data: if is_image {
                OverlayData::EmptyImage(Box::new(read_empty_image(scene, ob)))
            } else {
                shown_data.unwrap_or_default()
            },
        }
    }
}
