// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/space_view3d/view3d_navigate_view_all.cc (v5.3.1): the
// bounds View All and View Selected frame (`view3d_calc_minmax_visible`,
// `view3d_calc_minmax_selected`, `view3d_object_skip_minmax`, `view3d_object_calc_minmax`), with
// layer.cc's `BKE_base_is_visible` and view3d_utils.cc's `ED_view3d_camera_lock_check`.

//! The box around what the 3D view shows, or around what is selected, from the evaluated scene.
//!
//! Answered "not ported: <name>" in `missing`: the selection of other modes than object mode
//! (edit mode's vertices, pose mode's bones, paint and sculpt modes, particles), clipping the box
//! to the view's clipping region (`ED_view3d_clipping_clamp_minmax`) and what the object bounds
//! leave out (`depsgraph::object_bounds`). Gizmos that can be selected (`is_face_map`) wait for
//! gizmo maps: there are none to select yet.

use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::{
    BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT, BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT, BASE_SELECTED, OB_EMPTY,
    OB_EMPTY_IMAGE,
};
use blenkernel::object_bounds::{Bounds, empty_image_frame_is_visible_in_view3d, init_minmax, minmax_v3};
use depsgraph::Depsgraph;
use depsgraph::object_bounds::{object_minmax, object_minmax_dupli};
use dna::{RegionView3D, View3D};

/// `V3D_LOCAL_COLLECTIONS` of `View3D.flag`; `V3D_LOCK_CAMERA` of `View3D.flag2`.
const V3D_LOCAL_COLLECTIONS: i32 = 1 << 0;
const V3D_LOCK_CAMERA: i32 = 1 << 5;
/// `RV3D_CAMOB` of `RegionView3D.persp`; `RV3D_CLIPPING` of `RegionView3D.rflag`.
const RV3D_CAMOB: u8 = 2;
const RV3D_CLIPPING: i32 = 1 << 2;
/// `OB_WIRE`, `OB_SOLID` (`eDrawType`).
const OB_WIRE: i32 = 2;
const OB_SOLID: i32 = 3;
/// `eObjectMode` bits that have their own selection.
const OB_MODE_EDIT: i32 = 1 << 0;
const OB_MODE_SCULPT: i32 = 1 << 1;
const OB_MODE_VERTEX_PAINT: i32 = 1 << 2;
const OB_MODE_WEIGHT_PAINT: i32 = 1 << 3;
const OB_MODE_TEXTURE_PAINT: i32 = 1 << 4;
const OB_MODE_PARTICLE_EDIT: i32 = 1 << 5;
const OB_MODE_POSE: i32 = 1 << 6;
const OB_MODE_SCULPT_CURVES: i32 = 1 << 12;

/// What a view needs to know of the scene: the evaluated graph and the view.
pub struct ViewScene<'a> {
    pub graph: &'a Depsgraph,
    pub main: &'a Main,
    pub v3d: &'a View3D,
    pub rv3d: &'a RegionView3D,
}

/// `ED_view3d_camera_lock_check`: the view looks through its camera and moves it.
#[must_use]
pub fn camera_lock_check(main: &Main, v3d: &View3D, rv3d: &RegionView3D) -> bool {
    let editable = main.find(v3d.camera).and_then(|c| main.own::<dna::Object>(c)).is_some_and(|c| c.id.lib.is_null());
    editable && v3d.flag2 & V3D_LOCK_CAMERA != 0 && rv3d.persp == RV3D_CAMOB
}

/// An evaluated base: the evaluated object's copy of its base's flags.
struct BaseEval {
    object: IdRef,
    flag: i32,
    local_view_bits: u16,
    local_collections_bits: u16,
    kind: i16,
}

/// `BKE_base_is_visible` for a 3D view.
fn base_is_visible(v3d: &View3D, base: &BaseEval) -> bool {
    if base.flag & BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT == 0 {
        return false;
    }
    if !v3d.localvd.is_null() && i32::from(v3d.local_view_uid) & i32::from(base.local_view_bits) == 0 {
        return false;
    }
    if (1i64 << i64::from(base.kind).clamp(0, 62)) & i64::from(v3d.object_type_exclude_viewport) != 0 {
        return false;
    }
    if i32::from(v3d.flag) & V3D_LOCAL_COLLECTIONS != 0 {
        return i32::from(v3d.local_collections_uid) & i32::from(base.local_collections_bits) != 0;
    }
    base.flag & BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT != 0
}

