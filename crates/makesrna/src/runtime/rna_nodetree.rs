// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_node_socket.cc and rna_nodetree.cc (v5.3.1), the
// RNA_RUNTIME halves, and what they use of source/blender/blenkernel/intern/node.cc: what DNA and the
// registered types tell. What sockets declare and infer waits for the nodes themselves.

//! Nodes and their sockets.

use super::rna_screen::links;
use crate::consts::{self, SELECT};
use crate::define::node_ui_text::NODE_KINDS;
use dna::{bNode, bNodeLink, bNodeSocket, bNodeTree, bNodeTreeInterface, str_of};
use rna::{
    Data, EnumPropertyItem, Func, PointerRna, PropId, Registry, Res, Rna, RnaError, StructRna, item, str_escape,
};
use std::borrow::Cow;
use std::mem::offset_of;

/// `bke::node_find_node`: the node a socket is one of.
fn socket_node(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let Data::Dna(socket) = p.data else { return Err(RnaError::NoData) };
    let tree = p.owner_id.ok_or(RnaError::NoData)?;
    for node in links(r, tree.offset(offset_of!(bNodeTree, nodes)))? {
        for list in [offset_of!(bNode, inputs), offset_of!(bNode, outputs)] {
            if links(r, node.offset(list))?.contains(&socket) {
                return r.pointer_create(p.owner_id, super::of_name(r, "Node")?, Data::Dna(node));
            }
        }
    }
    Err(RnaError::NoData)
}

/// `rna_NodeSocket_path`: the socket by its number in its node.
fn socket_path(r: &Rna, p: &PointerRna) -> Res<Option<String>> {
    let node = socket_node(r, p)?.dna()?;
    let is_input = i32::from(r.dna::<bNodeSocket>(p)?.in_out) == consts::SOCK_IN;
    let list = if is_input { offset_of!(bNode, inputs) } else { offset_of!(bNode, outputs) };
    let at = p.dna()?;
    let index = links(r, node.offset(list))?.iter().position(|s| *s == at).ok_or(RnaError::NoData)?;
    let name = str_escape(&str_of(&r.main()?.dna::<bNode>(node)?.name));
    Ok(Some(format!("nodes[\"{name}\"].{}[{index}]", if is_input { "inputs" } else { "outputs" })))
}

/// `rna_Node_location_get`: where the node is, seen from the frame it is in.
fn node_location(r: &Rna, p: &PointerRna, v: &mut [f32]) -> Res<()> {
    let main = r.main()?;
    let node: &bNode = r.dna(p)?;
    let parent = main.follow(p.dna()?.offset(offset_of!(bNode, parent)))?;
    let offset = match parent {
        Some(parent) => main.dna::<bNode>(parent)?.location,
        None => [0.0; 2],
    };
    for ((v, l), o) in v.iter_mut().zip(node.location).zip(offset) {
        *v = l - o;
    }
    Ok(())
}

/// The struct of the node's type.
fn node_struct<'a>(r: &'a Rna, p: &PointerRna) -> Res<&'a StructRna> {
    Ok(r.brna.srna(p.type_.ok_or(RnaError::NoData)?))
}

fn idname(chars: &[u8]) -> Vec<u8> {
    str_of(chars).into_owned().into_bytes()
}

