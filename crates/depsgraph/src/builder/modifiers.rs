// SPDX-FileCopyrightText: 2005-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the `update_depsgraph` and `depends_on_time` callbacks of
// source/blender/modifiers/intern/MOD_*.cc and source/blender/shader_fx/intern/FX_shader_*.cc, and
// `gather_eval_dependencies_recursive` of source/blender/nodes/intern/dependencies.cc (v5.3.1).

//! What each modifier needs of other objects.

use super::lookup::{self, name, texture_depends_on_time};
use super::relations::{
    CD_MASK_MDEFORMVERT, Key, NEED_CURVE_PATH, NEED_SHRINKWRAP_BOUNDARY, RelationBuilder, bone, comp, op,
};
use crate::idprop::idprop_ids;
use crate::node::*;
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::collection::collection_object_cache;
use blenkernel::dna_enums::*;
use dna::{ModifierData, Object, Ptr, bNode, bNodeLink, bNodeSocket, bNodeTree, str_of};
use rustc_hash::{FxHashMap, FxHashSet};

/// `CD_MASK_PROP_ALL`: every type of generic attribute.
const CD_MASK_PROP_ALL: u64 = 1 << 10
    | 1 << 11
    | 1 << 12
    | 1 << 17
    | 1 << 20
    | 1 << 22
    | 1 << 24
    | 1 << 45
    | 1 << 46
    | 1 << 47
    | 1 << 48
    | 1 << 49
    | 1 << 50
    | 1 << 52;

/// The modifier whose relations are added (`ModifierUpdateDepsgraphContext` and its node handle).
struct Handle<'h> {
    /// The operation of the modifier.
    node: u32,
    id: IdRef,
    /// The name of its relations.
    name: &'h str,
}

