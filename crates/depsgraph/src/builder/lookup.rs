// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel (v5.3.1): `BKE_key_from_id` of key.cc,
// `BKE_object_material_array_p` of material.cc, `BKE_ptcache_foreach_object_cache` of pointcache.cc,
// `BKE_image_user_id_has_animation` of image.cc, the runtime flags of node_tree_update.cc,
// `BKE_texture_dependsOnTime` of texture.cc, `BKE_mball_basis_find` of mball.cc.

//! What both builders ask of the data.

use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::dna_enums::*;
use dna::{ListBase, ModifierData, Ptr, TimeMarker, bNode, bNodeSocket, bNodeTree, str_of};

const SH_NODE_TEX_IMAGE: i16 = 143;
const SH_NODE_TEX_ENVIRONMENT: i16 = 157;
const CMP_NODE_IMAGE: i16 = 220;
const CMP_NODE_CRYPTOMATTE: i16 = 326;
const TEX_NODE_IMAGE: i16 = 409;
const NODE_GROUP: i16 = 2;
const NODE_CUSTOM_GROUP: i16 = 9;

/// A layer of a Grease Pencil drawing, as far as its parent.
pub(crate) struct GreasePencilLayer {
    pub parent: Ptr,
    pub parent_bone: String,
}

/// `GreasePencil::layers`: the layers of all groups, from the bottom up.
pub(crate) fn grease_pencil_layers(data: &IdData) -> Vec<GreasePencilLayer> {
    fn walk(data: &IdData, group: Ptr, out: &mut Vec<GreasePencilLayer>, depth: usize) {
        let Some(g) = data.one::<dna::GreasePencilLayerTreeGroup>(group).filter(|_| depth < 256) else { return };
        for (at, node) in data.list::<dna::GreasePencilLayerTreeNode>(g.children) {
            if i32::from(node.r#type) == GP_LAYER_TREE_GROUP {
                walk(data, at, out, depth + 1);
            } else if let Some(l) = data.one::<dna::GreasePencilLayer>(at) {
                out.push(GreasePencilLayer { parent: l.parent, parent_bone: data.string(l.parsubstr).into_owned() });
            }
        }
    }
    let mut out = Vec::new();
    if let Some(gp) = data.own::<dna::GreasePencil>() {
        walk(data, gp.root_group_ptr, &mut out, 0);
    }
    out
}

/// The materials of object data (`BKE_object_material_array_p`).
pub(crate) fn data_materials(data: &IdData) -> Vec<Ptr> {
    macro_rules! slots {
        ($t:ident, $mat:ident, $n:ident) => {
            data.own::<dna::$t>().map(|d| (d.$mat, i32::from(d.$n)))
        };
    }
    let slots = match &data.code {
        b"ME" => slots!(Mesh, mat, totcol),
        b"CU" => slots!(Curve, mat, totcol),
        b"MB" => slots!(MetaBall, mat, totcol),
        b"CV" => slots!(Curves, mat, totcol),
        b"PT" => slots!(PointCloud, mat, totcol),
        b"VO" => slots!(Volume, mat, totcol),
        b"GP" => slots!(GreasePencil, material_array, material_array_num),
        _ => None,
    };
    slots.map(|(at, n)| data.array::<Ptr>(at, n).to_vec()).unwrap_or_default()
}

/// `BKE_key_from_id`: the shape keys of object data.
pub(crate) fn key_from_id(main: &Main, id: IdRef) -> Option<IdRef> {
    let data = &main.id(id)?.data;
    let key = match &data.code {
        b"ME" => data.own::<dna::Mesh>()?.key,
        b"CU" => data.own::<dna::Curve>().filter(|c| i32::from(c.ob_type) != OB_FONT)?.key,
        b"LT" => data.own::<dna::Lattice>()?.key,
        _ => return None,
    };
    main.find(key)
}

