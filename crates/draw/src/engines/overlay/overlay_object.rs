// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// The distance of a camera's focus is ported from source/blender/blenkernel/intern/camera.cc
// (v5.3.1).

//! What the overlays need to know of objects, read from the file. **Until there is a dependency
//! graph** these are the saved objects and their saved data: without modifiers, and constraints'
//! targets only where they are whole objects.

use super::overlay_bone::ArmatureData;
use super::overlay_lattice::LatticeData;
use crate::engines::workbench::workbench_materials::MaterialImage;
use blenkernel::DisplayScene;
use blenkernel::scene::DisplayObject;
use blenloader::{BlendFile, StructRef};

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
    /// Something of it is where another object is (a parent, a target, what a camera focuses on), so it is
    /// read again when any of them changes.
    pub shows_others: bool,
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

fn f(s: &StructRef<'_>, name: &str) -> f32 {
    s.float(name).unwrap_or(0.0)
}

fn i(s: &StructRef<'_>, name: &str) -> i64 {
    s.int(name).unwrap_or(0)
}

fn location(scene: &DisplayScene, object: Option<u32>) -> Option<[f32; 3]> {
    let (m, _) = scene.object_world(object)?;
    let [.., [x, y, z, _]] = m.0;
    Some([x, y, z])
}

fn read_light(la: &StructRef<'_>) -> LightData {
    const LA_SHOW_CONE: i64 = 1 << 17;
    LightData {
        kind: i(la, "type"),
        color: [f(la, "r"), f(la, "g"), f(la, "b")],
        att_dist: f(la, "att_dist"),
        clipsta: f(la, "clipsta"),
        radius: f(la, "radius"),
        spotsize: f(la, "spotsize"),
        spotblend: f(la, "spotblend"),
        show_cone: i(la, "mode") & LA_SHOW_CONE != 0,
        area_shape: i(la, "area_shape"),
        area_size: [f(la, "area_size"), f(la, "area_sizey")],
    }
}

fn read_probe(prb: &StructRef<'_>) -> LightProbeData {
    LightProbeData {
        kind: i(prb, "type"),
        flag: i(prb, "flag"),
        attenuation_type: i(prb, "attenuation_type"),
        parallax_type: i(prb, "parallax_type"),
        distinf: f(prb, "distinf"),
        distpar: f(prb, "distpar"),
        falloff: f(prb, "falloff"),
        clipsta: f(prb, "clipsta"),
        clipend: f(prb, "clipend"),
        grid_resolution: ["grid_resolution_x", "grid_resolution_y", "grid_resolution_z"].map(|n| i(prb, n)),
        grid_surfel_density: i(prb, "grid_surfel_density"),
    }
}

/// The images of a camera. Movie clips wait for their reader.
fn read_camera_images(cam: &StructRef<'_>) -> Vec<CameraImage> {
    const SHOW_BG_IMAGE: i64 = 1 << 10;
    const DISABLED: i64 = 1 << 3;
    const SOURCE_IMAGE: i64 = 0;
    const VIEW_AS_RENDER: i64 = 1 << 11;
    if i(cam, "flag") & SHOW_BG_IMAGE == 0 {
        return Vec::new();
    }
    let read = |bg: StructRef<'_>| {
        let flag = i(&bg, "flag");
        if flag & DISABLED != 0 || i(&bg, "source") != SOURCE_IMAGE {
            return None;
        }
        let ima = bg.deref("ima")?.first()?;
        let image = MaterialImage::read_image(&ima)?;
        let pixel = |name: &str| ima.float(name).filter(|a| *a > 0.0).unwrap_or(1.0);
        let aspect = (image.width.max(1) as f32 * pixel("aspx")) / (image.height.max(1) as f32 * pixel("aspy"));
        Some(CameraImage {
            image,
            aspect,
            view_as_render: i(&ima, "flag") & VIEW_AS_RENDER != 0,
            offset: bg.floats::<2>("offset").unwrap_or_default(),
            scale: f(&bg, "scale"),
            rotation: f(&bg, "rotation"),
            alpha: f(&bg, "alpha"),
            flag,
        })
    };
    cam.list("bg_images").filter_map(read).collect()
}

