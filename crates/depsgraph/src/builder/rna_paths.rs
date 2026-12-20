// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Properties by their paths, through RNA (`RNA_path_resolve_full`), with what the graph asks of their
//! types.

use crate::parts::{RnaPointer, RnaProp, RnaType};
use crate::rna_data::MainData;
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::{OB_FONT, OB_SURF};
use dna::Ptr;
use makesrna::blender_rna;
use rna::{BlenderRna, Data, PROP_BOOLEAN, PROP_ENUM, PROP_FORCE_GEOMETRY_EVAL, PointerRna, PropRef, Rna, StructId};
use std::sync::LazyLock;

/// What the graph takes the structs of RNA for, by their numbers.
static KINDS: LazyLock<Vec<RnaType>> = LazyLock::new(|| {
    let brna = blender_rna();
    (0..brna.structs.len() as u32).map(|i| kind_of(brna, StructId(i))).collect()
});

/// The types told apart by `RNANodeQuery::construct_node_identifier`, in its order.
fn kind_of(brna: &BlenderRna, srna: StructId) -> RnaType {
    let name = &*brna.srna(srna).identifier;
    let exact = match name {
        "PoseBone" => RnaType::PoseBone,
        "Bone" => RnaType::Bone,
        "ConstraintTarget" | "ConstraintTargetBone" => RnaType::ConstraintTarget,
        "Object" => RnaType::Object,
        "ShapeKey" => RnaType::ShapeKey,
        "Key" => RnaType::Key,
        "Scene" => RnaType::Scene,
        "ViewLayer" => RnaType::ViewLayer,
        "StripTransform" | "StripCrop" | "StripColorBalanceData" => RnaType::Strip,
        "Curve" | "TextCurve" | "BezierSplinePoint" | "SplinePoint" | "MeshVertex" | "MeshEdge" | "MeshLoop"
        | "MeshPolygon" => RnaType::GeometryElement,
        _ => RnaType::Other,
    };
    if exact != RnaType::Other {
        return exact;
    }
    const BASES: [(&str, RnaType); 18] = [
        ("Constraint", RnaType::Constraint),
        ("NodesModifier", RnaType::NodesModifier),
        ("Modifier", RnaType::Modifier),
        ("Mesh", RnaType::GeometryPart),
        ("Spline", RnaType::GeometryPart),
        ("TextBox", RnaType::GeometryPart),
        ("AnnotationLayer", RnaType::GeometryPart),
        ("LatticePoint", RnaType::GeometryPart),
        ("MeshUVLoop", RnaType::GeometryPart),
        ("MeshLoopColor", RnaType::GeometryPart),
        ("VertexGroupElement", RnaType::GeometryPart),
        ("ShaderFx", RnaType::GeometryPart),
        ("Strip", RnaType::Strip),
        ("StripModifier", RnaType::Strip),
        ("NodeSocket", RnaType::NodeSocket),
        ("ShaderNode", RnaType::ShaderNode),
        ("ImageUser", RnaType::ImageUser),
        ("SceneCompositorEffect", RnaType::SceneCompositorEffect),
    ];
    let is_a = |base: &str| brna.struct_find(base).is_some_and(|b| brna.struct_is_a(srna, b));
    BASES.iter().find(|(base, _)| is_a(base)).map_or(RnaType::Other, |(_, kind)| *kind)
}

/// `RNA_id_pointer_create`: the struct an ID is in RNA.
#[must_use]
pub fn rna_id_pointer(main: &Main, id: IdRef) -> Option<RnaPointer> {
    let data = &main.id(id)?.data;
    let code: &[u8] = &data.code;
    // `rna_Curve_refine`.
    let name = match data.own::<dna::Curve>().map(|cu| i32::from(cu.ob_type)) {
        Some(OB_FONT) => "TextCurve",
        Some(OB_SURF) => "SurfaceCurve",
        _ => rna::rna_id_type_name(code)?,
    };
    let kind = blender_rna().struct_find(name).map_or(RnaType::Other, kind);
    Some(RnaPointer { owner: id, data: data.addr, kind })
}

fn kind(srna: StructId) -> RnaType {
    KINDS.get(srna.0 as usize).copied().unwrap_or(RnaType::Other)
}

/// RNA's pointer to the start of a path: an ID, or a view layer of a scene.
pub(crate) fn pointer_rna(rna: &Rna<'_>, data: &MainData<'_>, main: &Main, from: &RnaPointer) -> Option<PointerRna> {
    let id = data.data_ptr(from.owner, main.id(from.owner)?.data.addr)?;
    if from.kind == RnaType::ViewLayer {
        let at = data.data_ptr(from.owner, from.data)?;
        return Some(PointerRna::new(Some(id), rna.brna.struct_find("ViewLayer")?, Data::Dna(at)));
    }
    rna.id_pointer_create(id).ok()
}

/// `RNA_path_resolve_full`: the data a path leads to and the property at its end, if there is one.
pub(crate) fn resolve(main: &Main, from: &RnaPointer, path: &str) -> Option<(RnaPointer, Option<RnaProp>)> {
    let data = MainData::new(main, None);
    let rna = Rna::new(blender_rna(), &data);
    let start = pointer_rna(&rna, &data, main, from)?;
    let found = match rna.path_resolve(&start, path) {
        Ok(found) => found?,
        Err(e) => {
            log::debug!("the path {path}: {e}");
            return None;
        }
    };
    let Data::Dna(at) = found.ptr.data else { return None };
    let (in_id, place) = data.place(at)?;
    let owner = found.ptr.owner_id.and_then(|o| data.place(o)).map_or(in_id, |(id, _)| id);
    let mut of = found.ptr.type_.map_or(RnaType::Other, kind);
    if of == RnaType::Other {
        // `RNA_struct_search_closest_ancestor_by_type`.
        let is_effect = |t: StructId| kind(t) == RnaType::SceneCompositorEffect;
        if found.ptr.ancestors.iter().any(|a| is_effect(a.type_)) {
            of = RnaType::SceneCompositorEffect;
        }
    }
    let prop = match found.prop {
        None => None,
        Some(PropRef::Id(p)) => {
            let property = rna.main().ok()?.dna::<dna::IDProperty>(p).ok()?;
            Some(RnaProp {
                identifier: dna::str_of(&property.name).into_owned(),
                is_idprop: true,
                force_geometry_eval: false,
                is_array: i32::from(property.r#type) == blenkernel::dna_enums::IDP_ARRAY,
                is_bits: false,
            })
        }
        Some(PropRef::Rna(p)) => {
            let p = rna.brna.prop(p);
            Some(RnaProp {
                identifier: p.identifier.to_string(),
                is_idprop: false,
                force_geometry_eval: p.flag & PROP_FORCE_GEOMETRY_EVAL != 0,
                is_array: p.arraydimension > 0 || p.funcs.getlength.is_some(),
                is_bits: matches!(p.type_, PROP_BOOLEAN | PROP_ENUM),
            })
        }
    };
    Some((RnaPointer { owner, data: Ptr(place.block.0 + u64::from(place.offset)), kind: of }, prop))
}
