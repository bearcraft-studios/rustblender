// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/object.cc (v5.3.1): `BKE_object_get_parent_matrix`
// and the kinds of parents, and object_update.cc: `BKE_object_eval_parent`,
// `BKE_object_eval_transform_final`.

//! Objects while they are evaluated: their matrices in the world, constraints, poses, and what
//! others read of their data (the path of a curve, the points of a mesh).

use crate::anim_enums::BEZT_FLAG_SELECT;
use crate::anim_path::AnimPath;
use crate::armature::{Armature, Pose};
use crate::attribute_storage::AttributeStorage;
use crate::bmain::IdData;
use crate::constraint::{Constraint, constraints_read};
use crate::curve_bevlist::Curve;
use crate::customdata;
use crate::id_read::IdReader;
use crate::key::{Key, KeyOwner, curve_element_count, points_to_curve};
use crate::mesh::Mesh;
use crate::mesh_normals;
use crate::object::Object;
use crate::object_runtime::ObjectRuntime;
use crate::rig_enums::*;
use crate::shrinkwrap::{self, Surface};
use blenlib::kdopbvh::BVHTree;
use blenlib::math_rotation::{normalize_qt, quat_apply_track, quat_to_mat3, tri_to_quat};
use blenlib::math_vector::{mid3, mul_v3_fl};
use blenlib::threading::isolate_task;
use blenlib::{Float3, Float4x4, add_v3};
use blenloader::{BlendFile, BlockRef};
use dna::{MDeformVert, MDeformWeight, Ptr, str_of};
use rustc_hash::FxHashMap;
use std::sync::{Arc, OnceLock};

/// `CD_MDEFORMVERT`.
const CD_MDEFORMVERT: i64 = 2;
/// `OB_SHAPE_LOCK`.
const OB_SHAPE_LOCK: u8 = 1 << 0;

/// The weights of a mesh's vertices in its vertex groups (`MDeformVert`), in one list.
#[derive(Clone, Default)]
pub struct DeformVerts {
    offsets: Vec<u32>,
    weights: Vec<MDeformWeight>,
}