/// Whether the mesh that is edited differs from the one that is shown (`mesh_has_edit_cage`): when a
/// modifier works in edit mode after the last one that is shown on the cage. **Until modifiers are
/// evaluated here** every modifier is taken for one that can do both.
fn has_edit_cage(ob: &StructRef<'_>) -> bool {
    const REALTIME: i64 = 1 << 0;
    const EDIT_MODE: i64 = 1 << 2;
    const ON_CAGE: i64 = 1 << 3;
    let mode = |md: StructRef<'_>| md.sub("modifier").map_or_else(|| i(&md, "mode"), |m| i(&m, "mode"));
    let last = ob.list("modifiers").map(mode).filter(|m| m & (REALTIME | EDIT_MODE) == REALTIME | EDIT_MODE).last();
    last.is_some_and(|m| m & ON_CAGE == 0)
}

fn read_camera(cam: &StructRef<'_>, scene: &DisplayScene, o: &DisplayObject) -> CameraData {
    const CAM_ORTHO: i64 = 1;
    let dof = cam.sub("dof");
    let focus_object = dof.as_ref().and_then(|d| d.deref("focus_object")).map(|b| b.index);
    let focus_distance = match location(scene, focus_object) {
        Some(to) => {
            let [_, _, [zx, zy, zz, _], [x, y, z, _]] = o.world.0;
            let (view_dir, _) = blenlib::normalize_v3([zx, zy, zz]);
            blenlib::dot_v3(view_dir, blenlib::sub_v3([x, y, z], to)).abs()
        }
        None => dof.as_ref().map_or(0.0, |d| f(d, "focus_distance")),
    };
    CameraData {
        is_ortho: i(cam, "type") == CAM_ORTHO,
        flag: i(cam, "flag"),
        clip_start: cam.float("clip_start").or_else(|| cam.float("clipsta")).unwrap_or(0.1),
        clip_end: cam.float("clip_end").or_else(|| cam.float("clipend")).unwrap_or(100.0),
        lens: f(cam, "lens"),
        ortho_scale: f(cam, "ortho_scale"),
        drawsize: f(cam, "drawsize"),
        sensor: [f(cam, "sensor_x"), f(cam, "sensor_y")],
        shift: [f(cam, "shiftx"), f(cam, "shifty")],
        sensor_fit: i(cam, "sensor_fit"),
        focus_distance: focus_distance.max(1e-5),
        images: read_camera_images(cam),
    }
}

fn read_empty_image(ob: &StructRef<'_>) -> EmptyImage {
    const USE_ALPHA_BLEND: i64 = 1 << 0;
    let image = ob.deref("data").and_then(|b| b.first());
    let aspect = |name: &str| image.as_ref().and_then(|s| s.float(name)).filter(|a| *a > 0.0).unwrap_or(1.0);
    EmptyImage {
        image: image.as_ref().and_then(MaterialImage::read_image),
        aspect: [aspect("aspx"), aspect("aspy")],
        offset: ob.floats::<2>("ima_ofs").unwrap_or([-0.5; 2]),
        depth_mode: i(ob, "empty_image_depth"),
        visibility_flag: i(ob, "empty_image_visibility_flag"),
        use_alpha_blend: i(ob, "empty_image_flag") & USE_ALPHA_BLEND != 0,
    }
}

/// The places constraints' lines go to, for those whose panel is open and whose target is an
/// object. Targets within objects (bones, groups of vertices) wait for the pose and the kernel.
fn constraint_targets(ob: &StructRef<'_>, scene: &DisplayScene) -> Vec<[f32; 3]> {
    let mut out = Vec::new();
    for con in ob.list("constraints") {
        if i(&con, "ui_expand_flag") & 1 == 0 {
            continue;
        }
        let Some(data) = con.deref("data").and_then(|b| b.first()) else { continue };
        let has_subtarget = data.string("subtarget").is_some_and(|s| !s.is_empty());
        if has_subtarget {
            continue;
        }
        let target = data.deref("tar").map(|b| b.index);
        out.extend(target.and_then(|t| location(scene, Some(t))));
    }
    out
}

