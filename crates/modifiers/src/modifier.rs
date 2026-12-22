// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/modifier.cc and blenkernel/intern/mesh_data_update.cc (v5.3.1). Waiting for the dependency
// graph: other objects are given in the context; `Original coordinates` of textures (`CD_ORCO`); the
// layers that say which original element each one came from (`CD_ORIGINDEX`), which edit mode and hooks
// after other modifiers need. Waiting for geometry sets: nodes and everything that isn't a mesh.

//! The stack of modifiers of one object.

use crate::dna_modifier_types::*;
use crate::{
    mod_armature, mod_array, mod_bevel, mod_boolean, mod_build, mod_cast, mod_correctivesmooth, mod_decimate,
    mod_displace, mod_edgesplit, mod_hook, mod_laplaciandeform, mod_laplaciansmooth, mod_mask, mod_meshdeform,
    mod_mirror, mod_screw, mod_simpledeform, mod_smooth, mod_solidify, mod_subsurf, mod_surfacedeform, mod_triangulate,
    mod_uvproject, mod_uvwarp, mod_warp, mod_wave, mod_weld, mod_wireframe,
};
use blenkernel::armature::{Armature, Pose};
use blenlib::math_matrix::Float4x4;
use bmesh::bmesh_mesh_convert::MeshData;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

/// An object as modifiers see it.
#[derive(Clone, Debug)]
pub struct Object {
    pub object_to_world: Float4x4,
    /// How many material slots it has.
    pub totcol: i32,
    /// Its mesh, evaluated; `None` for objects that are no mesh.
    pub mesh: Option<Arc<MeshData>>,
    /// The material ID block of each of its `totcol` slots, as `BKE_object_material_get` gives it (the
    /// object's own where the slot is linked to the object, else the data's); `None` for an empty slot.
    pub materials: Vec<Option<u32>>,
    /// The armature and its pose, for objects that are one.
    pub armature: Option<Arc<PosedArmature>>,
    /// `ob->type == OB_CAMERA`.
    pub is_camera: bool,
}

/// An armature with the pose it is in (`Object::data` and `Object::pose`).
pub struct PosedArmature {
    pub armature: Arc<Armature>,
    pub pose: Pose,
}

impl std::fmt::Debug for PosedArmature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PosedArmature({} bones)", self.armature.bones.len())
    }
}

impl Default for Object {
    fn default() -> Self {
        Self {
            object_to_world: Float4x4::from_scale([1.0; 3]),
            totcol: 0,
            mesh: None,
            materials: Vec::new(),
            armature: None,
            is_camera: false,
        }
    }
}

/// `ModifierEvalContext`.
#[derive(Debug)]
pub struct ModifierEvalContext<'a> {
    /// The object whose stack it is.
    pub object: &'a Object,
    /// The others, by the pointers in the modifiers' settings.
    pub objects: &'a HashMap<dna::Ptr, Object>,
    /// `MOD_APPLY_RENDER`.
    pub use_render: bool,
    /// The mesh is an edit mesh's (`mesh->runtime->edit_mesh != nullptr`): the modifiers asked for are the ones
    /// shown in edit mode (`editbmesh_calc_modifiers`' `required_mode`).
    pub edit_mode: bool,
    /// The frame (`DEG_get_ctime`).
    pub ctime: f32,
    /// For the objects of each collection, and of those inside it, in the order
    /// `FOREACH_COLLECTION_OBJECT_RECURSIVE` visits them: their pointers in `objects`.
    pub collections: HashMap<dna::Ptr, Vec<dna::Ptr>>,
    error: RefCell<Option<Cow<'static, str>>>,
    /// `DEG_is_active(depsgraph)`: the graph of the window, the only one that may bind.
    pub graph_is_active: bool,
    /// The positions of `ob->data` (the mesh as stored, before the modifiers); `None` for objects that are no
    /// mesh. Read by the modifiers whose rest shape is the original (Corrective Smooth).
    pub original_positions: Option<Vec<[f32; 3]>>,
    /// The points modifiers are bound to, by their address: Corrective Smooth's `bind_coords`, Laplacian Deform's
    /// `vertexco`.
    pub bind_coords: HashMap<dna::Ptr, Vec<[f32; 3]>>,
    /// The binds of Surface Deform modifiers, by the address of `verts`.
    pub surface_binds: HashMap<dna::Ptr, Arc<[mod_surfacedeform::SDefVert]>>,
    /// The binds of Mesh Deform modifiers, by the address of `bindcagecos`.
    pub mesh_binds: HashMap<dna::Ptr, Arc<mod_meshdeform::MeshDeformBind>>,
    /// What the evaluated modifiers keep; whoever evaluates gives them back until the object is copied again.
    pub caches: RefCell<ModifierCaches>,
    /// What modifiers bound in this evaluation; [`Self::take_bound`] gives it to whoever copies it to the
    /// modifier of the original object (`BKE_modifier_get_original`).
    bound: RefCell<Vec<BoundData>>,
}