/// Whether a link starts or ends at the socket (`bNodeSocket::is_directly_linked`).
fn is_linked(r: &Rna, p: &PointerRna) -> Res<bool> {
    let (main, socket) = (r.main()?, p.dna()?);
    for link in links(r, p.owner_id.ok_or(RnaError::NoData)?.offset(offset_of!(bNodeTree, links)))? {
        for end in [offset_of!(bNodeLink, fromsock), offset_of!(bNodeLink, tosock)] {
            if main.follow(link.offset(end))? == Some(socket) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// `node_socket_link_limit`: that of the socket's type when the program registered it.
fn link_limit(r: &Rna, p: &PointerRna) -> Res<i32> {
    let socket: &bNodeSocket = r.dna(p)?;
    if socket.flag as i32 & consts::SOCK_MULTI_INPUT != 0 {
        return Ok(4095);
    }
    Ok(match (str_of(&socket.idname).as_ref(), i32::from(socket.in_out)) {
        (_, consts::SOCK_OUT) | ("NodeSocketVirtual", _) => 0xFFF,
        _ => 1,
    })
}

/// `node_static_socket_label`.
fn socket_type_label(type_: i32) -> &'static str {
    match type_ {
        consts::SOCK_FLOAT => "Float",
        consts::SOCK_INT => "Integer",
        consts::SOCK_BOOLEAN => "Boolean",
        consts::SOCK_ROTATION => "Rotation",
        consts::SOCK_MATRIX => "Matrix",
        consts::SOCK_VECTOR => "Vector",
        consts::SOCK_RGBA => "Color",
        consts::SOCK_STRING => "String",
        consts::SOCK_SHADER => "Shader",
        consts::SOCK_OBJECT => "Object",
        consts::SOCK_IMAGE => "Image",
        consts::SOCK_GEOMETRY => "Geometry",
        consts::SOCK_COLLECTION => "Collection",
        consts::SOCK_TEXTURE => "Texture",
        consts::SOCK_MATERIAL => "Material",
        consts::SOCK_FONT => "Font",
        consts::SOCK_SCENE => "Scene",
        consts::SOCK_TEXT_ID => "Text",
        consts::SOCK_MASK => "Mask",
        consts::SOCK_SOUND => "Sound",
        consts::SOCK_MENU => "Menu",
        consts::SOCK_BUNDLE => "Bundle",
        consts::SOCK_CLOSURE => "Closure",
        consts::SOCK_INT_VECTOR => "Integer Vector",
        _ => "",
    }
}

/// The `label_fn` of the sockets that have one in their node's declaration.
fn declared_label(r: &Rna, node: &PointerRna, socket: &bNodeSocket) -> Res<Option<&'static str>> {
    use consts::*;
    let n: &bNode = r.dna(node)?;
    let (kind, identifier) = (str_of(&n.idname), str_of(&socket.identifier));
    let storage = || {
        let at = node.dna()?.offset(offset_of!(bNode, storage));
        r.main()?.follow(at)?.ok_or(RnaError::NoData)
    };
    let (operation, input) = (i32::from(n.custom1), i32::from(socket.in_out) == SOCK_IN);
    Ok(Some(match (&*kind, &*identifier) {
        ("ShaderNodeMath", "Value") if input => match operation {
            NODE_MATH_POWER => "Base",
            NODE_MATH_DEGREES => "Radians",
            NODE_MATH_RADIANS => "Degrees",
            _ => "Value",
        },
        ("ShaderNodeMath", "Value_001") => match operation {
            NODE_MATH_WRAP => "Max",
            NODE_MATH_MULTIPLY_ADD => "Multiplier",
            NODE_MATH_LESS_THAN | NODE_MATH_GREATER_THAN => "Threshold",
            NODE_MATH_PINGPONG => "Scale",
            NODE_MATH_SNAP => "Increment",
            NODE_MATH_POWER => "Exponent",
            NODE_MATH_LOGARITHM => "Base",
            _ => "Value",
        },
        ("ShaderNodeMath", "Value_002") => match operation {
            NODE_MATH_WRAP => "Min",
            NODE_MATH_MULTIPLY_ADD => "Addend",
            NODE_MATH_COMPARE => "Epsilon",
            NODE_MATH_SMOOTH_MAX | NODE_MATH_SMOOTH_MIN => "Distance",
            _ => "Value",
        },
        ("FunctionNodeIntegerMath", "Value") if input => {
            if operation == NODE_INTEGER_MATH_POWER {
                "Base"
            } else {
                "Value"
            }
        }
        ("FunctionNodeIntegerMath", "Value_001") => match operation {
            NODE_INTEGER_MATH_MULTIPLY_ADD => "Multiplier",
            NODE_INTEGER_MATH_POWER => "Exponent",
            _ => "Value",
        },
        ("FunctionNodeIntegerMath", "Value_002") => {
            if operation == NODE_INTEGER_MATH_MULTIPLY_ADD {
                "Addend"
            } else {
                "Value"
            }
        }
        ("GeometryNodeMeshLine", "Offset") => {
            let line: &dna::NodeGeometryMeshLine = r.main()?.dna(storage()?)?;
            if i32::from(line.mode) == GEO_NODE_MESH_LINE_MODE_END_POINTS { "End Location" } else { "Offset" }
        }
        (
            "ShaderNodeCombineColor"
            | "ShaderNodeSeparateColor"
            | "FunctionNodeCombineColor"
            | "FunctionNodeSeparateColor",
            color @ ("Red" | "Green" | "Blue"),
        ) => {
            let mode = i32::from(r.main()?.dna::<dna::NodeCombSepColor>(storage()?)?.mode);
            match (color, mode) {
                ("Red", NODE_COMBSEP_COLOR_HSL | NODE_COMBSEP_COLOR_HSV) => "Hue",
                ("Red", _) => "Red",
                ("Green", NODE_COMBSEP_COLOR_HSL | NODE_COMBSEP_COLOR_HSV) => "Saturation",
                ("Green", _) => "Green",
                (_, NODE_COMBSEP_COLOR_HSL) => "Lightness",
                (_, NODE_COMBSEP_COLOR_HSV) => "Value",
                _ => "Blue",
            }
        }
        ("CompositorNodeCombineColor" | "CompositorNodeSeparateColor", color @ ("Red" | "Green" | "Blue")) => {
            let mode = i32::from(r.main()?.dna::<dna::NodeCMPCombSepColor>(storage()?)?.mode);
            match (color, mode) {
                ("Red", CMP_NODE_COMBSEP_COLOR_HSV | CMP_NODE_COMBSEP_COLOR_HSL) => "Hue",
                ("Red", CMP_NODE_COMBSEP_COLOR_YCC | CMP_NODE_COMBSEP_COLOR_YUV) => "Y",
                ("Red", _) => "Red",
                ("Green", CMP_NODE_COMBSEP_COLOR_HSV | CMP_NODE_COMBSEP_COLOR_HSL) => "Saturation",
                ("Green", CMP_NODE_COMBSEP_COLOR_YCC) => "Cb",
                ("Green", CMP_NODE_COMBSEP_COLOR_YUV) => "U",
                ("Green", _) => "Green",
                (_, CMP_NODE_COMBSEP_COLOR_HSV) => "Value",
                (_, CMP_NODE_COMBSEP_COLOR_HSL) => "Lightness",
                (_, CMP_NODE_COMBSEP_COLOR_YCC) => "Cr",
                (_, CMP_NODE_COMBSEP_COLOR_YUV) => "V",
                _ => "Blue",
            }
        }
        _ => return Ok(None),
    }))
}

/// `bke::node_socket_label`. A declared socket's own label doesn't count, only its declaration's. The
/// nodes of textures are made from templates instead (but for groups), and a type that isn't there
/// declares nothing.
fn socket_label(r: &Rna, p: &PointerRna) -> Res<Vec<u8>> {
    let socket: &bNodeSocket = r.dna(p)?;
    let node = socket_node(r, p)?;
    let kind = str_of(&r.dna::<bNode>(&node)?.idname);
    let declared =
        kind == "TextureNodeGroup" || !kind.starts_with("TextureNode") && NODE_KINDS.iter().any(|k| k.0 == kind);
    if !declared {
        return Ok(idname(if socket.label[0] != 0 { &socket.label } else { &socket.name }));
    }
    Ok(match declared_label(r, &node, socket)? {
        Some(label) => label.into(),
        None => idname(&socket.name),
    })
}

/// What a node type was registered with: its legacy name and class.
fn node_kind(r: &Rna, p: &PointerRna) -> Res<(&'static str, Option<i32>)> {
    let idname = str_of(&r.dna::<bNode>(p)?.idname);
    let kind = NODE_KINDS
        .iter()
        .find(|k| k.0 == idname)
        .ok_or_else(|| RnaError::NotPorted(format!("type {idname}").into()))?;
    Ok((kind.1, kind.2))
}

/// `rna_node_type_get`.
fn node_type(r: &Rna, p: &PointerRna) -> Res<Vec<u8>> {
    let (name, _) = node_kind(r, p)?;
    Ok(if name.is_empty() { idname(&r.dna::<bNode>(p)?.idname) } else { name.into() })
}

/// `node_color_tag`.
fn node_color_tag(r: &Rna, p: &PointerRna) -> Res<i32> {
    use consts::bke::NodeColorTag as Tag;
    Ok(match node_kind(r, p)?.1.ok_or_else(|| RnaError::NotPorted("bNodeType::ui_class".into()))? {
        consts::NODE_CLASS_INPUT => Tag::Input,
        consts::NODE_CLASS_OUTPUT => Tag::Output,
        consts::NODE_CLASS_OP_COLOR => Tag::Color,
        consts::NODE_CLASS_OP_VECTOR => Tag::Vector,
        consts::NODE_CLASS_OP_FILTER => Tag::Filter,
        consts::NODE_CLASS_CONVERTER => Tag::Converter,
        consts::NODE_CLASS_MATTE => Tag::Matte,
        consts::NODE_CLASS_DISTORT => Tag::Distort,
        consts::NODE_CLASS_PATTERN => Tag::Pattern,
        consts::NODE_CLASS_TEXTURE => Tag::Texture,
        consts::NODE_CLASS_SCRIPT => Tag::Script,
        consts::NODE_CLASS_INTERFACE => Tag::Interface,
        consts::NODE_CLASS_SHADER => Tag::Shader,
        consts::NODE_CLASS_GEOMETRY => Tag::Geometry,
        consts::NODE_CLASS_ATTRIBUTE => Tag::Attribute,
        consts::NODE_CLASS_GROUP => Tag::Group,
        _ => Tag::None,
    })
}

/// The name and description of the node trees the program registers (`register_node_tree_type_*`).
static TREE_TYPES: &[(&str, &str, &str)] = &[
    ("CompositorNodeTree", "Compositor", "Create effects and post-process renders, images, and the 3D Viewport"),
    ("GeometryNodeTree", "Geometry Node Editor", "Advanced geometry editing and tools creation using nodes"),
    ("ShaderNodeTree", "Shader Editor", "Edit materials, lights, and world shading using nodes"),
    ("TextureNodeTree", "Texture Node Editor", "Edit textures using nodes"),
];

/// The kinds of node trees as a menu, in the order they are registered in
/// (`RNA_enum_node_tree_types_itemf_impl`).
pub(super) static TREE_ITEMS: &[EnumPropertyItem] = &[
    item(
        0,
        "GeometryNodeTree",
        consts::ICON_GEOMETRY_NODES,
        "Geometry Node Editor",
        "Advanced geometry editing and tools creation using nodes",
    ),
    item(
        1,
        "CompositorNodeTree",
        consts::ICON_NODE_COMPOSITING,
        "Compositor",
        "Create effects and post-process renders, images, and the 3D Viewport",
    ),
    item(
        2,
        "ShaderNodeTree",
        consts::ICON_NODE_MATERIAL,
        "Shader Editor",
        "Edit materials, lights, and world shading using nodes",
    ),
    item(3, "TextureNodeTree", consts::ICON_NODE_TEXTURE, "Texture Node Editor", "Edit textures using nodes"),
];

/// `rna_node_tree_idname_to_enum`.
pub(super) fn tree_number(idname: &[u8]) -> i32 {
    let idname = str_of(idname);
    TREE_ITEMS.iter().find(|i| i.identifier == idname).map_or(-1, |i| i.value)
}

/// `find_socket_by_key`: by identifier, but for the nodes whose identifiers are no names, or by
/// name.
fn socket_named(r: &Rna, p: &PointerRna, list: usize, key: &str) -> Res<Option<PointerRna>> {
    let main = r.main()?;
    let sockets = links(r, p.dna()?.offset(list))?;
    let idname = str_of(&r.dna::<bNode>(p)?.idname);
    let by_identifier = !matches!(&*idname, "ShaderNodeMix" | "ShaderNodeMapRange");
    for identifier in [true, false] {
        for &at in sockets.iter().filter(|_| by_identifier || !identifier) {
            let s: &bNodeSocket = main.dna(at)?;
            let name = if identifier { str_of(&s.identifier) } else { str_of(&s.name) };
            if s.flag as i32 & consts::SOCK_UNAVAIL == 0 && name == key {
                return r.pointer_create_with_parent(p, super::of_name(r, "NodeSocket")?, Data::Dna(at)).map(Some);
            }
        }
    }
    Ok(None)
}

fn tree_type(r: &Rna, p: &PointerRna) -> Res<&'static (&'static str, &'static str, &'static str)> {
    let idname = str_of(&r.dna::<bNodeTree>(p)?.idname);
    TREE_TYPES.iter().find(|t| t.0 == idname).ok_or_else(|| RnaError::NotPorted(format!("type {idname}").into()))
}