impl RelationBuilder<'_> {
    /// `DEG_add_object_relation`.
    fn object_relation(&mut self, h: &Handle<'_>, ob: Ptr, kind: NodeType) {
        if let Some(ob) = self.find(ob) {
            self.add(&comp(ob, kind), &Key::Node(h.node), h.name.to_owned(), 0);
        }
    }

    /// `DEG_add_object_relation` with the transform and the geometry.
    fn object_relations(&mut self, h: &Handle<'_>, ob: Ptr, kinds: &[NodeType]) {
        kinds.iter().for_each(|kind| self.object_relation(h, ob, *kind));
    }

    /// `DEG_add_depends_on_transform_relation`.
    fn own_transform(&mut self, h: &Handle<'_>) {
        let body = lookup::rigidbody_object(self.main, h.id);
        let from = if lookup::rigidbody_depends_on_geometry(body) {
            op(h.id, NodeType::Transform, OperationCode::TransformEval)
        } else {
            comp(h.id, NodeType::Transform)
        };
        self.add(&from, &Key::Node(h.node), h.name.to_owned(), 0);
    }

    /// `DEG_add_generic_id_relation`.
    fn generic_id_relation(&mut self, h: &Handle<'_>, id: IdRef) {
        let from = op(id, NodeType::GenericDatablock, OperationCode::GenericDatablockUpdate);
        self.add(&from, &Key::Node(h.node), h.name.to_owned(), 0);
    }

    /// `DEG_add_bone_relation`.
    fn bone_relation(&mut self, h: &Handle<'_>, ob: IdRef, bone_name: &str) {
        let from = Key::Component { id: ob, kind: NodeType::Bone, name: bone_name.into() };
        self.add(&from, &Key::Node(h.node), h.name.to_owned(), 0);
    }

    /// `MOD_depsgraph_update_object_bone_relation`.
    fn object_bone_relation(&mut self, h: &Handle<'_>, ob: Ptr, bone_name: &[u8]) {
        let Some(id) = self.find(ob) else { return };
        let has_bone = bone_name.first().is_some_and(|c| *c != 0) && self.object_type(id) == OB_ARMATURE;
        self.object_relation(h, ob, if has_bone { NodeType::EvalPose } else { NodeType::Transform });
    }

    /// A texture with the object that gives it its space: the end of several modifiers. Returns
    /// whether the object's own transform is needed.
    fn texture_relations(&mut self, h: &Handle<'_>, tex: Ptr, mapping: i32, map_ob: Ptr, map_bone: &[u8]) -> bool {
        let Some(tex) = self.find(tex) else { return false };
        self.generic_id_relation(h, tex);
        if mapping == MOD_DISP_MAP_OBJECT && self.find(map_ob).is_some() {
            self.object_bone_relation(h, map_ob, map_bone);
            return true;
        }
        mapping == MOD_DISP_MAP_GLOBAL
    }

    /// The `update_depsgraph` of a modifier.
    pub(super) fn modifier_update_depsgraph(
        &mut self,
        id: IdRef,
        data: &IdData,
        at: Ptr,
        md: &ModifierData,
        node: u32,
    ) {
        use NodeType::{EvalPose, Geometry, Transform};
        const BOTH: &[NodeType] = &[Transform, Geometry];
        let handle = |name| Handle { node, id, name };
        macro_rules! get {
            ($t:ident) => {
                match data.one::<dna::$t>(at) {
                    Some(d) => d,
                    None => return,
                }
            };
        }
        /// Relations to objects, then the own transform when any is there.
        macro_rules! objects_then_own {
            ($name:literal, $t:ident, $($member:ident => $kinds:expr),+) => {{
                let d = get!($t);
                let h = handle($name);
                let mut any = false;
                $(
                    self.object_relations(&h, d.$member, $kinds);
                    any |= self.find(d.$member).is_some();
                )+
                if any {
                    self.own_transform(&h);
                }
            }};
        }
        match md.r#type {
            eModifierType_Armature => {
                let d = get!(ArmatureModifierData);
                let h = handle("Armature Modifier");
                if let Some(arm) = self.find(d.object) {
                    self.armature_relations(&h, d, arm);
                    self.object_relation(&h, d.object, Transform);
                }
                self.own_transform(&h);
            }
            eModifierType_Array => {
                let d = get!(ArrayModifierData);
                self.object_relation(&handle("Array Modifier Start Cap"), d.start_cap, Geometry);
                self.object_relation(&handle("Array Modifier End Cap"), d.end_cap, Geometry);
                if let Some(curve) = self.find(d.curve_ob) {
                    self.object_relation(&handle("Array Modifier Curve"), d.curve_ob, Geometry);
                    self.add_special_eval_flag(curve, NEED_CURVE_PATH);
                }
                if self.find(d.offset_ob).is_some() {
                    self.object_relation(&handle("Array Modifier Offset"), d.offset_ob, Transform);
                    self.own_transform(&handle("Array Modifier"));
                }
            }
            eModifierType_Boolean => {
                let d = get!(BooleanModifierData);
                let h = handle("Boolean Modifier");
                if i32::from(d.flag) & eBooleanModifierFlag_Object != 0 {
                    self.object_relations(&h, d.object, BOTH);
                }
                if i32::from(d.flag) & eBooleanModifierFlag_Collection != 0
                    && let Some(c) = self.find(d.collection)
                {
                    self.collection_geometry_relation(&h, c);
                }
                // We need own transformation as well.
                self.own_transform(&h);
            }
            eModifierType_Cast => objects_then_own!("Cast Modifier", CastModifierData, object => &[Transform]),
            eModifierType_Cloth => {
                let d = get!(ClothModifierData);
                if let Some(coll) = data.one::<dna::ClothCollSettings>(d.coll_parms)
                    && coll.flags & CLOTH_COLLSETTINGS_FLAG_ENABLED != 0
                {
                    let group = self.find(coll.group);
                    self.add_collision_relations(node, id, group, eModifierType_Collision, None, "Cloth Collision");
                }
                if let Some(sim) = data.one::<dna::ClothSimSettings>(d.sim_parms) {
                    let group = self.effector_group(data, sim.effector_weights);
                    self.add_forcefield_relations(node, id, group, true, 0, "Cloth Field");
                }
                self.own_transform(&handle("Cloth Modifier"));
            }
            eModifierType_Collision => self.own_transform(&handle("Collision Modifier")),
            eModifierType_Curve => {
                let d = get!(CurveModifierData);
                let h = handle("Curve Modifier");
                if let Some(curve) = self.find(d.object) {
                    // The path is made from the curve's own transform.
                    self.object_relations(&h, d.object, BOTH);
                    self.add_special_eval_flag(curve, NEED_CURVE_PATH);
                }
                self.own_transform(&h);
            }
            eModifierType_DataTransfer => {
                let d = get!(DataTransferModifierData);
                let h = handle("DataTransfer Modifier");
                if let Some(source) = self.find(d.ob_source) {
                    self.object_relation(&h, d.ob_source, Geometry);
                    self.add_customdata_mask(source, data_transfer_masks(d.data_types));
                    if d.flags.cast_signed() & MOD_DATATRANSFER_OBSRC_TRANSFORM != 0 {
                        self.object_relation(&h, d.ob_source, Transform);
                        self.own_transform(&h);
                    }
                }
            }
            eModifierType_Displace => {
                let d = get!(DisplaceModifierData);
                let h = handle("Displace Modifier");
                let mut own = d.space == MOD_DISP_SPACE_GLOBAL
                    && matches!(d.direction, MOD_DISP_DIR_X | MOD_DISP_DIR_Y | MOD_DISP_DIR_Z | MOD_DISP_DIR_RGB_XYZ);
                own |= self.texture_relations(&h, d.texture, d.texmapping, d.map_object, &d.map_bone);
                if own {
                    self.own_transform(&h);
                }
            }
            eModifierType_DynamicPaint => {
                let d = get!(DynamicPaintModifierData);
                // The canvas looks at brushes, at force fields when paint drips.
                let canvas = data.one::<dna::DynamicPaintCanvasSettings>(d.canvas);
                let Some(canvas) = canvas.filter(|_| d.r#type == MOD_DYNAMICPAINT_TYPE_CANVAS) else { return };
                for (_, surface) in data.list::<dna::DynamicPaintSurface>(canvas.surfaces) {
                    if surface.effect & MOD_DPAINT_EFFECT_DO_DRIP != 0 {
                        let group = self.effector_group(data, surface.effector_weights);
                        self.add_forcefield_relations(node, id, group, true, 0, "Dynamic Paint Field");
                    }
                    // Actual code uses custom loop over group/scene without layer checks in dynamicPaint_doStep.
                    let group = self.find(surface.brush_group);
                    let kind = Some(MOD_DYNAMICPAINT_TYPE_BRUSH);
                    let modifier = eModifierType_DynamicPaint;
                    self.add_collision_relations(node, id, group, modifier, kind, "Dynamic Paint Brush");
                }
            }
            eModifierType_Fluid => {
                let d = get!(FluidModifierData);
                let domain = data.one::<dna::FluidDomainSettings>(d.domain);
                let Some(domain) = domain.filter(|_| d.r#type & MOD_FLUID_TYPE_DOMAIN != 0) else { return };
                let (flow, effec) = (Some(MOD_FLUID_TYPE_FLOW), Some(MOD_FLUID_TYPE_EFFEC));
                let group = self.find(domain.fluid_group);
                self.add_collision_relations(node, id, group, eModifierType_Fluid, flow, "Fluid Flow");
                let group = self.find(domain.effector_group);
                self.add_collision_relations(node, id, group, eModifierType_Fluid, effec, "Fluid Effector");
                let group = self.effector_group(data, domain.effector_weights);
                self.add_forcefield_relations(node, id, group, true, PFIELD_FLUIDFLOW, "Fluid Force Field");
                self.object_relations(&handle("Fluid Guiding Object"), domain.guide_parent, BOTH);
            }
            eModifierType_Hook => {
                let d = get!(HookModifierData);
                let h = handle("Hook Modifier");
                if let Some(target) = self.find(d.object) {
                    let subtarget = name(&d.subtarget);
                    if !subtarget.is_empty() {
                        self.bone_relation(&h, target, &subtarget);
                    }
                    self.object_relation(&h, d.object, Transform);
                }
                // We need own transformation as well.
                self.own_transform(&h);
            }
            eModifierType_Lattice => {
                let d = get!(LatticeModifierData);
                let h = handle("Lattice Modifier");
                if self.find(d.object).is_some_and(|l| self.object_type(l) == OB_LATTICE) {
                    self.object_relations(&h, d.object, &[Geometry, Transform]);
                    self.own_transform(&h);
                }
            }
            eModifierType_Mask => objects_then_own!("Mask Modifier", MaskModifierData, ob_arm => &[Transform]),
            eModifierType_MeshToVolume => {
                let h = handle("Mesh to Volume Modifier");
                self.own_transform(&h);
                self.object_relations(&h, get!(MeshToVolumeModifierData).object, &[Geometry, Transform]);
            }
            eModifierType_VolumeToMesh => {
                let h = handle("Volume to Mesh Modifier");
                self.own_transform(&h);
                self.object_relations(&h, get!(VolumeToMeshModifierData).object, &[Geometry, Transform]);
            }
            eModifierType_MeshDeform => {
                let h = handle("Mesh Deform Modifier");
                self.object_relations(&h, get!(MeshDeformModifierData).object, BOTH);
                // We need own transformation as well.
                self.own_transform(&h);
            }
            eModifierType_MeshSequenceCache => {
                let h = handle("Mesh Cache File");
                self.object_relation(&h, get!(MeshSeqCacheModifierData).cache_file, NodeType::Cache);
            }
            eModifierType_Mirror => objects_then_own!("Mirror Modifier", MirrorModifierData, mirror_ob => &[Transform]),
            eModifierType_Nodes => {
                self.nodes_update_depsgraph(&handle("Nodes Modifier"), data, get!(NodesModifierData))
            }
            eModifierType_NormalEdit => {
                objects_then_own!("NormalEdit Modifier", NormalEditModifierData, target => &[Transform]);
            }
            eModifierType_ParticleInstance => {
                let d = get!(ParticleInstanceModifierData);
                self.object_relations(&handle("Particle Instance Modifier"), d.ob, BOTH);
            }
            eModifierType_Screw => objects_then_own!("Screw Modifier", ScrewModifierData, ob_axis => &[Transform]),
            eModifierType_Shrinkwrap => {
                let d = get!(ShrinkwrapModifierData);
                let h = handle("Shrinkwrap Modifier");
                for target in [d.target, d.auxTarget] {
                    self.object_relations(&h, target, BOTH);
                    if i32::from(d.shrinkType) == MOD_SHRINKWRAP_TARGET_PROJECT
                        && let Some(target) = self.find(target)
                    {
                        self.add_special_eval_flag(target, NEED_SHRINKWRAP_BOUNDARY);
                    }
                }
                self.own_transform(&h);
            }
            eModifierType_SimpleDeform => {
                objects_then_own!("SimpleDeform Modifier", SimpleDeformModifierData, origin => &[Transform]);
            }
            eModifierType_Softbody => {
                // Actual code uses ccd_build_deflector_hash.
                if let Some(soft) = self.own::<Object>(id).and_then(|o| data.one::<dna::SoftBody>(o.soft)) {
                    let group = self.find(soft.collision_group);
                    self.add_collision_relations(node, id, group, eModifierType_Collision, None, "Softbody Collision");
                    let group = self.effector_group(data, soft.effector_weights);
                    self.add_forcefield_relations(node, id, group, true, 0, "Softbody Field");
                }
                // We need own transformation as well.
                self.own_transform(&handle("SoftBody Modifier"));
            }
            eModifierType_SurfaceDeform => {
                let h = handle("Surface Deform Modifier");
                self.object_relation(&h, get!(SurfaceDeformModifierData).target, Geometry);
            }
            eModifierType_UVProject => {
                let d = get!(UVProjectModifierData);
                let h = handle("UV Project Modifier");
                let n = usize::try_from(d.projectors_num).unwrap_or(0);
                let used: Vec<Ptr> = d.projectors.iter().take(n).copied().filter(|p| self.find(*p).is_some()).collect();
                used.iter().for_each(|p| self.object_relation(&h, *p, Transform));
                if !used.is_empty() {
                    self.own_transform(&h);
                }
            }
            eModifierType_UVWarp => {
                let d = get!(UVWarpModifierData);
                let h = handle("UVWarp Modifier");
                self.object_bone_relation(&h, d.object_src, &d.bone_src);
                self.object_bone_relation(&h, d.object_dst, &d.bone_dst);
                self.own_transform(&h);
            }
            eModifierType_VolumeDisplace => {
                let d = get!(VolumeDisplaceModifierData);
                let h = handle("Volume Displace Modifier");
                if let Some(tex) = self.find(d.texture) {
                    self.generic_id_relation(&h, tex);
                }
                if d.texture_map_mode == MOD_VOLUME_DISPLACE_MAP_OBJECT {
                    self.object_relation(&h, d.texture_map_object, Transform);
                }
            }
            eModifierType_Warp => {
                let d = get!(WarpModifierData);
                let h = handle("Warp Modifier");
                let mut own = false;
                if self.find(d.object_from).is_some() && self.find(d.object_to).is_some() {
                    self.object_bone_relation(&h, d.object_from, &d.bone_from);
                    self.object_bone_relation(&h, d.object_to, &d.bone_to);
                    own = true;
                }
                own |= self.texture_relations(&h, d.texture, d.texmapping, d.map_object, &d.map_bone);
                if own {
                    self.own_transform(&h);
                }
            }
            eModifierType_Wave => {
                let d = get!(WaveModifierData);
                let h = handle("Wave Modifier");
                let mut own = self.find(d.objectcenter).is_some();
                self.object_relation(&h, d.objectcenter, Transform);
                own |= self.texture_relations(&h, d.texture, d.texmapping, d.map_object, &d.map_bone);
                if own {
                    self.own_transform(&h);
                }
            }
            eModifierType_WeightVGEdit => {
                let d = get!(WeightVGEditModifierData);
                let h = handle("WeightVGEdit Modifier");
                if self.texture_relations(
                    &h,
                    d.mask_texture,
                    d.mask_tex_mapping,
                    d.mask_tex_map_obj,
                    &d.mask_tex_map_bone,
                ) {
                    self.own_transform(&h);
                }
            }
            eModifierType_WeightVGMix => {
                let d = get!(WeightVGMixModifierData);
                let h = handle("WeightVGMix Modifier");
                if self.texture_relations(
                    &h,
                    d.mask_texture,
                    d.mask_tex_mapping,
                    d.mask_tex_map_obj,
                    &d.mask_tex_map_bone,
                ) {
                    self.own_transform(&h);
                }
            }
            eModifierType_WeightVGProximity => {
                let d = get!(WeightVGProximityModifierData);
                let h = handle("WeightVGProximity Modifier");
                let mut own = false;
                if let Some(target) = self.find(d.proximity_ob_target) {
                    self.object_relation(&h, d.proximity_ob_target, Transform);
                    let has_data = self.own::<Object>(target).is_some_and(|o| !o.data.is_null());
                    if has_data && d.proximity_mode == MOD_WVG_PROXIMITY_GEOMETRY {
                        self.object_relation(&h, d.proximity_ob_target, Geometry);
                    }
                    own = true;
                }
                own |= self.texture_relations(
                    &h,
                    d.mask_texture,
                    d.mask_tex_mapping,
                    d.mask_tex_map_obj,
                    &d.mask_tex_map_bone,
                );
                if own {
                    self.own_transform(&h);
                }
            }
            _ => self.grease_pencil_update_depsgraph(id, data, at, md, node, &[EvalPose, Transform]),
        }
    }

    /// The modifiers of Grease Pencil drawings.
    fn grease_pencil_update_depsgraph(
        &mut self,
        id: IdRef,
        data: &IdData,
        at: Ptr,
        md: &ModifierData,
        node: u32,
        pose: &[NodeType],
    ) {
        use NodeType::{Geometry, Parameters, Transform};
        const BOTH: &[NodeType] = &[Transform, Geometry];
        let handle = |name| Handle { node, id, name };
        let own = self.data(id).map_or(Ptr::NULL, |d| d.addr);
        macro_rules! get {
            ($t:ident) => {
                match data.one::<dna::$t>(at) {
                    Some(d) => d,
                    None => return,
                }
            };
        }
        match md.r#type {
            eModifierType_GreasePencilArmature => {
                let h = handle("Armature Modifier");
                self.object_relations(&h, get!(GreasePencilArmatureModifierData).object, pose);
                self.object_relation(&h, own, Transform);
            }
            eModifierType_GreasePencilArray => {
                let d = get!(GreasePencilArrayModifierData);
                self.object_and_own(&handle("Grease Pencil Array Modifier"), d.object);
            }
            eModifierType_GreasePencilBuild => {
                let h = handle("Build Modifier");
                self.object_relation(&h, get!(GreasePencilBuildModifierData).object, Transform);
                self.object_relation(&h, own, Transform);
            }
            eModifierType_GreasePencilHook => {
                let d = get!(GreasePencilHookModifierData);
                let h = handle("Hook Modifier");
                if let Some(target) = self.find(d.object) {
                    let subtarget = name(&d.subtarget);
                    if !subtarget.is_empty() {
                        self.bone_relation(&h, target, &subtarget);
                    }
                    self.object_relation(&h, d.object, Transform);
                }
                self.object_relation(&h, own, Transform);
            }
            eModifierType_GreasePencilLattice => {
                let h = handle("Grease Pencil Lattice Modifier");
                self.object_relations(&h, get!(GreasePencilLatticeModifierData).object, BOTH);
                self.own_transform(&h);
            }
            eModifierType_GreasePencilMirror => {
                let d = get!(GreasePencilMirrorModifierData);
                self.object_and_own(&handle("Grease Pencil Mirror Modifier"), d.object);
            }
            eModifierType_GreasePencilOffset => {
                self.object_relation(&handle("Grease Pencil Offset Modifier"), own, Transform);
            }
            eModifierType_GreasePencilOutline => {
                let d = get!(GreasePencilOutlineModifierData);
                let h = handle("Grease Pencil Outline Modifier");
                let camera = self.scene.and_then(|s| self.own::<dna::Scene>(s)).map_or(Ptr::NULL, |s| s.camera);
                self.object_relations(&h, camera, &[Transform, Parameters]);
                self.object_relation(&h, d.object, Transform);
                self.object_relation(&h, own, Transform);
            }
            eModifierType_GreasePencilShrinkwrap => {
                let d = get!(GreasePencilShrinkwrapModifierData);
                let h = handle("Grease Pencil Shrinkwrap Modifier");
                for target in [d.target, d.aux_target] {
                    self.object_relations(&h, target, BOTH);
                    if i32::from(d.shrink_type) == MOD_SHRINKWRAP_TARGET_PROJECT
                        && let Some(target) = self.find(target)
                    {
                        self.add_special_eval_flag(target, NEED_SHRINKWRAP_BOUNDARY);
                    }
                }
                self.own_transform(&h);
            }
            eModifierType_GreasePencilTint => {
                let h = handle("Grease Pencil Tint Modifier");
                self.object_relation(&h, get!(GreasePencilTintModifierData).object, Transform);
                self.object_relation(&h, own, Transform);
            }
            eModifierType_GreasePencilWeightProximity => {
                let d = get!(GreasePencilWeightProximityModifierData);
                self.object_and_own(&handle("Grease Pencil Proximity Modifier"), d.object);
            }
            eModifierType_GreasePencilLineart => {
                let d = get!(GreasePencilLineartModifierData);
                let h = handle("Line Art Modifier");
                self.object_relation(&h, own, Transform);
                let Some(scene) = self.scene else { return };
                let Some(sc) = self.own::<dna::Scene>(scene) else { return };
                if let Some(master) = self.find(sc.master_collection) {
                    self.lineart_collection(&h, master, 0);
                }
                if d.calculation_flags & MOD_LINEART_USE_CUSTOM_CAMERA != 0 && !d.source_camera.is_null() {
                    self.object_relations(&h, d.source_camera, &[Transform, Parameters]);
                } else if self.find(sc.camera).is_some() {
                    self.object_relations(&h, sc.camera, &[Transform, Parameters]);
                    self.add(&comp(scene, Parameters), &Key::Node(node), "Line Art Modifier", 0);
                }
                self.object_relation(&h, d.light_contour_object, Transform);
            }
            _ => {}
        }
    }

    /// An object's transform and, when it is there, the own one.
    fn object_and_own(&mut self, h: &Handle<'_>, ob: Ptr) {
        if self.find(ob).is_some() {
            self.object_relation(h, ob, NodeType::Transform);
            self.own_transform(h);
        }
    }

    /// `add_this_collection` of the line art modifier.
    fn lineart_collection(&mut self, h: &Handle<'_>, collection: IdRef, depth: usize) {
        if depth > 64 {
            return;
        }
        let usage = self.own::<dna::Collection>(collection).map_or(0, |c| i32::from(c.lineart_usage));
        let default_add = usage & COLLECTION_LRT_EXCLUDE == 0;
        for base in collection_object_cache(self.main, collection) {
            let Some(ob) = self.own::<Object>(base.object) else { continue };
            // As in the original, always as the viewport sees it.
            if ob.visibility_flag & OB_HIDE_VIEWPORT != 0 && !self.is_object_visibility_animated(base.object) {
                continue;
            }
            let Some(addr) = self.data(base.object).map(|d| d.addr) else { continue };
            let kind = i32::from(ob.r#type);
            if matches!(kind, OB_MESH | OB_MBALL | OB_CURVES_LEGACY | OB_SURF | OB_FONT | OB_CURVES) {
                let usage = i32::from(ob.lineart.usage);
                if (usage == OBJECT_LRT_INHERIT && default_add) || usage != OBJECT_LRT_EXCLUDE {
                    self.object_relations(h, addr, &[NodeType::Geometry, NodeType::Transform]);
                }
            }
            if kind == OB_EMPTY
                && i32::from(ob.transflag) & OB_DUPLICOLLECTION != 0
                && let Some(instanced) = self.find(ob.instance_collection)
            {
                self.lineart_collection(h, instanced, depth + 1);
            }
        }
    }

    /// The bones an armature modifier reads: those with a vertex group, or the whole pose when
    /// envelopes count.
    fn armature_relations(&mut self, h: &Handle<'_>, d: &dna::ArmatureModifierData, arm: IdRef) {
        let flag = i32::from(d.deformflag);
        let by_groups = flag & ARM_DEF_ENVELOPE == 0
            && self.own::<Object>(arm).is_some_and(|o| !o.pose.is_null())
            && matches!(self.object_type(h.id), OB_MESH | OB_LATTICE);
        if !by_groups {
            if let Some(addr) = self.data(arm).map(|d| d.addr) {
                self.object_relation(h, addr, NodeType::EvalPose);
            }
            return;
        }
        if flag & ARM_DEF_VGROUP == 0 {
            return;
        }
        // If neither vertex groups nor envelopes are used, the modifier has no bone dependencies.
        let groups = self.own::<Object>(h.id).and_then(|o| self.find(o.data)).and_then(|d| self.data(d));
        let names: Vec<String> = groups.map(vertex_group_names).unwrap_or_default();
        for group in names {
            let key = bone(arm, &group, OperationCode::BoneLocal);
            if self.has_node(&key) {
                self.bone_relation(h, arm, &group);
            }
        }
    }

    /// The collection of effector weights.
    fn effector_group(&self, data: &IdData, weights: Ptr) -> Option<IdRef> {
        self.find(data.one::<dna::EffectorWeights>(weights)?.group)
    }

    /// `DEG_add_collection_geometry_relation`.
    fn collection_geometry_relation(&mut self, h: &Handle<'_>, collection: IdRef) {
        let from = op(collection, NodeType::Geometry, OperationCode::GeometryEvalDone);
        self.add(&from, &Key::Node(h.node), h.name.to_owned(), 0);
    }

    /// `BKE_modifier_depends_ontime`.
    pub(super) fn modifier_depends_on_time(&self, data: &IdData, at: Ptr, md: &ModifierData) -> bool {
        macro_rules! texture {
            ($t:ident, $m:ident) => {
                data.one::<dna::$t>(at).is_some_and(|d| texture_depends_on_time(self.main, d.$m))
            };
        }
        match md.r#type {
            eModifierType_Build
            | eModifierType_Cloth
            | eModifierType_Collision
            | eModifierType_DynamicPaint
            | eModifierType_Explode
            | eModifierType_Fluid
            | eModifierType_Softbody
            | eModifierType_Surface
            | eModifierType_Wave => true,
            eModifierType_Displace => texture!(DisplaceModifierData, texture),
            eModifierType_Warp => texture!(WarpModifierData, texture),
            eModifierType_VolumeDisplace => texture!(VolumeDisplaceModifierData, texture),
            eModifierType_WeightVGEdit => texture!(WeightVGEditModifierData, mask_texture),
            eModifierType_WeightVGMix => texture!(WeightVGMixModifierData, mask_texture),
            eModifierType_WeightVGProximity => texture!(WeightVGProximityModifierData, mask_texture),
            eModifierType_MeshCache => data
                .one::<dna::MeshCacheModifierData>(at)
                .is_some_and(|d| i32::from(d.play_mode) == MOD_MESHCACHE_PLAY_CFEA),
            eModifierType_MeshSequenceCache => {
                data.one::<dna::MeshSeqCacheModifierData>(at).is_some_and(|d| self.find(d.cache_file).is_some())
            }
            eModifierType_GreasePencilNoise => {
                data.one::<dna::GreasePencilNoiseModifierData>(at).is_some_and(|d| d.flag & GP_NOISE_USE_RANDOM != 0)
            }
            eModifierType_Nodes => {
                let Some(d) = data.one::<dna::NodesModifierData>(at) else { return false };
                let Some(tree) = self.find(d.node_group) else { return false };
                let bakes = data.structs::<dna::NodesModifierBake>(d.bakes, d.bakes_num);
                bakes.iter().any(|b| i32::from(b.bake_mode) == NODES_MODIFIER_BAKE_MODE_ANIMATION)
                    || eval_dependencies(self.main, tree).time_dependent
            }
            _ => false,
        }
    }

    /// The nodes modifier: everything its node groups and their inputs use.
    fn nodes_update_depsgraph(&mut self, h: &Handle<'_>, data: &IdData, d: &dna::NodesModifierData) {
        let Some(tree) = self.find(d.node_group) else { return };
        // `DEG_add_node_tree_output_relation`.
        let output = op(tree, NodeType::NtreeOutput, OperationCode::NtreeOutput);
        self.add(&output, &Key::Node(h.node), h.name.to_owned(), 0);
        let preprocess = op(tree, NodeType::NtreeGeometryPreprocess, OperationCode::NtreeGeometryPreprocess);
        self.add(&preprocess, &Key::Node(h.node), h.name.to_owned(), relation_flag::NO_FLUSH);

        let mut deps = eval_dependencies(self.main, tree);
        idprop_ids(data, d.modifier.system_properties, &mut |p| deps.add(self.main, p));
        for bake in data.structs::<dna::NodesModifierBake>(d.bakes, d.bakes_num) {
            for block in data.structs::<dna::NodesModifierDataBlock>(bake.data_blocks, bake.data_blocks_num) {
                deps.add(self.main, block.id);
            }
        }
        for id in deps.ids {
            match &self.code(id) {
                b"OB" => self.nodes_object_relation(h, id),
                b"GR" => self.nodes_collection_relation(h, id, 0),
                b"IM" | b"TE" => self.generic_id_relation(h, id),
                b"VF" => {
                    // `DEG_add_vfont_relation`.
                    let from = op(id, NodeType::Parameters, OperationCode::ParametersExit);
                    self.add(&from, &Key::Node(h.node), h.name.to_owned(), 0);
                }
                _ => {}
            }
        }
        if deps.needs_own_transform {
            self.own_transform(h);
        }
        let Some(scene) = self.scene else { return };
        if deps.needs_active_camera {
            // `DEG_add_scene_camera_relation`.
            let camera = self.own::<dna::Scene>(scene).and_then(|s| self.find(s.camera));
            let others = lookup::marker_cameras(self.main, scene);
            for camera in camera.into_iter().chain(others) {
                self.add(&comp(camera, NodeType::Transform), &Key::Node(h.node), h.name.to_owned(), 0);
                let ob_data = self.own::<Object>(camera).and_then(|o| self.find(o.data));
                if self.object_type(camera) == OB_CAMERA
                    && let Some(ob_data) = ob_data
                {
                    self.add(&comp(ob_data, NodeType::Parameters), &Key::Node(h.node), h.name.to_owned(), 0);
                }
            }
        }
        if deps.needs_active_camera || deps.needs_scene_render_params {
            self.add(&comp(scene, NodeType::Parameters), &Key::Node(h.node), h.name.to_owned(), 0);
        }
    }

    /// `bke::compositor::add_depsgraph_relations`: what the nodes of an effect of the scene use. `node` is the
    /// output of its node tree.
    pub(super) fn compositor_update_depsgraph(
        &mut self,
        scene: IdRef,
        data: &IdData,
        effect: &dna::SceneCompositorEffect,
        node: u32,
    ) {
        let Some(tree) = self.find(effect.node_group) else { return };
        let mut deps = eval_dependencies(self.main, tree);
        idprop_ids(data, effect.system_properties, &mut |p| deps.add(self.main, p));
        let handle = |name| Handle { node, id: scene, name };
        for id in &deps.ids {
            let Some(addr) = self.data(*id).map(|d| d.addr) else { continue };
            match &self.code(*id) {
                b"OB" => {
                    self.object_relation(&handle("Object Transform -> Compositor"), addr, NodeType::Transform);
                    match self.object_type(*id) {
                        OB_CAMERA => {
                            self.object_relation(
                                &handle("Camera Parameters -> Compositor"),
                                addr,
                                NodeType::Parameters,
                            );
                        }
                        OB_ARMATURE => {
                            self.object_relation(&handle("Armature Pose -> Compositor"), addr, NodeType::EvalPose);
                        }
                        _ => {}
                    }
                }
                b"IM" => self.generic_id_relation(&handle("Image -> Compositor"), *id),
                b"TE" => self.generic_id_relation(&handle("Texture -> Compositor"), *id),
                b"VF" => {
                    let from = op(*id, NodeType::Parameters, OperationCode::ParametersExit);
                    self.add(&from, &Key::Node(node), "Font -> Compositor", 0);
                }
                _ => {}
            }
        }
        if deps.needs_active_camera {
            let camera = self.own::<dna::Scene>(scene).and_then(|s| self.find(s.camera));
            for camera in camera.into_iter().chain(lookup::marker_cameras(self.main, scene)) {
                let name = "Active Camera Transforms -> Compositor";
                self.add(&comp(camera, NodeType::Transform), &Key::Node(node), name, 0);
            }
        }
        if deps.needs_active_camera || deps.needs_scene_render_params {
            let name = "Active Camera Parameters -> Compositor";
            self.add(&comp(scene, NodeType::Parameters), &Key::Node(node), name, 0);
        }
        if deps.time_dependent {
            self.add(&Key::Time, &Key::Node(node), "Time Source -> Compositor", 0);
        }
    }

    /// `add_object_relation` of `MOD_nodes.cc`.
    fn nodes_object_relation(&mut self, h: &Handle<'_>, id: IdRef) {
        let Some(addr) = self.data(id).map(|d| d.addr) else { return };
        self.object_relation(h, addr, NodeType::Transform);
        if id == h.id {
            return;
        }
        let Some(ob) = self.own::<Object>(id) else { return };
        let kind = i32::from(ob.r#type);
        let instanced = self.find(ob.instance_collection);
        if let Some(c) = instanced.filter(|_| kind == OB_EMPTY && ob.modifiers.first_.is_null()) {
            self.nodes_collection_relation(h, c, 0);
        } else if crate::depsgraph_tag::geometry_tag_to_component(self.main, id) == Some(NodeType::Geometry) {
            self.object_relation(h, addr, NodeType::Geometry);
            self.add_customdata_mask(id, NODES_MASKS);
        }
        match kind {
            OB_CAMERA => self.object_relation(h, addr, NodeType::Parameters),
            OB_ARMATURE => self.object_relation(h, addr, NodeType::EvalPose),
            _ => {}
        }
    }

    /// `add_collection_relation` of `MOD_nodes.cc`.
    fn nodes_collection_relation(&mut self, h: &Handle<'_>, collection: IdRef, depth: usize) {
        if depth == 0 {
            self.collection_geometry_relation(h, collection);
        }
        if depth > 64 {
            return;
        }
        // `DEG_add_collection_geometry_customdata_mask`.
        for base in collection_object_cache(self.main, collection) {
            self.add_customdata_mask(base.object, NODES_MASKS);
            let instanced = self.own::<Object>(base.object).and_then(|o| self.find(o.instance_collection));
            if self.object_type(base.object) == OB_EMPTY
                && let Some(c) = instanced
            {
                self.nodes_collection_relation(h, c, depth + 1);
            }
        }
    }

    /// The shader effects of Grease Pencil objects.
    pub(super) fn build_shader_fx(&mut self, id: IdRef, ob: &Object, eval: &Key<'_>) {
        if ob.shader_fx.first_.is_null() {
            return;
        }
        let Some(data) = self.data(id) else { return };
        let Some(node) = self.entry_of(eval) else { return };
        for (at, fx) in data.list::<dna::ShaderFxData>(ob.shader_fx) {
            let (name, target) = match fx.r#type {
                eShaderFxType_Shadow => {
                    ("Shadow ShaderFx", data.one::<dna::ShadowShaderFxData>(at).map_or(Ptr::NULL, |d| d.object))
                }
                eShaderFxType_Swirl => {
                    ("Swirl ShaderFx", data.one::<dna::SwirlShaderFxData>(at).map_or(Ptr::NULL, |d| d.object))
                }
                _ => continue,
            };
            let h = Handle { node, id, name };
            self.object_relation(&h, target, NodeType::Transform);
            self.object_relation(&h, data.addr, NodeType::Transform);
        }
    }
}