/// The view layer's bases as evaluated (`BKE_view_layer_object_bases_get` of the evaluated layer).
fn bases_eval(s: &ViewScene<'_>) -> Vec<BaseEval> {
    let bases = s.main.layer_bases(s.graph.scene, s.graph.view_layer);
    bases
        .bases
        .iter()
        .filter_map(|b| {
            let e = s.graph.evaluated(b.object)?;
            let ob = e.data.own::<dna::Object>()?;
            Some(BaseEval {
                object: b.object,
                flag: e.object.base_flag,
                local_view_bits: e.object.base_local_view_bits,
                local_collections_bits: e.object.local_collections_bits,
                kind: ob.r#type,
            })
        })
        .collect()
}

/// `view3d_object_skip_minmax`: `None` to leave the object out, else whether only its place counts
/// (image empties whose frame this view hides).
fn object_skip_minmax(s: &ViewScene<'_>, base: &BaseEval, skip_camera: bool) -> Option<bool> {
    if skip_camera && s.main.find(s.v3d.camera) == Some(base.object) {
        return None;
    }
    let ob = s.main.own::<dna::Object>(base.object)?;
    let is_image = i32::from(ob.r#type) == OB_EMPTY && i32::from(ob.empty_drawtype) == OB_EMPTY_IMAGE;
    Some(is_image && !empty_image_frame_is_visible_in_view3d(ob, s.rv3d.is_persp != 0))
}

/// `view3d_object_calc_minmax`: the object's instances, else its own box (or its place).
fn object_calc_minmax(s: &ViewScene<'_>, ob: IdRef, only_center: bool, b: &mut Bounds, missing: &mut Vec<String>) {
    if object_minmax_dupli(s.graph, s.main, ob, &mut b.0, &mut b.1, false, missing) {
        return;
    }
    let Some(e) = s.graph.evaluated(ob) else { return };
    if only_center {
        minmax_v3(&mut b.0, &mut b.1, e.object.object_to_world.location());
    } else {
        object_minmax(s.graph, s.main, &e, &mut b.0, &mut b.1, missing);
    }
}

/// `RV3D_CLIPPING_ENABLED` with `ED_view3d_clipping_clamp_minmax`, which isn't ported.
fn clip(s: &ViewScene<'_>, clip_bounds: bool, missing: &mut Vec<String>) {
    let shading = i32::from(s.v3d.shading.r#type);
    if clip_bounds && i32::from(s.rv3d.rflag) & RV3D_CLIPPING != 0 && (shading == OB_WIRE || shading == OB_SOLID) {
        missing.push("ED_view3d_clipping_clamp_minmax".into());
    }
}

/// Whether the camera is left out: the view moves it (in any region with `use_all_regions`).
fn skip_camera(s: &ViewScene<'_>, use_all_regions: bool) -> bool {
    camera_lock_check(s.main, s.v3d, s.rv3d) || (use_all_regions && s.v3d.flag2 & V3D_LOCK_CAMERA != 0)
}

/// `view3d_calc_minmax_visible`: the box around every object the view shows; `None` without any.
#[must_use]
pub fn calc_minmax_visible(
    s: &ViewScene<'_>,
    use_all_regions: bool,
    clip_bounds: bool,
    missing: &mut Vec<String>,
) -> Option<Bounds> {
    let skip_camera = skip_camera(s, use_all_regions);
    let mut b = init_minmax();
    let mut changed = false;
    for base in bases_eval(s).iter().filter(|b| base_is_visible(s.v3d, b)) {
        let Some(only_center) = object_skip_minmax(s, base, skip_camera) else { continue };
        object_calc_minmax(s, base.object, only_center, &mut b, missing);
        changed = true;
    }
    if !changed {
        return None;
    }
    clip(s, clip_bounds, missing);
    Some(b)
}

/// `view3d_calc_minmax_selected` in object mode: the box around the selected objects the view
/// shows. Gives also whether to zoom (always, in the modes that are ported).
#[must_use]
pub fn calc_minmax_selected(
    s: &ViewScene<'_>,
    use_all_regions: bool,
    clip_bounds: bool,
    missing: &mut Vec<String>,
) -> Option<(Bounds, bool)> {
    let active = s.main.layer_bases(s.graph.scene, s.graph.view_layer).active;
    let mode = active.and_then(|a| s.graph.evaluated(a)).and_then(|e| e.data.own::<dna::Object>().map(|o| o.mode));
    let mode = mode.unwrap_or(0);
    let other_modes: [(i32, &str); 6] = [
        (OB_MODE_EDIT, "ED_view3d_minmax_verts (edit mode)"),
        (OB_MODE_POSE, "BKE_pose_minmax of objects in pose mode"),
        (
            OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT | OB_MODE_TEXTURE_PAINT,
            "paintface_minmax, stroke_get_average (paint modes)",
        ),
        (OB_MODE_PARTICLE_EDIT, "PE_minmax (particle edit mode)"),
        (OB_MODE_SCULPT_CURVES, "ED_view3d_minmax_verts (curves sculpt mode)"),
        (OB_MODE_SCULPT, "stroke_get_average (sculpt mode)"),
    ];
    if let Some((_, what)) = other_modes.iter().find(|(bits, _)| mode & bits != 0) {
        missing.push((*what).to_owned());
        return None;
    }
    let skip_camera = skip_camera(s, use_all_regions);
    let mut b = init_minmax();
    let mut changed = false;
    for base in bases_eval(s).iter().filter(|b| b.flag & BASE_SELECTED != 0 && base_is_visible(s.v3d, b)) {
        let Some(only_center) = object_skip_minmax(s, base, skip_camera) else { continue };
        object_calc_minmax(s, base.object, only_center, &mut b, missing);
        changed = true;
    }
    if !changed {
        return None;
    }
    clip(s, clip_bounds, missing);
    Some((b, true))
}

#[cfg(test)]
#[allow(clippy::panic, clippy::indexing_slicing, clippy::unwrap_used)]
pub(crate) mod tests {
    use super::*;
    use crate::space_view3d::view3d_navigate::tests::{Ctx, f3};
    use crate::space_view3d::view3d_navigate::{RV3D_PERSP, from_minmax};
    use blenloader::BlendFile;
    use depsgraph::EvalMode;
    use depsgraph::display::EvaluatedScene;
    use depsgraph::object_bounds::object_boundbox_get;
    use std::sync::Arc;

    fn evaluated(path: &str) -> EvaluatedScene {
        let path = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
        let file = Arc::new(BlendFile::open(&path).unwrap());
        EvaluatedScene::new(&file, EvalMode::Viewport).unwrap().unwrap()
    }

    /// A 3D view with nothing set but perspective, as the start-up file's.
    fn views() -> (View3D, RegionView3D) {
        let mut rv3d: RegionView3D = bytemuck::Zeroable::zeroed();
        rv3d.persp = RV3D_PERSP;
        rv3d.is_persp = 1;
        (bytemuck::Zeroable::zeroed(), rv3d)
    }

    /// What View All and View Selected frame in the start-up file.
    pub(crate) fn startup_bounds() -> (Option<Bounds>, Option<Bounds>) {
        let es = evaluated("assets/startup.blend");
        let (v3d, rv3d) = views();
        let s = ViewScene { graph: &es.graph, main: &es.main, v3d: &v3d, rv3d: &rv3d };
        let mut missing = Vec::new();
        let visible = calc_minmax_visible(&s, false, true, &mut missing);
        let selected = calc_minmax_selected(&s, false, true, &mut missing).map(|(b, _)| b);
        assert!(missing.is_empty(), "{missing:?}");
        (visible, selected)
    }

    /// What differs from Blender for a known reason in other parts, by the start of the check's
    /// name: counted and shown, not failed.
    const KNOWN: &[(&str, &str)] = &[(
        "picture Subsurf",
        "Blender leaves a last Subdivision Surface to drawing and keeps the cage mesh \
             (ME_WRAPPER_TYPE_SUBD); the dependency graph here subdivides",
    )];

    /// Checks against the referee, and those that differ.
    #[derive(Default)]
    struct Tally {
        checks: usize,
        diffs: Vec<String>,
    }

    impl Tally {
        fn same(&mut self, what: String, have: &[f32], want: &serde_json::Value) {
            let want: Vec<f32> = if want.is_number() { vec![want.as_f64().unwrap() as f32] } else { f3(want) };
            self.checks += 1;
            // Within the fixture's six decimals, and a float's precision of larger numbers.
            let close =
                have.len() == want.len() && have.iter().zip(&want).all(|(h, w)| (h - w).abs() <= 2e-6 + 2e-6 * w.abs());
            if !close {
                self.diffs.push(format!("{what}: {have:?}, Blender {want:?}"));
            }
        }
    }

    /// The bounds of each object, and the view that frames them, against Blender's for the
    /// start-up file and the dependency graph's picture scene (meshes with modifiers, instances,
    /// an armature, empties, a camera).
    #[test]
    fn navigation_view_bounds_match_blender() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/view_bounds.json");
        let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let (mut t, mut not_ported) = (Tally::default(), Vec::new());
        for (label, file) in [("startup", "assets/startup.blend"), ("picture", "tests/data/v503_graph_picture.blend")] {
            let f = &fixture[label];
            let es = evaluated(file);
            let (v3d, rv3d) = views();
            let s = ViewScene { graph: &es.graph, main: &es.main, v3d: &v3d, rv3d: &rv3d };
            let start = &f["start"];
            let mut view = rv3d;
            let start_loc: [f32; 3] = f3(&start["view_location"]).try_into().unwrap();
            view.ofs = start_loc.map(|x| -x);
            view.dist = start["view_distance"].as_f64().unwrap() as f32;
            let region = f3(&f["region"]);
            let mut ctx = Ctx::for_view(view, region[0] as i32, region[1] as i32, f["lens"].as_f64().unwrap() as f32);
            ctx.user.smooth_viewtx = 0;
            // The view after framing a box from the file's view; it stays without one.
            let mut framed = |b: Option<Bounds>| {
                ctx.rv3d = view;
                if let Some((min, max)) = b {
                    from_minmax(&mut ctx, min, max, true, 0);
                }
                (ctx.rv3d.ofs.map(|x| -x), ctx.rv3d.dist)
            };
            let mut missing = Vec::new();
            let all = calc_minmax_visible(&s, false, true, &mut missing);
            let selected = calc_minmax_selected(&s, false, true, &mut missing).map(|(b, _)| b);
            for (key, b) in [("view_all", all), ("view_selected", selected)] {
                let (loc, dist) = framed(b);
                t.same(format!("{label} {key} location"), &loc, &f[key]["view_location"]);
                t.same(format!("{label} {key} distance"), &[dist], &f[key]["view_distance"]);
            }
            for (name, o) in f["objects"].as_object().unwrap() {
                let ob = es.main.find_name(&format!("OB{name}")).unwrap();
                let local = {
                    let e = es.graph.evaluated(ob).unwrap();
                    object_boundbox_get(&es.graph, &es.main, &e, &mut missing)
                };
                match (local, o["bound_box"].as_array()) {
                    (Some((lo, hi)), Some(want)) => {
                        t.same(format!("{label} {name} bound_box min"), &lo, &want[0]);
                        t.same(format!("{label} {name} bound_box max"), &hi, &want[1]);
                    }
                    (None, None) => t.checks += 1,
                    (have, _) => {
                        t.checks += 1;
                        t.diffs.push(format!("{label} {name} bound_box: {have:?}, Blender {}", o["bound_box"]));
                    }
                }
                if o["view_selected"].is_null() {
                    continue;
                }
                let mut b = init_minmax();
                object_calc_minmax(&s, ob, false, &mut b, &mut missing);
                let (loc, dist) = framed(Some(b));
                t.same(format!("{label} {name} framed location"), &loc, &o["view_selected"]["view_location"]);
                t.same(format!("{label} {name} framed distance"), &[dist], &o["view_selected"]["view_distance"]);
            }
            not_ported.extend(missing.into_iter().map(|m| format!("not ported: {label} {m}")));
        }
        println!("view bounds: {} checks, {} differ, {} not ported", t.checks, t.diffs.len(), not_ported.len());
        let known = |d: &String| KNOWN.iter().find(|(start, _)| d.starts_with(start));
        let mut unknown = 0;
        for d in t.diffs.iter().chain(&not_ported) {
            match known(d) {
                Some((_, why)) => println!("  {d} (known: {why})"),
                None => {
                    unknown += 1;
                    println!("  {d}");
                }
            }
        }
        assert_eq!(unknown, 0);
    }
}