/// `rna_NodeTree_color_tag_itemf`: the tags a tree of its type may have.
fn tree_color_tags(r: &Rna, p: &PointerRna, _: PropId) -> Res<Cow<'static, [EnumPropertyItem]>> {
    use consts::bke::NodeColorTag as Tag;
    let type_ = r.id::<bNodeTree>(p)?.r#type;
    let may_have = |i: &&EnumPropertyItem| match i.value {
        Tag::Attribute | Tag::Geometry => type_ == consts::NTREE_GEOMETRY,
        Tag::Shader | Tag::Script => type_ == consts::NTREE_SHADER,
        Tag::Distort | Tag::Filter | Tag::Matte => type_ == consts::NTREE_COMPOSIT,
        Tag::Pattern | Tag::Interface | Tag::Group => false,
        _ => true,
    };
    let items = crate::define::rna_nodetree::rna_enum_node_color_tag_items;
    Ok(Cow::Owned(items.iter().filter(may_have).cloned().collect()))
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_NodeInputs_lookup_string",
        Func::CollectionLookupString(|r, p, key| socket_named(r, p, offset_of!(bNode, inputs), key)),
    ),
    (
        "rna_NodeOutputs_lookup_string",
        Func::CollectionLookupString(|r, p, key| socket_named(r, p, offset_of!(bNode, outputs), key)),
    ),
    ("rna_SpaceNodeEditor_tree_type_itemf", Func::EnumItems(|_, _, _| Ok(Cow::Borrowed(TREE_ITEMS)))),
    (
        "rna_SpaceNodeEditor_tree_type_get",
        Func::EnumGet(|r, p| Ok(tree_number(&r.dna::<dna::SpaceNode>(p)?.tree_idname))),
    ),
    ("rna_NodeSocket_path", Func::StructPath(socket_path)),
    ("rna_NodeSocket_is_linked_get", Func::BoolGet(is_linked)),
    ("rna_NodeSocket_link_limit_get", Func::IntGet(link_limit)),
    (
        "rna_NodeSocket_bl_label_get",
        Func::StringGet(|r, p| Ok(socket_type_label(i32::from(r.dna::<bNodeSocket>(p)?.r#type)).into())),
    ),
    ("rna_NodeSocket_label_get", Func::StringGet(socket_label)),
    ("rna_node_type_get", Func::StringGet(node_type)),
    ("rna_Node_color_tag_get", Func::EnumGet(node_color_tag)),
    // A node type's name and description are those of its struct.
    ("rna_Node_bl_label_get", Func::StringGet(|r, p| Ok(node_struct(r, p)?.name.as_bytes().to_vec()))),
    ("rna_Node_bl_description_get", Func::StringGet(|r, p| Ok(node_struct(r, p)?.description.as_bytes().to_vec()))),
    ("rna_NodeTree_bl_idname_get", Func::StringGet(|r, p| Ok(idname(&r.dna::<bNodeTree>(p)?.idname)))),
    ("rna_NodeTree_bl_label_get", Func::StringGet(|r, p| Ok(tree_type(r, p)?.1.into()))),
    ("rna_NodeTree_bl_description_get", Func::StringGet(|r, p| Ok(tree_type(r, p)?.2.into()))),
    ("rna_NodeTree_color_tag_itemf", Func::EnumItems(tree_color_tags)),
    (
        "rna_NodeTreeInterface_root_panel_get",
        Func::PointerGet(|r, p| {
            let panel = p.dna()?.offset(offset_of!(bNodeTreeInterface, root_panel));
            r.pointer_create(p.owner_id, super::of_name(r, "NodeTreeInterfacePanel")?, Data::Dna(panel))
        }),
    ),
    ("rna_NodeSocket_select_get", Func::BoolGet(|r, p| Ok(r.dna::<bNodeSocket>(p)?.flag as i32 & SELECT != 0))),
    ("rna_NodeSocket_node_get", Func::PointerGet(socket_node)),
    (
        "rna_NodeSocket_is_output_get",
        Func::BoolGet(|r, p| Ok(i32::from(r.dna::<bNodeSocket>(p)?.in_out) == crate::consts::SOCK_OUT)),
    ),
    ("rna_NodeSocket_bl_idname_get", Func::StringGet(|r, p| Ok(idname(&r.dna::<bNodeSocket>(p)?.idname)))),
    ("rna_Node_bl_idname_get", Func::StringGet(|r, p| Ok(idname(&r.dna::<bNode>(p)?.idname)))),
    ("rna_Node_location_get", Func::FloatArrayGet(node_location)),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