/// The objects that object data uses for its own shape: what bevels and tapers a curve, the curve a
/// text follows, the surface hair grows on.
pub(crate) fn curve_objects(main: &Main, id: IdRef) -> Vec<IdRef> {
    let Some(data) = main.id(id).map(|id| &id.data) else { return Vec::new() };
    let used = match &data.code {
        b"CU" => data.own::<dna::Curve>().map(|c| [c.bevobj, c.taperobj, c.textoncurve]),
        b"CV" => data.own::<dna::Curves>().map(|c| [c.surface, Ptr::NULL, Ptr::NULL]),
        _ => None,
    };
    used.into_iter().flatten().filter_map(|p| main.find(p)).collect()
}

/// `MTex` slots of particles that have a texture.
pub(crate) fn particle_textures(main: &Main, id: IdRef) -> Vec<(IdRef, dna::MTex)> {
    let Some(data) = main.id(id).map(|id| &id.data) else { return Vec::new() };
    let slots = data.own::<dna::ParticleSettings>().map(|p| p.mtex).into_iter().flatten();
    slots
        .filter_map(|slot| {
            let mtex = data.one::<dna::MTex>(slot)?;
            Some((main.find(mtex.tex)?, *mtex))
        })
        .collect()
}

/// The custom properties of an armature's bones and bone collections.
pub(crate) fn armature_properties(data: &IdData) -> Vec<Ptr> {
    fn bones(data: &IdData, list: ListBase, out: &mut Vec<Ptr>, depth: usize) {
        if depth > 256 {
            return;
        }
        for (_, b) in data.list::<dna::Bone>(list) {
            out.extend([b.prop, b.system_properties]);
            bones(data, b.childbase, out, depth + 1);
        }
    }
    let mut out = Vec::new();
    if let Some(arm) = data.own::<dna::bArmature>() {
        bones(data, arm.bonebase, &mut out, 0);
        for c in data.array::<Ptr>(arm.collection_array, arm.collection_array_num) {
            if let Some(c) = data.one::<dna::BoneCollection>(*c) {
                out.extend([c.prop, c.system_properties]);
            }
        }
    }
    out.retain(|p| !p.is_null());
    out
}

/// The cameras that markers of a scene switch to, without the scene's own.
pub(crate) fn marker_cameras(main: &Main, scene: IdRef) -> Vec<IdRef> {
    let Some(data) = main.id(scene).map(|id| &id.data) else { return Vec::new() };
    let Some(sc) = data.own::<dna::Scene>() else { return Vec::new() };
    data.list::<TimeMarker>(sc.markers)
        .filter(|(_, m)| m.camera != sc.camera)
        .filter_map(|(_, m)| main.find(m.camera))
        .collect()
}