/// `dependency_data_mask` of `MOD_nodes.cc`.
const NODES_MASKS: CustomDataMasks = CustomDataMasks {
    vert: CD_MASK_PROP_ALL | CD_MASK_MDEFORMVERT,
    edge: CD_MASK_PROP_ALL,
    face: CD_MASK_PROP_ALL,
    loop_: CD_MASK_PROP_ALL,
    poly: CD_MASK_PROP_ALL,
};

/// `BKE_object_data_transfer_dttypes_to_cdmask`: what a transfer reads, as far as it is in custom data.
fn data_transfer_masks(types: i32) -> CustomDataMasks {
    /// `DT_TYPE_MDEFORMVERT`.
    const DT_TYPE_MDEFORMVERT: i32 = 1 << 0;
    /// `DT_TYPE_UV`.
    const DT_TYPE_UV: i32 = 1 << 24;
    /// `CD_MASK_PROP_FLOAT2`.
    const CD_MASK_PROP_FLOAT2: u64 = 1 << 49;
    /// `DT_TYPE_MPROPCOL_VERT`, `DT_TYPE_MPROPCOL_LOOP` and the bit of `CD_PROP_COLOR`; the same for
    /// colours in bytes.
    const COLORS: [(i32, i32, u64); 2] = [(1 << 16, 1 << 28, 1 << 47), (1 << 27, 1 << 29, 1 << 17)];
    let mut masks = CustomDataMasks::default();
    for (vert, corner, mask) in COLORS {
        if types & vert != 0 {
            masks.vert |= mask;
        }
        if types & corner != 0 {
            masks.loop_ |= mask;
        }
    }
    if types & DT_TYPE_MDEFORMVERT != 0 {
        masks.vert |= CD_MASK_MDEFORMVERT;
    }
    if types & DT_TYPE_UV != 0 {
        masks.loop_ |= CD_MASK_PROP_FLOAT2;
    }
    masks
}