impl DeformVerts {
    /// The weights of one vertex.
    #[must_use]
    pub fn vert(&self, i: usize) -> &[MDeformWeight] {
        match (self.offsets.get(i), self.offsets.get(i + 1)) {
            (Some(&a), Some(&b)) => self.weights.get(a as usize..b as usize).unwrap_or(&[]),
            _ => &[],
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    /// Puts the weights of each vertex into the list.
    #[must_use]
    pub fn new(verts: impl Iterator<Item = Vec<MDeformWeight>>) -> DeformVerts {
        let mut d = DeformVerts { offsets: vec![0], weights: Vec::new() };
        for v in verts {
            d.weights.extend(v);
            d.offsets.push(u32::try_from(d.weights.len()).unwrap_or(u32::MAX));
        }
        d
    }
}

/// `BKE_defvert_find_index`: the weight of a vertex in a group.
#[must_use]
pub fn defvert_find(weights: &[MDeformWeight], group: i32) -> Option<f32> {
    weights.iter().find(|w| w.def_nr == group.cast_unsigned()).map(|w| w.weight)
}

/// A mesh that other objects read from. **Until modifiers:** it is as it is in the file.
pub struct EvalMesh<'a> {
    /// Its block in the file, when it comes from one.
    pub block: Option<BlockRef<'a>>,
    /// The mesh of the running program that it is of, as long as both have the same vertices.
    pub data: Option<IdData>,
    /// Its attributes, when modifiers made others of them than `data` has.
    pub attributes: Option<AttributeStorage<'static>>,
    pub mesh: Mesh<'a>,
    pub vertex_groups: Vec<String>,
    pub deform_verts: DeformVerts,
    vert_normals: OnceLock<Vec<Float3>>,
    surface: OnceLock<Surface>,
    vert_tree: OnceLock<BVHTree>,
}

/// Up to so many vertices, faces and corners, everything [`EvalMesh`] works out runs on one thread.
const SERIAL: usize = 1024;

impl<'a> EvalMesh<'a> {
    /// A mesh without vertex groups.
    #[must_use]
    pub fn new(mesh: Mesh<'a>) -> EvalMesh<'a> {
        let (vert_normals, surface, vert_tree) = Default::default();
        EvalMesh {
            block: None,
            data: None,
            attributes: None,
            mesh,
            vertex_groups: Vec::new(),
            deform_verts: DeformVerts::default(),
            vert_normals,
            surface,
            vert_tree,
        }
    }

    /// Reads the mesh in an ID block with code `ME`.
    #[must_use]
    pub fn read(block: BlockRef<'a>) -> Option<EvalMesh<'a>> {
        let mesh = Mesh::read(block).ok()?;
        let r = IdReader::new(block);
        let vertex_groups = block.typed_first::<dna::Mesh>().map_or_else(Vec::new, |me| {
            let groups = r.list::<dna::bDeformGroup>(me.vertex_group_names);
            groups.iter().map(|(_, g)| str_of(&g.name).into_owned()).collect()
        });
        let deform_verts = block
            .first()
            .and_then(|me| customdata::find_layer(&me, "vdata", CD_MDEFORMVERT, None))
            .and_then(|l| l.block.typed::<MDeformVert>())
            .map(|verts| DeformVerts::new(verts.iter().map(|v| r.structs(v.dw, v.totweight))))
            .unwrap_or_default();
        Some(EvalMesh { block: Some(block), vertex_groups, deform_verts, ..EvalMesh::new(mesh) })
    }

    /// A mesh of the running program, `data` the mesh it was made from: its vertex groups count as long as
    /// the vertices are as many.
    #[must_use]
    pub fn of(mesh: Mesh<'a>, data: &IdData) -> EvalMesh<'a> {
        let (mut vertex_groups, mut deform_verts, mut same) = (Vec::new(), DeformVerts::default(), None);
        if let Some(me) = data.own::<dna::Mesh>().filter(|_| &data.code == b"ME") {
            let groups = data.list::<dna::bDeformGroup>(me.vertex_group_names);
            vertex_groups = groups.map(|(_, g)| str_of(&g.name).into_owned()).collect();
            let is_same = usize::try_from(me.verts_num) == Ok(mesh.positions.len());
            same = is_same.then(|| data.clone());
            let layers = data.structs::<dna::CustomDataLayer>(me.vert_data.layers, me.vert_data.totlayer);
            if let Some(l) = layers.iter().find(|l| i64::from(l.r#type) == CD_MDEFORMVERT)
                && is_same
            {
                let verts = data.structs::<MDeformVert>(l.data, me.verts_num);
                let weights = |v: &MDeformVert| data.structs::<MDeformWeight>(v.dw, v.totweight).to_vec();
                deform_verts = DeformVerts::new(verts.iter().map(weights));
            }
        }
        EvalMesh { data: same, vertex_groups, deform_verts, ..EvalMesh::new(mesh) }
    }

    /// Works something out that others wait for meanwhile, as `CacheMutex::ensure` does. `f` must not ask for
    /// another of these values.
    fn calc<R: Send>(&self, f: impl FnOnce() -> R + Send) -> R {
        let mesh = &self.mesh;
        let elements = mesh.positions.len().max(mesh.corner_verts.len()).max(mesh.faces_num());
        if elements <= SERIAL { f() } else { isolate_task(f) }
    }

    pub fn vert_normals(&self) -> &[Float3] {
        self.vert_normals.get_or_init(|| self.calc(|| mesh_normals::vert_normals(&self.mesh)))
    }

    /// The triangles in a search tree.
    pub fn surface(&self) -> &Surface {
        // First, not while the surface is made.
        let vert_normals = self.vert_normals();
        self.surface.get_or_init(|| self.calc(|| Surface::new(&self.mesh, vert_normals)))
    }

    /// The vertices in a search tree.
    pub fn vert_tree(&self) -> &BVHTree {
        self.vert_tree.get_or_init(|| self.calc(|| shrinkwrap::vert_tree(&self.mesh)))
    }

    /// `BKE_object_defgroup_name_index`.
    #[must_use]
    pub fn vertex_group(&self, name: &str) -> Option<i32> {
        self.vertex_groups.iter().position(|g| g == name).and_then(|i| i32::try_from(i).ok())
    }
}

/// A legacy curve with its path.
#[derive(Clone)]
pub struct EvalCurve {
    /// As it is in the file, with its time animated.
    pub curve: Curve,
    /// Its shape keys.
    pub key: Ptr,
    /// The path, with the shape keys. **Until modifiers:** without those.
    pub path: Option<AnimPath>,
    /// The splines with the shape keys (`CurveCache.deformed_nurbs` before the modifiers): what the display
    /// lists are made of.
    pub deformed: Curve,
}

impl EvalCurve {
    /// The part of `BKE_displist_make_curveTypes` that paths need: the points with the shape keys
    /// (`BKE_curve_calc_modifiers_pre`), then the path along them.
    fn shape(&mut self, key: &Key, only: Option<usize>) {
        let owner = KeyOwner { elements: curve_element_count(&self.curve.nurbs), only, ..Default::default() };
        let Some(points) = key.evaluate(&owner, None) else { return };
        let mut curve = self.curve.clone();
        points_to_curve(&points, &mut curve.nurbs);
        curve.nurbs.iter_mut().for_each(|nu| nu.handles_calc(BEZT_FLAG_SELECT, true));
        self.path = AnimPath::new(&curve);
        self.deformed = curve;
    }
}

/// An object while it is evaluated.
#[derive(Clone)]
pub struct EvalObject<'a> {
    pub name: String,
    /// `ObjectType`.
    pub kind: i16,
    /// Its own location, rotation and scale: as they are in the file, then animated.
    pub ob: Object,
    pub parent: Ptr,
    /// `eObject_Partype`, and the bone or vertices it is for.
    pub partype: i16,
    pub parsubstr: String,
    pub par: [i32; 3],
    pub parent_bone_head_tail_factor: f32,
    pub trackflag: i16,
    pub upflag: i16,
    /// Only one of its shape keys is shown (`OB_SHAPE_LOCK`), by the index.
    pub shape_only: Option<usize>,
    /// The data block.
    pub data: Ptr,
    pub object_to_world: Float4x4,
    pub world_to_object: Float4x4,
    /// The inverse of what the constraints changed.
    pub constinv: Float4x4,
    pub constraints: Vec<Constraint>,
    pub armature: Option<Arc<Armature>>,
    pub pose: Option<Pose>,
    pub curve: Option<EvalCurve>,
    pub mesh: Option<Arc<EvalMesh<'a>>>,
}

impl EvalCurve {
    /// A curve of the running program with its path.
    #[must_use]
    pub fn of(data: &IdData, key: Option<&Key>, only: Option<usize>) -> Option<EvalCurve> {
        let cu = data.own::<dna::Curve>()?;
        let curve = Curve::read(&IdReader::of(data), cu);
        let mut this = EvalCurve { path: AnimPath::new(&curve), key: cu.key, deformed: curve.clone(), curve };
        if let Some(key) = key {
            this.shape(key, only);
        }
        Some(this)
    }

    /// `ob_parcurve`: where on this curve, at the present time, a child is that follows it with these axes.
    #[must_use]
    pub fn parent_matrix(&self, trackflag: i16, upflag: i16) -> Option<Float4x4> {
        let EvalCurve { curve, path, .. } = self;
        if curve.flag & CU_PATH == 0 {
            return None;
        }
        let mut ctime = if curve.pathlen != 0 { curve.ctime / curve.pathlen as f32 } else { curve.ctime };
        if curve.flag & CU_PATH_CLAMP != 0 {
            ctime = ctime.clamp(0.0, 1.0);
        }
        let Some(p) = path.as_ref()?.where_is(ctime) else { return Some(Float4x4::IDENTITY) };
        let mut mat = Float4x4::IDENTITY;
        if curve.flag & CU_FOLLOW != 0 {
            let quat = quat_apply_track(p.quat, trackflag.clamp(0, 5), upflag.clamp(0, 2));
            mat = quat_to_mat3(normalize_qt(quat)).to_4x4();
        }
        if curve.flag & CU_PATH_RADIUS != 0 {
            mat = Float4x4::from_scale([p.radius; 3]).mul(&mat);
        }
        Some(mat.with_location(p.vec))
    }
}

/// `ob_parbone`: where a child of a bone is, `head_tail` along it.
#[must_use]
pub fn bone_parent_matrix(arm: &Armature, pose: &Pose, name: &str, head_tail: f32) -> Float4x4 {
    let Some(i) = arm.find(name) else { return Float4x4::IDENTITY };
    let (bone, pchan) = (arm.bone(i), pose.at(i));
    if bone.flag & BONE_RELATIVE_PARENTING != 0 {
        return pchan.chan_mat;
    }
    let y = pchan.pose_mat.0[1];
    let along = mul_v3_fl([y[0], y[1], y[2]], bone.length * head_tail);
    pchan.pose_mat.with_location(add_v3(pchan.pose_mat.location(), along))
}

impl<'a> EvalObject<'a> {
    /// An object of the running program, with its transform as it is now. Its constraints, pose, curve and
    /// mesh are the caller's business.
    #[must_use]
    pub fn of(d: &dna::Object, runtime: &ObjectRuntime) -> EvalObject<'a> {
        EvalObject {
            name: str_of(&d.id.name).into_owned(),
            kind: d.r#type,
            ob: Object::from_dna(d),
            parent: d.parent,
            partype: d.partype & PARTYPE,
            parsubstr: str_of(&d.parsubstr).into_owned(),
            par: [d.par1, d.par2, d.par3],
            parent_bone_head_tail_factor: d.parent_bone_head_tail_factor,
            trackflag: d.trackflag,
            upflag: d.upflag,
            shape_only: (d.shapeflag & OB_SHAPE_LOCK != 0).then(|| usize::try_from(d.shapenr - 1).unwrap_or(0)),
            data: d.data,
            object_to_world: runtime.object_to_world,
            world_to_object: runtime.world_to_object,
            constinv: runtime.constinv,
            constraints: Vec::new(),
            armature: None,
            pose: None,
            curve: None,
            mesh: None,
        }
    }

    /// Reads the object in an ID block with code `OB`. Meshes are left out until somebody needs them.
    #[must_use]
    pub fn read(block: BlockRef<'a>) -> Option<EvalObject<'a>> {
        let d = block.typed_first::<dna::Object>()?;
        let r = IdReader::new(block);
        let data = r.block(d.data);
        let armature = data.filter(|_| d.r#type == OB_ARMATURE).and_then(|b| {
            let arm = b.typed_first::<dna::bArmature>()?;
            Some(Arc::new(Armature::read(&IdReader::new(b), &b.id_name(), &arm)))
        });
        let curve = data.filter(|_| d.r#type == OB_CURVES_LEGACY).and_then(|b| {
            let cu = b.typed_first::<dna::Curve>()?;
            let curve = Curve::read(&IdReader::new(b), &cu);
            Some(EvalCurve { path: AnimPath::new(&curve), key: cu.key, deformed: curve.clone(), curve })
        });
        let pose = armature.as_ref().and_then(|arm| Some(Pose::read(&r, &r.one::<dna::bPose>(d.pose)?, arm)));
        Some(EvalObject {
            name: block.id_name(),
            kind: d.r#type,
            ob: Object::read(block)?,
            parent: d.parent,
            partype: d.partype & PARTYPE,
            parsubstr: str_of(&d.parsubstr).into_owned(),
            par: [d.par1, d.par2, d.par3],
            parent_bone_head_tail_factor: d.parent_bone_head_tail_factor,
            trackflag: d.trackflag,
            upflag: d.upflag,
            shape_only: (d.shapeflag & OB_SHAPE_LOCK != 0).then(|| usize::try_from(d.shapenr - 1).unwrap_or(0)),
            data: d.data,
            object_to_world: Float4x4::IDENTITY,
            world_to_object: Float4x4::IDENTITY,
            constinv: Float4x4::IDENTITY,
            constraints: constraints_read(&r, d.constraints),
            armature,
            pose,
            curve,
            mesh: None,
        })
    }

    /// The pose with the armature it is of.
    #[must_use]
    pub fn posed(&self) -> Option<(&Armature, &Pose)> {
        Some((self.armature.as_deref()?, self.pose.as_ref()?))
    }

    /// `BKE_object_eval_transform_final`.
    pub fn eval_transform_final(&mut self) {
        self.world_to_object = self.object_to_world.inverted_safe();
    }

    /// `ob_parbone`.
    fn bone_parent_matrix(&self, child: &EvalObject<'_>) -> Float4x4 {
        let Some((arm, pose)) = self.posed() else { return Float4x4::IDENTITY };
        bone_parent_matrix(arm, pose, &child.parsubstr, child.parent_bone_head_tail_factor)
    }

    /// `give_parvert`: a vertex of a mesh or a point of a curve. **Not yet:** lattices.
    fn vertex(&self, nr: i32) -> Float3 {
        let Ok(mut nr) = usize::try_from(nr) else { return [0.0; 3] };
        if let Some(m) = &self.mesh {
            return m.mesh.positions.get(nr).copied().unwrap_or_default();
        }
        // `BKE_nurbList_index_get_co`.
        for nu in self.curve.iter().flat_map(|c| &c.curve.nurbs) {
            let co = if nu.kind == CU_BEZIER { nu.bezt.get(nr).map(|b| b.vec[1]) } else { None };
            let co = co.or_else(|| nu.bp.get(nr).map(|p| [p.vec[0], p.vec[1], p.vec[2]]));
            if let Some(co) = co {
                return co;
            }
            nr -= nu.bezt.len().max(nu.bp.len());
        }
        [0.0; 3]
    }

    /// `BKE_object_get_parent_matrix`: the space a child of this object is in.
    #[must_use]
    pub fn parent_matrix(&self, child: &EvalObject<'_>) -> Float4x4 {
        let world = &self.object_to_world;
        match child.partype {
            PARBONE => world.mul(&self.bone_parent_matrix(child)),
            PARVERT1 => Float4x4::IDENTITY.with_location(world.transform_point(self.vertex(child.par[0]))),
            PARVERT3 => {
                if !matches!(self.kind, OB_MESH | OB_SURF | OB_CURVES_LEGACY | OB_LATTICE) {
                    return *world;
                }
                let [a, b, c] = child.par.map(|nr| self.vertex(nr));
                world.mul(&quat_to_mat3(tri_to_quat(a, b, c)).to_4x4().with_location(mid3(a, b, c)))
            }
            _ => {
                let along = self.curve.as_ref().filter(|_| child.partype == PAROBJECT);
                match along.and_then(|c| c.parent_matrix(child.trackflag, child.upflag)) {
                    Some(m) => world.mul(&m),
                    None => *world,
                }
            }
        }
    }
}

/// The objects of a scene while they are evaluated, by the address they have in the file.
#[derive(Default)]
pub struct EvalObjects<'a> {
    pub map: FxHashMap<Ptr, EvalObject<'a>>,
    /// Shape keys, by the address of their ID.
    pub keys: FxHashMap<Ptr, Key>,
    /// Objects of the dependency graph that are only read.
    pub shared: Vec<(Ptr, Arc<EvalObject<'a>>)>,
}

impl<'a> EvalObjects<'a> {
    #[must_use]
    pub fn get(&self, ptr: Ptr) -> Option<&EvalObject<'a>> {
        self.map.get(&ptr).or_else(|| self.shared.iter().find(|(p, _)| *p == ptr).map(|(_, ob)| &**ob))
    }

    pub fn get_mut(&mut self, ptr: Ptr) -> Option<&mut EvalObject<'a>> {
        self.map.get_mut(&ptr)
    }