/// What a modifier bound itself to.
#[derive(Clone, Debug)]
pub enum Bound {
    /// Points: Corrective Smooth's and Laplacian Deform's.
    Points(Vec<[f32; 3]>),
    Surface(mod_surfacedeform::SurfaceBound),
    /// Mesh Deform's.
    Cage(mod_meshdeform::MeshDeformBound),
}

/// The `persistent_uid` of a modifier and what it bound itself to.
pub type BoundData = (i32, Bound);

/// What modifiers of an evaluated object keep between two evaluations, by their `persistent_uid`: the original has
/// it in the evaluated modifier, which goes when the object is copied from the original again.
#[derive(Debug, Default)]
pub struct ModifierCaches {
    /// `bind_coords` that a Corrective Smooth modifier filled itself.
    pub corrective_smooth: HashMap<i32, Vec<[f32; 3]>>,
    pub laplacian_deform: HashMap<i32, mod_laplaciandeform::LaplacianDeformCache>,
    pub surface_deform: HashMap<i32, mod_surfacedeform::SurfaceDeformCache>,
    pub mesh_deform: HashMap<i32, mod_meshdeform::MeshDeformCache>,
}

impl<'a> ModifierEvalContext<'a> {
    #[must_use]
    pub fn new(object: &'a Object, objects: &'a HashMap<dna::Ptr, Object>) -> Self {
        Self {
            object,
            objects,
            use_render: false,
            edit_mode: false,
            ctime: 1.0,
            collections: HashMap::new(),
            error: RefCell::new(None),
            graph_is_active: true,
            original_positions: None,
            bind_coords: HashMap::new(),
            surface_binds: HashMap::new(),
            mesh_binds: HashMap::new(),
            caches: RefCell::default(),
            bound: RefCell::default(),
        }
    }

    #[must_use]
    pub fn object_at(&self, ob: dna::Ptr) -> Option<&'a Object> {
        self.objects.get(&ob)
    }

    /// `BKE_modifier_set_error`: what the user reads at the modifier that runs.
    pub fn set_error(&self, message: impl Into<Cow<'static, str>>) {
        *self.error.borrow_mut() = Some(message.into());
    }

    /// What the modifier with a `persistent_uid` binds at this evaluation.
    pub fn set_bound(&self, uid: i32, bound: Bound) {
        self.bound.borrow_mut().push((uid, bound));
    }

    pub fn set_bound_coords(&self, uid: i32, coords: Vec<[f32; 3]>) {
        self.set_bound(uid, Bound::Points(coords));
    }

    /// What [`Self::set_bound`] left.
    #[must_use]
    pub fn take_bound(&self) -> Vec<BoundData> {
        self.bound.take()
    }

    /// The message [`Self::set_error`] left, if any.
    #[must_use]
    pub fn error(&self) -> Option<Cow<'static, str>> {
        self.error.borrow().clone()
    }
}