/// The ID in the default value of a socket that takes one.
pub(crate) fn socket_id(data: &IdData, socket: &bNodeSocket) -> Option<Ptr> {
    if !matches!(
        i32::from(socket.r#type),
        SOCK_OBJECT
            | SOCK_IMAGE
            | SOCK_COLLECTION
            | SOCK_TEXTURE
            | SOCK_MATERIAL
            | SOCK_FONT
            | SOCK_SCENE
            | SOCK_MASK
            | SOCK_SOUND
    ) {
        return None;
    }
    // The pointer is the first member of all of them.
    data.array::<Ptr>(socket.default_value, 1).first().copied().filter(|p| !p.is_null())
}

/// `bNode::is_group`.
pub(crate) fn is_group_node(node: &bNode) -> bool {
    matches!(node.type_legacy, NODE_GROUP | NODE_CUSTOM_GROUP)
}

/// The custom properties of a tree's sockets: the inputs, then the outputs.
pub(crate) fn interface_properties(data: &IdData, tree: &bNodeTree) -> Vec<Ptr> {
    fn walk(data: &IdData, panel: &dna::bNodeTreeInterfacePanel, out: &mut [Vec<Ptr>; 2], depth: usize) {
        if depth > 64 {
            return;
        }
        for item in data.array::<Ptr>(panel.items_array, panel.items_num) {
            if let Some(socket) = data.one::<dna::bNodeTreeInterfaceSocket>(*item) {
                let [inputs, outputs] = &mut *out;
                if socket.flag & NODE_INTERFACE_SOCKET_INPUT != 0 {
                    inputs.push(socket.properties);
                }
                if socket.flag & NODE_INTERFACE_SOCKET_OUTPUT != 0 {
                    outputs.push(socket.properties);
                }
            } else if let Some(panel) = data.one::<dna::bNodeTreeInterfacePanel>(*item) {
                walk(data, panel, out, depth + 1);
            }
        }
    }
    let mut out = [Vec::new(), Vec::new()];
    walk(data, &tree.tree_interface.root_panel, &mut out, 0);
    let mut all = out.concat();
    all.retain(|p| !p.is_null());
    all
}

/// The parents of a mask's points.
pub(crate) fn mask_parents(data: &IdData) -> Vec<dna::MaskParent> {
    let Some(mask) = data.own::<dna::Mask>() else { return Vec::new() };
    let mut out = Vec::new();
    for (_, layer) in data.list::<dna::MaskLayer>(mask.masklayers) {
        for (_, spline) in data.list::<dna::MaskSpline>(layer.splines) {
            let points = data.structs::<dna::MaskSplinePoint>(spline.points, spline.tot_point);
            out.extend(points.iter().map(|p| p.parent).filter(|p| !p.id.is_null()));
        }
    }
    out
}

/// `BKE_mask_is_animated`.
pub(crate) fn mask_is_animated(data: &IdData) -> bool {
    let Some(mask) = data.own::<dna::Mask>() else { return false };
    data.list::<dna::MaskLayer>(mask.masklayers).any(|(_, l)| !l.splines_shapes.first_.is_null())
}

pub(crate) fn rigidbody_world(main: &Main, scene: IdRef) -> Option<&dna::RigidBodyWorld> {
    let data = &main.id(scene)?.data;
    data.one(data.own::<dna::Scene>()?.rigidbody_world)
}

pub(crate) fn rigidbody_object(main: &Main, ob: IdRef) -> Option<&dna::RigidBodyOb> {
    let data = &main.id(ob)?.data;
    data.one(data.own::<dna::Object>()?.rigidbody_object)
}

/// `rigidbody_object_depends_on_evaluated_geometry`.
pub(crate) fn rigidbody_depends_on_geometry(body: Option<&dna::RigidBodyOb>) -> bool {
    body.is_some_and(|b| {
        matches!(i32::from(b.shape), RB_SHAPE_CONVEXH | RB_SHAPE_TRIMESH) && i32::from(b.mesh_source) != RBO_MESH_BASE
    })
}

/// A point cache of an object (`PTCacheID`), as far as relations ask.
pub(crate) struct PointCache {
    /// `PTCACHE_TYPE_RIGIDBODY`.
    pub is_rigidbody: bool,
    /// The modifier it belongs to, by its place in the stack.
    pub modifier: Option<usize>,
}

/// `BKE_ptcache_foreach_object_cache`, without those of instanced collections.
pub(crate) fn point_caches(main: &Main, scene: Option<IdRef>, id: IdRef) -> Vec<PointCache> {
    let mut out = Vec::new();
    let Some((data, ob)) = main.id(id).and_then(|id| Some((&id.data, id.data.own::<dna::Object>()?))) else {
        return out;
    };
    let of = |modifier| PointCache { is_rigidbody: false, modifier };
    if !ob.soft.is_null() {
        out.push(of(None));
    }
    for (_, psys) in data.list::<dna::ParticleSystem>(ob.particlesystem) {
        let Some(part) = main.find(psys.part).and_then(|p| main.own::<dna::ParticleSettings>(p)) else { continue };
        let is_still = matches!(i32::from(part.phystype), PART_PHYS_NO | PART_PHYS_KEYED);
        if !is_still && i32::from(part.r#type) != PART_FLUID {
            out.push(of(None));
        }
    }
    for (i, (at, md)) in data.list::<ModifierData>(ob.modifiers).enumerate() {
        match md.r#type {
            eModifierType_Cloth => out.push(of(Some(i))),
            eModifierType_Fluid => {
                if data.one::<dna::FluidModifierData>(at).is_some_and(|f| f.r#type & MOD_FLUID_TYPE_DOMAIN != 0) {
                    out.push(of(Some(i)));
                }
            }
            eModifierType_DynamicPaint => {
                let canvas = data
                    .one::<dna::DynamicPaintModifierData>(at)
                    .and_then(|p| data.one::<dna::DynamicPaintCanvasSettings>(p.canvas));
                if let Some(canvas) = canvas {
                    out.extend(data.list::<dna::DynamicPaintSurface>(canvas.surfaces).map(|_| of(Some(i))));
                }
            }
            _ => {}
        }
    }
    if !ob.rigidbody_object.is_null() && scene.is_some_and(|s| rigidbody_world(main, s).is_some()) {
        out.push(PointCache { is_rigidbody: true, modifier: None });
    }
    out
}