impl OverlayObject {
    #[must_use]
    pub fn read(file: &BlendFile, scene: &DisplayScene, o: &DisplayObject) -> Self {
        let Some(ob) = file.block(o.object).and_then(|b| b.first()) else { return Self::default() };
        let data = o.data.and_then(|d| file.block(d)).and_then(|b| b.first());
        const EMPTY: i64 = 0;
        const LAMP: i64 = 10;
        const CAMERA: i64 = 11;
        const LATTICE: i64 = 22;
        const LIGHTPROBE: i64 = 13;
        const OB_TEXSPACE: i64 = 1 << 2;
        let empty_drawtype = i(&ob, "empty_drawtype");
        let texspace = data.as_ref().filter(|_| i(&ob, "dtx") & OB_TEXSPACE != 0).and_then(|d| {
            let place = d.floats::<3>("texspace_location").or_else(|| d.floats::<3>("loc"))?;
            let size = d.floats::<3>("texspace_size").or_else(|| d.floats::<3>("size"))?;
            Some((place, size))
        });
        let field =
            ob.deref("pd").and_then(|b| b.first()).filter(|pd| i(pd, "forcefield") != 0).map(|pd| ForceFieldData {
                forcefield: i(&pd, "forcefield"),
                falloff: i(&pd, "falloff"),
                flag: i(&pd, "flag"),
                strength: f(&pd, "f_strength"),
                maxdist: f(&pd, "maxdist"),
                mindist: f(&pd, "mindist"),
                maxrad: f(&pd, "maxrad"),
                minrad: f(&pd, "minrad"),
            });
        // Only parents that are shown get a line.
        let parent = ob.deref("parent").map(|b| b.index);
        let parent = parent.filter(|p| scene.shown_objects.contains(p));
        const ARMATURE: i64 = 25;
        const OB_MODE_EDIT: i64 = 1 << 0;
        let armature = data.as_ref().filter(|_| o.kind == ARMATURE);
        let armature = armature.map(|arm| {
            let is_edit = i(&ob, "mode") & OB_MODE_EDIT != 0;
            Box::new(ArmatureData::read(file, &ob, arm, is_edit, o.pose.as_deref()))
        });
        let focus = |d: &StructRef<'_>| d.sub("dof").and_then(|d| d.deref("focus_object")).is_some();
        Self {
            shows_others: ob.deref("parent").is_some()
                || ob.list("constraints").next().is_some()
                || (o.kind == CAMERA && data.as_ref().is_some_and(focus)),
            has_edit_cage: has_edit_cage(&ob),
            armature,
            empty_drawtype,
            empty_drawsize: f(&ob, "empty_drawsize"),
            boundtype: i(&ob, "boundtype"),
            texspace,
            parent_origin: parent.and_then(|p| location(scene, Some(p))),
            constraint_targets: constraint_targets(&ob, scene),
            field,
            rigidbody_shape: ob.deref("rigidbody_object").and_then(|b| b.first()).map(|rb| i(&rb, "shape")),
            data: match (o.kind, data) {
                (LAMP, Some(la)) => OverlayData::Light(read_light(&la)),
                (LIGHTPROBE, Some(prb)) => OverlayData::LightProbe(read_probe(&prb)),
                (CAMERA, Some(cam)) => OverlayData::Camera(read_camera(&cam, scene, o)),
                (LATTICE, Some(lt)) => OverlayData::Lattice(Box::new(LatticeData::read(&lt))),
                (EMPTY, _) if empty_drawtype == empty_type::IMAGE => {
                    OverlayData::EmptyImage(Box::new(read_empty_image(&ob)))
                }
                _ => OverlayData::None,
            },
        }
    }
}