macro_rules! modifiers {
    ($($(#[$doc:meta])* $name:ident($data:ident) = $kind:ident;)+) => {
        /// A modifier with its settings.
        #[derive(Clone, Copy)]
        pub enum Modifier {
            $($(#[$doc])* $name(dna::$data),)+
        }

        impl Modifier {
            /// From a block of a file (or the original's memory); `None` for types that aren't here yet.
            #[must_use]
            pub fn from_bytes(kind: i32, bytes: &[u8]) -> Option<Self> {
                match kind {
                    $($kind => {
                        let bytes = bytes.get(..size_of::<dna::$data>())?;
                        bytemuck::try_pod_read_unaligned(bytes).ok().map(Self::$name)
                    })+
                    _ => None,
                }
            }

            /// A new one.
            #[must_use]
            pub fn new(kind: i32) -> Option<Self> {
                let mut new = match kind {
                    $($kind => Self::$name(<dna::$data as DnaDefault>::new()),)+
                    _ => return None,
                };
                let md = new.data_mut();
                md.r#type = kind;
                md.mode = eModifierMode_Realtime | eModifierMode_Render;
                Some(new)
            }

            #[must_use]
            pub fn data(&self) -> &dna::ModifierData {
                match self {
                    $(Self::$name(md) => &md.modifier,)+
                }
            }

            pub fn data_mut(&mut self) -> &mut dna::ModifierData {
                match self {
                    $(Self::$name(md) => &mut md.modifier,)+
                }
            }
        }
    };
}

modifiers! {
    Subsurf(SubsurfModifierData) = eModifierType_Subsurf;
    Build(BuildModifierData) = eModifierType_Build;
    Mirror(MirrorModifierData) = eModifierType_Mirror;
    Decimate(DecimateModifierData) = eModifierType_Decimate;
    Wave(WaveModifierData) = eModifierType_Wave;
    Hook(HookModifierData) = eModifierType_Hook;
    Array(ArrayModifierData) = eModifierType_Array;
    EdgeSplit(EdgeSplitModifierData) = eModifierType_EdgeSplit;
    Displace(DisplaceModifierData) = eModifierType_Displace;
    Smooth(SmoothModifierData) = eModifierType_Smooth;
    LaplacianSmooth(LaplacianSmoothModifierData) = eModifierType_LaplacianSmooth;
    CorrectiveSmooth(CorrectiveSmoothModifierData) = eModifierType_CorrectiveSmooth;
    LaplacianDeform(LaplacianDeformModifierData) = eModifierType_LaplacianDeform;
    Cast(CastModifierData) = eModifierType_Cast;
    Bevel(BevelModifierData) = eModifierType_Bevel;
    SimpleDeform(SimpleDeformModifierData) = eModifierType_SimpleDeform;
    Mask(MaskModifierData) = eModifierType_Mask;
    Solidify(SolidifyModifierData) = eModifierType_Solidify;
    Warp(WarpModifierData) = eModifierType_Warp;
    UVWarp(UVWarpModifierData) = eModifierType_UVWarp;
    Triangulate(TriangulateModifierData) = eModifierType_Triangulate;
    Wireframe(WireframeModifierData) = eModifierType_Wireframe;
    Weld(WeldModifierData) = eModifierType_Weld;
    Armature(ArmatureModifierData) = eModifierType_Armature;
    Boolean(BooleanModifierData) = eModifierType_Boolean;
    Screw(ScrewModifierData) = eModifierType_Screw;
    UVProject(UVProjectModifierData) = eModifierType_UVProject;
    SurfaceDeform(SurfaceDeformModifierData) = eModifierType_SurfaceDeform;
    MeshDeform(MeshDeformModifierData) = eModifierType_MeshDeform;
}

/// Moves the vertices only.
fn deform(mut mesh: MeshData, deform_verts: impl FnOnce(&MeshData, &mut [[f32; 3]])) -> MeshData {
    let mut positions = mesh.positions.clone();
    deform_verts(&mesh, &mut positions);
    mesh.positions = positions;
    mesh
}

impl Modifier {
    /// `ModifierTypeType::OnlyDeform`.
    #[must_use]
    pub fn only_deforms(&self) -> bool {
        matches!(
            self,
            Self::Wave(_)
                | Self::Hook(_)
                | Self::Displace(_)
                | Self::Smooth(_)
                | Self::LaplacianSmooth(_)
                | Self::CorrectiveSmooth(_)
                | Self::LaplacianDeform(_)
                | Self::SurfaceDeform(_)
                | Self::MeshDeform(_)
                | Self::Cast(_)
                | Self::SimpleDeform(_)
                | Self::Warp(_)
                | Self::Armature(_)
        )
    }

    /// `ModifierTypeInfo::is_disabled`: its settings would do nothing.
    #[must_use]
    pub fn is_disabled(&self, ctx: &ModifierEvalContext<'_>) -> bool {
        match self {
            Self::Armature(md) => mod_armature::is_disabled(md, ctx),
            Self::Array(md) => mod_array::is_disabled(md, ctx),
            Self::Boolean(md) => mod_boolean::is_disabled(md, ctx),
            Self::Bevel(md) => mod_bevel::is_disabled(md),
            Self::Cast(md) => mod_cast::is_disabled(md),
            Self::Displace(md) => mod_displace::is_disabled(md),
            Self::Hook(md) => mod_hook::is_disabled(md),
            Self::Smooth(md) => mod_smooth::is_disabled(md),
            Self::LaplacianSmooth(md) => mod_laplaciansmooth::is_disabled(md),
            Self::LaplacianDeform(md) => mod_laplaciandeform::is_disabled(md),
            Self::Subsurf(md) => mod_subsurf::is_disabled(md, ctx),
            Self::SurfaceDeform(md) => mod_surfacedeform::is_disabled(md, ctx),
            Self::MeshDeform(md) => mod_meshdeform::is_disabled(md, ctx),
            Self::Warp(md) => mod_warp::is_disabled(md),
            _ => false,
        }
    }

    /// `BKE_modifier_modify_mesh` or `BKE_modifier_deform_verts`.
    #[must_use]
    pub fn apply(&self, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
        match self {
            Self::Boolean(md) => mod_boolean::modify_mesh(md, ctx, mesh),
            Self::Armature(md) => deform(mesh, |mesh, co| mod_armature::deform_verts(md, ctx, mesh, co, None)),
            Self::Mirror(md) => mod_mirror::modify_mesh(md, ctx, mesh),
            Self::Screw(md) => mod_screw::modify_mesh(md, ctx, mesh),
            Self::Decimate(md) => mod_decimate::modify_mesh(md, ctx, mesh),
            Self::Array(md) => mod_array::modify_mesh(md, ctx, mesh),
            Self::EdgeSplit(md) => mod_edgesplit::modify_mesh(md, mesh),
            Self::Bevel(md) => mod_bevel::modify_mesh(md, ctx, mesh),
            Self::Triangulate(md) => mod_triangulate::modify_mesh(md, mesh),
            Self::Wireframe(md) => mod_wireframe::modify_mesh(md, ctx, mesh),
            Self::Weld(md) => mod_weld::modify_mesh(md, mesh),
            Self::Build(md) => mod_build::modify_mesh(md, ctx, &mesh),
            Self::Mask(md) => mod_mask::modify_mesh(md, mesh),
            Self::Solidify(md) => mod_solidify::modify_mesh(md, ctx, mesh),
            Self::Subsurf(md) => mod_subsurf::modify_mesh(md, ctx, mesh),
            Self::UVProject(md) => mod_uvproject::modify_mesh(md, ctx, mesh),
            Self::UVWarp(md) => mod_uvwarp::modify_mesh(md, ctx, mesh),
            Self::Wave(md) => deform(mesh, |mesh, co| mod_wave::deform_verts(md, ctx, mesh, co)),
            Self::Hook(md) => deform(mesh, |mesh, co| mod_hook::deform_verts(md, ctx, mesh, co)),
            Self::Displace(md) => deform(mesh, |mesh, co| mod_displace::deform_verts(md, ctx, mesh, co)),
            Self::Smooth(md) => deform(mesh, |mesh, co| mod_smooth::deform_verts(md, mesh, co)),
            Self::LaplacianSmooth(md) => deform(mesh, |mesh, co| mod_laplaciansmooth::deform_verts(md, mesh, co)),
            Self::LaplacianDeform(md) => deform(mesh, |mesh, co| mod_laplaciandeform::deform_verts(md, ctx, mesh, co)),
            Self::SurfaceDeform(md) => deform(mesh, |mesh, co| mod_surfacedeform::deform_verts(md, ctx, mesh, co)),
            Self::MeshDeform(md) => deform(mesh, |mesh, co| mod_meshdeform::deform_verts(md, ctx, mesh, co)),
            Self::CorrectiveSmooth(md) => {
                deform(mesh, |mesh, co| mod_correctivesmooth::deform_verts(md, ctx, mesh, co))
            }
            Self::Cast(md) => deform(mesh, |mesh, co| mod_cast::deform_verts(md, ctx, mesh, co)),
            Self::SimpleDeform(md) => deform(mesh, |mesh, co| mod_simpledeform::deform_verts(md, ctx, mesh, co)),
            Self::Warp(md) => deform(mesh, |mesh, co| mod_warp::deform_verts(md, ctx, mesh, co)),
        }
    }

    /// `eModifierTypeFlag_SupportsEditmode`: every type here has it but Build and Decimate (the `flags` of
    /// their `ModifierTypeInfo`).
    #[must_use]
    pub fn supports_editmode(&self) -> bool {
        !matches!(self, Self::Build(_) | Self::Decimate(_))
    }

    /// `BKE_modifier_is_enabled`.
    #[must_use]
    pub fn is_enabled(&self, ctx: &ModifierEvalContext<'_>, required_mode: u32) -> bool {
        let mode = self.data().mode;
        mode & required_mode == required_mode
            && !self.is_disabled(ctx)
            && mode & eModifierMode_DisableTemporary == 0
            && (required_mode & eModifierMode_Editmode == 0 || self.supports_editmode())
    }
}

/// `mesh_calc_modifiers`: what the stack makes of a mesh, and for each modifier what went wrong.
#[must_use]
pub fn mesh_calc_modifiers(
    stack: &[Modifier],
    ctx: &ModifierEvalContext<'_>,
    mut mesh: MeshData,
) -> (MeshData, Vec<Option<Cow<'static, str>>>) {
    let required_mode = crate::mod_subsurf::eval_required_mode(ctx.use_render, ctx.edit_mode);
    let mut errors = Vec::with_capacity(stack.len());
    let mut prev_coords: Vec<Option<Vec<[f32; 3]>>> = vec![None; stack.len()];
    for (n, md) in stack.iter().enumerate() {
        ctx.error.take();
        if md.is_enabled(ctx, required_mode) {
            let prev = prev_coords.get_mut(n).and_then(Option::take);
            if matches!(md, Modifier::Armature(_) | Modifier::MeshDeform(_)) {
                // `MOD_previous_vcos_store`: the Armature modifiers after this one that mix with the
                // points as they were before it.
                let mut next = n + 1;
                while let Some(Modifier::Armature(after)) = stack.get(next) {
                    match prev_coords.get_mut(next) {
                        Some(slot @ None) if after.multi != 0 => *slot = Some(mesh.positions.clone()),
                        _ => break,
                    }
                    next += 1;
                }
            }
            if let Modifier::Armature(amd) = md {
                mesh = deform(mesh, |mesh, co| mod_armature::deform_verts(amd, ctx, mesh, co, prev.as_deref()));
            } else {
                mesh = md.apply(ctx, mesh);
            }
        }
        errors.push(ctx.error.take());
    }
    (mesh, errors)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    /// `BKE_subsurf_modifier_eval_required_mode`, and `BKE_modifier_is_enabled`'s test of Editmode: a modifier
    /// shows in edit mode only when it is on there and its type supports it.
    #[test]
    fn edit_mode_asks_for_the_edit_mode_flag_and_a_type_that_supports_it() {
        use crate::mod_subsurf::eval_required_mode;
        assert_eq!(eval_required_mode(true, false), eModifierMode_Render);
        assert_eq!(eval_required_mode(true, true), eModifierMode_Render, "a final render ignores edit mode");
        assert_eq!(eval_required_mode(false, false), eModifierMode_Realtime);
        assert_eq!(eval_required_mode(false, true), eModifierMode_Realtime | eModifierMode_Editmode);

        let object = Object::default();
        let objects = HashMap::new();
        let ctx = ModifierEvalContext::new(&object, &objects);
        let edit = eval_required_mode(false, true);
        let object_mode = eval_required_mode(false, false);
        let make = |kind: i32, mode: u32| {
            let mut md = Modifier::new(kind).expect("a modifier of this type is ported");
            md.data_mut().mode = mode;
            md
        };
        // Subsurf (levels 1 by default) supports edit mode: on in edit mode it runs there, else it does not.
        let on = eModifierMode_Realtime | eModifierMode_Render;
        let subsurf = |mode| make(eModifierType_Subsurf, mode);
        assert!(subsurf(on).is_enabled(&ctx, object_mode));
        assert!(!subsurf(on).is_enabled(&ctx, edit), "not shown in edit mode");
        assert!(subsurf(on | eModifierMode_Editmode).is_enabled(&ctx, edit));
        // Build and Decimate don't support it, whatever their mode says.
        for kind in [eModifierType_Build, eModifierType_Decimate] {
            let md = make(kind, on | eModifierMode_Editmode);
            assert!(!md.supports_editmode());
            assert!(!md.is_enabled(&ctx, edit), "type {kind} has no edit mode");
            assert!(md.is_enabled(&ctx, object_mode));
        }
    }
}