/// `BKE_ptcache_object_has`.
pub(crate) fn has_point_cache(main: &Main, scene: Option<IdRef>, id: IdRef) -> bool {
    !point_caches(main, scene, id).is_empty()
}

/// `BKE_image_is_animated`.
pub(crate) fn image_is_animated(main: &Main, image: Ptr) -> bool {
    let image = main.find(image).and_then(|i| main.own::<dna::Image>(i));
    image.is_some_and(|i| matches!(i32::from(i.source), IMA_SRC_SEQUENCE | IMA_SRC_MOVIE))
}

/// `NTREE_RUNTIME_FLAG_HAS_IMAGE_ANIMATION`: a shader tree, or a group in it, has an image that
/// changes with time.
fn ntree_has_image_animation(main: &Main, tree: IdRef, depth: usize) -> bool {
    let Some((data, t)) = main.id(tree).and_then(|id| Some((&id.data, id.data.own::<bNodeTree>()?))) else {
        return false;
    };
    depth < 64
        && data.list::<bNode>(t.nodes).any(|(_, n)| {
            if is_group_node(n) {
                return main.find(n.id).is_some_and(|g| ntree_has_image_animation(main, g, depth + 1));
            }
            t.r#type == NTREE_SHADER
                && matches!(n.type_legacy, SH_NODE_TEX_IMAGE | SH_NODE_TEX_ENVIRONMENT)
                && image_is_animated(main, n.id)
        })
}

/// Whether an ID has images that change with time, as `build_animation_images` asks: materials and
/// worlds for what their node trees use, others for their own (`BKE_image_user_id_has_animation`).
pub(crate) fn has_image_animation(main: &Main, id: IdRef) -> bool {
    let Some(data) = main.id(id).map(|id| &id.data) else { return false };
    let tree = |ptr: Ptr| main.find(ptr).is_some_and(|t| ntree_has_image_animation(main, t, 0));
    match &data.code {
        b"MA" => data.own::<dna::Material>().is_some_and(|m| tree(m.nodetree)),
        b"WO" => data.own::<dna::World>().is_some_and(|w| tree(w.nodetree)),
        _ => image_user_id_has_animation(main, data),
    }
}