    /// Finds the path of a curve again, when it has shape keys.
    pub fn eval_path(&mut self, ptr: Ptr) {
        let Some(ob) = self.map.get_mut(&ptr) else { return };
        if let Some(c) = &mut ob.curve
            && let Some(key) = self.keys.get(&c.key)
        {
            c.shape(key, ob.shape_only);
        }
    }

    /// Reads all objects of a file, and the meshes that constraints or vertex parents read from.
    #[must_use]
    pub fn read(file: &'a BlendFile) -> EvalObjects<'a> {
        let mut objects = EvalObjects::default();
        for (i, b) in file.blocks().iter().enumerate().filter(|(_, b)| b.is_id()) {
            let Some(block) = u32::try_from(i).ok().and_then(|i| file.block(i)) else { continue };
            if b.code_str() == "KE"
                && let Some(key) = block.typed_first::<dna::Key>()
            {
                objects.keys.insert(Ptr(b.old), Key::read(&IdReader::new(block), &key));
            } else if b.code_str() == "OB"
                && let Some(ob) = EvalObject::read(block)
            {
                objects.map.insert(Ptr(b.old), ob);
            }
        }
        let mut wanted: Vec<Ptr> = Vec::new();
        for ob in objects.map.values() {
            if matches!(ob.partype, PARVERT1 | PARVERT3) {
                wanted.push(ob.parent);
            }
            let of_pose = ob.pose.iter().flat_map(|p| &p.channels).flat_map(|c| &c.constraints);
            for con in ob.constraints.iter().chain(of_pose) {
                wanted.extend(con.targets().iter().map(|t| t.tar));
            }
        }
        let mut meshes: FxHashMap<Ptr, Option<Arc<EvalMesh<'a>>>> = FxHashMap::default();
        for ptr in wanted {
            let Some(ob) = objects.map.get_mut(&ptr).filter(|ob| ob.kind == OB_MESH && ob.mesh.is_none()) else {
                continue;
            };
            let reader = file.block(ob.ob.block).map(IdReader::new);
            let read = || reader.and_then(|r| r.block(ob.data)).and_then(EvalMesh::read).map(Arc::new);
            ob.mesh = meshes.entry(ob.data).or_insert_with(read).clone();
        }
        // Flags of poses need the types of the targets.
        let armatures: Vec<Ptr> = objects.map.iter().filter(|(_, o)| o.kind == OB_ARMATURE).map(|(p, _)| *p).collect();
        for ob in objects.map.values_mut() {
            if let (Some(arm), Some(pose)) = (&ob.armature, &mut ob.pose) {
                pose.update_constraint_flags(arm, |p| armatures.contains(&p));
            }
        }
        objects
    }
}