/// The names of the vertex groups of object data.
fn vertex_group_names(data: &IdData) -> Vec<String> {
    let list = match &data.code {
        b"ME" => data.own::<dna::Mesh>().map(|m| m.vertex_group_names),
        b"LT" => data.own::<dna::Lattice>().map(|l| l.vertex_group_names),
        _ => None,
    };
    list.map(|l| data.list::<dna::bDeformGroup>(l).map(|(_, g)| name(&g.name)).collect()).unwrap_or_default()
}

/// `EvalDependencies`: what node groups need. All objects are needed in every way there is.
#[derive(Debug, Clone, Default)]
struct EvalDependencies {
    ids: Vec<IdRef>,
    needs_own_transform: bool,
    needs_active_camera: bool,
    needs_scene_render_params: bool,
    time_dependent: bool,
}

impl EvalDependencies {
    fn add(&mut self, main: &Main, ptr: Ptr) {
        if let Some(id) = main.find(ptr)
            && !self.ids.contains(&id)
        {
            self.ids.push(id);
        }
    }

    fn merge(&mut self, other: &EvalDependencies) {
        for id in &other.ids {
            if !self.ids.contains(id) {
                self.ids.push(*id);
            }
        }
        self.needs_own_transform |= other.needs_own_transform;
        self.needs_active_camera |= other.needs_active_camera;
        self.needs_scene_render_params |= other.needs_scene_render_params;
        self.time_dependent |= other.time_dependent;
    }
}