/// `BKE_image_user_id_has_animation`.
pub(crate) fn image_user_id_has_animation(main: &Main, data: &IdData) -> bool {
    match &data.code {
        b"OB" => data
            .own::<dna::Object>()
            .is_some_and(|o| i32::from(o.empty_drawtype) == OB_EMPTY_IMAGE && image_is_animated(main, o.data)),
        b"TE" => {
            data.own::<dna::Tex>().is_some_and(|t| i32::from(t.r#type) == TEX_IMAGE && image_is_animated(main, t.ima))
        }
        b"CA" => data
            .own::<dna::Camera>()
            .is_some_and(|c| data.list::<dna::CameraBGImage>(c.bg_images).any(|(_, b)| image_is_animated(main, b.ima))),
        b"NT" => data.own::<bNodeTree>().is_some_and(|t| {
            data.list::<bNode>(t.nodes).any(|(_, n)| {
                let uses_image = match t.r#type {
                    NTREE_SHADER => matches!(n.type_legacy, SH_NODE_TEX_IMAGE | SH_NODE_TEX_ENVIRONMENT),
                    NTREE_TEXTURE => n.type_legacy == TEX_NODE_IMAGE,
                    NTREE_COMPOSIT => {
                        n.type_legacy == CMP_NODE_IMAGE || (n.type_legacy == CMP_NODE_CRYPTOMATTE && n.custom1 == 1)
                    }
                    _ => false,
                };
                uses_image && image_is_animated(main, n.id)
            })
        }),
        _ => false,
    }
}

/// `BKE_texture_dependsOnTime`.
pub(crate) fn texture_depends_on_time(main: &Main, tex: Ptr) -> bool {
    let Some(tex) = main.find(tex).and_then(|t| main.own::<dna::Tex>(t)) else { return false };
    image_is_animated(main, tex.ima) || !tex.adt.is_null() || i32::from(tex.r#type) == TEX_NOISE
}

/// `BLI_string_split_name_number`: `"Ball.003"` is `"Ball"` and 3.
fn split_name_number(name: &str) -> (&str, i32) {
    if let Some((left, number)) = name.rsplit_once('.')
        && !number.is_empty()
        && number.bytes().all(|c| c.is_ascii_digit())
    {
        return (left, number.parse().unwrap_or(0));
    }
    (name, 0)
}

/// `BKE_mball_basis_find`: the metaball of the same family with the lowest number, which has the
/// geometry of all of them.
pub(crate) fn mball_basis_find(main: &Main, scene: IdRef, ob: IdRef) -> IdRef {
    let name_of = |id: IdRef| main.id(id).map_or("", |id| id.name.get(2..).unwrap_or(""));
    let (basis_name, mut basis_nr) = split_name_number(name_of(ob));
    let mut basis = ob;
    for (at, _) in blenkernel::layer::view_layers(main, scene) {
        for base in &main.layer_bases(scene, at).bases {
            if base.object == ob || main.own::<dna::Object>(base.object).is_none_or(|o| i32::from(o.r#type) != OB_MBALL)
            {
                continue;
            }
            let (name, nr) = split_name_number(name_of(base.object));
            if name == basis_name && nr < basis_nr {
                (basis, basis_nr) = (base.object, nr);
            }
        }
    }
    basis
}

/// `is_metaball_object_operation`, `is_modifier_subframe_operation`: objects that can't be evaluated
/// beside others, as metaballs look at all of their family and some simulations evaluate other objects.
pub(crate) fn is_single_threaded(main: &Main, id: IdRef) -> bool {
    let Some((data, ob)) = main.id(id).and_then(|id| Some((&id.data, id.data.own::<dna::Object>()?))) else {
        return false;
    };
    i32::from(ob.r#type) == OB_MBALL
        || data.list::<ModifierData>(ob.modifiers).any(|(at, md)| match md.r#type {
            eModifierType_Fluid => {
                data.one::<dna::FluidModifierData>(at).is_some_and(|f| f.r#type == MOD_FLUID_TYPE_DOMAIN)
            }
            eModifierType_DynamicPaint => {
                data.one::<dna::DynamicPaintModifierData>(at).is_some_and(|p| p.r#type == MOD_DYNAMICPAINT_TYPE_CANVAS)
            }
            _ => false,
        })
}

/// A name in a `char` array of some struct, owned.
pub(crate) fn name(chars: &[u8]) -> String {
    str_of(chars).into_owned()
}