/// `gather_eval_dependencies_recursive`.
fn eval_dependencies(main: &Main, tree: IdRef) -> EvalDependencies {
    gather(main, tree, &mut FxHashMap::default())
}

fn gather(main: &Main, tree: IdRef, done: &mut FxHashMap<IdRef, EvalDependencies>) -> EvalDependencies {
    const NODE_MUTED: i32 = 1 << 9;
    const NODE_LINK_MUTED: i32 = 1 << 4;
    const SOCK_UNAVAIL: i32 = 1 << 3;
    const SOCK_INT: i32 = 6;
    const SOCK_FLOAT: i32 = 0;
    const NODE_DEFAULT_INPUT_SCENE_FRAME: i32 = 8;
    const NODE_DEFAULT_INPUT_SELF_OBJECT: i32 = 10;
    if let Some(d) = done.get(&tree) {
        return d.clone();
    }
    // Groups in a circle end here.
    done.insert(tree, EvalDependencies::default());
    let mut deps = EvalDependencies::default();
    let Some((data, t)) = main.id(tree).and_then(|id| Some((&id.data, id.data.own::<bNodeTree>()?))) else {
        return deps;
    };
    let nodes: Vec<(Ptr, &bNode)> = data.list::<bNode>(t.nodes).collect();
    let is_muted = |n: &bNode| n.flag & NODE_MUTED != 0;

    // `is_logically_linked`: past reroutes, and not by muted links.
    let mut from: FxHashMap<Ptr, Vec<(Ptr, Ptr)>> = FxHashMap::default();
    for (_, l) in data.list::<bNodeLink>(t.links) {
        let is_off = |s: Ptr| data.one::<bNodeSocket>(s).is_none_or(|s| i32::from(s.flag) & SOCK_UNAVAIL != 0);
        if l.flag & NODE_LINK_MUTED == 0 && !is_off(l.fromsock) && !is_off(l.tosock) {
            from.entry(l.tosock).or_default().push((l.fromnode, l.fromsock));
        }
    }
    let reroutes: FxHashMap<Ptr, Ptr> =
        nodes.iter().filter(|(_, n)| str_of(&n.idname) == "NodeReroute").map(|(p, n)| (*p, n.inputs.first_)).collect();
    let linked = |socket: Ptr| {
        let mut seen = FxHashSet::default();
        let mut todo = vec![socket];
        while let Some(s) = todo.pop() {
            for (node, _) in from.get(&s).into_iter().flatten() {
                match reroutes.get(node) {
                    Some(input) if seen.insert(*input) => todo.push(*input),
                    Some(_) => {}
                    None => return true,
                }
            }
        }
        false
    };

    for (_, node) in &nodes {
        // Sockets of groups say in the group what they take when nothing is given.
        let group = main.find(node.id).filter(|_| lookup::is_group_node(node));
        let defaults = group.map(|g| group_input_defaults(main, g)).unwrap_or_default();
        for (list, is_input) in [(node.inputs, true), (node.outputs, false)] {
            for (at, socket) in data.list::<bNodeSocket>(list) {
                if is_input && linked(at) {
                    continue;
                }
                let default = defaults.get(str_of(&socket.identifier).as_ref()).copied().filter(|_| is_input);
                match i32::from(socket.r#type) {
                    SOCK_OBJECT if default == Some(NODE_DEFAULT_INPUT_SELF_OBJECT) => deps.needs_own_transform = true,
                    SOCK_INT | SOCK_FLOAT if default == Some(NODE_DEFAULT_INPUT_SCENE_FRAME) => {
                        deps.time_dependent = true;
                    }
                    _ => {
                        if let Some(p) = lookup::socket_id(data, socket) {
                            deps.add(main, p);
                        }
                    }
                }
            }
        }
    }
    deps.time_dependent |= super::anim_data::is_animated(main, tree);
    for (_, node) in nodes.iter().filter(|(_, n)| !is_muted(n)) {
        match str_of(&node.idname).as_ref() {
            "GeometryNodeInputActiveCamera" => deps.needs_active_camera = true,
            "GeometryNodeCameraInfo" => {
                deps.needs_scene_render_params |= data.list::<bNodeSocket>(node.outputs).any(|(at, s)| {
                    str_of(&s.identifier) == "Projection Matrix" && from.values().flatten().any(|(_, sock)| *sock == at)
                });
            }
            "GeometryNodeSimulationInput"
            | "GeometryNodeInputSceneTime"
            | "CompositorNodeSceneTime"
            | "CompositorNodeTime"
            | "CompositorNodeTrackPos"
            | "CompositorNodeStabilize"
            | "CompositorNodePlaneTrackDeform"
            | "CompositorNodeMovieDistortion"
            | "CompositorNodeMovieClip"
            | "CompositorNodeKeyingScreen" => deps.time_dependent = true,
            "GeometryNodeSelfObject" | "GeometryNodeDeformCurvesOnSurface" => deps.needs_own_transform = true,
            "GeometryNodeCollectionInfo" => {
                deps.needs_own_transform |= data
                    .one::<dna::NodeGeometryCollectionInfo>(node.storage)
                    .is_some_and(|s| i32::from(s.transform_space) == GEO_NODE_TRANSFORM_SPACE_RELATIVE);
            }
            "GeometryNodeObjectInfo" => {
                deps.needs_own_transform |= data
                    .one::<dna::NodeGeometryObjectInfo>(node.storage)
                    .is_some_and(|s| i32::from(s.transform_space) == GEO_NODE_TRANSFORM_SPACE_RELATIVE);
            }
            _ => {}
        }
        // Data-blocks used directly by nodes.
        if !lookup::is_group_node(node) && !node.id.is_null() {
            deps.time_dependent |= lookup::image_is_animated(main, node.id);
            deps.add(main, node.id);
        }
    }
    for (_, node) in nodes.iter().filter(|(_, n)| lookup::is_group_node(n)) {
        if let Some(group) = main.find(node.id) {
            let of_group = gather(main, group, done);
            deps.merge(&of_group);
        }
    }
    done.insert(tree, deps.clone());
    deps
}

/// What the inputs of a group take when nothing is given (`NodeDefaultInputType`), by identifier.
fn group_input_defaults(main: &Main, group: IdRef) -> FxHashMap<String, i32> {
    fn walk(data: &IdData, panel: &dna::bNodeTreeInterfacePanel, out: &mut FxHashMap<String, i32>, depth: usize) {
        for item in data.array::<Ptr>(panel.items_array, panel.items_num) {
            if let Some(s) = data.one::<dna::bNodeTreeInterfaceSocket>(*item) {
                if s.default_input != 0 && s.flag & NODE_INTERFACE_SOCKET_INPUT != 0 {
                    out.insert(data.string(s.identifier).into_owned(), i32::from(s.default_input));
                }
            } else if let Some(p) = data.one::<dna::bNodeTreeInterfacePanel>(*item).filter(|_| depth < 64) {
                walk(data, p, out, depth + 1);
            }
        }
    }
    let mut out = FxHashMap::default();
    if let Some((data, t)) = main.id(group).and_then(|id| Some((&id.data, id.data.own::<bNodeTree>()?))) {
        walk(data, &t.tree_interface.root_panel, &mut out, 0);
    }
    out
}
