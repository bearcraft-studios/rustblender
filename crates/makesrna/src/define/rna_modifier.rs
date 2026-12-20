// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_modifier.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_object_modifier_type_items: &[EnumPropertyItem] = &[
    item_opt(0, "", 0, Some("Modify"), None),
    item(eModifierType_GreasePencilWeightProximity, "GREASE_PENCIL_VERTEX_WEIGHT_PROXIMITY", ICON_MOD_VERTEX_WEIGHT, "Vertex Weight Proximity", "Generate vertex weights based on distance to object"),
    item_opt(0, "", 0, Some("Modify"), None),
    item(eModifierType_DataTransfer, "DATA_TRANSFER", ICON_MOD_DATA_TRANSFER, "Data Transfer", "Transfer several types of data (vertex groups, UV maps, vertex colors, custom normals) from one mesh to another"),
    item(eModifierType_MeshCache, "MESH_CACHE", ICON_MOD_MESHDEFORM, "Mesh Cache", "Deform the mesh using an external frame-by-frame vertex transform cache"),
    item(eModifierType_MeshSequenceCache, "MESH_SEQUENCE_CACHE", ICON_MOD_MESHDEFORM, "Mesh Sequence Cache", "Deform the mesh or curve using an external mesh cache in Alembic format"),
    item(eModifierType_NormalEdit, "NORMAL_EDIT", ICON_MOD_NORMALEDIT, "Normal Edit", "Modify the direction of the surface normals"),
    item(eModifierType_WeightedNormal, "WEIGHTED_NORMAL", ICON_MOD_NORMALEDIT, "Weighted Normal", "Modify the direction of the surface normals using a weighting method"),
    item(eModifierType_UVProject, "UV_PROJECT", ICON_MOD_UVPROJECT, "UV Project", "Project the UV map coordinates from the negative Z axis of another object"),
    item(eModifierType_UVWarp, "UV_WARP", ICON_MOD_UVPROJECT, "UV Warp", "Transform the UV map using the difference between two objects"),
    item(eModifierType_WeightVGEdit, "VERTEX_WEIGHT_EDIT", ICON_MOD_VERTEX_WEIGHT, "Vertex Weight Edit", "Modify of the weights of a vertex group"),
    item(eModifierType_WeightVGMix, "VERTEX_WEIGHT_MIX", ICON_MOD_VERTEX_WEIGHT, "Vertex Weight Mix", "Mix the weights of two vertex groups"),
    item(eModifierType_WeightVGProximity, "VERTEX_WEIGHT_PROXIMITY", ICON_MOD_VERTEX_WEIGHT, "Vertex Weight Proximity", "Set the vertex group weights based on the distance to another target object"),
    item(eModifierType_GreasePencilColor, "GREASE_PENCIL_COLOR", ICON_MOD_HUE_SATURATION, "Hue/Saturation", "Change hue/saturation/value of the strokes"),
    item(eModifierType_GreasePencilTint, "GREASE_PENCIL_TINT", ICON_MOD_TINT, "Tint", "Tint the color of the strokes"),
    item(eModifierType_GreasePencilOpacity, "GREASE_PENCIL_OPACITY", ICON_MOD_OPACITY, "Opacity", "Change the opacity of the strokes"),
    item(eModifierType_GreasePencilWeightAngle, "GREASE_PENCIL_VERTEX_WEIGHT_ANGLE", ICON_MOD_VERTEX_WEIGHT, "Vertex Weight Angle", "Generate vertex weights based on stroke angle"),
    item(eModifierType_GreasePencilTime, "GREASE_PENCIL_TIME", ICON_MOD_TIME, "Time Offset", "Offset keyframes"),
    item(eModifierType_GreasePencilTexture, "GREASE_PENCIL_TEXTURE", ICON_MOD_UVPROJECT, "Texture Mapping", "Change stroke UV texture values"),
    item_opt(0, "", 0, Some("Generate"), None),
    item(eModifierType_Array, "ARRAY", ICON_MOD_ARRAY, "Array", "Create copies of the shape with offsets"),
    item(eModifierType_Bevel, "BEVEL", ICON_MOD_BEVEL, "Bevel", "Generate sloped corners by adding geometry to the mesh's edges or vertices"),
    item(eModifierType_Boolean, "BOOLEAN", ICON_MOD_BOOLEAN, "Boolean", "Use another shape to cut, combine or perform a difference operation"),
    item(eModifierType_Build, "BUILD", ICON_MOD_BUILD, "Build", "Cause the faces of the mesh object to appear or disappear one after the other over time"),
    item(eModifierType_Decimate, "DECIMATE", ICON_MOD_DECIM, "Decimate", "Reduce the geometry density"),
    item(eModifierType_EdgeSplit, "EDGE_SPLIT", ICON_MOD_EDGESPLIT, "Edge Split", "Split away joined faces at the edges"),
    item(eModifierType_Nodes, "NODES", ICON_GEOMETRY_NODES, "Geometry Nodes", ""),
    item(eModifierType_Mask, "MASK", ICON_MOD_MASK, "Mask", "Dynamically hide vertices based on a vertex group or armature"),
    item(eModifierType_Mirror, "MIRROR", ICON_MOD_MIRROR, "Mirror", "Mirror along the local X, Y and/or Z axes, over the object origin"),
    item(eModifierType_MeshToVolume, "MESH_TO_VOLUME", ICON_VOLUME_DATA, "Mesh to Volume", ""),
    item(eModifierType_Multires, "MULTIRES", ICON_MOD_MULTIRES, "Multiresolution", "Subdivide the mesh in a way that allows editing the higher subdivision levels"),
    item(eModifierType_Remesh, "REMESH", ICON_MOD_REMESH, "Remesh", "Generate new mesh topology based on the current shape"),
    item(eModifierType_Screw, "SCREW", ICON_MOD_SCREW, "Screw", "Lathe around an axis, treating the input mesh as a profile"),
    item(eModifierType_Skin, "SKIN", ICON_MOD_SKIN, "Skin", "Create a solid shape from vertices and edges, using the vertex radius to define the thickness"),
    item(eModifierType_Solidify, "SOLIDIFY", ICON_MOD_SOLIDIFY, "Solidify", "Make the surface thick"),
    item(eModifierType_Subsurf, "SUBSURF", ICON_MOD_SUBSURF, "Subdivision Surface", "Split the faces into smaller parts, giving it a smoother appearance"),
    item(eModifierType_Triangulate, "TRIANGULATE", ICON_MOD_TRIANGULATE, "Triangulate", "Convert all polygons to triangles"),
    item(eModifierType_VolumeToMesh, "VOLUME_TO_MESH", ICON_VOLUME_DATA, "Volume to Mesh", ""),
    item(eModifierType_Weld, "WELD", ICON_AUTOMERGE_OFF, "Weld", "Find groups of vertices closer than dist and merge them together"),
    item(eModifierType_Wireframe, "WIREFRAME", ICON_MOD_WIREFRAME, "Wireframe", "Convert faces into thickened edges"),
    item(eModifierType_GreasePencilArray, "GREASE_PENCIL_ARRAY", ICON_MOD_ARRAY, "Array", "Duplicate strokes into an array"),
    item(eModifierType_GreasePencilBuild, "GREASE_PENCIL_BUILD", ICON_MOD_BUILD, "Build", "Grease Pencil build modifier"),
    item(eModifierType_GreasePencilLength, "GREASE_PENCIL_LENGTH", ICON_MOD_LENGTH, "Length", "Grease Pencil length modifier"),
    item(eModifierType_GreasePencilLineart, "LINEART", ICON_MOD_LINEART, "Line Art", "Generate Line Art from scene geometries"),
    item(eModifierType_GreasePencilMirror, "GREASE_PENCIL_MIRROR", ICON_MOD_MIRROR, "Mirror", "Duplicate strokes like a mirror"),
    item(eModifierType_GreasePencilMultiply, "GREASE_PENCIL_MULTIPLY", ICON_GP_MULTIFRAME_EDITING, "Multiple Strokes", "Generate multiple strokes around original strokes"),
    item(eModifierType_GreasePencilSimplify, "GREASE_PENCIL_SIMPLIFY", ICON_MOD_SIMPLIFY, "Simplify", "Simplify stroke reducing number of points"),
    item(eModifierType_GreasePencilSubdiv, "GREASE_PENCIL_SUBDIV", ICON_MOD_SUBSURF, "Subdivide", "Grease Pencil subdivide modifier"),
    item(eModifierType_GreasePencilEnvelope, "GREASE_PENCIL_ENVELOPE", ICON_MOD_ENVELOPE, "Envelope", "Create an envelope shape"),
    item(eModifierType_GreasePencilOutline, "GREASE_PENCIL_OUTLINE", ICON_MOD_OUTLINE, "Outline", "Convert stroke to outline"),
    item_opt(0, "", 0, Some("Deform"), None),
    item(eModifierType_Armature, "ARMATURE", ICON_MOD_ARMATURE, "Armature", "Deform the shape using an armature object"),
    item(eModifierType_Cast, "CAST", ICON_MOD_CAST, "Cast", "Shift the shape towards a predefined primitive"),
    item(eModifierType_Curve, "CURVE", ICON_MOD_CURVE, "Curve", "Bend the mesh using a curve object"),
    item(eModifierType_Displace, "DISPLACE", ICON_MOD_DISPLACE, "Displace", "Offset vertices based on a texture"),
    item(eModifierType_Hook, "HOOK", ICON_HOOK, "Hook", "Deform specific points using another object"),
    item(eModifierType_LaplacianDeform, "LAPLACIANDEFORM", ICON_MOD_MESHDEFORM, "Laplacian Deform", "Deform based a series of anchor points"),
    item(eModifierType_Lattice, "LATTICE", ICON_MOD_LATTICE, "Lattice", "Deform using the shape of a lattice object"),
    item(eModifierType_MeshDeform, "MESH_DEFORM", ICON_MOD_MESHDEFORM, "Mesh Deform", "Deform using a different mesh, which acts as a deformation cage"),
    item(eModifierType_Shrinkwrap, "SHRINKWRAP", ICON_MOD_SHRINKWRAP, "Shrinkwrap", "Project the shape onto another object"),
    item(eModifierType_SimpleDeform, "SIMPLE_DEFORM", ICON_MOD_SIMPLEDEFORM, "Simple Deform", "Deform the shape by twisting, bending, tapering or stretching"),
    item(eModifierType_Smooth, "SMOOTH", ICON_MOD_SMOOTH, "Smooth", "Smooth the mesh by flattening the angles between adjacent faces"),
    item(eModifierType_CorrectiveSmooth, "CORRECTIVE_SMOOTH", ICON_MOD_SMOOTH, "Smooth Corrective", "Smooth the mesh while still preserving the volume"),
    item(eModifierType_LaplacianSmooth, "LAPLACIANSMOOTH", ICON_MOD_SMOOTH, "Smooth Laplacian", "Reduce the noise on a mesh surface with minimal changes to its shape"),
    item(eModifierType_SurfaceDeform, "SURFACE_DEFORM", ICON_MOD_MESHDEFORM, "Surface Deform", "Transfer motion from another mesh"),
    item(eModifierType_Warp, "WARP", ICON_MOD_WARP, "Warp", "Warp parts of a mesh to a new location in a very flexible way thanks to 2 specified objects"),
    item(eModifierType_Wave, "WAVE", ICON_MOD_WAVE, "Wave", "Adds a ripple-like motion to an object's geometry"),
    item(eModifierType_VolumeDisplace, "VOLUME_DISPLACE", ICON_VOLUME_DATA, "Volume Displace", "Deform volume based on noise or other vector fields"),
    item(eModifierType_GreasePencilHook, "GREASE_PENCIL_HOOK", ICON_HOOK, "Hook", "Deform stroke points using objects"),
    item(eModifierType_GreasePencilNoise, "GREASE_PENCIL_NOISE", ICON_MOD_NOISE, "Noise", "Generate noise wobble in Grease Pencil strokes"),
    item(eModifierType_GreasePencilOffset, "GREASE_PENCIL_OFFSET", ICON_MOD_OFFSET, "Offset", "Change stroke location, rotation, or scale"),
    item(eModifierType_GreasePencilSmooth, "GREASE_PENCIL_SMOOTH", ICON_SMOOTHCURVE, "Smooth", "Smooth Grease Pencil strokes"),
    item(eModifierType_GreasePencilThickness, "GREASE_PENCIL_THICKNESS", ICON_MOD_THICKNESS, "Thickness", "Change stroke thickness"),
    item(eModifierType_GreasePencilLattice, "GREASE_PENCIL_LATTICE", ICON_MOD_LATTICE, "Lattice", "Deform strokes using a lattice object"),
    item(eModifierType_GreasePencilDash, "GREASE_PENCIL_DASH", ICON_MOD_DASH, "Dot Dash", "Generate dot-dash styled strokes"),
    item(eModifierType_GreasePencilArmature, "GREASE_PENCIL_ARMATURE", ICON_MOD_ARMATURE, "Armature", "Deform stroke points using armature object"),
    item(eModifierType_GreasePencilShrinkwrap, "GREASE_PENCIL_SHRINKWRAP", ICON_MOD_SHRINKWRAP, "Shrinkwrap", "Project the shape onto another object"),
    item_opt(0, "", 0, Some("Physics"), None),
    item(eModifierType_Cloth, "CLOTH", ICON_MOD_CLOTH, "Cloth", "Physic simulation for cloth"),
    item(eModifierType_Collision, "COLLISION", ICON_MOD_PHYSICS, "Collision", "For colliders participating in physics simulation, control which level in the modifier stack is used as the collision surface"),
    item(eModifierType_DynamicPaint, "DYNAMIC_PAINT", ICON_MOD_DYNAMICPAINT, "Dynamic Paint", "Turn objects into paint canvases and brushes, creating color attributes, image sequences, or displacement"),
    item(eModifierType_Explode, "EXPLODE", ICON_MOD_EXPLODE, "Explode", "Break apart the mesh faces and let them follow particles"),
    item(eModifierType_Fluid, "FLUID", ICON_MOD_FLUIDSIM, "Fluid", "Physics simulation for fluids, like water, oil and smoke"),
    item(eModifierType_Ocean, "OCEAN", ICON_MOD_OCEAN, "Ocean", "Generate a moving ocean surface"),
    item(eModifierType_ParticleInstance, "PARTICLE_INSTANCE", ICON_MOD_PARTICLE_INSTANCE, "Particle Instance", "Duplicate mesh at the location of particles"),
    item(eModifierType_ParticleSystem, "PARTICLE_SYSTEM", ICON_MOD_PARTICLES, "Particle System", "Spawn particles from the shape"),
    item(eModifierType_Softbody, "SOFT_BODY", ICON_MOD_SOFT, "Soft Body", "Simulate soft deformable objects"),
    item(eModifierType_Surface, "SURFACE", ICON_MODIFIER, "Surface", ""),
];

pub static rna_enum_modifier_triangulate_quad_method_items: &[EnumPropertyItem] = &[
    item(MOD_TRIANGULATE_QUAD_BEAUTY, "BEAUTY", 0, "Beauty", "Split the quads in nice triangles, slower method"),
    item(MOD_TRIANGULATE_QUAD_FIXED, "FIXED", 0, "Fixed", "Split the quads on the first and third vertices"),
    item(MOD_TRIANGULATE_QUAD_ALTERNATE, "FIXED_ALTERNATE", 0, "Fixed Alternate", "Split the quads on the 2nd and 4th vertices"),
    item(MOD_TRIANGULATE_QUAD_SHORTEDGE, "SHORTEST_DIAGONAL", 0, "Shortest Diagonal", "Split the quads along their shortest diagonal"),
    item(MOD_TRIANGULATE_QUAD_LONGEDGE, "LONGEST_DIAGONAL", 0, "Longest Diagonal", "Split the quads along their longest diagonal"),
];

pub static rna_enum_modifier_triangulate_ngon_method_items: &[EnumPropertyItem] = &[
    item(MOD_TRIANGULATE_NGON_BEAUTY, "BEAUTY", 0, "Beauty", "Arrange the new triangles evenly (slow)"),
    item(MOD_TRIANGULATE_NGON_EARCLIP, "CLIP", 0, "Clip", "Split the polygons with an ear clipping algorithm"),
];

pub static rna_enum_modifier_shrinkwrap_mode_items: &[EnumPropertyItem] = &[
    item(MOD_SHRINKWRAP_ON_SURFACE, "ON_SURFACE", 0, "On Surface", "The point is constrained to the surface of the target object, with distance offset towards the original point location"),
    item(MOD_SHRINKWRAP_INSIDE, "INSIDE", 0, "Inside", "The point is constrained to be inside the target object"),
    item(MOD_SHRINKWRAP_OUTSIDE, "OUTSIDE", 0, "Outside", "The point is constrained to be outside the target object"),
    item(MOD_SHRINKWRAP_OUTSIDE_SURFACE, "OUTSIDE_SURFACE", 0, "Outside Surface", "The point is constrained to the surface of the target object, with distance offset always to the outside, towards or away from the original location"),
    item(MOD_SHRINKWRAP_ABOVE_SURFACE, "ABOVE_SURFACE", 0, "Above Surface", "The point is constrained to the surface of the target object, with distance offset applied exactly along the target normal"),
];

pub static rna_enum_shrinkwrap_type_items: &[EnumPropertyItem] = &[
    item(MOD_SHRINKWRAP_NEAREST_SURFACE, "NEAREST_SURFACEPOINT", 0, "Nearest Surface Point", "Shrink the mesh to the nearest target surface"),
    item(MOD_SHRINKWRAP_PROJECT, "PROJECT", 0, "Project", "Shrink the mesh to the nearest target surface along a given axis"),
    item(MOD_SHRINKWRAP_NEAREST_VERTEX, "NEAREST_VERTEX", 0, "Nearest Vertex", "Shrink the mesh to the nearest target vertex"),
    item(MOD_SHRINKWRAP_TARGET_PROJECT, "TARGET_PROJECT", 0, "Target Normal Project", "Shrink the mesh to the nearest target surface along the interpolated vertex normals of the target"),
];

pub static rna_enum_shrinkwrap_face_cull_items: &[EnumPropertyItem] = &[
    item(0, "OFF", 0, "Off", "No culling"),
    item(MOD_SHRINKWRAP_CULL_TARGET_FRONTFACE, "FRONT", 0, "Front", "No projection when in front of the face"),
    item(MOD_SHRINKWRAP_CULL_TARGET_BACKFACE, "BACK", 0, "Back", "No projection when behind the face"),
];

pub static rna_enum_node_warning_type_items: &[EnumPropertyItem] = &[
    item(nodes::NodeWarningType::Error, "ERROR", ICON_STATUS_ERROR_FILLED, "Error", ""),
    item(nodes::NodeWarningType::Warning, "WARNING", ICON_STATUS_WARNING_FILLED, "Warning", ""),
    item(nodes::NodeWarningType::Info, "INFO", ICON_STATUS_INFO_FILLED, "Info", ""),
];

pub(crate) static modifier_warp_falloff_items: &[EnumPropertyItem] = &[
    item(eWarp_Falloff_None, "NONE", 0, "No Falloff", ""),
    item(eWarp_Falloff_Curve, "CURVE", 0, "Curve", ""),
    item(eWarp_Falloff_Smooth, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", ""),
    item(eWarp_Falloff_Sphere, "SPHERE", ICON_SPHERECURVE, "Sphere", ""),
    item(eWarp_Falloff_Root, "ROOT", ICON_ROOTCURVE, "Root", ""),
    item(eWarp_Falloff_InvSquare, "INVERSE_SQUARE", ICON_INVERSESQUARECURVE, "Inverse Square", ""),
    item(eWarp_Falloff_Sharp, "SHARP", ICON_SHARPCURVE, "Sharp", ""),
    item(eWarp_Falloff_Linear, "LINEAR", ICON_LINCURVE, "Linear", ""),
    item(eWarp_Falloff_Const, "CONSTANT", ICON_NOCURVE, "Constant", ""),
];

pub static rna_enum_dt_method_vertex_items: &[EnumPropertyItem] = &[
    item(MREMAP_MODE_TOPOLOGY, "TOPOLOGY", 0, "Topology", "Copy from identical topology meshes"),
    item(MREMAP_MODE_VERT_NEAREST, "NEAREST", 0, "Nearest Vertex", "Copy from closest vertex"),
    item(MREMAP_MODE_VERT_EDGE_NEAREST, "EDGE_NEAREST", 0, "Nearest Edge Vertex", "Copy from closest vertex of closest edge"),
    item(MREMAP_MODE_VERT_EDGEINTERP_NEAREST, "EDGEINTERP_NEAREST", 0, "Nearest Edge Interpolated", "Copy from interpolated values of vertices from closest point on closest edge"),
    item(MREMAP_MODE_VERT_FACE_NEAREST, "POLY_NEAREST", 0, "Nearest Face Vertex", "Copy from closest vertex of closest face"),
    item(MREMAP_MODE_VERT_POLYINTERP_NEAREST, "POLYINTERP_NEAREST", 0, "Nearest Face Interpolated", "Copy from interpolated values of vertices from closest point on closest face"),
    item(MREMAP_MODE_VERT_POLYINTERP_VNORPROJ, "POLYINTERP_VNORPROJ", 0, "Projected Face Interpolated", "Copy from interpolated values of vertices from point on closest face hit by normal-projection"),
];

pub static rna_enum_dt_method_edge_items: &[EnumPropertyItem] = &[
    item(MREMAP_MODE_TOPOLOGY, "TOPOLOGY", 0, "Topology", "Copy from identical topology meshes"),
    item(MREMAP_MODE_EDGE_VERT_NEAREST, "VERT_NEAREST", 0, "Nearest Vertices", "Copy from most similar edge (edge which vertices are the closest of destination edge's ones)"),
    item(MREMAP_MODE_EDGE_NEAREST, "NEAREST", 0, "Nearest Edge", "Copy from closest edge (using midpoints)"),
    item(MREMAP_MODE_EDGE_POLY_NEAREST, "POLY_NEAREST", 0, "Nearest Face Edge", "Copy from closest edge of closest face (using midpoints)"),
    item(MREMAP_MODE_EDGE_EDGEINTERP_VNORPROJ, "EDGEINTERP_VNORPROJ", 0, "Projected Edge Interpolated", "Interpolate all source edges hit by the projection of destination one along its own normal (from vertices)"),
];

pub static rna_enum_dt_method_loop_items: &[EnumPropertyItem] = &[
    item(MREMAP_MODE_TOPOLOGY, "TOPOLOGY", 0, "Topology", "Copy from identical topology meshes"),
    item(MREMAP_MODE_LOOP_NEAREST_LOOPNOR, "NEAREST_NORMAL", 0, "Nearest Corner and Best Matching Normal", "Copy from nearest corner which has the best matching normal"),
    item(MREMAP_MODE_LOOP_NEAREST_POLYNOR, "NEAREST_POLYNOR", 0, "Nearest Corner and Best Matching Face Normal", "Copy from nearest corner which has the face with the best matching normal to destination corner's face one"),
    item(MREMAP_MODE_LOOP_POLY_NEAREST, "NEAREST_POLY", 0, "Nearest Corner of Nearest Face", "Copy from nearest corner of nearest face"),
    item(MREMAP_MODE_LOOP_POLYINTERP_NEAREST, "POLYINTERP_NEAREST", 0, "Nearest Face Interpolated", "Copy from interpolated corners of the nearest source face"),
    item(MREMAP_MODE_LOOP_POLYINTERP_LNORPROJ, "POLYINTERP_LNORPROJ", 0, "Projected Face Interpolated", "Copy from interpolated corners of the source face hit by corner normal projection"),
];

pub static rna_enum_dt_method_poly_items: &[EnumPropertyItem] = &[
    item(MREMAP_MODE_TOPOLOGY, "TOPOLOGY", 0, "Topology", "Copy from identical topology meshes"),
    item(MREMAP_MODE_POLY_NEAREST, "NEAREST", 0, "Nearest Face", "Copy from nearest face (using center points)"),
    item(MREMAP_MODE_POLY_NOR, "NORMAL", 0, "Best Normal-Matching", "Copy from source face which normal is the closest to destination one"),
    item(MREMAP_MODE_POLY_POLYINTERP_PNORPROJ, "POLYINTERP_PNORPROJ", 0, "Projected Face Interpolated", "Interpolate all source polygons intersected by the projection of destination one along its own normal"),
];

pub static rna_enum_dt_mix_mode_items: &[EnumPropertyItem] = &[
    item(CDT_MIX_TRANSFER, "REPLACE", 0, "Replace", "Overwrite all elements' data"),
    item(CDT_MIX_REPLACE_ABOVE_THRESHOLD, "ABOVE_THRESHOLD", 0, "Above Threshold", "Only replace destination elements where data is above given threshold (exact behavior depends on data type)"),
    item(CDT_MIX_REPLACE_BELOW_THRESHOLD, "BELOW_THRESHOLD", 0, "Below Threshold", "Only replace destination elements where data is below given threshold (exact behavior depends on data type)"),
    item(CDT_MIX_MIX, "MIX", 0, "Mix", "Mix source value into destination one, using given threshold as factor"),
    item(CDT_MIX_ADD, "ADD", 0, "Add", "Add source value to destination one, using given threshold as factor"),
    item(CDT_MIX_SUB, "SUB", 0, "Subtract", "Subtract source value to destination one, using given threshold as factor"),
    item(CDT_MIX_MUL, "MUL", 0, "Multiply", "Multiply source value to destination one, using given threshold as factor"),
];

pub static rna_enum_dt_layers_select_src_items: &[EnumPropertyItem] = &[
    item(DT_LAYERS_ACTIVE_SRC, "ACTIVE", 0, "Active Layer", "Only transfer active data layer"),
    item(DT_LAYERS_ALL_SRC, "ALL", 0, "All Layers", "Transfer all data layers"),
    item(DT_LAYERS_VGROUP_SRC_BONE_SELECT, "BONE_SELECT", 0, "Selected Pose Bones", "Transfer all vertex groups used by selected pose bones"),
    item(DT_LAYERS_VGROUP_SRC_BONE_DEFORM, "BONE_DEFORM", 0, "Deform Pose Bones", "Transfer all vertex groups used by deform bones"),
];

pub static rna_enum_dt_layers_select_dst_items: &[EnumPropertyItem] = &[
    item(DT_LAYERS_ACTIVE_DST, "ACTIVE", 0, "Active Layer", "Affect active data layer of all targets"),
    item(DT_LAYERS_NAME_DST, "NAME", 0, "By Name", "Match target data layers to affect by name"),
    item(DT_LAYERS_INDEX_DST, "INDEX", 0, "By Order", "Match target data layers to affect by order (indices)"),
];

pub static rna_enum_axis_xy_items: &[EnumPropertyItem] = &[
    item(0, "X", 0, "X", ""),
    item(1, "Y", 0, "Y", ""),
];

pub static rna_enum_axis_xyz_items: &[EnumPropertyItem] = &[
    item(0, "X", 0, "X", ""),
    item(1, "Y", 0, "Y", ""),
    item(2, "Z", 0, "Z", ""),
];

pub static rna_enum_axis_flag_xyz_items: &[EnumPropertyItem] = &[
    item(1 << 0, "X", 0, "X", ""),
    item(1 << 1, "Y", 0, "Y", ""),
    item(1 << 2, "Z", 0, "Z", ""),
];

pub static rna_enum_subdivision_uv_smooth_items: &[EnumPropertyItem] = &[
    item(SUBSURF_UV_SMOOTH_NONE, "NONE", 0, "None", "UVs are not smoothed, boundaries are kept sharp"),
    item(SUBSURF_UV_SMOOTH_PRESERVE_CORNERS, "PRESERVE_CORNERS", 0, "Keep Corners", "UVs are smoothed, corners on discontinuous boundary are kept sharp"),
    item(SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS, "PRESERVE_CORNERS_AND_JUNCTIONS", 0, "Keep Corners, Junctions", "UVs are smoothed, corners on discontinuous boundary and junctions of 3 or more regions are kept sharp"),
    item(SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE, "PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE", 0, "Keep Corners, Junctions, Concave", "UVs are smoothed, corners on discontinuous boundary, junctions of 3 or more regions and darts and concave corners are kept sharp"),
    item(SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES, "PRESERVE_BOUNDARIES", 0, "Keep Boundaries", "UVs are smoothed, boundaries are kept sharp"),
    item(SUBSURF_UV_SMOOTH_ALL, "SMOOTH_ALL", 0, "All", "UVs and boundaries are smoothed"),
];

pub static rna_enum_subdivision_boundary_smooth_items: &[EnumPropertyItem] = &[
    item(SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS, "PRESERVE_CORNERS", 0, "Keep Corners", "Smooth boundaries, but corners are kept sharp"),
    item(SUBSURF_BOUNDARY_SMOOTH_ALL, "ALL", 0, "All", "Smooth boundaries, including corners"),
];

pub(crate) static grease_pencil_build_time_mode_items: &[EnumPropertyItem] = &[
    item(MOD_GREASE_PENCIL_BUILD_TIMEMODE_DRAWSPEED, "DRAWSPEED", 0, "Natural Drawing Speed", "Use recorded speed multiplied by a factor"),
    item(MOD_GREASE_PENCIL_BUILD_TIMEMODE_FRAMES, "FRAMES", 0, "Number of Frames", "Set a fixed number of frames for all build animations"),
    item(MOD_GREASE_PENCIL_BUILD_TIMEMODE_PERCENTAGE, "PERCENTAGE", 0, "Percentage Factor", "Set a manual percentage to build"),
];

fn rna_def_modifier_panel_open_prop(brna: &mut BlenderRna, srna: StructId, identifier: &'static str, id: i32) {
    let mut prop: PropId;
    prop = brna.def_property(srna, identifier, PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier.layout_panel_open_flag"), 1 << id);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
}

fn rna_def_property_subdivision_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "uv_smooth", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("uv_smooth"));
    brna.def_property_enum_items(prop, rna_enum_subdivision_uv_smooth_items);
    brna.def_property_ui_text(prop, "UV Smooth", "Controls how smoothing is applied to UVs");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "quality", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("quality"));
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_range(prop, 1.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Quality", "Accuracy of vertex positions, lower value is faster but less precise");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "boundary_smooth", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("boundary_smooth"));
    brna.def_property_enum_items(prop, rna_enum_subdivision_boundary_smooth_items);
    brna.def_property_ui_text(prop, "Boundary Smooth", "Controls how open boundaries are smoothed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_subsurf(brna: &mut BlenderRna) {
    static prop_subdivision_type_items: &[EnumPropertyItem] = &[
        item(SUBSURF_TYPE_CATMULL_CLARK, "CATMULL_CLARK", 0, "Catmull-Clark", "Create a smooth curved surface using the Catmull-Clark subdivision scheme"),
        item(SUBSURF_TYPE_SIMPLE, "SIMPLE", 0, "Simple", "Subdivide faces without changing shape"),
    ];
    static prop_adaptive_space_items: &[EnumPropertyItem] = &[
        item(SUBSURF_ADAPTIVE_SPACE_PIXEL, "PIXEL", 0, "Pixel", "Subdivide polygons to reach a specified pixel size on screen"),
        item(SUBSURF_ADAPTIVE_SPACE_OBJECT, "OBJECT", 0, "Object", "Subdivide to reach a specified edge length in object space. This is required to use adaptive subdivision for instanced meshes"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SubsurfModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Subdivision Surface Modifier", "Subdivision surface modifier");
    brna.def_struct_sdna(srna, "SubsurfModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SUBSURF);
    rna_def_property_subdivision_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "subdivision_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("subdivType"));
    brna.def_property_enum_items(prop, prop_subdivision_type_items);
    brna.def_property_ui_text(prop, "Subdivision Type", "Select type of subdivision algorithm");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "levels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("levels"));
    brna.def_property_range(prop, 0.0, 11.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Levels", "Number of subdivisions to perform in the 3D viewport");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "render_levels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("renderLevels"));
    brna.def_property_range(prop, 0.0, 11.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Render Levels", "Number of subdivisions to perform when rendering");
    prop = brna.def_property(srna, "show_only_control_edges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eSubsurfModifierFlag_ControlEdges as i64);
    brna.def_property_ui_text(prop, "Optimal Display", "Skip displaying interior subdivided edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_creases", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eSubsurfModifierFlag_UseCrease as i64);
    brna.def_property_ui_text(prop, "Use Creases", "Use mesh crease information to sharpen edges or corners");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_custom_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eSubsurfModifierFlag_UseCustomNormals as i64);
    brna.def_property_ui_text(prop, "Use Custom Normals", "Interpolates existing custom normals to resulting mesh");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_limit_surface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flags"), eSubsurfModifierFlag_UseRecursiveSubdivision as i64);
    brna.def_property_ui_text(prop, "Use Limit Surface", "Place vertices at the surface that would be produced with infinite levels of subdivision (smoothest possible shape)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_adaptive_subdivision", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eSubsurfModifierFlag_UseAdaptiveSubdivision as i64);
    brna.def_property_ui_text(prop, "Use Adaptive Subdivision", "Adaptively subdivide mesh based on camera distance");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "adaptive_space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_adaptive_space_items);
    brna.def_property_ui_text(prop, "Adaptive Space", "How to adaptively subdivide the mesh");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "adaptive_pixel_size", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_ui_text(prop, "Pixel Size", "Target polygon pixel size for adaptive subdivision");
    brna.def_property_range(prop, 0.1, 1000.0);
    brna.def_property_ui_range(prop, 0.5, 1000.0, 10.0, 3);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "adaptive_object_edge_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Edge Length", "Target object space edge length for adaptive subdivision");
    brna.def_property_range(prop, 0.0001, 1000.0);
    brna.def_property_ui_range(prop, 0.001, 1000.0, 10.0, 3);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_adaptive_subdivision_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_advanced_panel", 1);
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_generic_map_info(brna: &mut BlenderRna, srna: StructId) {
    static prop_texture_coordinates_items: &[EnumPropertyItem] = &[
        item(MOD_DISP_MAP_LOCAL, "LOCAL", 0, "Local", "Use the local coordinate system for the texture coordinates"),
        item(MOD_DISP_MAP_GLOBAL, "GLOBAL", 0, "Global", "Use the global coordinate system for the texture coordinates"),
        item(MOD_DISP_MAP_OBJECT, "OBJECT", 0, "Object", "Use the linked object's local coordinate system for the texture coordinates"),
        item(MOD_DISP_MAP_UV, "UV", 0, "UV", "Use UV coordinates for the texture coordinates"),
    ];
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "texture", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Texture", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "texture_coords", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("texmapping"));
    brna.def_property_enum_items(prop, prop_texture_coordinates_items);
    brna.def_property_ui_text(prop, "Texture Coordinates", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "uv_layer", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("uvlayer_name"));
    brna.def_property_ui_text(prop, "UV Map", "UV map name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_MappingInfoModifier_uvlayer_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "texture_coords_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("map_object"));
    brna.def_property_ui_text(prop, "Texture Coordinate Object", "Object to set the texture coordinates");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "texture_coords_bone", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("map_bone"));
    brna.def_property_ui_text(prop, "Texture Coordinate Bone", "Bone to set the texture coordinates");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_warp(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WarpModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Warp Modifier", "Warp modifier");
    brna.def_struct_sdna(srna, "WarpModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_WARP);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object_from", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("object_from"));
    brna.def_property_ui_text(prop, "Object From", "Object to transform from");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "bone_from", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("bone_from"));
    brna.def_property_ui_text(prop, "Bone From", "Bone to transform from");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "object_to", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("object_to"));
    brna.def_property_ui_text(prop, "Object To", "Object to transform to");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "bone_to", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("bone_to"));
    brna.def_property_ui_text(prop, "Bone To", "Bone defining offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Strength", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, modifier_warp_falloff_items);
    brna.def_property_ui_text(prop, "Falloff Type", "");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Radius", "Radius to apply");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curfalloff"));
    brna.def_property_ui_text(prop, "Falloff Curve", "Custom falloff curve");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_volume_preserve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WARP_VOLUME_PRESERVE as i64);
    brna.def_property_ui_text(prop, "Preserve Volume", "Preserve volume when rotations are used");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for modulating the deform");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WarpModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WARP_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    rna_def_modifier_generic_map_info(brna, srna);
}

fn rna_def_modifier_multires(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MultiresModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Multires Modifier", "Multiresolution mesh modifier");
    brna.def_struct_sdna(srna, "MultiresModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MULTIRES);
    brna.define_lib_overridable(true);
    rna_def_property_subdivision_common(brna, srna);
    prop = brna.def_property(srna, "levels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("lvl"));
    brna.def_property_ui_text(prop, "Levels", "Number of subdivisions to use in the viewport");
    brna.def_property_int_funcs(prop, None, None, Some("rna_MultiresModifier_level_range"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "sculpt_levels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("sculptlvl"));
    brna.def_property_ui_text(prop, "Sculpt Levels", "Number of subdivisions to use in sculpt mode");
    brna.def_property_int_funcs(prop, None, None, Some("rna_MultiresModifier_level_range"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "render_levels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("renderlvl"));
    brna.def_property_ui_text(prop, "Render Levels", "The subdivision level visible at render time");
    brna.def_property_int_funcs(prop, None, None, Some("rna_MultiresModifier_level_range"));
    prop = brna.def_property(srna, "total_levels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("totlvl"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Total Levels", "Number of subdivisions for which displacements are stored");
    prop = brna.def_property(srna, "is_external", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_MultiresModifier_external_get"), None);
    brna.def_property_ui_text(prop, "External", "Store multires displacements outside the .blend file, to save memory");
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_funcs(prop, Some("rna_MultiresModifier_filepath_get"), Some("rna_MultiresModifier_filepath_length"), Some("rna_MultiresModifier_filepath_set"));
    brna.def_property_ui_text(prop, "File Path", "Path to external displacements file");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_only_control_edges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eMultiresModifierFlag_ControlEdges as i64);
    brna.def_property_ui_text(prop, "Optimal Display", "Skip drawing/rendering of interior subdivided edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_creases", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eMultiresModifierFlag_UseCrease as i64);
    brna.def_property_ui_text(prop, "Use Creases", "Use mesh crease information to sharpen edges or corners");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_custom_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eMultiresModifierFlag_UseCustomNormals as i64);
    brna.def_property_ui_text(prop, "Use Custom Normals", "Interpolates existing custom normals to resulting mesh");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_sculpt_base_mesh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), eMultiresModifierFlag_UseSculptBaseMesh as i64);
    brna.def_property_ui_text(prop, "Sculpt Base Mesh", "Make Sculpt Mode tools deform the base mesh while previewing the displacement of higher subdivision levels");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_lattice(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LatticeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Lattice Modifier", "Lattice deformation modifier");
    brna.def_struct_sdna(srna, "LatticeModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_LATTICE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Lattice object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_LatticeModifier_object_set"), None, Some("rna_Lattice_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_LatticeModifier_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LATTICE_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Strength", "Strength of modifier effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_curve(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_deform_axis_items: &[EnumPropertyItem] = &[
        item(MOD_CURVE_POSX, "POS_X", 0, "X", ""),
        item(MOD_CURVE_POSY, "POS_Y", 0, "Y", ""),
        item(MOD_CURVE_POSZ, "POS_Z", 0, "Z", ""),
        item(MOD_CURVE_NEGX, "NEG_X", 0, "-X", ""),
        item(MOD_CURVE_NEGY, "NEG_Y", 0, "-Y", ""),
        item(MOD_CURVE_NEGZ, "NEG_Z", 0, "-Z", ""),
    ];
    srna = brna.def_struct("CurveModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Curve Modifier", "Curve deformation modifier");
    brna.def_struct_sdna(srna, "CurveModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_CURVE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Curve object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_CurveModifier_object_set"), None, Some("rna_Curve_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_CurveModifier_dependency_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_CurveModifier_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CURVE_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "deform_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("defaxis"));
    brna.def_property_enum_items(prop, prop_deform_axis_items);
    brna.def_property_ui_text(prop, "Deform Axis", "The axis that the curve deforms along");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_build(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BuildModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Build Modifier", "Build effect modifier");
    brna.def_struct_sdna(srna, "BuildModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_BUILD);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Start Frame", "Start frame of the effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_duration", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("length"));
    brna.def_property_range(prop, 1.0, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Length", "Total time the build effect requires");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_reverse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_BUILD_FLAG_REVERSE as i64);
    brna.def_property_ui_text(prop, "Reversed", "Deconstruct the mesh instead of building it");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_random_order", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_BUILD_FLAG_RANDOMIZE as i64);
    brna.def_property_ui_text(prop, "Randomize", "Randomize the faces or edges during build");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Seed", "Seed for random if used");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_mirror(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MirrorModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Mirror Modifier", "Mirroring modifier");
    brna.def_struct_sdna(srna, "MirrorModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MIRROR);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("flag"), MOD_MIR_AXIS_X as i64, 3);
    brna.def_property_ui_text(prop, "Mirror Axis", "Enable axis mirror");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_bisect_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("flag"), MOD_MIR_BISECT_AXIS_X as i64, 3);
    brna.def_property_ui_text(prop, "Bisect Axis", "Cuts the mesh across the mirror plane");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_bisect_flip_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("flag"), MOD_MIR_BISECT_FLIP_AXIS_X as i64, 3);
    brna.def_property_ui_text(prop, "Bisect Flip Axis", "Flips the direction of the slice");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MIR_CLIPPING as i64);
    brna.def_property_ui_text(prop, "Clip", "Prevent vertices from going through the mirror during transform");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_mirror_vertex_groups", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MIR_VGROUP as i64);
    brna.def_property_ui_text(prop, "Mirror Vertex Groups", "Mirror vertex groups (e.g. .R->.L)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_mirror_merge", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), MOD_MIR_NO_MERGE as i64);
    brna.def_property_ui_text(prop, "Merge Vertices", "Merge vertices within the merge threshold");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_mirror_u", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MIR_MIRROR_U as i64);
    brna.def_property_ui_text(prop, "Mirror U", "Mirror the U texture coordinate around the flip offset point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_mirror_v", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MIR_MIRROR_V as i64);
    brna.def_property_ui_text(prop, "Mirror V", "Mirror the V texture coordinate around the flip offset point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_mirror_udim", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MIR_MIRROR_UDIM as i64);
    brna.def_property_ui_text(prop, "Mirror UDIM", "Mirror the texture coordinate around each tile center");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mirror_offset_u", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_offset[0]"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 2.0, 4);
    brna.def_property_ui_text(prop, "Flip U Offset", "Amount to offset mirrored UVs flipping point from the 0.5 on the U axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mirror_offset_v", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_offset[1]"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 2.0, 4);
    brna.def_property_ui_text(prop, "Flip V Offset", "Amount to offset mirrored UVs flipping point from the 0.5 point on the V axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset_u", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_offset_copy[0]"));
    brna.def_property_range(prop, -10000.0, 10000.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 2.0, 4);
    brna.def_property_ui_text(prop, "U Offset", "Mirrored UV offset on the U axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset_v", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_offset_copy[1]"));
    brna.def_property_range(prop, -10000.0, 10000.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 2.0, 4);
    brna.def_property_ui_text(prop, "V Offset", "Mirrored UV offset on the V axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "merge_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("tolerance"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 6);
    brna.def_property_ui_text(prop, "Merge Distance", "Distance within which mirrored vertices are merged");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "bisect_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("bisect_threshold"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 6);
    brna.def_property_ui_text(prop, "Bisect Distance", "Distance from the bisect plane within which vertices are removed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mirror_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mirror_ob"));
    brna.def_property_ui_text(prop, "Mirror Object", "Object to use as mirror");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_decimate(brna: &mut BlenderRna) {
    static modifier_decim_mode_items: &[EnumPropertyItem] = &[
        item(MOD_DECIM_MODE_COLLAPSE, "COLLAPSE", 0, "Collapse", "Use edge collapsing"),
        item(MOD_DECIM_MODE_UNSUBDIV, "UNSUBDIV", 0, "Un-Subdivide", "Use un-subdivide face reduction"),
        item(MOD_DECIM_MODE_DISSOLVE, "DISSOLVE", 0, "Planar", "Dissolve geometry to form planar polygons"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("DecimateModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Decimate Modifier", "Decimation modifier");
    brna.def_struct_sdna(srna, "DecimateModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_DECIM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "decimate_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, modifier_decim_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_translation_context(prop, Some("Mesh"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "ratio", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("percent"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 4);
    brna.def_property_ui_text(prop, "Ratio", "Ratio of triangles to reduce to (collapse only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("iter"));
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Iterations", "Number of times reduce the geometry (unsubdivide only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "angle_limit", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_ui_range(prop, 0.0, 3.141592653589793, 10.0, 4);
    brna.def_property_ui_text(prop, "Angle Limit", "Only dissolve angles below this (planar only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name (collapse only)");
    brna.def_property_string_funcs(prop, None, None, Some("rna_DecimateModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_DECIM_FLAG_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence (collapse only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_collapse_triangulate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_DECIM_FLAG_TRIANGULATE as i64);
    brna.def_property_ui_text(prop, "Triangulate", "Keep triangulated faces resulting from decimation (collapse only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_symmetry", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_DECIM_FLAG_SYMMETRY as i64);
    brna.def_property_ui_text(prop, "Symmetry", "Maintain symmetry on an axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "symmetry_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("symmetry_axis"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "Axis", "Axis of symmetry");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("defgrp_factor"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 4);
    brna.def_property_ui_text(prop, "Factor", "Vertex group strength");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_dissolve_boundaries", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_DECIM_FLAG_ALL_BOUNDARY_VERTS as i64);
    brna.def_property_ui_text(prop, "All Boundaries", "Dissolve all vertices in between face boundaries (planar only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "delimit", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, rna_enum_mesh_delimit_mode_items);
    brna.def_property_ui_text(prop, "Delimit", "Limit merging geometry");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "face_count", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Face Count", "The current number of faces in the decimated mesh");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_wave(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WaveModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Wave Modifier", "Wave effect modifier");
    brna.def_struct_sdna(srna, "WaveModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_WAVE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_X as i64);
    brna.def_property_ui_text(prop, "X", "X axis motion");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Y axis motion");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_CYCL as i64);
    brna.def_property_ui_text(prop, "Cyclic", "Cyclic wave effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_NORM as i64);
    brna.def_property_ui_text(prop, "Normals", "Displace along normals");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_NORM_X as i64);
    brna.def_property_ui_text(prop, "X Normal", "Enable displacement along the X normal");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_NORM_Y as i64);
    brna.def_property_ui_text(prop, "Y Normal", "Enable displacement along the Y normal");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_NORM_Z as i64);
    brna.def_property_ui_text(prop, "Z Normal", "Enable displacement along the Z normal");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "time_offset", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("timeoffs"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Time Offset", "Either the starting frame (for positive speed) or ending frame (for negative speed)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lifetime", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("lifetime"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Lifetime", "Lifetime of the wave in frames, zero means infinite");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "damping_time", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("damp"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Damping Time", "Number of frames in which the wave damps out after it dies");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("falloff"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 100.0, 2);
    brna.def_property_ui_text(prop, "Falloff Radius", "Distance after which it fades out");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "start_position_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("startx"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 100.0, 2);
    brna.def_property_ui_text(prop, "Start Position X", "X coordinate of the start position");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "start_position_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("starty"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 100.0, 2);
    brna.def_property_ui_text(prop, "Start Position Y", "Y coordinate of the start position");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "start_position_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("objectcenter"));
    brna.def_property_ui_text(prop, "Start Position Object", "Object which defines the wave center");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for modulating the wave");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WaveModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WAVE_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1.0, 1.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Speed", "Speed of the wave, towards the starting point when negative");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "height", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -2.0, 2.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Height", "Height of the wave");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "width", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 5.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Width", "Distance between the waves");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "narrowness", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("narrow"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Narrowness", "Distance between the top and the base of a wave, the higher the value, the more narrow the wave");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    rna_def_modifier_generic_map_info(brna, srna);
}

fn rna_def_modifier_armature(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ArmatureModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Armature Modifier", "Armature deformation modifier");
    brna.def_struct_sdna(srna, "ArmatureModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_ARMATURE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Armature object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ArmatureModifier_object_set"), None, Some("rna_Armature_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_bone_envelopes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_ENVELOPE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Bone Envelopes", "Bind Bone envelopes to armature modifier");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_vertex_groups", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_VGROUP as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Vertex Groups", "Bind vertex groups to armature modifier");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_deform_preserve_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_QUATERNION as i64);
    brna.def_property_ui_text(prop, "Preserve Volume", "Deform rotation interpolation with quaternions");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_multi_modifier", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("multi"), 0);
    brna.def_property_ui_text(prop, "Multi Modifier", "Use same input as previous modifier, and mix results using overall vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_ArmatureModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_hook(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("HookModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Hook Modifier", "Hook modifier to modify the location of vertices");
    brna.def_struct_sdna(srna, "HookModifierData");
    brna.def_struct_ui_icon(srna, ICON_HOOK);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("force"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Strength", "Relative force of the hook");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, modifier_warp_falloff_items);
    brna.def_property_ui_text(prop, "Falloff Type", "");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("falloff"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 100.0, 2);
    brna.def_property_ui_text(prop, "Radius", "If not zero, the distance from the hook where influence ends");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curfalloff"));
    brna.def_property_ui_text(prop, "Falloff Curve", "Custom falloff curve");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "center", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("cent"));
    brna.def_property_ui_text(prop, "Hook Center", "Center of the hook, used for falloff and display");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "matrix_inverse", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("parentinv"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Matrix", "Reverse the transformation between this object and its target");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Parent Object for hook, also recalculates and clears offset");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_override_funcs(prop, None, None, Some("rna_HookModifier_object_override_apply"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_HookModifier_object_set"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "Name of Parent Bone for hook (if applicable), also recalculates and clears offset");
    brna.def_property_string_funcs(prop, None, None, Some("rna_HookModifier_subtarget_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_falloff_uniform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_HOOK_UNIFORM_SPACE as i64);
    brna.def_property_ui_text(prop, "Uniform Falloff", "Compensate for non-uniform object scale");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_HookModifier_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_indices", PROP_INT, PROP_UNSIGNED);
    brna.def_property_array(prop, RNA_MAX_ARRAY_LENGTH);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_HookModifier_vertex_indices_get_length"));
    brna.def_property_int_funcs(prop, Some("rna_HookModifier_vertex_indices_get"), None, None);
    brna.def_property_ui_text(prop, "Vertex Indices", "Indices of vertices bound to the modifier. For Bézier curves, handles count as additional vertices.");
    func = brna.def_function(srna, "vertex_indices_set", Some("rna_HookModifier_vertex_indices_set"));
    brna.def_function_ui_description(func, "Validates and assigns the array of vertex indices bound to the modifier");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, INT_MIN, INT_MAX, "", "Vertex Indices", 0, INT_MAX);
    brna.def_property_array(parm, RNA_MAX_ARRAY_LENGTH);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_HOOK_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_softbody(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SoftBodyModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Soft Body Modifier", "Soft body simulation modifier");
    brna.def_struct_sdna(srna, "SoftbodyModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SOFT);
    prop = brna.def_property(srna, "settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "SoftBodySettings");
    brna.def_property_pointer_funcs(prop, Some("rna_SoftBodyModifier_settings_get"), None, None, None);
    brna.def_property_ui_text(prop, "Soft Body Settings", "");
    prop = brna.def_property(srna, "point_cache", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PointCache");
    brna.def_property_pointer_funcs(prop, Some("rna_SoftBodyModifier_point_cache_get"), None, None, None);
    brna.def_property_ui_text(prop, "Soft Body Point Cache", "");
}

fn rna_def_modifier_boolean(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_operand_items: &[EnumPropertyItem] = &[
        item(eBooleanModifierFlag_Object, "OBJECT", 0, "Object", "Use a mesh object as the operand for the Boolean operation"),
        item(eBooleanModifierFlag_Collection, "COLLECTION", 0, "Collection", "Use a collection of mesh objects as the operand for the Boolean operation"),
    ];
    static prop_operation_items: &[EnumPropertyItem] = &[
        item(eBooleanModifierOp_Intersect, "INTERSECT", 0, "Intersect", "Keep the part of the mesh that is common between all operands"),
        item(eBooleanModifierOp_Union, "UNION", 0, "Union", "Combine meshes in an additive way"),
        item(eBooleanModifierOp_Difference, "DIFFERENCE", 0, "Difference", "Combine meshes in a subtractive way"),
    ];
    static prop_solver_items: &[EnumPropertyItem] = &[
        item(eBooleanModifierSolver_Float, "FLOAT", 0, "Float", "Simple solver with good performance, without support for overlapping geometry"),
        item(eBooleanModifierSolver_Mesh_Arr, "EXACT", 0, "Exact", "Slower solver with the best results for coplanar faces"),
        item(eBooleanModifierSolver_Manifold, "MANIFOLD", 0, "Manifold", "Fastest solver that works only on manifold meshes but gives better results"),
    ];
    static material_mode_items: &[EnumPropertyItem] = &[
        item(eBooleanModifierMaterialMode_Index, "INDEX", 0, "Index Based", "Set the material on new faces based on the order of the material slot lists. If a material does not exist on the modifier object, the face will use the same material slot or the first if the object does not have enough slots."),
        item(eBooleanModifierMaterialMode_Transfer, "TRANSFER", 0, "Transfer", "Transfer materials from non-empty slots to the result mesh, adding new materials as necessary. For empty slots, fall back to using the same material index as the operand mesh."),
    ];
    srna = brna.def_struct("BooleanModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Boolean Modifier", "Boolean operations modifier");
    brna.def_struct_sdna(srna, "BooleanModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_BOOLEAN);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Mesh object to use for Boolean operation");
    brna.def_property_pointer_funcs(prop, None, Some("rna_BooleanModifier_object_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "collection", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("collection"));
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Collection", "Use mesh objects in this collection for Boolean operation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "operation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_operation_items);
    brna.def_property_enum_default(prop, eBooleanModifierOp_Difference);
    brna.def_property_ui_text(prop, "Operation", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "operand_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_operand_items);
    brna.def_property_ui_text(prop, "Operand Type", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "double_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("double_threshold"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 6);
    brna.def_property_ui_scale_type(prop, PROP_SCALE_LOG);
    brna.def_property_ui_text(prop, "Overlap Threshold", "Threshold for checking overlapping geometry");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "solver", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_solver_items);
    brna.def_property_enum_default(prop, eBooleanModifierSolver_Mesh_Arr);
    brna.def_property_ui_text(prop, "Solver", "Method for calculating booleans");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_self", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eBooleanModifierFlag_Self as i64);
    brna.def_property_ui_text(prop, "Self Intersection", "Allow self-intersection in operands");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_hole_tolerant", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eBooleanModifierFlag_HoleTolerant as i64);
    brna.def_property_ui_text(prop, "Hole Tolerant", "Better results when there are holes (slower)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, material_mode_items);
    brna.def_property_enum_default(prop, eBooleanModifierMaterialMode_Index);
    brna.def_property_ui_text(prop, "Material Mode", "Method for setting materials on the new faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    static debug_items: &[EnumPropertyItem] = &[
        item(eBooleanModifierBMeshFlag_BMesh_Separate, "SEPARATE", 0, "Separate", ""),
        item(eBooleanModifierBMeshFlag_BMesh_NoDissolve, "NO_DISSOLVE", 0, "No Dissolve", ""),
        item(eBooleanModifierBMeshFlag_BMesh_NoConnectRegions, "NO_CONNECT_REGIONS", 0, "No Connect Regions", ""),
    ];
    prop = brna.def_property(srna, "debug_options", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_sdna(prop, None, Some("bm_flag"));
    brna.def_property_enum_items(prop, debug_items);
    brna.def_property_ui_text(prop, "Debug", "Debugging options, only when started with '-d'");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_array(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_fit_type_items: &[EnumPropertyItem] = &[
        item(MOD_ARR_FIXEDCOUNT, "FIXED_COUNT", 0, "Fixed Count", "Duplicate the object a certain number of times"),
        item(MOD_ARR_FITLENGTH, "FIT_LENGTH", 0, "Fit Length", "Duplicate the object as many times as fits in a certain length"),
        item(MOD_ARR_FITCURVE, "FIT_CURVE", 0, "Fit Curve", "Fit the duplicated objects to a curve"),
    ];
    srna = brna.def_struct("ArrayModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Array Modifier", "Array duplication modifier");
    brna.def_struct_sdna(srna, "ArrayModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_ARRAY);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "fit_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_fit_type_items);
    brna.def_property_ui_text(prop, "Fit Type", "Array length calculation method");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "count", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_ui_range(prop, 1.0, 1000.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Count", "Number of duplicates to make");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fit_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("length"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_range(prop, 0.0, 10000.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Length", "Length to fit array within");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_ob"));
    brna.def_property_ui_text(prop, "Curve", "Curve object to fit array length to");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ArrayModifier_curve_ob_set"), None, Some("rna_Curve_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_ArrayModifier_dependency_update"));
    prop = brna.def_property(srna, "use_constant_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("offset_type"), MOD_ARR_OFF_CONST as i64);
    brna.def_property_ui_text(prop, "Constant Offset", "Add a constant offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "constant_offset_displace", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Constant Offset Displacement", "Value for the distance between arrayed items");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_relative_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("offset_type"), MOD_ARR_OFF_RELATIVE as i64);
    brna.def_property_ui_text(prop, "Relative Offset", "Add an offset relative to the object's bounding box");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "relative_offset_displace", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_ui_text(prop, "Relative Offset Displacement", "The size of the geometry will determine the distance between arrayed items");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_merge_vertices", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_ARR_MERGE as i64);
    brna.def_property_ui_text(prop, "Merge Vertices", "Merge vertices in adjacent duplicates");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_merge_vertices_cap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_ARR_MERGEFINAL as i64);
    brna.def_property_ui_text(prop, "Merge End Vertices", "Merge vertices in first and last duplicates");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "merge_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("merge_dist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 4);
    brna.def_property_ui_text(prop, "Merge Distance", "Limit below which to merge vertices");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_object_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("offset_type"), MOD_ARR_OFF_OBJ as i64);
    brna.def_property_ui_text(prop, "Object Offset", "Add another object's transformation to the total offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("offset_ob"));
    brna.def_property_ui_text(prop, "Object Offset", "Use the location and rotation of another object to determine the distance and rotational change between arrayed items");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "start_cap", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Start Cap", "Mesh object to use as a start cap");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ArrayModifier_start_cap_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "end_cap", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "End Cap", "Mesh object to use as an end cap");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ArrayModifier_end_cap_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "offset_u", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_offset[0]"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 2.0, 4);
    brna.def_property_ui_text(prop, "U Offset", "Amount to offset array UVs on the U axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset_v", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("uv_offset[1]"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 2.0, 4);
    brna.def_property_ui_text(prop, "V Offset", "Amount to offset array UVs on the V axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_edgesplit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("EdgeSplitModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "EdgeSplit Modifier", "Edge splitting modifier to create sharp edges");
    brna.def_struct_sdna(srna, "EdgeSplitModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_EDGESPLIT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "split_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0, 3.1415927, 10.0, 2);
    brna.def_property_ui_text(prop, "Split Angle", "Angle above which to split edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edge_angle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_EDGESPLIT_FROMANGLE as i64);
    brna.def_property_ui_text(prop, "Use Edge Angle", "Split edges with high angle between faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edge_sharp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_EDGESPLIT_FROMFLAG as i64);
    brna.def_property_ui_text(prop, "Use Sharp Edges", "Split edges that are marked as sharp");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_displace(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_direction_items: &[EnumPropertyItem] = &[
        item(MOD_DISP_DIR_X, "X", 0, "X", "Use the texture's intensity value to displace in the X direction"),
        item(MOD_DISP_DIR_Y, "Y", 0, "Y", "Use the texture's intensity value to displace in the Y direction"),
        item(MOD_DISP_DIR_Z, "Z", 0, "Z", "Use the texture's intensity value to displace in the Z direction"),
        item(MOD_DISP_DIR_NOR, "NORMAL", 0, "Normal", "Use the texture's intensity value to displace along the vertex normal"),
        item(MOD_DISP_DIR_CLNOR, "CUSTOM_NORMAL", 0, "Custom Normal", "Use the texture's intensity value to displace along the (averaged) custom normal (falls back to vertex)"),
        item(MOD_DISP_DIR_RGB_XYZ, "RGB_TO_XYZ", 0, "RGB to XYZ", "Use the texture's RGB values to displace the mesh in the XYZ direction"),
    ];
    static prop_space_items: &[EnumPropertyItem] = &[
        item(MOD_DISP_SPACE_LOCAL, "LOCAL", 0, "Local", "Direction is defined in local coordinates"),
        item(MOD_DISP_SPACE_GLOBAL, "GLOBAL", 0, "Global", "Direction is defined in global coordinates"),
    ];
    srna = brna.def_struct("DisplaceModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Displace Modifier", "Displacement modifier");
    brna.def_struct_sdna(srna, "DisplaceModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_DISPLACE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_DisplaceModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mid_level", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("midlevel"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Midlevel", "Material value that gives no displacement");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Strength", "Amount to displace geometry");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_direction_items);
    brna.def_property_ui_text(prop, "Direction", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_space_items);
    brna.def_property_ui_text(prop, "Space", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_DISP_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    rna_def_modifier_generic_map_info(brna, srna);
}

fn rna_def_modifier_uvproject(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UVProjectModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "UV Project Modifier", "UV projection modifier to set UVs from a projector");
    brna.def_struct_sdna(srna, "UVProjectModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_UVPROJECT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "uv_layer", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("uvlayer_name"));
    brna.def_property_ui_text(prop, "UV Map", "UV map name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_UVProjectModifier_uvlayer_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "projector_count", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("projectors_num"));
    brna.def_property_ui_text(prop, "Number of Projectors", "Number of projectors to use");
    brna.def_property_int_funcs(prop, None, Some("rna_UVProjectModifier_num_projectors_set"), None);
    brna.def_property_range(prop, 1.0, MOD_UVPROJECT_MAXPROJECTORS as f64);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "projectors", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "UVProjector");
    brna.def_property_collection_funcs(prop, Some("rna_UVProject_projectors_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Projectors", "");
    prop = brna.def_property(srna, "aspect_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("aspectx"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 1.0, FLT_MAX);
    brna.def_property_ui_range(prop, 1.0, 1000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Aspect X", "Horizontal aspect ratio (only used for camera projectors)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "aspect_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("aspecty"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 1.0, FLT_MAX);
    brna.def_property_ui_range(prop, 1.0, 1000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Aspect Y", "Vertical aspect ratio (only used for camera projectors)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "scale_x", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scalex"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Scale X", "Horizontal scale (only used for camera projectors)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "scale_y", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scaley"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Scale Y", "Vertical scale (only used for camera projectors)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    srna = brna.def_struct("UVProjector", None);
    brna.def_struct_ui_text(srna, "UVProjector", "UV projector used by the UV project modifier");
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_pointer_funcs(prop, Some("rna_UVProjector_object_get"), Some("rna_UVProjector_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_ui_text(prop, "Object", "Object to use as projector transform");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_smooth(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SmoothModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Smooth Modifier", "Smoothing effect modifier");
    brna.def_struct_sdna(srna, "SmoothModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SMOOTH);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SMOOTH_X as i64);
    brna.def_property_ui_text(prop, "X", "Smooth object along X axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SMOOTH_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Smooth object along Y axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SMOOTH_Z as i64);
    brna.def_property_ui_text(prop, "Z", "Smooth object along Z axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fac"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Factor", "Strength of modifier effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("repeat"));
    brna.def_property_ui_range(prop, 0.0, 30.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Repeat", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_SmoothModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SMOOTH_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_correctivesmooth(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static modifier_smooth_type_items: &[EnumPropertyItem] = &[
        item(MOD_CORRECTIVESMOOTH_SMOOTH_SIMPLE, "SIMPLE", 0, "Simple", "Use the average of adjacent edge-vertices"),
        item(MOD_CORRECTIVESMOOTH_SMOOTH_LENGTH_WEIGHT, "LENGTH_WEIGHTED", 0, "Length Weight", "Use the average of adjacent edge-vertices weighted by their length"),
    ];
    static modifier_rest_source_items: &[EnumPropertyItem] = &[
        item(MOD_CORRECTIVESMOOTH_RESTSOURCE_ORCO, "ORCO", 0, "Original Coords", "Use base mesh vertex coordinates as the rest position"),
        item(MOD_CORRECTIVESMOOTH_RESTSOURCE_BIND, "BIND", 0, "Bind Coords", "Use bind vertex coordinates for rest position"),
    ];
    srna = brna.def_struct("CorrectiveSmoothModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Corrective Smooth Modifier", "Correct distortion caused by deformation");
    brna.def_struct_sdna(srna, "CorrectiveSmoothModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SMOOTH);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("lambda"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 5.0, 3);
    brna.def_property_ui_text(prop, "Lambda Factor", "Smooth effect factor");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("repeat"));
    brna.def_property_ui_range(prop, 0.0, 200.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Repeat", "");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 5.0, 3);
    brna.def_property_ui_text(prop, "Scale", "Compensate for scale applied by other modifiers");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    prop = brna.def_property(srna, "rest_source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("rest_source"));
    brna.def_property_enum_items(prop, modifier_rest_source_items);
    brna.def_property_ui_text(prop, "Rest Source", "Select the source of rest positions");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_rest_source_update"));
    prop = brna.def_property(srna, "smooth_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("smooth_type"));
    brna.def_property_enum_items(prop, modifier_smooth_type_items);
    brna.def_property_ui_text(prop, "Smooth Type", "Method used for smoothing");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CORRECTIVESMOOTH_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_CorrectiveSmoothModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    prop = brna.def_property(srna, "is_bind", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Bind current shape", "");
    brna.def_property_boolean_funcs(prop, Some("rna_CorrectiveSmoothModifier_is_bind_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_only_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CORRECTIVESMOOTH_ONLY_SMOOTH as i64);
    brna.def_property_ui_text(prop, "Only Smooth", "Apply smoothing without reconstructing the surface");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_pin_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CORRECTIVESMOOTH_PIN_BOUNDARY as i64);
    brna.def_property_ui_text(prop, "Pin Boundaries", "Excludes boundary vertices from being smoothed");
    brna.def_property_update(prop, 0, Some("rna_CorrectiveSmoothModifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_laplaciansmooth(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LaplacianSmoothModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Laplacian Smooth Modifier", "Smoothing effect modifier");
    brna.def_struct_sdna(srna, "LaplacianSmoothModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SMOOTH);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANSMOOTH_X as i64);
    brna.def_property_ui_text(prop, "X", "Smooth object along X axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANSMOOTH_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Smooth object along Y axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANSMOOTH_Z as i64);
    brna.def_property_ui_text(prop, "Z", "Smooth object along Z axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_volume_preserve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANSMOOTH_PRESERVE_VOLUME as i64);
    brna.def_property_ui_text(prop, "Preserve Volume", "Apply volume preservation after smooth");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normalized", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANSMOOTH_NORMALIZED as i64);
    brna.def_property_ui_text(prop, "Normalized", "Improve and stabilize the enhanced shape");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lambda_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("lambda"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 5.0, 3);
    brna.def_property_ui_text(prop, "Lambda Factor", "Smooth effect factor");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lambda_border", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("lambda_border"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1000.0, 1000.0, 5.0, 3);
    brna.def_property_ui_text(prop, "Lambda Border", "Lambda factor in border");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("repeat"));
    brna.def_property_ui_range(prop, 0.0, 200.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Repeat", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of Vertex Group which determines influence of modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_LaplacianSmoothModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANSMOOTH_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_cast(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_cast_type_items: &[EnumPropertyItem] = &[
        item(MOD_CAST_TYPE_SPHERE, "SPHERE", 0, "Sphere", ""),
        item(MOD_CAST_TYPE_CYLINDER, "CYLINDER", 0, "Cylinder", ""),
        item(MOD_CAST_TYPE_CUBOID, "CUBOID", 0, "Cuboid", ""),
    ];
    srna = brna.def_struct("CastModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Cast Modifier", "Modifier to cast to other shapes");
    brna.def_struct_sdna(srna, "CastModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_CAST);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "cast_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_cast_type_items);
    brna.def_property_ui_text(prop, "Shape", "Target object shape");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Control object: if available, its location determines the center of the effect");
    brna.def_property_pointer_funcs(prop, None, Some("rna_CastModifier_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CAST_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CAST_X as i64);
    brna.def_property_ui_text(prop, "X", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CAST_Y as i64);
    brna.def_property_ui_text(prop, "Y", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CAST_Z as i64);
    brna.def_property_ui_text(prop, "Z", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_radius_as_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CAST_SIZE_FROM_RADIUS as i64);
    brna.def_property_ui_text(prop, "Size from Radius", "Use radius as size of projection shape (0 = auto)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_transform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_CAST_USE_OB_TRANSFORM as i64);
    brna.def_property_ui_text(prop, "Use Transform", "Use object transform to control projection shape");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fac"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -10.0, 10.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Factor", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Radius", "Only deform vertices within this distance from the center of the effect (leave as 0 for infinite.)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Size", "Size of projection shape (leave as 0 for auto)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_CastModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_meshdeform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshDeformModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "MeshDeform Modifier", "Mesh deformation modifier to deform with other meshes");
    brna.def_struct_sdna(srna, "MeshDeformModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MESHDEFORM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Mesh object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_MeshDeformModifier_object_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "is_bound", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_MeshDeformModifier_is_bound_get"), None);
    brna.def_property_ui_text(prop, "Bound", "Whether geometry has been bound to control cage");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MDEF_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_MeshDeformModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "precision", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("gridsize"));
    brna.def_property_range(prop, 2.0, 10.0);
    brna.def_property_ui_text(prop, "Precision", "The grid size for binding");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_dynamic_bind", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MDEF_DYNAMIC_BIND as i64);
    brna.def_property_ui_text(prop, "Dynamic", "Recompute binding dynamically on top of other deformers (slower and more memory consuming)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_particlesystem(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ParticleSystemModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "ParticleSystem Modifier", "Particle system simulation modifier");
    brna.def_struct_sdna(srna, "ParticleSystemModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_PARTICLES);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "particle_system", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("psys"));
    brna.def_property_ui_text(prop, "Particle System", "Particle System that this modifier controls");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_particleinstance(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static particleinstance_space: &[EnumPropertyItem] = &[
        item(eParticleInstanceSpace_Local, "LOCAL", 0, "Local", "Use offset from the particle object in the instance object"),
        item(eParticleInstanceSpace_World, "WORLD", 0, "World", "Use world space offset in the instance object"),
    ];
    srna = brna.def_struct("ParticleInstanceModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "ParticleInstance Modifier", "Particle system instancing modifier");
    brna.def_struct_sdna(srna, "ParticleInstanceModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_PARTICLES);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Mesh_object_poll"));
    brna.def_property_ui_text(prop, "Object", "Object that has the particle system");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "particle_system_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("psys"));
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Particle System Number", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "particle_system", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ParticleSystem");
    brna.def_property_pointer_funcs(prop, Some("rna_ParticleInstanceModifier_particle_system_get"), Some("rna_ParticleInstanceModifier_particle_system_set"), None, Some("rna_ParticleInstanceModifier_particle_system_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Particle System", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("axis"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "Axis", "Pole axis for rotation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("space"));
    brna.def_property_enum_items(prop, particleinstance_space);
    brna.def_property_ui_text(prop, "Space", "Space to use for copying mesh data");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_Parents as i64);
    brna.def_property_ui_text(prop, "Regular", "Create instances from normal particles");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_children", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_Children as i64);
    brna.def_property_ui_text(prop, "Children", "Create instances from child particles");
    brna.def_property_translation_context(prop, Some("ParticleSettings"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_Path as i64);
    brna.def_property_ui_text(prop, "Path", "Create instances along particle paths");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_unborn", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_Unborn as i64);
    brna.def_property_ui_text(prop, "Unborn", "Show instances when particles are unborn");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_alive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_Alive as i64);
    brna.def_property_ui_text(prop, "Alive", "Show instances when particles are alive");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_dead", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_Dead as i64);
    brna.def_property_ui_text(prop, "Dead", "Show instances when particles are dead");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_preserve_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_KeepShape as i64);
    brna.def_property_ui_text(prop, "Keep Shape", "Don't stretch the object");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eParticleInstanceFlag_UseSize as i64);
    brna.def_property_ui_text(prop, "Size", "Use particle size to scale the instances");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "position", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("position"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Position", "Position along path");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_position", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("random_position"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Random Position", "Randomize position along path");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Rotation", "Rotation around path");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_rotation", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("random_rotation"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Random Rotation", "Randomize rotation around path");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "particle_amount", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Particle Amount", "Amount of particles to use for instancing");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "particle_offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Particle Offset", "Relative offset of particles to use for instancing, to avoid overlap of multiple instances");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "index_layer_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("index_layer_name"));
    brna.def_property_ui_text(prop, "Index Layer Name", "Custom data layer name for the index");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "value_layer_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("value_layer_name"));
    brna.def_property_ui_text(prop, "Value Layer Name", "Custom data layer name for the randomized value");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_explode(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ExplodeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Explode Modifier", "Explosion effect modifier based on a particle system");
    brna.def_struct_sdna(srna, "ExplodeModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_EXPLODE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_ExplodeModifier_vgroup_get"), Some("rna_ExplodeModifier_vgroup_length"), Some("rna_ExplodeModifier_vgroup_set"));
    brna.def_property_ui_text(prop, "Vertex Group", "");
    prop = brna.def_property(srna, "protect", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Protect", "Clean vertex group edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edge_cut", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eExplodeFlag_EdgeCut as i64);
    brna.def_property_ui_text(prop, "Cut Edges", "Cut face edges for nicer shrapnel");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_unborn", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eExplodeFlag_Unborn as i64);
    brna.def_property_ui_text(prop, "Unborn", "Show mesh when particles are unborn");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_alive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eExplodeFlag_Alive as i64);
    brna.def_property_ui_text(prop, "Alive", "Show mesh when particles are alive");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_dead", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eExplodeFlag_Dead as i64);
    brna.def_property_ui_text(prop, "Dead", "Show mesh when particles are dead");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eExplodeFlag_PaSize as i64);
    brna.def_property_ui_text(prop, "Size", "Use particle size for the shrapnel");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "particle_uv", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("uvname"));
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_ui_text(prop, "Particle UV", "UV map to change with particle age");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eExplodeFlag_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_cloth(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ClothModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Cloth Modifier", "Cloth simulation modifier");
    brna.def_struct_sdna(srna, "ClothModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_CLOTH);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("sim_parms"));
    brna.def_property_ui_text(prop, "Cloth Settings", "");
    prop = brna.def_property(srna, "collision_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("coll_parms"));
    brna.def_property_ui_text(prop, "Cloth Collision Settings", "");
    prop = brna.def_property(srna, "solver_result", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ClothSolverResult");
    brna.def_property_pointer_sdna(prop, None, Some("solver_result"));
    brna.def_property_ui_text(prop, "Solver Result", "");
    prop = brna.def_property(srna, "point_cache", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Point Cache", "");
    prop = brna.def_property(srna, "hair_grid_min", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hair_grid_min"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Hair Grid Minimum", "");
    prop = brna.def_property(srna, "hair_grid_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hair_grid_max"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Hair Grid Maximum", "");
    prop = brna.def_property(srna, "hair_grid_resolution", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("hair_grid_res"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Hair Grid Resolution", "");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_fluid(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_fluid_type_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", ""),
        item(MOD_FLUID_TYPE_DOMAIN, "DOMAIN", 0, "Domain", "Container of the fluid simulation"),
        item(MOD_FLUID_TYPE_FLOW, "FLOW", 0, "Flow", "Add or remove fluid to a domain object"),
        item(MOD_FLUID_TYPE_EFFEC, "EFFECTOR", 0, "Effector", "Deflect fluids and influence the fluid flow"),
    ];
    srna = brna.def_struct("FluidModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Fluid Modifier", "Fluid simulation modifier");
    brna.def_struct_sdna(srna, "FluidModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_FLUIDSIM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "domain_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("domain"));
    brna.def_property_ui_text(prop, "Domain Settings", "");
    prop = brna.def_property(srna, "flow_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("flow"));
    brna.def_property_ui_text(prop, "Flow Settings", "");
    prop = brna.def_property(srna, "effector_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("effector"));
    brna.def_property_ui_text(prop, "Effector Settings", "");
    prop = brna.def_property(srna, "fluid_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_fluid_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_fluid_set_type"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_dynamic_paint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("DynamicPaintModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Dynamic Paint Modifier", "Dynamic Paint modifier");
    brna.def_struct_sdna(srna, "DynamicPaintModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_DYNAMICPAINT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "canvas_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("canvas"));
    brna.def_property_ui_text(prop, "Canvas Settings", "");
    prop = brna.def_property(srna, "brush_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("brush"));
    brna.def_property_ui_text(prop, "Brush Settings", "");
    prop = brna.def_property(srna, "ui_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_prop_dynamicpaint_type_items);
    brna.def_property_translation_context(prop, Some("Simulation"));
    brna.def_property_ui_text(prop, "Type", "");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_collision(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CollisionModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Collision Modifier", "Collision modifier defining modifier stack position used for collision");
    brna.def_struct_sdna(srna, "CollisionModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_PHYSICS);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "CollisionSettings");
    brna.def_property_pointer_funcs(prop, Some("rna_CollisionModifier_settings_get"), None, None, None);
    brna.def_property_ui_text(prop, "Settings", "");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_bevel(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_limit_method_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "None", "Bevel the entire mesh by a constant amount"),
        item(MOD_BEVEL_ANGLE, "ANGLE", 0, "Angle", "Only bevel edges with sharp enough angles between faces"),
        item(MOD_BEVEL_WEIGHT, "WEIGHT", 0, "Weight", "Use bevel weights to determine how much bevel is applied in edge mode"),
        item(MOD_BEVEL_VGROUP, "VGROUP", 0, "Vertex Group", "Use vertex group weights to select whether vertex or edge is beveled"),
    ];
    static prop_val_type_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_AMT_OFFSET, "OFFSET", 0, "Offset", "Amount is offset of new edges from original"),
        item(MOD_BEVEL_AMT_WIDTH, "WIDTH", 0, "Width", "Amount is width of new face"),
        item(MOD_BEVEL_AMT_DEPTH, "DEPTH", 0, "Depth", "Amount is perpendicular distance from original edge to bevel face"),
        item(MOD_BEVEL_AMT_PERCENT, "PERCENT", 0, "Percent", "Amount is percent of adjacent edge length"),
        item(MOD_BEVEL_AMT_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Amount is absolute distance along adjacent edge"),
    ];
    static prop_profile_type_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_PROFILE_SUPERELLIPSE, "SUPERELLIPSE", 0, "Superellipse", "The profile can be a concave or convex curve"),
        item(MOD_BEVEL_PROFILE_CUSTOM, "CUSTOM", 0, "Custom", "The profile can be any arbitrary path between its endpoints"),
    ];
    static prop_harden_normals_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_FACE_STRENGTH_NONE, "FSTR_NONE", 0, "None", "Do not set face strength"),
        item(MOD_BEVEL_FACE_STRENGTH_NEW, "FSTR_NEW", 0, "New", "Set face strength on new faces only"),
        item(MOD_BEVEL_FACE_STRENGTH_AFFECTED, "FSTR_AFFECTED", 0, "Affected", "Set face strength on new and affected faces only"),
        item(MOD_BEVEL_FACE_STRENGTH_ALL, "FSTR_ALL", 0, "All", "Set face strength on all faces"),
    ];
    static prop_miter_outer_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_MITER_SHARP, "MITER_SHARP", 0, "Sharp", "Outside of miter is sharp"),
        item(MOD_BEVEL_MITER_PATCH, "MITER_PATCH", 0, "Patch", "Outside of miter is squared-off patch"),
        item(MOD_BEVEL_MITER_ARC, "MITER_ARC", 0, "Arc", "Outside of miter is arc"),
    ];
    static prop_miter_inner_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_MITER_SHARP, "MITER_SHARP", 0, "Sharp", "Inside of miter is sharp"),
        item(MOD_BEVEL_MITER_ARC, "MITER_ARC", 0, "Arc", "Inside of miter is arc"),
    ];
    static prop_vmesh_method_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_VMESH_ADJ, "ADJ", 0, "Grid Fill", "Default patterned fill"),
        item(MOD_BEVEL_VMESH_CUTOFF, "CUTOFF", 0, "Cutoff", "A cut-off at the end of each profile before the intersection"),
    ];
    static prop_affect_items: &[EnumPropertyItem] = &[
        item(MOD_BEVEL_AFFECT_VERTICES, "VERTICES", 0, "Vertices", "Affect only vertices"),
        item(MOD_BEVEL_AFFECT_EDGES, "EDGES", 0, "Edges", "Affect only edges"),
    ];
    srna = brna.def_struct("BevelModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Bevel Modifier", "Bevel modifier to make edges and vertices more rounded");
    brna.def_struct_sdna(srna, "BevelModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_BEVEL);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "width", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Width", "Bevel amount");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "width_pct", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Width Percent", "Bevel amount for percentage method");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "segments", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("res"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Segments", "Number of segments for round edges/verts");
    brna.def_property_update(prop, 0, Some("rna_BevelModifier_update_segments"));
    prop = brna.def_property(srna, "affect", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("affect_type"));
    brna.def_property_enum_items(prop, prop_affect_items);
    brna.def_property_ui_text(prop, "Affect", "Affect edges or vertices");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "limit_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("lim_flags"));
    brna.def_property_enum_items(prop, prop_limit_method_items);
    brna.def_property_ui_text(prop, "Limit Method", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "edge_weight", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("edge_weight_name"));
    brna.def_property_ui_text(prop, "Edge Weight", "Attribute name for edge weight");
    brna.def_property_string_search_func(prop, Some("rna_BevelModifier_weight_attribute_visit_for_search"), PROP_STRING_SEARCH_SUGGESTION);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_weight", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vertex_weight_name"));
    brna.def_property_ui_text(prop, "Vertex Weight", "Attribute name for vertex weight");
    brna.def_property_string_search_func(prop, Some("rna_BevelModifier_weight_attribute_visit_for_search"), PROP_STRING_SEARCH_SUGGESTION);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "angle_limit", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("bevel_angle"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_range(prop, 0.0, 3.1415927, 10.0, 4);
    brna.def_property_ui_text(prop, "Angle", "Angle above which to bevel edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_BevelModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_BEVEL_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_clamp_overlap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flags"), MOD_BEVEL_OVERLAP_OK as i64);
    brna.def_property_ui_text(prop, "Clamp Overlap", "Clamp the width to avoid overlap");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("val_flags"));
    brna.def_property_enum_items(prop, prop_val_type_items);
    brna.def_property_ui_text(prop, "Width Type", "What distance Width measures");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "profile_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("profile_type"));
    brna.def_property_enum_items(prop, prop_profile_type_items);
    brna.def_property_ui_text(prop, "Profile Type", "The type of shape used to rebuild a beveled section");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "profile", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 2);
    brna.def_property_ui_text(prop, "Profile", "The profile shape (0.5 = round)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat"));
    brna.def_property_range(prop, -1.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Material Index", "Material index of generated faces, -1 for automatic");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "loop_slide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flags"), MOD_BEVEL_EVEN_WIDTHS as i64);
    brna.def_property_ui_text(prop, "Loop Slide", "Prefer sliding along edges to having even widths");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mark_seam", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_flags"), MOD_BEVEL_MARK_SEAM as i64);
    brna.def_property_ui_text(prop, "Mark Seams", "Mark Seams along beveled edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mark_sharp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_flags"), MOD_BEVEL_MARK_SHARP as i64);
    brna.def_property_ui_text(prop, "Mark Sharp", "Mark beveled edges as sharp");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "harden_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), -32768);
    brna.def_property_ui_text(prop, "Harden Normals", "Match normals of new faces to adjacent faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "face_strength_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("face_str_mode"));
    brna.def_property_enum_items(prop, prop_harden_normals_items);
    brna.def_property_ui_text(prop, "Face Strength", "Whether to set face strength, and which faces to set it on");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "miter_outer", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("miter_outer"));
    brna.def_property_enum_items(prop, prop_miter_outer_items);
    brna.def_property_ui_text(prop, "Outer Miter", "Pattern to use for outside of miters");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "miter_inner", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("miter_inner"));
    brna.def_property_enum_items(prop, prop_miter_inner_items);
    brna.def_property_ui_text(prop, "Inner Miter", "Pattern to use for inside of miters");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "spread", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("spread"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Spread", "Spread distance for inner miter arcs");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "custom_profile", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CurveProfile");
    brna.def_property_pointer_sdna(prop, None, Some("custom_profile"));
    brna.def_property_ui_text(prop, "Custom Profile Path", "The path for the custom profile");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vmesh_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("vmesh_method"));
    brna.def_property_enum_items(prop, prop_vmesh_method_items);
    brna.def_property_ui_text(prop, "Vertex Mesh Method", "The method to use to create the mesh at intersections");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_shrinkwrap(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ShrinkwrapModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Shrinkwrap Modifier", "Shrink wrapping modifier to shrink wrap and object to a target");
    brna.def_struct_sdna(srna, "ShrinkwrapModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SHRINKWRAP);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "wrap_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrinkType"));
    brna.def_property_enum_items(prop, rna_enum_shrinkwrap_type_items);
    brna.def_property_ui_text(prop, "Wrap Method", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "wrap_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrinkMode"));
    brna.def_property_enum_items(prop, rna_enum_modifier_shrinkwrap_mode_items);
    brna.def_property_ui_text(prop, "Snap Mode", "Select how vertices are constrained to the target surface");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "cull_face", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrinkOpts"));
    brna.def_property_enum_items(prop, rna_enum_shrinkwrap_face_cull_items);
    brna.def_property_enum_funcs(prop, Some("rna_ShrinkwrapModifier_face_cull_get"), Some("rna_ShrinkwrapModifier_face_cull_set"), None);
    brna.def_property_ui_text(prop, "Face Cull", "Stop vertices from projecting to a face on the target when facing towards/away");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Target", "Mesh target to shrink to");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ShrinkwrapModifier_target_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "auxiliary_target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("auxTarget"));
    brna.def_property_ui_text(prop, "Auxiliary Target", "Additional mesh target to shrink to");
    brna.def_property_pointer_funcs(prop, None, Some("rna_ShrinkwrapModifier_auxTarget_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgroup_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_ShrinkwrapModifier_vgroup_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("keepDist"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Offset", "Distance to keep from the target");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "project_limit", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("projLimit"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Project Limit", "Limit the distance used for projection (zero disables)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_project_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("projAxis"), MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS as i64);
    brna.def_property_ui_text(prop, "X", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_project_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("projAxis"), MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS as i64);
    brna.def_property_ui_text(prop, "Y", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_project_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("projAxis"), MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS as i64);
    brna.def_property_ui_text(prop, "Z", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "subsurf_levels", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("subsurfLevels"));
    brna.def_property_range(prop, 0.0, 6.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Subdivision Levels", "Number of subdivisions that must be performed before extracting vertices' positions and normals");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_negative_direction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrinkOpts"), MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR as i64);
    brna.def_property_ui_text(prop, "Negative", "Allow vertices to move in the negative direction of axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_positive_direction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrinkOpts"), MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR as i64);
    brna.def_property_ui_text(prop, "Positive", "Allow vertices to move in the positive direction of axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_invert_cull", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrinkOpts"), MOD_SHRINKWRAP_INVERT_CULL_TARGET as i64);
    brna.def_property_ui_text(prop, "Invert Cull", "When projecting in the negative direction invert the face cull mode");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrinkOpts"), MOD_SHRINKWRAP_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_mask(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static modifier_mask_mode_items: &[EnumPropertyItem] = &[
        item(MOD_MASK_MODE_VGROUP, "VERTEX_GROUP", 0, "Vertex Group", ""),
        item(MOD_MASK_MODE_ARM, "ARMATURE", 0, "Armature", ""),
    ];
    srna = brna.def_struct("MaskModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Mask Modifier", "Mask modifier to hide parts of the mesh");
    brna.def_struct_sdna(srna, "MaskModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MASK);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, modifier_mask_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "armature", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob_arm"));
    brna.def_property_ui_text(prop, "Armature", "Armature to use as source of bones to mask");
    brna.def_property_pointer_funcs(prop, None, Some("rna_MaskModifier_ob_arm_set"), None, Some("rna_Armature_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgroup"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_MaskModifier_vgroup_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MASK_INV as i64);
    brna.def_property_ui_text(prop, "Invert", "Use vertices that are not part of region defined");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MASK_SMOOTH as i64);
    brna.def_property_ui_text(prop, "Smooth", "Use vertex group weights to cut faces at the weight contour");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("threshold"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Threshold", "Weights over this threshold remain");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_simpledeform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static simple_deform_mode_items: &[EnumPropertyItem] = &[
        item(MOD_SIMPLEDEFORM_MODE_TWIST, "TWIST", 0, "Twist", "Rotate around the Z axis of the modifier space"),
        item(MOD_SIMPLEDEFORM_MODE_BEND, "BEND", 0, "Bend", "Bend the mesh over the Z axis of the modifier space"),
        item(MOD_SIMPLEDEFORM_MODE_TAPER, "TAPER", 0, "Taper", "Linearly scale along Z axis of the modifier space"),
        item(MOD_SIMPLEDEFORM_MODE_STRETCH, "STRETCH", 0, "Stretch", "Stretch the object along the Z axis of the modifier space"),
    ];
    srna = brna.def_struct("SimpleDeformModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "SimpleDeform Modifier", "Simple deformation modifier to apply effects such as twisting and bending");
    brna.def_struct_sdna(srna, "SimpleDeformModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SIMPLEDEFORM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "deform_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, simple_deform_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgroup_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_SimpleDeformModifier_vgroup_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "deform_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "Axis", "Deform around local axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "origin", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Origin", "Offset the origin and orientation of the deformation");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Factor", "Amount to deform object");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("factor"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 3);
    brna.def_property_ui_text(prop, "Angle", "Angle of deformation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "limits", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("limit"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 5.0, 2);
    brna.def_property_ui_text(prop, "Limits", "Lower/Upper limits for deform");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lock_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("axis"), MOD_SIMPLEDEFORM_LOCK_AXIS_X as i64);
    brna.def_property_ui_text(prop, "X", "Do not allow deformation along the X axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lock_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("axis"), MOD_SIMPLEDEFORM_LOCK_AXIS_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Do not allow deformation along the Y axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lock_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("axis"), MOD_SIMPLEDEFORM_LOCK_AXIS_Z as i64);
    brna.def_property_ui_text(prop, "Z", "Do not allow deformation along the Z axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SIMPLEDEFORM_FLAG_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_surface(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("SurfaceModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Surface Modifier", "Surface modifier defining modifier stack position used for surface fields");
    brna.def_struct_sdna(srna, "SurfaceModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_PHYSICS);
}

fn rna_def_modifier_solidify(brna: &mut BlenderRna) {
    static mode_items: &[EnumPropertyItem] = &[
        item(MOD_SOLIDIFY_MODE_EXTRUDE, "EXTRUDE", 0, "Simple", "Output a solidified version of a mesh by simple extrusion"),
        item(MOD_SOLIDIFY_MODE_NONMANIFOLD, "NON_MANIFOLD", 0, "Complex", "Output a manifold mesh even if the base mesh is non-manifold, where edges have 3 or more connecting faces. This method is slower."),
    ];
    static nonmanifold_thickness_mode_items: &[EnumPropertyItem] = &[
        item(MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_FIXED, "FIXED", 0, "Fixed", "Most basic thickness calculation"),
        item(MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_EVEN, "EVEN", 0, "Even", "Even thickness calculation which takes the angle between faces into account"),
        item(MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_CONSTRAINTS, "CONSTRAINTS", 0, "Constraints", "Thickness calculation using constraints, most advanced"),
    ];
    static nonmanifold_boundary_mode_items: &[EnumPropertyItem] = &[
        item(MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_NONE, "NONE", 0, "None", "No shape correction"),
        item(MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_ROUND, "ROUND", 0, "Round", "Round open perimeter shape"),
        item(MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_FLAT, "FLAT", 0, "Flat", "Flat open perimeter shape"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SolidifyModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Solidify Modifier", "Create a solid skin, compensating for sharp angles");
    brna.def_struct_sdna(srna, "SolidifyModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SOLIDIFY);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "solidify_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "Selects the used algorithm");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thickness", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Thickness", "Thickness of the shell");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thickness_clamp", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("offset_clamp"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Clamp", "Offset clamp based on geometry scale");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_thickness_angle_clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_OFFSET_ANGLE_CLAMP as i64);
    brna.def_property_ui_text(prop, "Angle Clamp", "Clamp thickness based on angles");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thickness_vertex_group", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("offset_fac_vg"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Vertex Group Factor", "Thickness factor to use for zero vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("offset_fac"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Offset", "Offset the thickness from the center");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "edge_crease_inner", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("crease_inner"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Inner Crease", "Assign a crease to inner edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "edge_crease_outer", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("crease_outer"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Outer Crease", "Assign a crease to outer edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "edge_crease_rim", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("crease_rim"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Rim Crease", "Assign a crease to the edges making up the rim");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material_offset", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat_ofs"));
    brna.def_property_range(prop, SHRT_MIN as f64, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Material Offset", "Offset material index of generated faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material_offset_rim", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat_ofs_rim"));
    brna.def_property_range(prop, SHRT_MIN as f64, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Rim Material Offset", "Offset material index of generated rim faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_SolidifyModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "shell_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("shell_defgrp_name"));
    brna.def_property_ui_text(prop, "Shell Vertex Group", "Vertex group that the generated shell geometry will be weighted to");
    brna.def_property_string_funcs(prop, None, None, Some("rna_SolidifyModifier_shell_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "rim_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("rim_defgrp_name"));
    brna.def_property_ui_text(prop, "Rim Vertex Group", "Vertex group that the generated rim geometry will be weighted to");
    brna.def_property_string_funcs(prop, None, None, Some("rna_SolidifyModifier_rim_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_rim", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_RIM as i64);
    brna.def_property_ui_text(prop, "Fill Rim", "Create edge loops between the inner and outer surfaces on face edges (slow, disable when not needed)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_even_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_EVEN as i64);
    brna.def_property_ui_text(prop, "Even Thickness", "Maintain thickness by adjusting for sharp corners (slow, disable when not needed)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_quality_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_NORMAL_CALC as i64);
    brna.def_property_ui_text(prop, "High Quality Normals", "Calculate normals which result in more even thickness (slow, disable when not needed)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_VGROUP_INV as i64);
    brna.def_property_ui_text(prop, "Vertex Group Invert", "Invert the vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_flat_faces", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_NONMANIFOLD_FLAT_FACES as i64);
    brna.def_property_ui_text(prop, "Flat Faces", "Make faces use the minimal vertex weight assigned to their vertices (ensures new faces remain parallel to their original ones, slow, disable when not needed)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_flip_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_FLIP as i64);
    brna.def_property_ui_text(prop, "Flip Normals", "Invert the face direction");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_rim_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SOLIDIFY_NOSHELL as i64);
    brna.def_property_ui_text(prop, "Only Rim", "Only add the rim to the original data");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "nonmanifold_thickness_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("nonmanifold_offset_mode"));
    brna.def_property_enum_items(prop, nonmanifold_thickness_mode_items);
    brna.def_property_ui_text(prop, "Thickness Mode", "Selects the used thickness algorithm");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "nonmanifold_boundary_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, nonmanifold_boundary_mode_items);
    brna.def_property_ui_text(prop, "Boundary Shape", "Selects the boundary adjustment algorithm");
    brna.def_property_translation_context(prop, Some("Mesh"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "nonmanifold_merge_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("merge_tolerance"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 4);
    brna.def_property_ui_text(prop, "Merge Threshold", "Distance within which degenerated geometry is merged");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "bevel_convex", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("bevel_convex"));
    brna.def_property_range(prop, -1.0, 1.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Bevel Convex", "Edge bevel weight to be added to outside edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_screw(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ScrewModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Screw Modifier", "Revolve edges");
    brna.def_struct_sdna(srna, "ScrewModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SCREW);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob_axis"));
    brna.def_property_ui_text(prop, "Object", "Object to define the screw axis");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "steps", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 512.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Steps", "Number of steps in the revolution");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "render_steps", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 512.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Render Steps", "Number of steps in the revolution");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("iter"));
    brna.def_property_range(prop, 1.0, 10000.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Iterations", "Number of times to apply the screw operation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "Axis", "Screw axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, -1);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Angle", "Angle of revolution");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "screw_offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("screw_ofs"));
    brna.def_property_ui_text(prop, "Screw", "Offset the revolution along its axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "merge_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("merge_dist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 4);
    brna.def_property_ui_text(prop, "Merge Distance", "Limit below which to merge vertices");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal_flip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_NORMAL_FLIP as i64);
    brna.def_property_ui_text(prop, "Flip", "Flip normals of lathed faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normal_calculate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_NORMAL_CALC as i64);
    brna.def_property_ui_text(prop, "Calculate Order", "Calculate the order of edges (needed for meshes, but not curves)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_object_screw_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_OBJECT_OFFSET as i64);
    brna.def_property_ui_text(prop, "Object Screw", "Use the distance between the objects to make a screw");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_merge_vertices", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_MERGE as i64);
    brna.def_property_ui_text(prop, "Merge Vertices", "Merge adjacent vertices (screw offset must be zero)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_smooth_shade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_SMOOTH_SHADING as i64);
    brna.def_property_ui_text(prop, "Smooth Shading", "Output faces with smooth shading rather than flat shaded");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_stretch_u", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_UV_STRETCH_U as i64);
    brna.def_property_ui_text(prop, "Stretch U", "Stretch the U coordinates between 0 and 1 when UVs are present");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_stretch_v", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SCREW_UV_STRETCH_V as i64);
    brna.def_property_ui_text(prop, "Stretch V", "Stretch the V coordinates between 0 and 1 when UVs are present");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_uvwarp(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UVWarpModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "UVWarp Modifier", "Add target position to UV coordinates");
    brna.def_struct_sdna(srna, "UVWarpModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_UVPROJECT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "axis_u", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("axis_u"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "U-Axis", "Pole axis for rotation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "axis_v", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("axis_v"));
    brna.def_property_enum_items(prop, rna_enum_axis_xyz_items);
    brna.def_property_ui_text(prop, "V-Axis", "Pole axis for rotation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "center", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("center"));
    brna.def_property_ui_text(prop, "UV Center", "Center point for rotate/scale");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Offset", "2D Offset for the warp");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_ui_text(prop, "Scale", "2D Scale for the warp");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_ui_text(prop, "Rotation", "2D Rotation for the warp");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object_from", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("object_src"));
    brna.def_property_ui_text(prop, "Object From", "Object defining offset");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "bone_from", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("bone_src"));
    brna.def_property_ui_text(prop, "Bone From", "Bone defining offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "object_to", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("object_dst"));
    brna.def_property_ui_text(prop, "Object To", "Object defining offset");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "bone_to", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("bone_dst"));
    brna.def_property_ui_text(prop, "Bone To", "Bone defining offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgroup_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_UVWarpModifier_vgroup_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_UVWARP_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "uv_layer", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("uvlayer_name"));
    brna.def_property_ui_text(prop, "UV Map", "UV map name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_UVWarpModifier_uvlayer_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_weightvg_mask(brna: &mut BlenderRna, srna: StructId, mask_flags: &'static str, invert_vgroup_mask_flag: i32, mask_vgroup_setter: &'static str, mask_uvlayer_setter: &'static str) {
    static weightvg_mask_tex_map_items: &[EnumPropertyItem] = &[
        item(MOD_DISP_MAP_LOCAL, "LOCAL", 0, "Local", "Use local generated coordinates"),
        item(MOD_DISP_MAP_GLOBAL, "GLOBAL", 0, "Global", "Use global coordinates"),
        item(MOD_DISP_MAP_OBJECT, "OBJECT", 0, "Object", "Use local generated coordinates of another object"),
        item(MOD_DISP_MAP_UV, "UV", 0, "UV", "Use coordinates from a UV layer"),
    ];
    static weightvg_mask_tex_used_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_MASK_TEX_USE_INT, "INT", 0, "Intensity", ""),
        item(MOD_WVG_MASK_TEX_USE_RED, "RED", 0, "Red", ""),
        item(MOD_WVG_MASK_TEX_USE_GREEN, "GREEN", 0, "Green", ""),
        item(MOD_WVG_MASK_TEX_USE_BLUE, "BLUE", 0, "Blue", ""),
        item(MOD_WVG_MASK_TEX_USE_HUE, "HUE", 0, "Hue", ""),
        item(MOD_WVG_MASK_TEX_USE_SAT, "SAT", 0, "Saturation", ""),
        item(MOD_WVG_MASK_TEX_USE_VAL, "VAL", 0, "Value", ""),
        item(MOD_WVG_MASK_TEX_USE_ALPHA, "ALPHA", 0, "Alpha", ""),
    ];
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mask_constant", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Influence", "Global influence of current modifications on vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mask_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("mask_defgrp_name"));
    brna.def_property_ui_text(prop, "Mask Vertex Group", "Masking vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some(mask_vgroup_setter));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_mask_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some(mask_flags), invert_vgroup_mask_flag as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group mask influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mask_texture", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Masking Tex", "Masking texture");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "mask_tex_use_channel", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_mask_tex_used_items);
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_ui_text(prop, "Use Channel", "Which texture channel to use for masking");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mask_tex_mapping", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_mask_tex_map_items);
    brna.def_property_ui_text(prop, "Texture Coordinates", "Which texture coordinates to use for mapping");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "mask_tex_uv_layer", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("mask_tex_uvlayer_name"));
    brna.def_property_ui_text(prop, "UV Map", "UV map name");
    brna.def_property_string_funcs(prop, None, None, Some(mask_uvlayer_setter));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mask_tex_map_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mask_tex_map_obj"));
    brna.def_property_ui_text(prop, "Texture Coordinate Object", "Which object to take texture coordinates from");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "mask_tex_map_bone", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("mask_tex_map_bone"));
    brna.def_property_ui_text(prop, "Texture Coordinate Bone", "Which bone to take texture coordinates from");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_weightvgedit(brna: &mut BlenderRna) {
    static weightvg_edit_falloff_type_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_MAPPING_NONE, "LINEAR", ICON_LINCURVE, "Linear", "Null action"),
        item(MOD_WVG_MAPPING_CURVE, "CURVE", ICON_RNDCURVE, "Custom Curve", ""),
        item(MOD_WVG_MAPPING_SHARP, "SHARP", ICON_SHARPCURVE, "Sharp", ""),
        item(MOD_WVG_MAPPING_SMOOTH, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", ""),
        item(MOD_WVG_MAPPING_ROOT, "ROOT", ICON_ROOTCURVE, "Root", ""),
        item(MOD_WVG_MAPPING_SPHERE, "ICON_SPHERECURVE", ICON_SPHERECURVE, "Sphere", ""),
        item(MOD_WVG_MAPPING_RANDOM, "RANDOM", ICON_RNDCURVE, "Random", ""),
        item(MOD_WVG_MAPPING_STEP, "STEP", ICON_IPO_CONSTANT, "Median Step", "Map all values below 0.5 to 0.0, and all others to 1.0"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VertexWeightEditModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "WeightVG Edit Modifier", "Edit the weights of vertices in a group");
    brna.def_struct_sdna(srna, "WeightVGEditModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_VERTEX_WEIGHT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WeightVGEditModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_edit_falloff_type_items);
    brna.def_property_ui_text(prop, "Falloff Type", "How weights are mapped to their new values");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edit_flags"), MOD_WVG_INVERT_FALLOFF as i64);
    brna.def_property_ui_text(prop, "Invert Falloff", "Invert the resulting falloff weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edit_flags"), MOD_WVG_EDIT_WEIGHTS_NORMALIZE as i64);
    brna.def_property_ui_text(prop, "Normalize Weights", "Normalize the resulting weights (otherwise they are only clamped within 0.0 to 1.0 range)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "map_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("cmap_curve"));
    brna.def_property_ui_text(prop, "Mapping Curve", "Custom mapping curve");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_add", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edit_flags"), MOD_WVG_EDIT_ADD2VG as i64);
    brna.def_property_ui_text(prop, "Group Add", "Add vertices with weight over threshold to vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_remove", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edit_flags"), MOD_WVG_EDIT_REMFVG as i64);
    brna.def_property_ui_text(prop, "Group Remove", "Remove vertices with weight below threshold from vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "default_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Default Weight", "Default weight a vertex will have if it is not in the vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "add_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("add_threshold"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Add Threshold", "Lower (inclusive) bound for a vertex's weight to be added to the vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "remove_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rem_threshold"));
    brna.def_property_range(prop, -1000.0, 1000.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Remove Threshold", "Upper (inclusive) bound for a vertex's weight to be removed from the vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    rna_def_modifier_weightvg_mask(brna, srna, "edit_flags", MOD_WVG_EDIT_INVERT_VGROUP_MASK, "rna_WeightVGEditModifier_mask_defgrp_name_set", "rna_WeightVGEditModifier_mask_tex_uvlayer_name_set");
}

fn rna_def_modifier_weightvgmix(brna: &mut BlenderRna) {
    static weightvg_mix_modes_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_MIX_SET, "SET", 0, "Replace", "Replace VGroup A's weights by VGroup B's ones"),
        item(MOD_WVG_MIX_ADD, "ADD", 0, "Add", "Add VGroup B's weights to VGroup A's ones"),
        item(MOD_WVG_MIX_SUB, "SUB", 0, "Subtract", "Subtract VGroup B's weights from VGroup A's ones"),
        item(MOD_WVG_MIX_MUL, "MUL", 0, "Multiply", "Multiply VGroup A's weights by VGroup B's ones"),
        item(MOD_WVG_MIX_DIV, "DIV", 0, "Divide", "Divide VGroup A's weights by VGroup B's ones"),
        item(MOD_WVG_MIX_DIF, "DIF", 0, "Difference", "Difference between VGroup A's and VGroup B's weights"),
        item(MOD_WVG_MIX_AVG, "AVG", 0, "Average", "Average value of VGroup A's and VGroup B's weights"),
        item(MOD_WVG_MIX_MIN, "MIN", 0, "Minimum", "Minimum of VGroup A's and VGroup B's weights"),
        item(MOD_WVG_MIX_MAX, "MAX", 0, "Maximum", "Maximum of VGroup A's and VGroup B's weights"),
    ];
    static weightvg_mix_set_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_SET_ALL, "ALL", 0, "All", "Affect all vertices (might add some to VGroup A)"),
        item(MOD_WVG_SET_A, "A", 0, "VGroup A", "Affect vertices in VGroup A"),
        item(MOD_WVG_SET_B, "B", 0, "VGroup B", "Affect vertices in VGroup B (might add some to VGroup A)"),
        item(MOD_WVG_SET_OR, "OR", 0, "VGroup A or B", "Affect vertices in at least one of both VGroups (might add some to VGroup A)"),
        item(MOD_WVG_SET_AND, "AND", 0, "VGroup A and B", "Affect vertices in both groups"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VertexWeightMixModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "WeightVG Mix Modifier", "Mix the weights of two vertex groups");
    brna.def_struct_sdna(srna, "WeightVGMixModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_VERTEX_WEIGHT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "vertex_group_a", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name_a"));
    brna.def_property_ui_text(prop, "Vertex Group A", "First vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WeightVGMixModifier_defgrp_name_a_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group_b", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name_b"));
    brna.def_property_ui_text(prop, "Vertex Group B", "Second vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WeightVGMixModifier_defgrp_name_b_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group_a", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WVG_MIX_INVERT_VGROUP_A as i64);
    brna.def_property_ui_text(prop, "Invert Weights A", "Invert the influence of vertex group A");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group_b", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WVG_MIX_INVERT_VGROUP_B as i64);
    brna.def_property_ui_text(prop, "Invert Weights B", "Invert the influence of vertex group B");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "default_weight_a", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Default Weight A", "Default weight a vertex will have if it is not in the first A vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "default_weight_b", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Default Weight B", "Default weight a vertex will have if it is not in the second B vgroup");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_mix_modes_items);
    brna.def_property_ui_text(prop, "Mix Mode", "How weights from vgroup B affect weights of vgroup A");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mix_set", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_mix_set_items);
    brna.def_property_ui_text(prop, "Vertex Set", "Which vertices should be affected");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WVG_MIX_WEIGHTS_NORMALIZE as i64);
    brna.def_property_ui_text(prop, "Normalize Weights", "Normalize the resulting weights (otherwise they are only clamped within 0.0 to 1.0 range)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    rna_def_modifier_weightvg_mask(brna, srna, "flag", MOD_WVG_MIX_INVERT_VGROUP_MASK, "rna_WeightVGMixModifier_mask_defgrp_name_set", "rna_WeightVGMixModifier_mask_tex_uvlayer_name_set");
}

fn rna_def_modifier_weightvgproximity(brna: &mut BlenderRna) {
    static weightvg_proximity_modes_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_PROXIMITY_OBJECT, "OBJECT", 0, "Object", "Use distance between affected and target objects"),
        item(MOD_WVG_PROXIMITY_GEOMETRY, "GEOMETRY", 0, "Geometry", "Use distance between affected object's vertices and target object, or target object's geometry"),
    ];
    static proximity_geometry_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_PROXIMITY_GEOM_VERTS, "VERTEX", 0, "Vertex", "Compute distance to nearest vertex"),
        item(MOD_WVG_PROXIMITY_GEOM_EDGES, "EDGE", 0, "Edge", "Compute distance to nearest edge"),
        item(MOD_WVG_PROXIMITY_GEOM_FACES, "FACE", 0, "Face", "Compute distance to nearest face"),
    ];
    static weightvg_proximity_falloff_type_items: &[EnumPropertyItem] = &[
        item(MOD_WVG_MAPPING_NONE, "LINEAR", ICON_LINCURVE, "Linear", "Null action"),
        item(MOD_WVG_MAPPING_CURVE, "CURVE", ICON_RNDCURVE, "Custom Curve", ""),
        item(MOD_WVG_MAPPING_SHARP, "SHARP", ICON_SHARPCURVE, "Sharp", ""),
        item(MOD_WVG_MAPPING_SMOOTH, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", ""),
        item(MOD_WVG_MAPPING_ROOT, "ROOT", ICON_ROOTCURVE, "Root", ""),
        item(MOD_WVG_MAPPING_SPHERE, "ICON_SPHERECURVE", ICON_SPHERECURVE, "Sphere", ""),
        item(MOD_WVG_MAPPING_RANDOM, "RANDOM", ICON_RNDCURVE, "Random", ""),
        item(MOD_WVG_MAPPING_STEP, "STEP", ICON_IPO_CONSTANT, "Median Step", "Map all values below 0.5 to 0.0, and all others to 1.0"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VertexWeightProximityModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "WeightVG Proximity Modifier", "Set the weights of vertices in a group from a target object's distance");
    brna.def_struct_sdna(srna, "WeightVGProximityModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_VERTEX_WEIGHT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WeightVGProximityModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "proximity_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_proximity_modes_items);
    brna.def_property_enum_default(prop, MOD_WVG_PROXIMITY_GEOMETRY);
    brna.def_property_ui_text(prop, "Proximity Mode", "Which distances to target object to use");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "proximity_geometry", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("proximity_flags"));
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, proximity_geometry_items);
    brna.def_property_enum_default(prop, MOD_WVG_PROXIMITY_GEOM_FACES);
    brna.def_property_ui_text(prop, "Proximity Geometry", "Use the shortest computed distance to target object's geometry as weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("proximity_ob_target"));
    brna.def_property_ui_text(prop, "Target Object", "Object to calculate vertices distances from");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "min_dist", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 10.0, -1);
    brna.def_property_ui_text(prop, "Lowest", "Distance mapping to weight 0.0");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "max_dist", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 10.0, -1);
    brna.def_property_ui_text(prop, "Highest", "Distance mapping to weight 1.0");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, weightvg_proximity_falloff_type_items);
    brna.def_property_ui_text(prop, "Falloff Type", "How weights are mapped to their new values");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proximity_flags"), MOD_WVG_PROXIMITY_INVERT_FALLOFF as i64);
    brna.def_property_ui_text(prop, "Invert Falloff", "Invert the resulting falloff weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proximity_flags"), MOD_WVG_PROXIMITY_WEIGHTS_NORMALIZE as i64);
    brna.def_property_ui_text(prop, "Normalize Weights", "Normalize the resulting weights (otherwise they are only clamped within 0.0 to 1.0 range)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "map_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("cmap_curve"));
    brna.def_property_ui_text(prop, "Mapping Curve", "Custom mapping curve");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    rna_def_modifier_weightvg_mask(brna, srna, "proximity_flags", MOD_WVG_PROXIMITY_INVERT_VGROUP_MASK, "rna_WeightVGProximityModifier_mask_defgrp_name_set", "rna_WeightVGProximityModifier_mask_tex_uvlayer_name_set");
}

fn rna_def_modifier_remesh(brna: &mut BlenderRna) {
    static mode_items: &[EnumPropertyItem] = &[
        item(MOD_REMESH_CENTROID, "BLOCKS", 0, "Blocks", "Output a blocky surface with no smoothing"),
        item(MOD_REMESH_MASS_POINT, "SMOOTH", 0, "Smooth", "Output a smooth surface with no sharp-features detection"),
        item(MOD_REMESH_SHARP_FEATURES, "SHARP", 0, "Sharp", "Output a surface that reproduces sharp edges and corners from the input mesh"),
        item(MOD_REMESH_VOXEL, "VOXEL", 0, "Voxel", "Output a mesh corresponding to the volume of the original mesh"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("RemeshModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Remesh Modifier", "Generate a new surface with regular topology that follows the shape of the input mesh");
    brna.def_struct_sdna(srna, "RemeshModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_REMESH);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_translation_context(prop, Some("Modifier"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, 0.99, 0.01, 4);
    brna.def_property_range(prop, 0.0, 0.99);
    brna.def_property_ui_text(prop, "Scale", "The ratio of the largest dimension of the model over the size of the grid");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Threshold", "If removing disconnected pieces, minimum size of components to preserve as a ratio of the number of polygons in the largest component");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "octree_depth", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("depth"));
    brna.def_property_range(prop, 1.0, 24.0);
    brna.def_property_ui_range(prop, 1.0, 12.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Octree Depth", "Resolution of the octree; higher values give finer details");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "sharpness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hermite_num"));
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Sharpness", "Tolerance for outliers; lower values filter noise while higher values will reproduce edges closer to the input");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "voxel_size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("voxel_size"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 2.0, 0.1, 3);
    brna.def_property_ui_scale_type(prop, PROP_SCALE_LOG);
    brna.def_property_ui_text(prop, "Voxel Size", "Size of the voxel in object space used for volume evaluation. Lower values preserve finer details.");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "adaptivity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("adaptivity"));
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Adaptivity", "Reduces the final face count by simplifying geometry where detail is not needed, generating triangles. A value greater than 0 disables Fix Poles.");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_remove_disconnected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_REMESH_FLOOD_FILL as i64);
    brna.def_property_ui_text(prop, "Remove Disconnected", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_smooth_shade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_REMESH_SMOOTH_SHADING as i64);
    brna.def_property_ui_text(prop, "Smooth Shading", "Output faces with smooth shading rather than flat shaded");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_ocean(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static geometry_items: &[EnumPropertyItem] = &[
        item(MOD_OCEAN_GEOM_GENERATE, "GENERATE", 0, "Generate", "Generate ocean surface geometry at the specified resolution"),
        item(MOD_OCEAN_GEOM_DISPLACE, "DISPLACE", 0, "Displace", "Displace existing geometry according to simulation"),
    ];
    static spectrum_items: &[EnumPropertyItem] = &[
        item(MOD_OCEAN_SPECTRUM_PHILLIPS, "PHILLIPS", 0, "Turbulent Ocean", "Use for turbulent seas with foam"),
        item(MOD_OCEAN_SPECTRUM_PIERSON_MOSKOWITZ, "PIERSON_MOSKOWITZ", 0, "Established Ocean", "Use for a large area, established ocean (Pierson-Moskowitz method)"),
        item(MOD_OCEAN_SPECTRUM_JONSWAP, "JONSWAP", 0, "Established Ocean (Sharp Peaks)", "Use for established oceans ('JONSWAP', Pierson-Moskowitz method) with peak sharpening"),
        item(MOD_OCEAN_SPECTRUM_TEXEL_MARSEN_ARSLOE, "TEXEL_MARSEN_ARSLOE", 0, "Shallow Water", "Use for shallow water ('JONSWAP', 'TMA' - Texel-Marsen-Arsloe method)"),
    ];
    srna = brna.def_struct("OceanModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Ocean Modifier", "Simulate an ocean surface");
    brna.def_struct_sdna(srna, "OceanModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_OCEAN);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "geometry_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("geometry_mode"));
    brna.def_property_enum_items(prop, geometry_items);
    brna.def_property_ui_text(prop, "Geometry", "Method of modifying geometry");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("size"));
    brna.def_property_ui_text(prop, "Size", "Surface scale factor (does not affect the height of the waves)");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "repeat_x", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("repeat_x"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Repeat X", "Repetitions of the generated surface in X");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "repeat_y", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("repeat_y"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Repeat Y", "Repetitions of the generated surface in Y");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_OCEAN_GENERATE_NORMALS as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Generate Normals", "Output normals for bump mapping - disabling can speed up performance if it's not needed");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "use_foam", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_OCEAN_GENERATE_FOAM as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Generate Foam", "Generate foam mask as a vertex color channel");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "use_spray", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_OCEAN_GENERATE_SPRAY as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Generate Spray Map", "Generate map of spray direction as a vertex color channel");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "invert_spray", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_OCEAN_INVERT_SPRAY as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Invert Spray", "Invert the spray direction map");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "spray_layer_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("spraylayername"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Spray Map", "Name of the vertex color layer used for the spray direction map");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "resolution", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("resolution"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 32.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Render Resolution", "Resolution of the generated surface for rendering and baking");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "viewport_resolution", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("viewport_resolution"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, 1024.0);
    brna.def_property_ui_range(prop, 1.0, 32.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Viewport Resolution", "Viewport resolution of the generated surface");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "spatial_size", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("spatial_size"));
    brna.def_property_ui_range(prop, 1.0, 512.0, 2.0, -1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Spatial Size", "Size of the simulation domain (in meters), and of the generated geometry (in BU)");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "wind_velocity", PROP_FLOAT, PROP_VELOCITY);
    brna.def_property_float_sdna(prop, None, Some("wind_velocity"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Wind Velocity", "Wind speed");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "damping", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("damp"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Damping", "Damp reflected waves going in opposite direction to the wind");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "wave_scale_min", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("smallest_wave"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Smallest Wave", "Shortest allowed wavelength");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "wave_alignment", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("wave_alignment"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Wave Alignment", "How much the waves are aligned to each other");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "wave_direction", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("wave_direction"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Wave Direction", "Main direction of the waves when they are (partially) aligned");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "wave_scale", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("wave_scale"));
    brna.def_property_ui_text(prop, "Wave Scale", "Scale of the displacement effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "depth", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("depth"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Depth", "Depth of the solid ground below the water surface");
    brna.def_property_ui_range(prop, 0.0, 250.0, 1.0, -1);
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "foam_coverage", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("foam_coverage"));
    brna.def_property_ui_text(prop, "Foam Coverage", "Amount of generated foam");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "bake_foam_fade", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("foam_fade"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Foam Fade", "How much foam accumulates over time (baked ocean only)");
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, -1);
    brna.def_property_update(prop, 0, None);
    prop = brna.def_property(srna, "foam_layer_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("foamlayername"));
    brna.def_property_ui_text(prop, "Foam Layer Name", "Name of the vertex color layer used for foam");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "choppiness", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("chop_amount"));
    brna.def_property_ui_text(prop, "Choppiness", "Choppiness of the wave's crest (adds some horizontal component to the displacement)");
    brna.def_property_ui_range(prop, 0.0, 4.0, 3.0, -1);
    brna.def_property_float_funcs(prop, None, Some("rna_OceanModifier_ocean_chop_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "time", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("time"));
    brna.def_property_ui_text(prop, "Time", "Current time of the simulation");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "spectrum", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("spectrum"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, spectrum_items);
    brna.def_property_ui_text(prop, "Spectrum", "Spectrum to use");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "fetch_jonswap", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("fetch_jonswap"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Fetch", "This is the distance from a lee shore, called the fetch, or the distance over which the wind blows with constant velocity. Used by 'JONSWAP' and 'TMA' models.");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "sharpen_peak_jonswap", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("sharpen_peak_jonswap"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Sharpen Peak", "Peak sharpening for 'JONSWAP' and 'TMA' models");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "random_seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("seed"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Random Seed", "Seed of the random generator");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("bakestart"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Bake Start", "Start frame of the ocean baking");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("bakeend"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Bake End", "End frame of the ocean baking");
    brna.def_property_update(prop, 0, Some("rna_OceanModifier_init_update"));
    prop = brna.def_property(srna, "is_cached", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cached"), 1);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Ocean is Cached", "Whether the ocean is using cached data or simulating");
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("cachepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "Cache Path", "Path to a folder to store external baked images");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_skin(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SkinModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Skin Modifier", "Generate Skin");
    brna.def_struct_sdna(srna, "SkinModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SKIN);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "branch_smoothing", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Branch Smoothing", "Smooth complex geometry around branches");
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_smooth_shade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_SKIN_SMOOTH_SHADING as i64);
    brna.def_property_ui_text(prop, "Smooth Shading", "Output faces with smooth shading rather than flat shaded");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_x_symmetry", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_axes"), MOD_SKIN_SYMM_X as i64);
    brna.def_property_ui_text(prop, "X", "Avoid making unsymmetrical quads across the X axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_y_symmetry", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_axes"), MOD_SKIN_SYMM_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Avoid making unsymmetrical quads across the Y axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_z_symmetry", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("symmetry_axes"), MOD_SKIN_SYMM_Z as i64);
    brna.def_property_ui_text(prop, "Z", "Avoid making unsymmetrical quads across the Z axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_triangulate(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TriangulateModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Triangulate Modifier", "Triangulate Mesh");
    brna.def_struct_sdna(srna, "TriangulateModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_TRIANGULATE);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "quad_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("quad_method"));
    brna.def_property_enum_items(prop, rna_enum_modifier_triangulate_quad_method_items);
    brna.def_property_ui_text(prop, "Quad Method", "Method for splitting the quads into triangles");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "ngon_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("ngon_method"));
    brna.def_property_enum_items(prop, rna_enum_modifier_triangulate_ngon_method_items);
    brna.def_property_ui_text(prop, "N-gon Method", "Method for splitting the n-gons into triangles");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "min_vertices", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("min_vertices"));
    brna.def_property_range(prop, 4.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Minimum Vertices", "Triangulate only polygons with vertex count greater than or equal to this number");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "keep_custom_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_TRIANGULATE_KEEP_CUSTOMLOOP_NORMALS as i64);
    brna.def_property_ui_text(prop, "Keep Normals", "Try to preserve custom normals.\nWarning: Depending on chosen triangulation method, shading may not be fully preserved, \"Fixed\" method usually gives the best result here");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_meshcache(brna: &mut BlenderRna) {
    static prop_format_type_items: &[EnumPropertyItem] = &[
        item(MOD_MESHCACHE_TYPE_MDD, "MDD", 0, "MDD", ""),
        item(MOD_MESHCACHE_TYPE_PC2, "PC2", 0, "PC2", ""),
    ];
    static prop_deform_mode_items: &[EnumPropertyItem] = &[
        item(MOD_MESHCACHE_DEFORM_OVERWRITE, "OVERWRITE", 0, "Overwrite", "Replace vertex coordinates with cached values"),
        item(MOD_MESHCACHE_DEFORM_INTEGRATE, "INTEGRATE", 0, "Integrate", "Integrate deformation from this modifier's input with the mesh-cache coordinates (useful for shape keys)"),
    ];
    static prop_interpolation_type_items: &[EnumPropertyItem] = &[
        item(MOD_MESHCACHE_INTERP_NONE, "NONE", 0, "None", ""),
        item(MOD_MESHCACHE_INTERP_LINEAR, "LINEAR", 0, "Linear", ""),
    ];
    static prop_time_type_items: &[EnumPropertyItem] = &[
        item(MOD_MESHCACHE_TIME_FRAME, "FRAME", 0, "Frame", "Control playback using a frame-number (ignoring time FPS and start frame from the file)"),
        item(MOD_MESHCACHE_TIME_SECONDS, "TIME", 0, "Time", "Control playback using time in seconds"),
        item(MOD_MESHCACHE_TIME_FACTOR, "FACTOR", 0, "Factor", "Control playback using a value between 0 and 1"),
    ];
    static prop_time_play_items: &[EnumPropertyItem] = &[
        item(MOD_MESHCACHE_PLAY_CFEA, "SCENE", 0, "Scene", "Use the time from the scene"),
        item(MOD_MESHCACHE_PLAY_EVAL, "CUSTOM", 0, "Custom", "Use the modifier's own time evaluation"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshCacheModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Cache Modifier", "Cache Mesh");
    brna.def_struct_sdna(srna, "MeshCacheModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MESHDEFORM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "cache_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_format_type_items);
    brna.def_property_ui_text(prop, "Format", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("interp"));
    brna.def_property_enum_items(prop, prop_interpolation_type_items);
    brna.def_property_ui_text(prop, "Interpolation", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "time_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("time_mode"));
    brna.def_property_enum_items(prop, prop_time_type_items);
    brna.def_property_ui_text(prop, "Time Mode", "Method to control playback time");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "play_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("play_mode"));
    brna.def_property_enum_items(prop, prop_time_play_items);
    brna.def_property_ui_text(prop, "Play Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "deform_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("deform_mode"));
    brna.def_property_enum_items(prop, prop_deform_mode_items);
    brna.def_property_ui_text(prop, "Deform Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File Path", "Path to external displacements file");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Influence", "Influence of the deformation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Name of the Vertex Group which determines the influence of the modifier per point");
    brna.def_property_string_funcs(prop, None, None, Some("rna_MeshCacheModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_MESHCACHE_INVERT_VERTEX_GROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "forward_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("forward_axis"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_ui_text(prop, "Forward", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "up_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("up_axis"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_ui_text(prop, "Up", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "flip_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("flip_axis"), MOD_MESHCACHE_FLIP_AXIS_X as i64, 3);
    brna.def_property_ui_text(prop, "Flip Axis", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("frame_start"));
    brna.def_property_range(prop, -1048574.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Frame Start", "Add this to the start frame");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frame_scale"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Frame Scale", "Evaluation time in seconds");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "eval_frame", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("eval_frame"));
    brna.def_property_range(prop, MINFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Evaluation Frame", "The frame to evaluate (starting at 0)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "eval_time", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("eval_time"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Evaluation Time", "Evaluation time in seconds");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "eval_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("eval_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Evaluation Factor", "Evaluation time in seconds");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_meshseqcache(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MeshSequenceCacheModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Cache Modifier", "Cache Mesh");
    brna.def_struct_sdna(srna, "MeshSeqCacheModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MESHDEFORM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "cache_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("cache_file"));
    brna.def_property_struct_type(prop, "CacheFile");
    brna.def_property_ui_text(prop, "Cache File", "");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "object_path", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Object Path", "Path to the object in the Alembic archive used to lookup geometric data");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    static read_flag_items: &[EnumPropertyItem] = &[
        item(MOD_MESHSEQ_READ_VERT, "VERT", 0, "Vertex", ""),
        item(MOD_MESHSEQ_READ_POLY, "POLY", 0, "Faces", ""),
        item(MOD_MESHSEQ_READ_UV, "UV", 0, "UV", ""),
        item(MOD_MESHSEQ_READ_COLOR, "COLOR", 0, "Color", ""),
        item(MOD_MESHSEQ_READ_ATTRIBUTES, "ATTRIBUTES", 0, "Attributes", ""),
    ];
    prop = brna.def_property(srna, "read_data", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_sdna(prop, None, Some("read_flag"));
    brna.def_property_enum_items(prop, read_flag_items);
    brna.def_property_ui_text(prop, "Read Data", "Data to read from the cache");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_vertex_interpolation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("read_flag"), MOD_MESHSEQ_INTERPOLATE_VERTICES as i64);
    brna.def_property_ui_text(prop, "Vertex Interpolation", "Allow interpolation of vertex positions");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "velocity_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("velocity_scale"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Velocity Scale", "Multiplier used to control the magnitude of the velocity vectors for time effects");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_laplaciandeform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LaplacianDeformModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Laplacian Deform Modifier", "Mesh deform modifier");
    brna.def_struct_sdna(srna, "LaplacianDeformModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MESHDEFORM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("anchor_grp_name"));
    brna.def_property_ui_text(prop, "Anchor Weights", "Name of Vertex Group which determines Anchors");
    brna.def_property_string_funcs(prop, None, None, Some("rna_LaplacianDeformModifier_anchor_grp_name_set"));
    prop = brna.def_property(srna, "iterations", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("repeat"));
    brna.def_property_ui_range(prop, 1.0, 50.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Repeat", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "is_bind", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_LaplacianDeformModifier_is_bind_get"), None);
    brna.def_property_ui_text(prop, "Bound", "Whether geometry has been bound to anchors");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_LAPLACIANDEFORM_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_weld(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static mode_items: &[EnumPropertyItem] = &[
        item(MOD_WELD_MODE_ALL, "ALL", 0, "All", "Full merge by distance"),
        item(MOD_WELD_MODE_CONNECTED, "CONNECTED", 0, "Connected", "Only merge along the edges"),
    ];
    srna = brna.def_struct("WeldModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Weld Modifier", "Weld modifier");
    brna.def_struct_sdna(srna, "WeldModifierData");
    brna.def_struct_ui_icon(srna, ICON_AUTOMERGE_OFF);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "Mode defines the merge rule");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "merge_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("merge_dist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.001, 6);
    brna.def_property_ui_text(prop, "Merge Distance", "Limit below which to merge vertices");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for selecting the affected areas");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WeldModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WELD_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "loose_edges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WELD_LOOSE_EDGES as i64);
    brna.def_property_ui_text(prop, "Only Loose Edges", "Collapse edges without faces, cloth sewing edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_wireframe(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WireframeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Wireframe Modifier", "Wireframe effect modifier");
    brna.def_struct_sdna(srna, "WireframeModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_WIREFRAME);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "thickness", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 4);
    brna.def_property_ui_text(prop, "Thickness", "Thickness factor");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thickness_vertex_group", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("offset_fac_vg"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Vertex Group Factor", "Thickness factor to use for zero vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("offset_fac"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.1, 4);
    brna.def_property_ui_text(prop, "Offset", "Offset the thickness from the center");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_replace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WIREFRAME_REPLACE as i64);
    brna.def_property_ui_text(prop, "Replace", "Remove original geometry");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_boundary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WIREFRAME_BOUNDARY as i64);
    brna.def_property_ui_text(prop, "Boundary", "Support face boundaries");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_even_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WIREFRAME_OFS_EVEN as i64);
    brna.def_property_ui_text(prop, "Offset Even", "Scale the offset to give more even thickness");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_relative_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WIREFRAME_OFS_RELATIVE as i64);
    brna.def_property_ui_text(prop, "Offset Relative", "Scale the offset by surrounding geometry");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_crease", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WIREFRAME_CREASE as i64);
    brna.def_property_ui_text(prop, "Offset Relative", "Crease hub edges for improved subdivision surface");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "crease_weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("crease_weight"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 1);
    brna.def_property_ui_text(prop, "Weight", "Crease weight (if active)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material_offset", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat_ofs"));
    brna.def_property_range(prop, SHRT_MIN as f64, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Material Offset", "Offset material index of generated faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for selecting the affected areas");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WireframeModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WIREFRAME_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_datatransfer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static DT_layer_vert_items: &[EnumPropertyItem] = &[
        item(DT_TYPE_MDEFORMVERT, "VGROUP_WEIGHTS", 0, "Vertex Groups", "Transfer active or all vertex groups"),
        item(DT_TYPE_BWEIGHT_VERT, "BEVEL_WEIGHT_VERT", 0, "Bevel Weight", "Transfer bevel weights"),
        item(DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT, "COLOR_VERTEX", 0, "Colors", "Transfer color attributes"),
    ];
    static DT_layer_edge_items: &[EnumPropertyItem] = &[
        item(DT_TYPE_SHARP_EDGE, "SHARP_EDGE", 0, "Sharp", "Transfer sharp mark"),
        item(DT_TYPE_SEAM, "SEAM", 0, "UV Seam", "Transfer UV seam mark"),
        item(DT_TYPE_CREASE, "CREASE", 0, "Crease", "Transfer subdivision crease values"),
        item(DT_TYPE_BWEIGHT_EDGE, "BEVEL_WEIGHT_EDGE", 0, "Bevel Weight", "Transfer bevel weights"),
        item(DT_TYPE_FREESTYLE_EDGE, "FREESTYLE_EDGE", 0, "Freestyle", "Transfer Freestyle edge mark"),
    ];
    static DT_layer_loop_items: &[EnumPropertyItem] = &[
        item(DT_TYPE_LNOR, "CUSTOM_NORMAL", 0, "Custom Normals", "Transfer custom normals"),
        item(DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP, "COLOR_CORNER", 0, "Colors", "Transfer color attributes"),
        item(DT_TYPE_UV, "UV", 0, "UVs", "Transfer UV layers"),
    ];
    static DT_layer_poly_items: &[EnumPropertyItem] = &[
        item(DT_TYPE_SHARP_FACE, "SMOOTH", 0, "Smooth", "Transfer flat/smooth mark"),
        item(DT_TYPE_FREESTYLE_FACE, "FREESTYLE_FACE", 0, "Freestyle Mark", "Transfer Freestyle face mark"),
    ];
    srna = brna.def_struct("DataTransferModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Data Transfer Modifier", "Modifier transferring some data from a source mesh");
    brna.def_struct_sdna(srna, "DataTransferModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_DATA_TRANSFER);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("ob_source"));
    brna.def_property_ui_text(prop, "Source Object", "Object to transfer data from");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_pointer_funcs(prop, None, Some("rna_DataTransferModifier_ob_source_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_boolean(srna, "use_object_transform", true, "Object Transform", "Evaluate source and destination meshes in global space");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_OBSRC_TRANSFORM as i64);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_boolean(srna, "use_vert_data", false, "Vertex Data", "Enable vertex data transfer");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_USE_VERT as i64);
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_use_data_update"));
    prop = brna.def_boolean(srna, "use_edge_data", false, "Edge Data", "Enable edge data transfer");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_USE_EDGE as i64);
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_use_data_update"));
    prop = brna.def_boolean(srna, "use_loop_data", false, "Face Corner Data", "Enable face corner data transfer");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_USE_LOOP as i64);
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_use_data_update"));
    prop = brna.def_boolean(srna, "use_poly_data", false, "Face Data", "Enable face data transfer");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_USE_POLY);
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_use_data_update"));
    prop = brna.def_enum_flag(srna, "data_types_verts", DT_layer_vert_items, 0, "Vertex Data Types", "Which vertex data layers to transfer");
    brna.def_property_enum_bitflag_sdna(prop, None, Some("data_types"));
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_data_types_update"));
    prop = brna.def_enum_flag(srna, "data_types_edges", DT_layer_edge_items, 0, "Edge Data Types", "Which edge data layers to transfer");
    brna.def_property_enum_bitflag_sdna(prop, None, Some("data_types"));
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_data_types_update"));
    prop = brna.def_enum_flag(srna, "data_types_loops", DT_layer_loop_items, 0, "Face Corner Data Types", "Which face corner data layers to transfer");
    brna.def_property_enum_bitflag_sdna(prop, None, Some("data_types"));
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_data_types_update"));
    prop = brna.def_enum_flag(srna, "data_types_polys", DT_layer_poly_items, 0, "Poly Data Types", "Which face data layers to transfer");
    brna.def_property_enum_bitflag_sdna(prop, None, Some("data_types"));
    brna.def_property_update(prop, 0, Some("rna_DataTransferModifier_data_types_update"));
    prop = brna.def_enum(srna, "vert_mapping", rna_enum_dt_method_vertex_items, MREMAP_MODE_VERT_NEAREST, "Vertex Mapping", "Method used to map source vertices to destination ones");
    brna.def_property_enum_sdna(prop, None, Some("vmap_mode"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "edge_mapping", rna_enum_dt_method_edge_items, MREMAP_MODE_EDGE_NEAREST, "Edge Mapping", "Method used to map source edges to destination ones");
    brna.def_property_enum_sdna(prop, None, Some("emap_mode"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "loop_mapping", rna_enum_dt_method_loop_items, MREMAP_MODE_LOOP_NEAREST_POLYNOR, "Face Corner Mapping", "Method used to map source faces' corners to destination ones");
    brna.def_property_enum_sdna(prop, None, Some("lmap_mode"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "poly_mapping", rna_enum_dt_method_poly_items, MREMAP_MODE_POLY_NEAREST, "Face Mapping", "Method used to map source faces to destination ones");
    brna.def_property_enum_sdna(prop, None, Some("pmap_mode"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_boolean(srna, "use_max_distance", false, "Only Neighbor Geometry", "Source elements must be closer than given distance from destination one");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_MAP_MAXDIST as i64);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_float(srna, "max_distance", 1.0, 0.0, f32::MAX, "Max Distance", "Maximum allowed distance between source and destination element, for non-topology mappings", 0.0, 100.0);
    brna.def_property_float_sdna(prop, None, Some("map_max_distance"));
    brna.def_property_subtype(prop, PROP_DISTANCE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_float(srna, "ray_radius", 0.0, 0.0, f32::MAX, "Ray Radius", "'Width' of rays (especially useful when raycasting against vertices or edges)", 0.0, 10.0);
    brna.def_property_float_sdna(prop, None, Some("map_ray_radius"));
    brna.def_property_subtype(prop, PROP_DISTANCE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_float(srna, "islands_precision", 0.0, 0.0, 1.0, "Islands Precision", "Factor controlling precision of islands handling (typically, 0.1 should be enough, higher values can make things really slow)", 0.0, 1.0);
    brna.def_property_subtype(prop, PROP_DISTANCE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_vgroup_select_src", rna_enum_dt_layers_select_src_items, DT_LAYERS_ALL_SRC, "Source Layers Selection", "Which layers to transfer, in case of multi-layers types");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_src[DT_MULTILAYER_INDEX_MDEFORMVERT]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_src_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_vcol_vert_select_src", rna_enum_dt_layers_select_src_items, DT_LAYERS_ALL_SRC, "Source Layers Selection", "Which layers to transfer, in case of multi-layers types");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_src[DT_MULTILAYER_INDEX_VCOL_VERT]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_src_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_vcol_loop_select_src", rna_enum_dt_layers_select_src_items, DT_LAYERS_ALL_SRC, "Source Layers Selection", "Which layers to transfer, in case of multi-layers types");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_src[DT_MULTILAYER_INDEX_VCOL_LOOP]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_src_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_uv_select_src", rna_enum_dt_layers_select_src_items, DT_LAYERS_ALL_SRC, "Source Layers Selection", "Which layers to transfer, in case of multi-layers types");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_src[DT_MULTILAYER_INDEX_UV]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_src_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_vgroup_select_dst", rna_enum_dt_layers_select_dst_items, DT_LAYERS_NAME_DST, "Destination Layers Matching", "How to match source and destination layers");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_dst[DT_MULTILAYER_INDEX_MDEFORMVERT]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_dst_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_vcol_vert_select_dst", rna_enum_dt_layers_select_dst_items, DT_LAYERS_NAME_DST, "Destination Layers Matching", "How to match source and destination layers");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_dst[DT_MULTILAYER_INDEX_VCOL_VERT]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_dst_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_vcol_loop_select_dst", rna_enum_dt_layers_select_dst_items, DT_LAYERS_NAME_DST, "Destination Layers Matching", "How to match source and destination layers");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_dst[DT_MULTILAYER_INDEX_VCOL_LOOP]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_dst_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "layers_uv_select_dst", rna_enum_dt_layers_select_dst_items, DT_LAYERS_NAME_DST, "Destination Layers Matching", "How to match source and destination layers");
    brna.def_property_enum_sdna(prop, None, Some("layers_select_dst[DT_MULTILAYER_INDEX_UV]"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_layers_select_dst_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_enum(srna, "mix_mode", rna_enum_dt_mix_mode_items, CDT_MIX_TRANSFER, "Mix Mode", "How to affect destination elements with source values");
    brna.def_property_enum_funcs(prop, None, None, Some("rna_DataTransferModifier_mix_mode_itemf"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_float_factor(srna, "mix_factor", 0.0, 0.0, 1.0, "Mix Factor", "Factor to use when applying data to destination (exact behavior depends on mix mode, multiplied with weights from vertex group when defined)", 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_string(srna, "vertex_group", None, MAX_VGROUP_NAME, "Vertex Group", "Vertex group name for selecting the affected areas");
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_DataTransferModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_boolean(srna, "invert_vertex_group", false, "Invert", "Invert vertex group influence");
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_DATATRANSFER_INVERT_VGROUP as i64);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_normaledit(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_mode_items: &[EnumPropertyItem] = &[
        item(MOD_NORMALEDIT_MODE_RADIAL, "RADIAL", 0, "Radial", "From an ellipsoid (shape defined by the boundbox's dimensions, target is optional)"),
        item(MOD_NORMALEDIT_MODE_DIRECTIONAL, "DIRECTIONAL", 0, "Directional", "Normals 'track' (point to) the target object"),
    ];
    static prop_mix_mode_items: &[EnumPropertyItem] = &[
        item(MOD_NORMALEDIT_MIX_COPY, "COPY", 0, "Copy", "Copy new normals (overwrite existing)"),
        item(MOD_NORMALEDIT_MIX_ADD, "ADD", 0, "Add", "Copy sum of new and old normals"),
        item(MOD_NORMALEDIT_MIX_SUB, "SUB", 0, "Subtract", "Copy new normals minus old normals"),
        item(MOD_NORMALEDIT_MIX_MUL, "MUL", 0, "Multiply", "Copy product of old and new normals (not cross product)"),
    ];
    srna = brna.def_struct("NormalEditModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Normal Edit Modifier", "Modifier affecting/generating custom normals");
    brna.def_struct_sdna(srna, "NormalEditModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_NORMALEDIT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_mode_items);
    brna.def_property_ui_text(prop, "Mode", "How to affect (generate) normals");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_float_array(srna, "offset", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Offset", "Offset from object's center", -100.0, 100.0);
    brna.def_property_subtype(prop, PROP_COORDS);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mix_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_mix_mode_items);
    brna.def_property_ui_text(prop, "Mix Mode", "How to mix generated normals with existing ones");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mix_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Mix Factor", "How much of generated normals to mix with existing ones");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mix_limit", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_text(prop, "Max Angle", "Maximum angle between old and new normals");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "no_polynors_fix", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_NORMALEDIT_NO_POLYNORS_FIX as i64);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_ui_text(prop, "Lock Polygon Normals", "Do not flip polygons when their normals are not consistent with their newly computed custom vertex normals");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for selecting/weighting the affected areas");
    brna.def_property_string_funcs(prop, None, None, Some("rna_NormalEditModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_NORMALEDIT_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Target", "Target object used to affect normals");
    brna.def_property_pointer_funcs(prop, None, Some("rna_NormalEditModifier_target_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_direction_parallel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_NORMALEDIT_USE_DIRECTION_PARALLEL as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Parallel Normals", "Use same direction for all normals, from origin to target's center (Directional mode only)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_surfacedeform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SurfaceDeformModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "SurfaceDeform Modifier", "");
    brna.def_struct_sdna(srna, "SurfaceDeformModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MESHDEFORM);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Target", "Mesh object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_SurfaceDeformModifier_target_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "falloff", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 2.0, 16.0);
    brna.def_property_ui_text(prop, "Interpolation Falloff", "Controls how much nearby polygons influence deformation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "is_bound", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_SurfaceDeformModifier_is_bound_get"), None);
    brna.def_property_ui_text(prop, "Bound", "Whether geometry has been bound to target mesh");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for selecting/weighting the affected areas");
    brna.def_property_string_funcs(prop, None, None, Some("rna_SurfaceDeformModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_SDEF_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_sparse_bind", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), MOD_SDEF_SPARSE_BIND as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Sparse Bind", "Only record binding data for vertices matching the vertex group at the time of bind");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_range(prop, -100.0, 100.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Strength", "Strength of modifier deformations");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_weightednormal(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_weighting_mode_items: &[EnumPropertyItem] = &[
        item(MOD_WEIGHTEDNORMAL_MODE_FACE, "FACE_AREA", 0, "Face Area", "Generate face area weighted normals"),
        item(MOD_WEIGHTEDNORMAL_MODE_ANGLE, "CORNER_ANGLE", 0, "Corner Angle", "Generate corner angle weighted normals"),
        item(MOD_WEIGHTEDNORMAL_MODE_FACE_ANGLE, "FACE_AREA_WITH_ANGLE", 0, "Face Area & Angle", "Generated normals weighted by both face area and angle"),
    ];
    srna = brna.def_struct("WeightedNormalModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "WeightedNormal Modifier", "");
    brna.def_struct_sdna(srna, "WeightedNormalModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_NORMALEDIT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "weight", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Weight", "Corrective factor applied to faces' weights, 50 is neutral, lower values increase weight of weak faces, higher values increase weight of strong faces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_weighting_mode_items);
    brna.def_property_ui_text(prop, "Weighting Mode", "Weighted vertex normal mode to use");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thresh", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Threshold", "Threshold value for different weights to be considered equal");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "keep_sharp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WEIGHTEDNORMAL_KEEP_SHARP as i64);
    brna.def_property_ui_text(prop, "Keep Sharp", "Keep sharp edges as computed for default custom normals, instead of setting a single weighted normal for each vertex");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("defgrp_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for modifying the selected areas");
    brna.def_property_string_funcs(prop, None, None, Some("rna_WeightedNormalModifier_defgrp_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WEIGHTEDNORMAL_INVERT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert vertex group influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_face_influence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_WEIGHTEDNORMAL_FACE_INFLUENCE as i64);
    brna.def_property_ui_text(prop, "Face Influence", "Use influence of face for weighting");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_nodes_data_block(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodesModifierDataBlock", None);
    brna.def_struct_sdna(srna, "NodesModifierDataBlock");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "id_name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Data-Block Name", "Name that is mapped to the referenced data-block");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "lib_name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Library Name", "Used when the data block is not local to the current .blend file but is linked from some library");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_pointer_funcs(prop, None, None, Some("rna_NodesModifierBake_data_block_typef"), None);
    brna.def_property_ui_text(prop, "Data-Block", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE | PROP_EDITABLE);
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_nodes_bake_data_blocks(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodesModifierBakeDataBlocks", None);
    brna.def_struct_sdna(srna, "NodesModifierBake");
    brna.def_struct_ui_text(srna, "Data-Blocks", "Collection of data-blocks that can be referenced by baked data");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("active_data_block"));
}

pub(crate) static bake_target_in_node_items: &[EnumPropertyItem] = &[
    item(NODES_MODIFIER_BAKE_TARGET_INHERIT, "INHERIT", 0, "Inherit from Modifier", "Use setting from the modifier"),
    item(NODES_MODIFIER_BAKE_TARGET_PACKED, "PACKED", 0, "Packed", "Pack the baked data into the .blend file"),
    item(NODES_MODIFIER_BAKE_TARGET_DISK, "DISK", 0, "Disk", "Store the baked data in a directory on disk"),
];

pub(crate) static bake_target_in_modifier_items: &[EnumPropertyItem] = &[
    item(NODES_MODIFIER_BAKE_TARGET_PACKED, "PACKED", 0, "Packed", "Pack the baked data into the .blend file"),
    item(NODES_MODIFIER_BAKE_TARGET_DISK, "DISK", 0, "Disk", "Store the baked data in a directory on disk"),
];

fn rna_def_modifier_nodes_bake(brna: &mut BlenderRna) {
    rna_def_modifier_nodes_bake_data_blocks(brna);
    static bake_mode_items: &[EnumPropertyItem] = &[
        item(NODES_MODIFIER_BAKE_MODE_ANIMATION, "ANIMATION", 0, "Animation", "Bake a frame range"),
        item(NODES_MODIFIER_BAKE_MODE_STILL, "STILL", 0, "Still", "Bake a single frame"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    srna = brna.def_struct("NodesModifierBake", None);
    brna.def_struct_ui_text(srna, "Nodes Modifier Bake", "");
    brna.def_struct_path_func(srna, Some("rna_NodesModifierBake_path"));
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE | PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_ui_text(prop, "Directory", "Location on disk where the bake data is stored");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_ui_text(prop, "Start Frame", "Frame where the baking starts");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_ui_text(prop, "End Frame", "Frame where the baking ends");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "use_custom_simulation_frame_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODES_MODIFIER_BAKE_CUSTOM_SIMULATION_FRAME_RANGE as i64);
    brna.def_property_ui_text(prop, "Custom Simulation Frame Range", "Override the simulation frame range from the scene");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "use_custom_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODES_MODIFIER_BAKE_CUSTOM_PATH as i64);
    brna.def_property_ui_text(prop, "Custom Path", "Specify a path where the baked data should be stored manually");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "bake_target", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, bake_target_in_node_items);
    brna.def_property_ui_text(prop, "Bake Target", "Where to store the baked data");
    brna.def_property_translation_context(prop, Some("CacheFile"));
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "bake_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, bake_mode_items);
    brna.def_property_ui_text(prop, "Bake Mode", "");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "bake_id", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Bake ID", "Identifier for this bake which remains unchanged even when the bake node is renamed, grouped or ungrouped");
    brna.def_property_int_sdna(prop, None, Some("id"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "node", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_ui_text(prop, "Node", "Bake node or simulation output node that corresponds to this bake. This node may be deeply nested in the modifier node group. It can be none in some cases like missing linked data blocks.");
    brna.def_property_pointer_funcs(prop, Some("rna_NodesModifierBake_node_get"), None, None, None);
    prop = brna.def_property(srna, "data_blocks", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "NodesModifierDataBlock");
    brna.def_property_collection_sdna(prop, None, Some("data_blocks"), Some("data_blocks_num"));
    brna.def_property_srna(prop, "NodesModifierBakeDataBlocks");
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_nodes_bakes(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodesModifierBakes", None);
    brna.def_struct_sdna(srna, "NodesModifierData");
    brna.def_struct_ui_text(srna, "Bakes", "Bake data for every bake node");
}

fn rna_def_modifier_nodes_warning(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodesModifierWarning", None);
    brna.def_struct_ui_text(srna, "Nodes Modifier Warning", "Warning created during evaluation of a geometry nodes modifier");
    prop = brna.def_property(srna, "message", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Message", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_NodesModifierWarning_message_get"), Some("rna_NodesModifierWarning_message_length"), None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_node_warning_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodesModifierWarning_type_get"), None, None);
}

fn rna_def_modifier_nodes_properties(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodesModifierProperties", None);
    brna.def_struct_ui_text(srna, "Geometry Nodes Modifier Properties", "");
    brna.def_struct_refine_func(srna, Some("rna_NodesModifierProperties_refine"));
    brna.def_struct_system_idprops_func(srna, Some("rna_Modifier_idprops"));
    brna.def_struct_path_func(srna, Some("rna_NodesModifierProperties_path"));
    srna = brna.def_struct("NodesModifierPropertiesEmpty", None);
    brna.def_struct_ui_text(srna, "Geometry Nodes Modifier Empty Properties", "");
    brna.def_struct_system_idprops_func(srna, Some("rna_Modifier_idprops"));
    brna.def_struct_path_func(srna, Some("rna_NodesModifierProperties_path"));
}

fn rna_def_modifier_nodes(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    rna_def_modifier_nodes_data_block(brna);
    rna_def_modifier_nodes_bake(brna);
    rna_def_modifier_nodes_bakes(brna);
    rna_def_modifier_nodes_warning(brna);
    rna_def_modifier_nodes_properties(brna);
    srna = brna.def_struct("NodesModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Nodes Modifier", "");
    brna.def_struct_sdna(srna, "NodesModifierData");
    brna.def_struct_ui_icon(srna, ICON_GEOMETRY_NODES);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "node_group", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Node Group", "Node group that controls what this modifier does");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_NodesModifier_node_group_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_node_group_update"));
    prop = brna.def_property(srna, "bake_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE | PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_ui_text(prop, "Simulation Bake Directory", "Location on disk where the bake data is stored");
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "bake_target", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, bake_target_in_modifier_items);
    brna.def_property_ui_text(prop, "Bake Target", "Where to store the baked data");
    brna.def_property_translation_context(prop, Some("CacheFile"));
    brna.def_property_update(prop, 0, Some("rna_NodesModifier_bake_update"));
    prop = brna.def_property(srna, "bakes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "NodesModifierBake");
    brna.def_property_ui_text(prop, "Bakes", "All potential bakes, as defined by the assigned Geometry Nodes");
    brna.def_property_collection_sdna(prop, None, Some("bakes"), Some("bakes_num"));
    brna.def_property_srna(prop, "NodesModifierBakes");
    brna.def_property_override_funcs(prop, Some("rna_NodesModifierBake_override_diff"), None, Some("rna_NodesModifierBake_override_apply"));
    prop = brna.def_property(srna, "show_group_selector", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), NODES_MODIFIER_HIDE_DATABLOCK_SELECTOR as i64);
    brna.def_property_ui_text(prop, "Show Node Group", "");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    prop = brna.def_property(srna, "show_manage_panel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), NODES_MODIFIER_HIDE_MANAGE_PANEL as i64);
    brna.def_property_ui_text(prop, "Show Manage Panel", "");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    prop = brna.def_property(srna, "node_warnings", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_NodesModifier_node_warnings_iterator_begin"), Some("rna_NodesModifier_node_warnings_iterator_next"), None, Some("rna_NodesModifier_node_warnings_iterator_get"), Some("rna_NodesModifier_node_warnings_length"), None, None, None);
    brna.def_property_struct_type(prop, "NodesModifierWarning");
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    func = brna.def_function(srna, "is_input_visible", Some("rna_NodesModifier_is_input_visible"));
    brna.def_function_flag(func, FUNC_SELF_AS_RNA | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Check whether an input is currently visible based on modifier settings.");
    parm = brna.def_string(func, "identifier", Some("Identifier"), 0, "", "The identifier of the input");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "is_input_used", Some("rna_NodesModifier_is_input_used"));
    brna.def_function_flag(func, FUNC_SELF_AS_RNA | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Check whether an input is currently used based on modifier settings.");
    parm = brna.def_string(func, "identifier", Some("Identifier"), 0, "", "The identifier of the input");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    rna_def_modifier_panel_open_prop(brna, srna, "open_output_attributes_panel", NODES_MODIFIER_PANEL_OUTPUT_ATTRIBUTES);
    rna_def_modifier_panel_open_prop(brna, srna, "open_manage_panel", NODES_MODIFIER_PANEL_MANAGE);
    rna_def_modifier_panel_open_prop(brna, srna, "open_bake_panel", NODES_MODIFIER_PANEL_BAKE);
    rna_def_modifier_panel_open_prop(brna, srna, "open_named_attributes_panel", NODES_MODIFIER_PANEL_NAMED_ATTRIBUTES);
    rna_def_modifier_panel_open_prop(brna, srna, "open_bake_data_blocks_panel", NODES_MODIFIER_PANEL_BAKE_DATA_BLOCKS);
    rna_def_modifier_panel_open_prop(brna, srna, "open_warnings_panel", NODES_MODIFIER_PANEL_WARNINGS);
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodesModifierProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    brna.def_property_pointer_funcs(prop, Some("rna_NodesModifierProperties_get"), None, None, None);
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_mesh_to_volume(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static resolution_mode_items: &[EnumPropertyItem] = &[
        item(MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_AMOUNT, "VOXEL_AMOUNT", 0, "Voxel Amount", "Desired number of voxels along one axis"),
        item(MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_SIZE, "VOXEL_SIZE", 0, "Voxel Size", "Desired voxel side length"),
    ];
    srna = brna.def_struct("MeshToVolumeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Mesh to Volume Modifier", "");
    brna.def_struct_sdna(srna, "MeshToVolumeModifierData");
    brna.def_struct_ui_icon(srna, ICON_VOLUME_DATA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "resolution_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, resolution_mode_items);
    brna.def_property_ui_text(prop, "Resolution Mode", "Mode for how the desired voxel size is specified");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "voxel_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Voxel Size", "Smaller values result in a higher resolution output");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 0.01, 4);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "voxel_amount", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Voxel Amount", "Approximate number of voxels along one axis");
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "interior_band_width", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Interior Band Width", "Width of the gradient inside of the mesh");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "density", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Density", "Density of the new volume");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_volume_displace(brna: &mut BlenderRna) {
    static prop_texture_map_mode_items: &[EnumPropertyItem] = &[
        item(MOD_VOLUME_DISPLACE_MAP_LOCAL, "LOCAL", 0, "Local", "Use the local coordinate system for the texture coordinates"),
        item(MOD_VOLUME_DISPLACE_MAP_GLOBAL, "GLOBAL", 0, "Global", "Use the global coordinate system for the texture coordinates"),
        item(MOD_VOLUME_DISPLACE_MAP_OBJECT, "OBJECT", 0, "Object", "Use the linked object's local coordinate system for the texture coordinates"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VolumeDisplaceModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Volume Displace Modifier", "");
    brna.def_struct_sdna(srna, "VolumeDisplaceModifierData");
    brna.def_struct_ui_icon(srna, ICON_VOLUME_DATA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Strength", "Strength of the displacement");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 4);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "texture", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Texture", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "texture_map_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_texture_map_mode_items);
    brna.def_property_ui_text(prop, "Texture Mapping Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "texture_map_object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object to use for texture mapping");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "texture_mid_level", PROP_FLOAT, PROP_XYZ);
    brna.def_property_ui_text(prop, "Texture Mid Level", "Subtracted from the texture color to get a displacement vector");
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 5);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "texture_sample_radius", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Texture Sample Radius", "Smaller values result in better performance but might cut off the volume");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 5);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_volume_to_mesh(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static resolution_mode_items: &[EnumPropertyItem] = &[
        item(VOLUME_TO_MESH_RESOLUTION_MODE_GRID, "GRID", 0, "Grid", "Use resolution of the volume grid"),
        item(VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_AMOUNT, "VOXEL_AMOUNT", 0, "Voxel Amount", "Desired number of voxels along one axis"),
        item(VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_SIZE, "VOXEL_SIZE", 0, "Voxel Size", "Desired voxel side length"),
    ];
    srna = brna.def_struct("VolumeToMeshModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Volume to Mesh Modifier", "");
    brna.def_struct_sdna(srna, "VolumeToMeshModifierData");
    brna.def_struct_ui_icon(srna, ICON_VOLUME_DATA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Threshold", "Voxels with a larger value are inside the generated mesh");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, 1.0, 0.1, 5);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "adaptivity", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Adaptivity", "Reduces the final face count by simplifying geometry where detail is not needed");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_smooth_shade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), VOLUME_TO_MESH_USE_SMOOTH_SHADE as i64);
    brna.def_property_ui_text(prop, "Smooth Shading", "Output faces with smooth shading rather than flat shaded");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "grid_name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Grid Name", "Grid in the volume object that is converted to a mesh");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "resolution_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, resolution_mode_items);
    brna.def_property_ui_text(prop, "Resolution Mode", "Mode for how the desired voxel size is specified");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "voxel_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Voxel Size", "Smaller values result in a higher resolution output");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 0.01, 4);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "voxel_amount", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Voxel Amount", "Approximate number of voxels along one axis");
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_layer_filter(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "tree_node_filter", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("influence.layer_name"));
    brna.def_property_ui_text(prop, "Layer", "Layer name");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_layer_pass_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_USE_LAYER_PASS_FILTER as i64);
    brna.def_property_ui_text(prop, "Use Layer Pass", "Use layer pass filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "layer_pass_filter", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("influence.layer_pass"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Layer Pass", "Layer pass filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_layer_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_INVERT_LAYER_FILTER as i64);
    brna.def_property_ui_text(prop, "Invert Layer", "Invert layer filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_layer_pass_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_INVERT_LAYER_PASS_FILTER as i64);
    brna.def_property_ui_text(prop, "Invert Layer Pass", "Invert layer pass filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_layer_group_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_USE_LAYER_GROUP_FILTER as i64);
    brna.def_property_ui_text(prop, "Layer Group", "Filter by layer group name");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_material_filter(brna: &mut BlenderRna, srna: StructId, material_set_fn: &'static str) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "material_filter", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("influence.material"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, Some(material_set_fn), None, Some("rna_GreasePencilModifier_material_poll"));
    brna.def_property_ui_text(prop, "Material", "Material used for filtering");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_material_pass_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_USE_MATERIAL_PASS_FILTER as i64);
    brna.def_property_ui_text(prop, "Use Material Pass", "Use material pass filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material_pass_filter", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("influence.material_pass"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Material Pass", "Material pass");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_material_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_INVERT_MATERIAL_FILTER as i64);
    brna.def_property_ui_text(prop, "Invert Material", "Invert material filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_material_pass_filter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_INVERT_MATERIAL_PASS_FILTER as i64);
    brna.def_property_ui_text(prop, "Invert Material Pass", "Invert material pass filter");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_vertex_group(brna: &mut BlenderRna, srna: StructId, vertex_group_name_set_fn: &'static str) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "vertex_group_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("influence.vertex_group_name"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for modulating the deform");
    brna.def_property_string_funcs(prop, None, None, Some(vertex_group_name_set_fn));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_INVERT_VERTEX_GROUP as i64);
    brna.def_property_ui_text(prop, "Invert Vertex Group", "Invert vertex group weights");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_custom_curve(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_custom_curve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("influence.flag"), GREASE_PENCIL_INFLUENCE_USE_CUSTOM_CURVE as i64);
    brna.def_property_ui_text(prop, "Use Custom Curve", "Use a custom curve to define a factor along the strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "custom_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("influence.custom_curve"));
    brna.def_property_ui_text(prop, "Curve", "Custom curve to apply effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_opacity(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static color_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_COLOR_BOTH, "BOTH", 0, "Stroke & Fill", "Modify fill and stroke colors"),
        item(MOD_GREASE_PENCIL_COLOR_STROKE, "STROKE", 0, "Stroke", "Modify stroke color only"),
        item(MOD_GREASE_PENCIL_COLOR_FILL, "FILL", 0, "Fill", "Modify fill color only"),
        item(MOD_GREASE_PENCIL_COLOR_HARDNESS, "HARDNESS", 0, "Hardness", "Modify stroke hardness"),
    ];
    srna = brna.def_struct("GreasePencilOpacityModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Opacity Modifier", "");
    brna.def_struct_sdna(srna, "GreasePencilOpacityModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_OPACITY);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilOpacityModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilOpacityModifier_vertex_group_name_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, color_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Attributes to modify");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "color_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("color_factor"));
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 2);
    brna.def_property_float_funcs(prop, None, Some("rna_GreasePencilOpacityModifier_opacity_factor_max_set"), Some("rna_GreasePencilOpacityModifier_opacity_factor_range"));
    brna.def_property_ui_text(prop, "Opacity Factor", "Factor of opacity");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "hardness_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("hardness_factor"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 0.1, 2);
    brna.def_property_ui_text(prop, "Hardness Factor", "Factor of stroke hardness");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_weight_as_factor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_OPACITY_USE_WEIGHT_AS_FACTOR as i64);
    brna.def_property_ui_text(prop, "Use Weight as Factor", "Use vertex group weight as factor instead of influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_uniform_opacity", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY as i64);
    brna.def_property_ui_text(prop, "Uniform Opacity", "Replace the stroke opacity instead of modulating each point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_subdiv(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static subdivision_type_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_SUBDIV_CATMULL, "CATMULL_CLARK", 0, "Catmull-Clark", ""),
        item(MOD_GREASE_PENCIL_SUBDIV_SIMPLE, "SIMPLE", 0, "Simple", ""),
    ];
    srna = brna.def_struct("GreasePencilSubdivModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Subdivision Modifier", "Subdivide Stroke modifier");
    brna.def_struct_sdna(srna, "GreasePencilSubdivModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SUBSURF);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilSubdivModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "level", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("level"));
    brna.def_property_range(prop, 0.0, 16.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, 0);
    brna.def_property_ui_text(prop, "Level", "Level of subdivision");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "subdivision_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, subdivision_type_items);
    brna.def_property_ui_text(prop, "Subdivision Type", "Select type of subdivision algorithm");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_color(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static color_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_COLOR_BOTH, "BOTH", 0, "Stroke & Fill", "Modify fill and stroke colors"),
        item(MOD_GREASE_PENCIL_COLOR_STROKE, "STROKE", 0, "Stroke", "Modify stroke color only"),
        item(MOD_GREASE_PENCIL_COLOR_FILL, "FILL", 0, "Fill", "Modify fill color only"),
    ];
    srna = brna.def_struct("GreasePencilColorModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Color Modifier", "");
    brna.def_struct_sdna(srna, "GreasePencilColorModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_HUE_SATURATION);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilColorModifier_material_filter_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, color_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Attributes to modify");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "hue", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_float_sdna(prop, None, Some("hsv[0]"));
    brna.def_property_ui_text(prop, "Hue", "Color hue offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "saturation", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_sdna(prop, None, Some("hsv[1]"));
    brna.def_property_ui_text(prop, "Saturation", "Color saturation factor");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_sdna(prop, None, Some("hsv[2]"));
    brna.def_property_ui_text(prop, "Value", "Color value factor");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_tint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static color_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_COLOR_BOTH, "BOTH", 0, "Stroke & Fill", "Modify fill and stroke colors"),
        item(MOD_GREASE_PENCIL_COLOR_STROKE, "STROKE", 0, "Stroke", "Modify stroke color only"),
        item(MOD_GREASE_PENCIL_COLOR_FILL, "FILL", 0, "Fill", "Modify fill color only"),
    ];
    static tint_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_TINT_UNIFORM, "UNIFORM", 0, "Uniform", ""),
        item(MOD_GREASE_PENCIL_TINT_GRADIENT, "GRADIENT", 0, "Gradient", ""),
    ];
    srna = brna.def_struct("GreasePencilTintModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Tint Modifier", "");
    brna.def_struct_sdna(srna, "GreasePencilTintModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_TINT);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilTintModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilTintModifier_vertex_group_name_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "color_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, color_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Attributes to modify");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 2.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Factor", "Factor for tinting");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "tint_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, tint_mode_items);
    brna.def_property_ui_text(prop, "Tint Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "Color used for tinting");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "color_ramp", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Color Ramp", "Gradient tinting colors");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object used for the gradient direction");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilTintModifier_object_set"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 1.0, 3);
    brna.def_property_ui_text(prop, "Radius", "Influence distance from the object");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
    prop = brna.def_property(srna, "use_weight_as_factor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_TINT_USE_WEIGHT_AS_FACTOR as i64);
    brna.def_property_ui_text(prop, "Use Weight as Factor", "Use vertex group weight as factor instead of influence");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_lineart(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static modifier_lineart_source_type: &[EnumPropertyItem] = &[
        item(LINEART_SOURCE_COLLECTION, "COLLECTION", 0, "Collection", ""),
        item(LINEART_SOURCE_OBJECT, "OBJECT", 0, "Object", ""),
        item(LINEART_SOURCE_SCENE, "SCENE", 0, "Scene", ""),
    ];
    static modifier_lineart_shadow_region_filtering: &[EnumPropertyItem] = &[
        item(LINEART_SHADOW_FILTER_NONE, "NONE", 0, "None", "Not filtering any lines based on illumination region"),
        item(LINEART_SHADOW_FILTER_ILLUMINATED, "ILLUMINATED", 0, "Illuminated", "Only selecting lines from illuminated regions"),
        item(LINEART_SHADOW_FILTER_SHADED, "SHADED", 0, "Shaded", "Only selecting lines from shaded regions"),
        item(LINEART_SHADOW_FILTER_ILLUMINATED_ENCLOSED_SHAPES, "ILLUMINATED_ENCLOSED", 0, "Illuminated (Enclosed Shapes)", "Selecting lines from lit regions, and make the combination of contour, light contour and shadow lines into enclosed shapes"),
    ];
    static modifier_lineart_silhouette_filtering: &[EnumPropertyItem] = &[
        item(LINEART_SILHOUETTE_FILTER_NONE, "NONE", 0, "Contour", ""),
        item(LINEART_SILHOUETTE_FILTER_GROUP, "GROUP", 0, "Silhouette", ""),
        item(LINEART_SILHOUETTE_FILTER_INDIVIDUAL, "INDIVIDUAL", 0, "Individual Silhouette", ""),
    ];
    srna = brna.def_struct("GreasePencilLineartModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Line Art Modifier", "Generate Line Art strokes from selected source");
    brna.def_struct_sdna(srna, "GreasePencilLineartModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_LINEART);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_custom_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_USE_CUSTOM_CAMERA as i64);
    brna.def_property_ui_text(prop, "Use Custom Camera", "Use custom camera instead of the active camera");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_fuzzy_intersections", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_INTERSECTION_AS_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Intersection With Contour", "Treat intersection and contour lines as if they were the same type so they can be chained together");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_fuzzy_all", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_EVERYTHING_AS_CONTOUR as i64);
    brna.def_property_ui_text(prop, "All Lines", "Treat all lines as the same line type so they can be chained together");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_object_instances", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_ALLOW_DUPLI_OBJECTS as i64);
    brna.def_property_ui_text(prop, "Instanced Objects", "Allow particle objects and face/vertex instances to show in Line Art");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edge_overlap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_ALLOW_OVERLAPPING_EDGES as i64);
    brna.def_property_ui_text(prop, "Handle Overlapping Edges", "Allow edges in the same location (i.e. from edge split) to show properly. May run slower.");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_clip_plane_boundaries", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES as i64);
    brna.def_property_ui_text(prop, "Clipping Boundaries", "Allow lines generated by the near/far clipping plane to be shown");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "crease_threshold", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_ui_range(prop, 0.0, 3.141592653589793, 0.01, 1);
    brna.def_property_ui_text(prop, "Crease Threshold", "Angles smaller than this will be treated as creases. Crease angle priority: object Line Art crease override > mesh auto smooth angle > Line Art default crease.");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "split_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle_splitting_threshold"));
    brna.def_property_ui_text(prop, "Angle Splitting", "Angle in screen space below which a stroke is split in two");
    brna.def_property_ui_range(prop, 0.0, 3.1328660073298216, 0.01, 1);
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "smooth_tolerance", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("chain_smooth_tolerance"));
    brna.def_property_ui_text(prop, "Smooth Tolerance", "Strength of smoothing applied on jagged chains");
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.05, 4);
    brna.def_property_range(prop, 0.0, 30.0);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_loose_as_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_LOOSE_AS_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Loose As Contour", "Loose edges will have contour type");
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_source_vertex_group", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_INVERT_SOURCE_VGROUP as i64);
    brna.def_property_ui_text(prop, "Invert Vertex Group", "Invert source vertex group values");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_output_vertex_group_match_by_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_MATCH_OUTPUT_VGROUP as i64);
    brna.def_property_ui_text(prop, "Match Output", "Match output vertex group based on name");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_face_mark", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_FILTER_FACE_MARK as i64);
    brna.def_property_ui_text(prop, "Filter Face Marks", "Filter feature lines using Freestyle face marks");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_face_mark_invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_FILTER_FACE_MARK_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert face mark filtering");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_face_mark_boundaries", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_FILTER_FACE_MARK_BOUNDARIES as i64);
    brna.def_property_ui_text(prop, "Boundaries", "Filter feature lines based on face mark boundaries");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_face_mark_keep_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Keep Contour", "Preserve contour lines while filtering");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "chaining_image_threshold", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Image Threshold", "Segments with an image distance smaller than this will be chained together");
    brna.def_property_ui_range(prop, 0.0, 0.3, 0.001, 4);
    brna.def_property_range(prop, 0.0, 0.3);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_loose_edge_chain", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_CHAIN_LOOSE_EDGES as i64);
    brna.def_property_ui_text(prop, "Chain Loose Edges", "Allow loose edges to be chained together");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_geometry_space_chain", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_CHAIN_GEOMETRY_SPACE as i64);
    brna.def_property_ui_text(prop, "Use Geometry Space", "Use geometry distance for chaining instead of image space");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_detail_preserve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_CHAIN_PRESERVE_DETAILS as i64);
    brna.def_property_ui_text(prop, "Preserve Details", "Keep the zig-zag \"noise\" in initial chaining");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_overlap_edge_type_support", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_ALLOW_OVERLAP_EDGE_TYPES as i64);
    brna.def_property_ui_text(prop, "Overlapping Edge Types", "Allow an edge to have multiple overlapping types. This will create a separate stroke for each overlapping type.");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "stroke_depth_offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Stroke Depth Offset", "Move strokes slightly towards the camera to avoid clipping while preserve depth for the viewport");
    brna.def_property_ui_range(prop, 0.0, 0.5, 0.001, 4);
    brna.def_property_range(prop, -0.1, FLT_MAX);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_offset_towards_custom_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LINEART_GPENCIL_OFFSET_TOWARDS_CUSTOM_CAMERA as i64);
    brna.def_property_ui_text(prop, "Offset Towards Custom Camera", "Offset strokes towards selected camera instead of the active camera");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "source_camera", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilLineartModifier_source_camera_set"), None, Some("rna_Camera_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Camera Object", "Use specified camera object for generating Line Art strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "light_contour_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Light Object", "Use this light object to generate light contour");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "source_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, modifier_lineart_source_type);
    brna.def_property_ui_text(prop, "Source Type", "Line Art stroke source type");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "source_object", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_ui_text(prop, "Object", "Generate strokes from this object");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "source_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_ui_text(prop, "Collection", "Generate strokes from the objects in this collection");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Use Contour", "Generate strokes from contours lines");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_loose", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_LOOSE as i64);
    brna.def_property_ui_text(prop, "Use Loose", "Generate strokes from loose edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_crease", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_CREASE as i64);
    brna.def_property_ui_text(prop, "Use Crease", "Generate strokes from creased edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_material", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_MATERIAL as i64);
    brna.def_property_ui_text(prop, "Use Material", "Generate strokes from borders between materials");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edge_mark", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_EDGE_MARK as i64);
    brna.def_property_ui_text(prop, "Use Edge Mark", "Generate strokes from Freestyle marked edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_intersection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_INTERSECTION as i64);
    brna.def_property_ui_text(prop, "Use Intersection", "Generate strokes from intersections");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_light_contour", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR as i64);
    brna.def_property_ui_text(prop, "Use Light Contour", "Generate light/shadow separation lines from a reference light object");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edge_types"), MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW as i64);
    brna.def_property_ui_text(prop, "Use Shadow", "Project contour lines using a light source object");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "shadow_region_filtering", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shadow_selection"));
    brna.def_property_enum_items(prop, modifier_lineart_shadow_region_filtering);
    brna.def_property_ui_text(prop, "Shadow Region Filtering", "Select feature lines that comes from lit or shaded regions. Will not affect cast shadow and light contour since they are at the border.");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "silhouette_filtering", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("silhouette_selection"));
    brna.def_property_enum_items(prop, modifier_lineart_silhouette_filtering);
    brna.def_property_ui_text(prop, "Silhouette Filtering", "Select contour or silhouette");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "fill_strokes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("fill_strokes"), 0);
    brna.def_property_ui_text(prop, "Fill Strokes", "Generate filled strokes instead of only outline");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_multiple_levels", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_multiple_levels"), 0);
    brna.def_property_ui_text(prop, "Use Occlusion Range", "Generate strokes from a range of occlusion levels");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "level_start", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Level Start", "Minimum number of occlusions for the generated strokes");
    brna.def_property_range(prop, 0.0, 128.0);
    brna.def_property_int_funcs(prop, None, Some("rna_Lineart_start_level_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "level_end", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Level End", "Maximum number of occlusions for the generated strokes");
    brna.def_property_range(prop, 0.0, 128.0);
    brna.def_property_int_funcs(prop, None, Some("rna_Lineart_end_level_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target_layer", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Layer", "Grease Pencil layer to which assign the generated strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target_material", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilLineartModifier_material_set"), None, Some("rna_GreasePencilModifier_material_poll"));
    brna.def_property_ui_text(prop, "Material", "Grease Pencil material assigned to the generated strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "source_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Source Vertex Group", "Match the beginning of vertex group names from mesh objects, match all when left empty");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgname"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilLineartModifier_vgname_set"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group name for selected strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "is_baked", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LINEART_GPENCIL_IS_BAKED as i64);
    brna.def_property_ui_text(prop, "Is Baked", "This modifier has baked data");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LINEART_GPENCIL_USE_CACHE as i64);
    brna.def_property_ui_text(prop, "Use Cache", "Use cached scene data from the first Line Art modifier in the stack. Certain settings will be unavailable.");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "overscan", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Overscan", "A margin to prevent strokes from ending abruptly at the edge of the image");
    brna.def_property_ui_range(prop, 0.0, 0.5, 0.01, 3);
    brna.def_property_range(prop, 0.0, 0.5);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Radius", "The radius for the generated strokes");
    brna.def_property_ui_range(prop, 0.0, 0.25, 0.01, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Opacity", "The strength value for the generate strokes");
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 2);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_material_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mask_switches"), LINEART_GPENCIL_MATERIAL_MASK_ENABLE as i64);
    brna.def_property_ui_text(prop, "Use Material Mask", "Use material masks to filter out occluded strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_material_mask_match", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mask_switches"), LINEART_GPENCIL_MATERIAL_MASK_MATCH as i64);
    brna.def_property_ui_text(prop, "Match Masks", "Require matching all material masks instead of just one");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_material_mask_bits", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("material_mask_bits"), 1 << 0, 8);
    brna.def_property_ui_text(prop, "Masks", "Mask bits to match from Material Line Art settings");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_intersection_match", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mask_switches"), LINEART_GPENCIL_INTERSECTION_MATCH as i64);
    brna.def_property_ui_text(prop, "Match Intersection", "Require matching all intersection masks instead of just one");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_intersection_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("intersection_mask"), 1 << 0, 8);
    brna.def_property_ui_text(prop, "Masks", "Mask bits to match from Collection Line Art settings");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_crease_on_smooth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES as i64);
    brna.def_property_ui_text(prop, "Crease On Smooth Surfaces", "Allow crease edges to show inside smooth surfaces");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_crease_on_sharp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_USE_CREASE_ON_SHARP_EDGES as i64);
    brna.def_property_ui_text(prop, "Crease On Sharp Edges", "Allow crease to show on sharp edges");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_image_boundary_trimming", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_USE_IMAGE_BOUNDARY_TRIMMING as i64);
    brna.def_property_ui_text(prop, "Image Boundary Trimming", "Trim all edges right at the boundary of image (including overscan region)");
    prop = brna.def_property(srna, "use_back_face_culling", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("calculation_flags"), MOD_LINEART_USE_BACK_FACE_CULLING as i64);
    brna.def_property_ui_text(prop, "Back Face Culling", "Remove all back faces to speed up calculation, this will create edges in different occlusion levels than when disabled");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "shadow_camera_near", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Shadow Camera Near", "Near clipping distance of shadow camera");
    brna.def_property_ui_range(prop, 0.0, 500.0, 0.1, 2);
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "shadow_camera_far", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Shadow Camera Far", "Far clipping distance of shadow camera");
    brna.def_property_ui_range(prop, 0.0, 500.0, 0.1, 2);
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "shadow_camera_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Shadow Camera Size", "Represents the \"Orthographic Scale\" of an orthographic camera. If the camera is positioned at the light's location with this scale, it will represent the coverage of the shadow \"camera\".");
    brna.def_property_ui_range(prop, 0.0, 500.0, 0.1, 2);
    brna.def_property_range(prop, 0.0, 10000.0);
    prop = brna.def_property(srna, "use_invert_collection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LINEART_GPENCIL_INVERT_COLLECTION as i64);
    brna.def_property_ui_text(prop, "Invert Collection Filtering", "Select everything except lines from specified collection");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_invert_silhouette", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), LINEART_GPENCIL_INVERT_SILHOUETTE_FILTER as i64);
    brna.def_property_ui_text(prop, "Invert Silhouette Filtering", "Select anti-silhouette lines");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_smooth(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilSmoothModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Smooth Modifier", "Smooth effect modifier");
    brna.def_struct_sdna(srna, "GreasePencilSmoothModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SMOOTH);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilSmoothModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilSmoothModifier_vertex_group_name_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Factor", "Amount of smooth to apply");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edit_position", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION as i64);
    brna.def_property_ui_text(prop, "Affect Position", "The modifier affects the position of the point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edit_strength", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_SMOOTH_MOD_STRENGTH as i64);
    brna.def_property_ui_text(prop, "Affect Strength", "The modifier affects the color strength of the point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edit_thickness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_SMOOTH_MOD_THICKNESS as i64);
    brna.def_property_ui_text(prop, "Affect Thickness", "The modifier affects the thickness of the point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_edit_uv", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_SMOOTH_MOD_UV as i64);
    brna.def_property_ui_text(prop, "Affect UV", "The modifier affects the UV rotation factor of the point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("step"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_text(prop, "Steps", "Number of times to apply smooth (high numbers can reduce fps)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_keep_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_SMOOTH_KEEP_SHAPE as i64);
    brna.def_property_ui_text(prop, "Keep Shape", "Smooth the details, but keep the overall shape");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_smooth_ends", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_SMOOTH_SMOOTH_ENDS as i64);
    brna.def_property_ui_text(prop, "Smooth Ends", "Smooth ends of strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_offset(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    static offset_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_OFFSET_RANDOM, "RANDOM", 0, "Random", "Randomize stroke offset"),
        item(MOD_GREASE_PENCIL_OFFSET_LAYER, "LAYER", 0, "Layer", "Offset layers by the same factor"),
        item(MOD_GREASE_PENCIL_OFFSET_STROKE, "STROKE", 0, "Stroke", "Offset strokes by the same factor based on stroke draw order"),
        item(MOD_GREASE_PENCIL_OFFSET_MATERIAL, "MATERIAL", 0, "Material", "Offset materials by the same factor"),
    ];
    srna = brna.def_struct("GreasePencilOffsetModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Offset Modifier", "");
    brna.def_struct_sdna(srna, "GreasePencilOffsetModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_OFFSET);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilOffsetModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilOffsetModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_general_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 1);
    prop = brna.def_property(srna, "offset_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, offset_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("loc"));
    brna.def_property_ui_text(prop, "Location", "Values for change location");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("rot"));
    brna.def_property_ui_text(prop, "Rotation", "Values for changes in rotation");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_ui_text(prop, "Scale", "Values for changes in scale");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "stroke_location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("stroke_loc"));
    brna.def_property_ui_text(prop, "Random Offset", "Value for changes in location");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "stroke_rotation", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("stroke_rot"));
    brna.def_property_ui_text(prop, "Random Rotation", "Value for changes in rotation");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "stroke_scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("stroke_scale"));
    brna.def_property_ui_text(prop, "Scale", "Value for changes in scale");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Seed", "Random seed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "stroke_step", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Step", "Number of elements that will be grouped");
    brna.def_property_range(prop, 1.0, 500.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "stroke_start_offset", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Start Offset", "Offset starting point");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_uniform_random_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_OFFSET_UNIFORM_RANDOM_SCALE as i64);
    brna.def_property_ui_text(prop, "Uniform Scale", "Use the same random seed for each scale axis for a uniform scale");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_noise(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static modifier_noise_random_mode_items: &[EnumPropertyItem] = &[
        item(GP_NOISE_RANDOM_STEP, "STEP", 0, "Steps", "Randomize every number of frames"),
        item(GP_NOISE_RANDOM_KEYFRAME, "KEYFRAME", 0, "Keyframes", "Randomize on keyframes only"),
    ];
    srna = brna.def_struct("GreasePencilNoiseModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Noise Modifier", "Noise effect modifier");
    brna.def_struct_sdna(srna, "GreasePencilNoiseModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_NOISE);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilNoiseModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilNoiseModifier_vertex_group_name_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_random_panel", 1);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("factor"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Position Factor", "Amount of noise to apply");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor_strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("factor_strength"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Strength Factor", "Amount of noise to apply to opacity");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor_thickness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("factor_thickness"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Thickness Factor", "Amount of noise to apply to thickness");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "factor_uvs", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("factor_uvs"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "UV Factor", "Amount of noise to apply to UV rotation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_random", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_NOISE_USE_RANDOM as i64);
    brna.def_property_ui_text(prop, "Random", "Use random values over time");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Noise Seed", "Random seed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "noise_scale", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("noise_scale"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Noise Scale", "Scale the noise frequency");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "noise_offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("noise_offset"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Noise Offset", "Offset the noise along the strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("step"));
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Step", "Number of frames between randomization steps");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("noise_mode"));
    brna.def_property_enum_items(prop, modifier_noise_random_mode_items);
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_ui_text(prop, "Mode", "Where to perform randomization");
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_length(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static gpencil_length_mode_items: &[EnumPropertyItem] = &[
        item(GP_LENGTH_RELATIVE, "RELATIVE", 0, "Relative", "Length in ratio to the stroke's length"),
        item(GP_LENGTH_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Length in geometry space"),
    ];
    srna = brna.def_struct("GreasePencilLengthModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Length Modifier", "Stretch or shrink strokes");
    brna.def_struct_sdna(srna, "GreasePencilLengthModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_LENGTH);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilLengthModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_random_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_curvature_panel", 1);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 2);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "start_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("start_fac"));
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Start Factor", "Added length to the start of each stroke relative to its length");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "end_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("end_fac"));
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 2);
    brna.def_property_ui_text(prop, "End Factor", "Added length to the end of each stroke relative to its length");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "start_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("start_fac"));
    brna.def_property_ui_range(prop, -100.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Start Factor", "Absolute added length to the start of each stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "end_length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("end_fac"));
    brna.def_property_ui_range(prop, -100.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "End Factor", "Absolute added length to the end of each stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_start_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rand_start_fac"));
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 1);
    brna.def_property_ui_text(prop, "Random Start Factor", "Size of random length added to the start of each stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_end_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rand_end_fac"));
    brna.def_property_ui_range(prop, -10.0, 10.0, 0.1, 1);
    brna.def_property_ui_text(prop, "Random End Factor", "Size of random length added to the end of each stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("rand_offset"));
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Random Noise Offset", "Smoothly offset each stroke's random value");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_random", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LENGTH_USE_RANDOM as i64);
    brna.def_property_ui_text(prop, "Random", "Use random values over time");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Seed", "Random seed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("step"));
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Step", "Number of frames between randomization steps");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "overshoot_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("overshoot_fac"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Used Length", "Defines what portion of the stroke is used for the calculation of the extension");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, gpencil_length_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Mode to define length");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_curvature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LENGTH_USE_CURVATURE as i64);
    brna.def_property_ui_text(prop, "Use Curvature", "Follow the curvature of the stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "invert_curvature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LENGTH_INVERT_CURVATURE as i64);
    brna.def_property_ui_text(prop, "Invert Curvature", "Invert the curvature of the stroke's extension");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "point_density", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.1, 1000.0);
    brna.def_property_ui_range(prop, 0.1, 1000.0, 1.0, 1);
    brna.def_property_ui_scale_type(prop, PROP_SCALE_CUBIC);
    brna.def_property_ui_text(prop, "Point Density", "Multiplied by Start/End for the total added point count");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "segment_influence", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, -2.0, 3.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Segment Influence", "Factor to determine how much the length of the individual segments should influence the final computed curvature. Higher factors makes small segments influence the overall curvature less.");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "max_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_text(prop, "Filter Angle", "Ignore points on the stroke that deviate from their neighbors by more than this angle when determining the extrapolation shape");
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_ui_range(prop, 0.0, 3.1328660073298216, 10.0, 1);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_mirror(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilMirrorModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Mirror Modifier", "");
    brna.def_struct_sdna(srna, "GreasePencilMirrorModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_MIRROR);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilMirrorModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object used as center");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilMirrorModifier_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_axis_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_MIRROR_AXIS_X as i64);
    brna.def_property_ui_text(prop, "X", "Mirror the X axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_axis_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_MIRROR_AXIS_Y as i64);
    brna.def_property_ui_text(prop, "Y", "Mirror the Y axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_axis_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_MIRROR_AXIS_Z as i64);
    brna.def_property_ui_text(prop, "Z", "Mirror the Z axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_thickness(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilThickModifierData", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Thickness Modifier", "Adjust stroke thickness");
    brna.def_struct_sdna(srna, "GreasePencilThickModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_THICKNESS);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilThickModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilThickModifier_vertex_group_name_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "thickness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("thickness"));
    brna.def_property_range(prop, -10.0, 100.0);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.005, 3);
    brna.def_property_ui_text(prop, "Thickness", "Absolute thickness to apply everywhere");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thickness_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("thickness_fac"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Thickness Factor", "Factor to multiply the thickness with");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_weight_factor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_THICK_WEIGHT_FACTOR as i64);
    brna.def_property_ui_text(prop, "Weighted", "Use weight to modulate effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_uniform_thickness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_THICK_NORMALIZE as i64);
    brna.def_property_ui_text(prop, "Uniform Thickness", "Replace the stroke thickness");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_array(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilArrayModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Instance Modifier", "Create grid of duplicate instances");
    brna.def_struct_sdna(srna, "GreasePencilArrayModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_ARRAY);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilArrayModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_constant_offset_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_relative_offset_panel", 1);
    rna_def_modifier_panel_open_prop(brna, srna, "open_object_offset_panel", 2);
    rna_def_modifier_panel_open_prop(brna, srna, "open_randomize_panel", 3);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 4);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "count", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, SHRT_MAX as f64);
    brna.def_property_ui_range(prop, 1.0, 50.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Count", "Number of items");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset_object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("object"));
    brna.def_property_ui_text(prop, "Offset Object", "Use the location and rotation of another object to determine the distance and rotational change between arrayed items");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "constant_offset", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Constant Offset", "Value for the distance between items");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "relative_offset", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("shift"));
    brna.def_property_ui_text(prop, "Relative Offset", "The size of the geometry will determine the distance between arrayed items");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_offset", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("rnd_offset"));
    brna.def_property_ui_text(prop, "Random Offset", "Value for changes in location");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_rotation", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("rnd_rot"));
    brna.def_property_ui_text(prop, "Random Rotation", "Value for changes in rotation");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "random_scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("rnd_scale"));
    brna.def_property_ui_text(prop, "Scale", "Value for changes in scale");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "seed", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Seed", "Random seed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "replace_material", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat_rpl"));
    brna.def_property_range(prop, 0.0, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Material", "Index of the material used for generated strokes (0 keep original material)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_constant_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_ARRAY_USE_OFFSET as i64);
    brna.def_property_ui_text(prop, "Offset", "Enable offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_object_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_ARRAY_USE_OB_OFFSET as i64);
    brna.def_property_ui_text(prop, "Use Object Offset", "Add another object's transformation to the total offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_relative_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE as i64);
    brna.def_property_ui_text(prop, "Shift", "Add an offset relative to the object's bounding box");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_uniform_random_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_ARRAY_UNIFORM_RANDOM_SCALE as i64);
    brna.def_property_ui_text(prop, "Uniform Scale", "Use the same random seed for each scale axis for a uniform scale");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_lattice(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilLatticeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Lattice Modifier", "Deform strokes using a lattice object");
    brna.def_struct_sdna(srna, "GreasePencilLatticeModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_LATTICE);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilLatticeModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilLatticeModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Lattice object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilLatticeModifier_object_set"), None, Some("rna_Lattice_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Strength", "Strength of modifier effect");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_dash_segment(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilDashModifierSegment", None);
    brna.def_struct_ui_text(srna, "Dash Modifier Segment", "Configuration for a single dash segment");
    brna.def_struct_sdna(srna, "GreasePencilDashModifierSegment");
    brna.def_struct_path_func(srna, Some("rna_GreasePencilDashModifierSegment_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of the dash segment");
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilDashModifierSegment_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER | NA_RENAME, None);
    prop = brna.def_property(srna, "dash", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "Dash", "The number of consecutive points from the original stroke to include in this segment");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "gap", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "Gap", "The number of points skipped after this segment");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_FACTOR | PROP_UNSIGNED);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Radius", "The factor to apply to the original point's radius for the new points");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Opacity", "The factor to apply to the original point's opacity for the new points");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "material_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat_nr"));
    brna.def_property_range(prop, -1.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "Material Index", "Use this index on generated segment. -1 means using the existing material.");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_DASH_USE_CYCLIC as i64);
    brna.def_property_ui_text(prop, "Cyclic", "Enable cyclic on individual stroke dashes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_dash(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilDashModifierData", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Dash Modifier", "Create dot-dash effect for strokes");
    brna.def_struct_sdna(srna, "GreasePencilDashModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_DASH);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilDashModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "segments", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilDashModifierSegment");
    brna.def_property_collection_sdna(prop, None, Some("segments_array"), None);
    brna.def_property_collection_funcs(prop, Some("rna_GreasePencilDashModifier_segments_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Segments", "");
    prop = brna.def_property(srna, "segment_active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Dash Segment Index", "Active index in the segment list");
    prop = brna.def_property(srna, "dash_offset", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Offset", "Offset into each stroke before the beginning of the dashed segment generation");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_weight_angle(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static axis_items: &[EnumPropertyItem] = &[
        item(0, "X", 0, "X", ""),
        item(1, "Y", 0, "Y", ""),
        item(2, "Z", 0, "Z", ""),
    ];
    static space_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_LOCAL, "LOCAL", 0, "Local Space", ""),
        item(MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_WORLD, "WORLD", 0, "World Space", ""),
    ];
    srna = brna.def_struct("GreasePencilWeightAngleModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Weight Modifier Angle", "Calculate Vertex Weight dynamically");
    brna.def_struct_sdna(srna, "GreasePencilWeightAngleModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_VERTEX_WEIGHT);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilWeightAngleModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilWeightAngleModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "target_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("target_vgname"));
    brna.def_property_ui_text(prop, "Vertex Group", "Output Vertex group");
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilWeightAngleModifier_target_vgname_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_multiply", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_WEIGHT_MULTIPLY_DATA as i64);
    brna.def_property_ui_text(prop, "Multiply Weights", "Multiply the calculated weights with the existing values in the vertex group");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_invert_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_WEIGHT_INVERT_OUTPUT as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert output weight values");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("angle"));
    brna.def_property_ui_text(prop, "Angle", "Angle");
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_update(prop, NC_SCENE, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("axis"));
    brna.def_property_enum_items(prop, axis_items);
    brna.def_property_ui_text(prop, "Axis", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("space"));
    brna.def_property_enum_items(prop, space_items);
    brna.def_property_ui_text(prop, "Space", "Coordinates space");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "minimum_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("min_weight"));
    brna.def_property_ui_text(prop, "Minimum", "Minimum value for vertex weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_multiply(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilMultiplyModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Multiply Modifier", "Generate multiple strokes from one stroke");
    brna.def_struct_sdna(srna, "GreasePencilMultiModifierData");
    brna.def_struct_ui_icon(srna, ICON_GP_MULTIFRAME_EDITING);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilMultiModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_fading_panel", 1);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_fade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_MULTIPLY_ENABLE_FADING as i64);
    brna.def_property_ui_text(prop, "Fade", "Fade the stroke thickness for each generated stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "duplicates", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("duplications"));
    brna.def_property_range(prop, 0.0, 999.0);
    brna.def_property_ui_range(prop, 1.0, 10.0, 1.0, 1);
    brna.def_property_ui_text(prop, "Duplicates", "How many copies of strokes be displayed");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 3);
    brna.def_property_ui_text(prop, "Distance", "Distance of duplications");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.01, 3);
    brna.def_property_ui_text(prop, "Offset", "Offset of duplicates, -1 to 1 (inner to outer)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fading_thickness", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Thickness", "Fade influence of stroke's thickness");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fading_opacity", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Opacity", "Fade influence of stroke's opacity");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fading_center", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Center", "Fade center");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_hook(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static hook_falloff_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_HOOK_Falloff_None, "NONE", 0, "No Falloff", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Curve, "CURVE", 0, "Curve", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Smooth, "SMOOTH", ICON_SMOOTHCURVE, "Smooth", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Sphere, "SPHERE", ICON_SPHERECURVE, "Sphere", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Root, "ROOT", ICON_ROOTCURVE, "Root", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_InvSquare, "INVERSE_SQUARE", ICON_INVERSESQUARECURVE, "Inverse Square", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Sharp, "SHARP", ICON_SHARPCURVE, "Sharp", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Linear, "LINEAR", ICON_LINCURVE, "Linear", ""),
        item(MOD_GREASE_PENCIL_HOOK_Falloff_Const, "CONSTANT", ICON_NOCURVE, "Constant", ""),
    ];
    srna = brna.def_struct("GreasePencilHookModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Hook Modifier", "Hook modifier to modify the location of stroke points");
    brna.def_struct_sdna(srna, "GreasePencilHookModifierData");
    brna.def_struct_ui_icon(srna, ICON_HOOK);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilHookModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilHookModifier_vertex_group_name_set");
    rna_def_modifier_grease_pencil_custom_curve(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_falloff_panel", 1);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Parent Object for hook, also recalculates and clears offset");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilHookModifier_object_set"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "subtarget", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("subtarget"));
    brna.def_property_ui_text(prop, "Sub-Target", "Name of Parent Bone for hook (if applicable), also recalculates and clears offset");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("force"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Strength", "Relative force of the hook");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, hook_falloff_items);
    brna.def_property_ui_text(prop, "Falloff Type", "");
    brna.def_property_translation_context(prop, Some("Curve"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "falloff_radius", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("falloff"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 100.0, 2);
    brna.def_property_ui_text(prop, "Radius", "If not zero, the distance from the hook where influence ends");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "center", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("cent"));
    brna.def_property_ui_text(prop, "Hook Center", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "matrix_inverse", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("parentinv"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Matrix", "Reverse the transformation between this object and its target");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_falloff_uniform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_HOOK_UNIFORM_SPACE as i64);
    brna.def_property_ui_text(prop, "Uniform Falloff", "Compensate for non-uniform object scale");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_weight_proximity(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilWeightProximityModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Weight Modifier Proximity", "Calculate Vertex Weight dynamically");
    brna.def_struct_sdna(srna, "GreasePencilWeightProximityModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_VERTEX_WEIGHT);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilWeightProximityModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilWeightProximityModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_multiply", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_MULTIPLY_DATA as i64);
    brna.def_property_ui_text(prop, "Multiply Weights", "Multiply the calculated weights with the existing values in the vertex group");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_invert_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_INVERT_OUTPUT as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert output weight values");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("target_vgname"));
    brna.def_property_ui_text(prop, "Vertex Group", "Output Vertex group");
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilWeightProximityModifier_target_vgname_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Target Object", "Object used as distance reference");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilWeightProximityModifier_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "distance_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("dist_start"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Lowest", "Distance mapping to 0.0 weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "minimum_weight", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("min_weight"));
    brna.def_property_ui_text(prop, "Minimum", "Minimum value for vertex weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "distance_end", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("dist_end"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1000.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Highest", "Distance mapping to 1.0 weight");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_simplify(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_gpencil_simplify_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_SIMPLIFY_FIXED, "FIXED", ICON_IPO_CONSTANT, "Fixed", "Delete alternating vertices in the stroke, except extremes"),
        item(MOD_GREASE_PENCIL_SIMPLIFY_ADAPTIVE, "ADAPTIVE", ICON_IPO_EASE_IN_OUT, "Adaptive", "Use a Ramer-Douglas-Peucker algorithm to simplify the stroke preserving main shape"),
        item(MOD_GREASE_PENCIL_SIMPLIFY_SAMPLE, "SAMPLE", ICON_IPO_EASE_IN_OUT, "Sample", "Re-sample the stroke with segments of the specified length"),
        item(MOD_GREASE_PENCIL_SIMPLIFY_MERGE, "MERGE", ICON_IPO_EASE_IN_OUT, "Merge", "Simplify the stroke by merging vertices closer than a given distance"),
    ];
    srna = brna.def_struct("GreasePencilSimplifyModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Simplify Modifier", "Simplify Stroke modifier");
    brna.def_struct_sdna(srna, "GreasePencilSimplifyModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SIMPLIFY);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilSimplifyModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilSimplifyModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("factor"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Factor", "Factor of Simplify");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_gpencil_simplify_mode_items);
    brna.def_property_ui_text(prop, "Mode", "How to simplify the stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "step", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("step"));
    brna.def_property_range(prop, 1.0, 50.0);
    brna.def_property_ui_text(prop, "Iterations", "Number of times to apply simplify");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("length"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.005, 1.0, 0.05, 3);
    brna.def_property_ui_text(prop, "Length", "Length of each segment");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "sharp_threshold", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("sharp_threshold"));
    brna.def_property_range(prop, 0.0, M_PI);
    brna.def_property_ui_range(prop, 0.0, M_PI, 1.0, 1);
    brna.def_property_ui_text(prop, "Sharp Threshold", "Preserve corners that have sharper angle than this threshold");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("distance"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 3);
    brna.def_property_ui_text(prop, "Distance", "Distance between points");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_armature(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilArmatureModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Armature Modifier", "Deform stroke points using armature object");
    brna.def_struct_sdna(srna, "GreasePencilArmatureModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_ARMATURE);
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilArmatureModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Armature object to deform with");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilArmatureModifier_object_set"), None, Some("rna_Armature_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "use_bone_envelopes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_ENVELOPE as i64);
    brna.def_property_ui_text(prop, "Use Bone Envelopes", "Bind Bone envelopes to armature modifier");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_vertex_groups", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_VGROUP as i64);
    brna.def_property_ui_text(prop, "Use Vertex Groups", "Bind vertex groups to armature modifier");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_deform_preserve_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("deformflag"), ARM_DEF_QUATERNION as i64);
    brna.def_property_ui_text(prop, "Preserve Volume", "Deform rotation interpolation with quaternions");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_time_segment(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static segment_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_TIME_SEG_MODE_NORMAL, "NORMAL", 0, "Regular", "Apply offset in usual animation direction"),
        item(MOD_GREASE_PENCIL_TIME_SEG_MODE_REVERSE, "REVERSE", 0, "Reverse", "Apply offset in reverse animation direction"),
        item(MOD_GREASE_PENCIL_TIME_SEG_MODE_PINGPONG, "PINGPONG", 0, "Ping Pong", "Loop back and forth"),
    ];
    srna = brna.def_struct("GreasePencilTimeModifierSegment", None);
    brna.def_struct_ui_text(srna, "Time Modifier Segment", "Configuration for a single dash segment");
    brna.def_struct_sdna(srna, "GreasePencilTimeModifierSegment");
    brna.def_struct_path_func(srna, Some("rna_GreasePencilTimeModifierSegment_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of the dash segment");
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilTimeModifierSegment_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER | NA_RENAME, None);
    prop = brna.def_property(srna, "segment_start", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "Frame Start", "First frame of the segment");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "segment_end", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "End", "Last frame of the segment");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "segment_repeat", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "Repeat", "Number of cycle repeats");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "segment_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("segment_mode"));
    brna.def_property_enum_items(prop, segment_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
}

fn rna_def_modifier_grease_pencil_time(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static time_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_TIME_MODE_NORMAL, "NORMAL", 0, "Regular", "Apply offset in usual animation direction"),
        item(MOD_GREASE_PENCIL_TIME_MODE_REVERSE, "REVERSE", 0, "Reverse", "Apply offset in reverse animation direction"),
        item(MOD_GREASE_PENCIL_TIME_MODE_FIX, "FIX", 0, "Fixed Frame", "Keep frame and do not change with time"),
        item(MOD_GREASE_PENCIL_TIME_MODE_PINGPONG, "PINGPONG", 0, "Ping Pong", "Loop back and forth starting in reverse"),
        item(MOD_GREASE_PENCIL_TIME_MODE_CHAIN, "CHAIN", 0, "Chain", "List of chained animation segments"),
    ];
    srna = brna.def_struct("GreasePencilTimeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Time Modifier", "Offset keyframes");
    brna.def_struct_sdna(srna, "GreasePencilTimeModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_TIME);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_custom_range_panel", 1);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "segments", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilTimeModifierSegment");
    brna.def_property_collection_sdna(prop, None, Some("segments_array"), None);
    brna.def_property_collection_funcs(prop, Some("rna_GreasePencilTimeModifier_segments_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Segments", "");
    prop = brna.def_property(srna, "segment_active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Time Segment Index", "Active index in the segment list");
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, time_mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "offset", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("offset"));
    brna.def_property_range(prop, SHRT_MIN as f64, SHRT_MAX as f64);
    brna.def_property_ui_text(prop, "Frame Offset", "Number of frames to offset original keyframe number or frame to fix");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frame_scale"));
    brna.def_property_range(prop, 0.001, 100.0);
    brna.def_property_ui_text(prop, "Frame Scale", "Evaluation time in seconds");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("sfra"));
    brna.def_property_int_funcs(prop, None, Some("rna_GreasePencilTimeModifier_start_frame_set"), None);
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_range(prop, MINFRAME as f64, MAXFRAME as f64, 1.0, 1);
    brna.def_property_ui_text(prop, "Start Frame", "First frame of the range");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("efra"));
    brna.def_property_int_funcs(prop, None, Some("rna_GreasePencilTimeModifier_end_frame_set"), None);
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_range(prop, MINFRAME as f64, MAXFRAME as f64, 1.0, 1);
    brna.def_property_ui_text(prop, "End Frame", "Final frame of the range");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_keep_loop", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_TIME_KEEP_LOOP as i64);
    brna.def_property_ui_text(prop, "Keep Loop", "Retiming end frames and move to start of animation to keep loop");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_custom_frame_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_TIME_CUSTOM_RANGE as i64);
    brna.def_property_ui_text(prop, "Custom Range", "Define a custom range of frames to use in modifier");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_envelope(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static envelope_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_ENVELOPE_DEFORM, "DEFORM", 0, "Deform", "Deform the stroke to best match the envelope shape"),
        item(MOD_GREASE_PENCIL_ENVELOPE_SEGMENTS, "SEGMENTS", 0, "Segments", "Add segments to create the envelope. Keep the original stroke."),
        item(MOD_GREASE_PENCIL_ENVELOPE_FILLS, "FILLS", 0, "Fills", "Add fill segments to create the envelope. Don't keep the original stroke."),
    ];
    srna = brna.def_struct("GreasePencilEnvelopeModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Envelope Modifier", "Envelope stroke effect modifier");
    brna.def_struct_sdna(srna, "GreasePencilEnvelopeModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_ENVELOPE);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilEnvelopeModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilEnvelopeModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, envelope_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Algorithm to use for generating the envelope");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "spread", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("spread"));
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Spread Length", "The number of points to skip to create straight segments");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "mat_nr", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mat_nr"));
    brna.def_property_range(prop, -1.0, INT16_MAX as f64);
    brna.def_property_ui_text(prop, "Material Index", "The material to use for the new strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "thickness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("thickness"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Thickness", "Multiplier for the thickness of the new strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("strength"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Strength", "Multiplier for the strength of the new strokes");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "skip", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("skip"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Skip Segments", "The number of generated segments to skip to reduce complexity");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_outline(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilOutlineModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Outline Modifier", "Outline of Strokes modifier from camera view");
    brna.def_struct_sdna(srna, "GreasePencilOutlineModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_OUTLINE);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilOutlineModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "thickness", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("thickness"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_text(prop, "Thickness", "Thickness of the perimeter stroke");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "sample_length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("sample_length"));
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Sample Length", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "subdivision", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("subdiv"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Subdivisions", "Number of subdivisions");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_keep_shape", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE as i64);
    brna.def_property_ui_text(prop, "Keep Shape", "Try to keep global shape");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "outline_material", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilOutlineModifier_outline_material_set"), None, Some("rna_GreasePencilModifier_material_poll"));
    brna.def_property_ui_text(prop, "Outline Material", "Material used for outline strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Target Object", "Target object to define stroke start");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilOutlineModifier_object_set"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_shrinkwrap(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilShrinkwrapModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Shrinkwrap Modifier", "Shrink wrapping modifier to shrink wrap an object to a target");
    brna.def_struct_sdna(srna, "GreasePencilShrinkwrapModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_SHRINKWRAP);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilShrinkwrapModifier_material_filter_set");
    rna_def_modifier_grease_pencil_vertex_group(brna, srna, "rna_GreasePencilShrinkwrapModifier_vertex_group_name_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "wrap_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrink_type"));
    brna.def_property_enum_items(prop, rna_enum_shrinkwrap_type_items);
    brna.def_property_ui_text(prop, "Wrap Method", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "wrap_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrink_mode"));
    brna.def_property_enum_items(prop, rna_enum_modifier_shrinkwrap_mode_items);
    brna.def_property_ui_text(prop, "Snap Mode", "Select how vertices are constrained to the target surface");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "cull_face", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("shrink_opts"));
    brna.def_property_enum_items(prop, rna_enum_shrinkwrap_face_cull_items);
    brna.def_property_enum_funcs(prop, Some("rna_GreasePencilShrinkwrapModifier_face_cull_get"), Some("rna_GreasePencilShrinkwrapModifier_face_cull_set"), None);
    brna.def_property_ui_text(prop, "Face Cull", "Stop vertices from projecting to a face on the target when facing towards/away");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Target", "Mesh target to shrink to");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilShrinkwrapModifier_target_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "auxiliary_target", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("aux_target"));
    brna.def_property_ui_text(prop, "Auxiliary Target", "Additional mesh target to shrink to");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilShrinkwrapModifier_aux_target_set"), None, Some("rna_Mesh_object_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("keep_dist"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Offset", "Distance to keep from the target");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "project_limit", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("proj_limit"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Project Limit", "Limit the distance used for projection (zero disables)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_project_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proj_axis"), MOD_SHRINKWRAP_PROJECT_OVER_X_AXIS as i64);
    brna.def_property_ui_text(prop, "X", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_project_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proj_axis"), MOD_SHRINKWRAP_PROJECT_OVER_Y_AXIS as i64);
    brna.def_property_ui_text(prop, "Y", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_project_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("proj_axis"), MOD_SHRINKWRAP_PROJECT_OVER_Z_AXIS as i64);
    brna.def_property_ui_text(prop, "Z", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "subsurf_levels", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("subsurf_levels"));
    brna.def_property_range(prop, 0.0, 6.0);
    brna.def_property_ui_range(prop, 0.0, 6.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Subdivision Levels", "Number of subdivisions that must be performed before extracting vertices' positions and normals");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_negative_direction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrink_opts"), MOD_SHRINKWRAP_PROJECT_ALLOW_NEG_DIR as i64);
    brna.def_property_ui_text(prop, "Negative", "Allow vertices to move in the negative direction of axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_positive_direction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrink_opts"), MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR as i64);
    brna.def_property_ui_text(prop, "Positive", "Allow vertices to move in the positive direction of axis");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_invert_cull", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shrink_opts"), MOD_SHRINKWRAP_INVERT_CULL_TARGET as i64);
    brna.def_property_ui_text(prop, "Invert Cull", "When projecting in the negative direction invert the face cull mode");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "smooth_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("smooth_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Smooth Factor", "Amount of smoothing to apply");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "smooth_step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("smooth_step"));
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_text(prop, "Steps", "Number of times to apply smooth (high numbers can reduce FPS)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_build(brna: &mut BlenderRna) {
    static prop_gpencil_build_mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_BUILD_MODE_SEQUENTIAL, "SEQUENTIAL", 0, "Sequential", "Strokes appear/disappear one after the other, but only a single one changes at a time"),
        item(MOD_GREASE_PENCIL_BUILD_MODE_CONCURRENT, "CONCURRENT", 0, "Concurrent", "Multiple strokes appear/disappear at once"),
        item(MOD_GREASE_PENCIL_BUILD_MODE_ADDITIVE, "ADDITIVE", 0, "Additive", "Builds only new strokes (assuming 'additive' drawing)"),
    ];
    static prop_gpencil_build_transition_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_BUILD_TRANSITION_GROW, "GROW", 0, "Grow", "Show points in the order they occur in each stroke (e.g. for animating lines being drawn)"),
        item(MOD_GREASE_PENCIL_BUILD_TRANSITION_SHRINK, "SHRINK", 0, "Shrink", "Hide points from the end of each stroke to the start (e.g. for animating lines being erased)"),
        item(MOD_GREASE_PENCIL_BUILD_TRANSITION_VANISH, "FADE", 0, "Vanish", "Hide points in the order they occur in each stroke (e.g. for animating ink fading or vanishing after getting drawn)"),
    ];
    static prop_gpencil_build_time_align_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_BUILD_TIMEALIGN_START, "START", 0, "Align Start", "All strokes start at same time (i.e. short strokes finish earlier)"),
        item(MOD_GREASE_PENCIL_BUILD_TIMEALIGN_END, "END", 0, "Align End", "All strokes end at same time (i.e. short strokes start later)"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilBuildModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Build Modifier", "Animate strokes appearing and disappearing");
    brna.def_struct_sdna(srna, "GreasePencilBuildModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_BUILD);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilBuildModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    rna_def_modifier_panel_open_prop(brna, srna, "open_frame_range_panel", 1);
    rna_def_modifier_panel_open_prop(brna, srna, "open_fading_panel", 2);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_gpencil_build_mode_items);
    brna.def_property_ui_text(prop, "Mode", "How strokes are being built");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "transition", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_gpencil_build_transition_items);
    brna.def_property_ui_text(prop, "Transition", "How are strokes animated (i.e. are they appearing or disappearing)");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "start_delay", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("start_delay"));
    brna.def_property_ui_text(prop, "Delay", "Number of frames after each GP keyframe before the modifier has any effect");
    brna.def_property_range(prop, 0.0, MAXFRAMEF as f64);
    brna.def_property_ui_range(prop, 0.0, 200.0, 1.0, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "length", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("length"));
    brna.def_property_ui_text(prop, "Length", "Maximum number of frames that the build effect can run for (unless another GP keyframe occurs before this time has elapsed)");
    brna.def_property_range(prop, 1.0, MAXFRAMEF as f64);
    brna.def_property_ui_range(prop, 1.0, 1000.0, 1.0, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "concurrent_time_alignment", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("time_alignment"));
    brna.def_property_enum_items(prop, prop_gpencil_build_time_align_items);
    brna.def_property_ui_text(prop, "Time Alignment", "How should strokes start to appear/disappear");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "time_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("time_mode"));
    brna.def_property_enum_items(prop, grease_pencil_build_time_mode_items);
    brna.def_property_enum_funcs(prop, None, None, Some("grease_pencil_build_time_mode_filter"));
    brna.def_property_ui_text(prop, "Timing", "Use drawing speed, a number of frames, or a manual factor to build strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "speed_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("speed_fac"));
    brna.def_property_ui_text(prop, "Speed Factor", "Multiply recorded drawing speed by a factor");
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 5.0, 0.001, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "speed_maxgap", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("speed_maxgap"));
    brna.def_property_ui_text(prop, "Maximum Gap", "The maximum gap between strokes in seconds");
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 4.0, 0.01, -1);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_restrict_frame_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_BUILD_RESTRICT_TIME as i64);
    brna.def_property_ui_text(prop, "Restrict Frame Range", "Only modify strokes during the specified frame range");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_percentage", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("time_mode"), MOD_GREASE_PENCIL_BUILD_TIMEMODE_PERCENTAGE as i64);
    brna.def_property_ui_text(prop, "Restrict Visible Points", "Use a percentage factor to determine the visible points");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "percentage_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("percentage_fac"));
    brna.def_property_ui_text(prop, "Factor", "Defines how much of the stroke is visible");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("start_frame"));
    brna.def_property_ui_text(prop, "Start Frame", "Start Frame (when Restrict Frame Range is enabled)");
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "frame_end", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("end_frame"));
    brna.def_property_ui_text(prop, "End Frame", "End Frame (when Restrict Frame Range is enabled)");
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "use_fading", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOD_GREASE_PENCIL_BUILD_USE_FADING as i64);
    brna.def_property_ui_text(prop, "Use Fading", "Fade out strokes instead of directly cutting off");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fade_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fade_fac"));
    brna.def_property_ui_text(prop, "Fade Factor", "Defines how much of the stroke is fading in/out");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "target_vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("target_vgname"));
    brna.def_property_ui_text(prop, "Vertex Group", "Output Vertex group");
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilBuildModifier_target_vgname_set"));
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fade_opacity_strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fade_opacity_strength"));
    brna.def_property_ui_text(prop, "Opacity Strength", "How much strength fading applies on top of stroke opacity");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fade_thickness_strength", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fade_thickness_strength"));
    brna.def_property_ui_text(prop, "Thickness Strength", "How much strength fading applies on top of stroke thickness");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Object", "Object used as build starting position");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilBuildModifier_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_modifier_grease_pencil_texture(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static fit_type_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_TEXTURE_CONSTANT_LENGTH, "CONSTANT_LENGTH", 0, "Constant Length", "Keep the texture at a constant length regardless of the length of each stroke"),
        item(MOD_GREASE_PENCIL_TEXTURE_FIT_STROKE, "FIT_STROKE", 0, "Stroke Length", "Scale the texture to fit the length of each stroke"),
    ];
    static mode_items: &[EnumPropertyItem] = &[
        item(MOD_GREASE_PENCIL_TEXTURE_STROKE, "STROKE", 0, "Stroke", "Manipulate only stroke texture coordinates"),
        item(MOD_GREASE_PENCIL_TEXTURE_FILL, "FILL", 0, "Fill", "Manipulate only fill texture coordinates"),
        item(MOD_GREASE_PENCIL_TEXTURE_STROKE_AND_FILL, "STROKE_AND_FILL", 0, "Stroke & Fill", "Manipulate both stroke and fill texture coordinates"),
    ];
    srna = brna.def_struct("GreasePencilTextureModifier", Some("Modifier"));
    brna.def_struct_ui_text(srna, "Grease Pencil Texture Modifier", "Transform stroke texture coordinates Modifier");
    brna.def_struct_sdna(srna, "GreasePencilTextureModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_UVPROJECT);
    rna_def_modifier_grease_pencil_layer_filter(brna, srna);
    rna_def_modifier_grease_pencil_material_filter(brna, srna, "rna_GreasePencilTextureModifier_material_filter_set");
    rna_def_modifier_panel_open_prop(brna, srna, "open_influence_panel", 0);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "uv_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("uv_offset"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -100.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "UV Offset", "Offset value to add to stroke UVs");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "uv_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("uv_scale"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "UV Scale", "Factor to scale the UVs");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "alignment_rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("alignment_rotation"));
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -1.5707964, 1.5707964);
    brna.def_property_ui_range(prop, -1.5707964, 1.5707964, 10.0, 3);
    brna.def_property_ui_text(prop, "Rotation", "Additional rotation applied to dots and square strokes");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fill_rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("fill_rotation"));
    brna.def_property_ui_text(prop, "Fill Rotation", "Additional rotation of the fill UV");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fill_offset", PROP_FLOAT, PROP_COORDS);
    brna.def_property_float_sdna(prop, None, Some("fill_offset"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Fill Offset", "Additional offset of the fill UV");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fill_scale", PROP_FLOAT, PROP_COORDS);
    brna.def_property_float_sdna(prop, None, Some("fill_scale"));
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_text(prop, "Fill Scale", "Additional scale of the fill UV");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "fit_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("fit_method"));
    brna.def_property_enum_items(prop, fit_type_items);
    brna.def_property_ui_text(prop, "Fit Method", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "");
    brna.def_property_update(prop, 0, Some("rna_Modifier_dependency_update"));
    brna.define_lib_overridable(false);
}

pub fn def_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Modifier", None);
    brna.def_struct_ui_text(srna, "Modifier", "Modifier affecting the geometry data of an object");
    brna.def_struct_refine_func(srna, Some("rna_Modifier_refine"));
    brna.def_struct_path_func(srna, Some("rna_Modifier_path"));
    brna.def_struct_sdna(srna, "ModifierData");
    brna.def_struct_ui_icon(srna, ICON_MODIFIER);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Modifier_name_set"));
    brna.def_property_ui_text(prop, "Name", "Modifier name");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER | NA_RENAME, Some("rna_Modifier_name_update"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_object_modifier_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    prop = brna.def_property(srna, "show_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eModifierMode_Realtime as i64);
    brna.def_property_ui_text(prop, "Realtime", "Display modifier in viewport");
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, Some("rna_Modifier_update"));
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_ON, 1);
    prop = brna.def_property(srna, "show_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eModifierMode_Render as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Render", "Use modifier during render");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_ON, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    prop = brna.def_property(srna, "show_in_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eModifierMode_Editmode as i64);
    brna.def_property_ui_text(prop, "Edit Mode", "Display modifier in Edit mode");
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    brna.def_property_ui_icon(prop, ICON_EDITMODE_HLT, 0);
    prop = brna.def_property(srna, "show_on_cage", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eModifierMode_OnCage as i64);
    brna.def_property_ui_text(prop, "On Cage", "Adjust edit cage to modifier result");
    brna.def_property_ui_icon(prop, ICON_MESH_DATA, 0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Modifier_show_expanded_get"), Some("rna_Modifier_show_expanded_set"));
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("ui_expand_flag"), 0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Expanded", "Set modifier expanded in the user interface");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    prop = brna.def_property(srna, "is_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eModifierFlag_Active as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Modifier_is_active_set"));
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Active", "The active modifier in the list");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    prop = brna.def_property(srna, "use_pin_to_last", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), eModifierFlag_PinLast as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Modifier_use_pin_to_last_set"));
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Pin to Last", "Keep the modifier at the end of the list");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    prop = brna.def_boolean(srna, "is_override_data", false, "Override Modifier", "In a local override object, whether this modifier comes from the linked reference object, or is local to the override");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), eModifierFlag_OverrideLibrary_Local as i64);
    prop = brna.def_property(srna, "use_apply_on_spline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), eModifierMode_ApplyOnSpline as i64);
    brna.def_property_ui_text(prop, "Apply on Spline", "Apply this and all preceding deformation modifiers on splines' points rather than on filled curve/surface");
    brna.def_property_ui_icon(prop, ICON_SURFACE_DATA, 0);
    brna.def_property_update(prop, 0, Some("rna_Modifier_update"));
    prop = brna.def_property(srna, "execution_time", PROP_FLOAT, PROP_TIME_ABSOLUTE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Execution Time", "Time in seconds that the modifier took to evaluate. This is only set on evaluated objects. If multiple modifiers run in parallel, execution time is not a reliable metric.");
    prop = brna.def_property(srna, "persistent_uid", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Persistent UID", "Uniquely identifies the modifier within the modifier stack that it is part of");
    rna_def_modifier_subsurf(brna);
    rna_def_modifier_lattice(brna);
    rna_def_modifier_curve(brna);
    rna_def_modifier_build(brna);
    rna_def_modifier_mirror(brna);
    rna_def_modifier_decimate(brna);
    rna_def_modifier_wave(brna);
    rna_def_modifier_armature(brna);
    rna_def_modifier_hook(brna);
    rna_def_modifier_softbody(brna);
    rna_def_modifier_boolean(brna);
    rna_def_modifier_array(brna);
    rna_def_modifier_edgesplit(brna);
    rna_def_modifier_displace(brna);
    rna_def_modifier_uvproject(brna);
    rna_def_modifier_smooth(brna);
    rna_def_modifier_correctivesmooth(brna);
    rna_def_modifier_cast(brna);
    rna_def_modifier_meshdeform(brna);
    rna_def_modifier_particlesystem(brna);
    rna_def_modifier_particleinstance(brna);
    rna_def_modifier_explode(brna);
    rna_def_modifier_cloth(brna);
    rna_def_modifier_collision(brna);
    rna_def_modifier_bevel(brna);
    rna_def_modifier_shrinkwrap(brna);
    rna_def_modifier_mask(brna);
    rna_def_modifier_simpledeform(brna);
    rna_def_modifier_warp(brna);
    rna_def_modifier_multires(brna);
    rna_def_modifier_surface(brna);
    rna_def_modifier_fluid(brna);
    rna_def_modifier_solidify(brna);
    rna_def_modifier_screw(brna);
    rna_def_modifier_uvwarp(brna);
    rna_def_modifier_weightvgedit(brna);
    rna_def_modifier_weightvgmix(brna);
    rna_def_modifier_weightvgproximity(brna);
    rna_def_modifier_dynamic_paint(brna);
    rna_def_modifier_ocean(brna);
    rna_def_modifier_remesh(brna);
    rna_def_modifier_skin(brna);
    rna_def_modifier_laplaciansmooth(brna);
    rna_def_modifier_triangulate(brna);
    rna_def_modifier_meshcache(brna);
    rna_def_modifier_laplaciandeform(brna);
    rna_def_modifier_weld(brna);
    rna_def_modifier_wireframe(brna);
    rna_def_modifier_datatransfer(brna);
    rna_def_modifier_normaledit(brna);
    rna_def_modifier_meshseqcache(brna);
    rna_def_modifier_surfacedeform(brna);
    rna_def_modifier_weightednormal(brna);
    rna_def_modifier_nodes(brna);
    rna_def_modifier_mesh_to_volume(brna);
    rna_def_modifier_volume_displace(brna);
    rna_def_modifier_volume_to_mesh(brna);
    rna_def_modifier_grease_pencil_opacity(brna);
    rna_def_modifier_grease_pencil_subdiv(brna);
    rna_def_modifier_grease_pencil_color(brna);
    rna_def_modifier_grease_pencil_tint(brna);
    rna_def_modifier_grease_pencil_smooth(brna);
    rna_def_modifier_grease_pencil_offset(brna);
    rna_def_modifier_grease_pencil_noise(brna);
    rna_def_modifier_grease_pencil_mirror(brna);
    rna_def_modifier_grease_pencil_thickness(brna);
    rna_def_modifier_grease_pencil_lattice(brna);
    rna_def_modifier_grease_pencil_dash_segment(brna);
    rna_def_modifier_grease_pencil_dash(brna);
    rna_def_modifier_grease_pencil_multiply(brna);
    rna_def_modifier_grease_pencil_length(brna);
    rna_def_modifier_grease_pencil_weight_angle(brna);
    rna_def_modifier_grease_pencil_array(brna);
    rna_def_modifier_grease_pencil_weight_proximity(brna);
    rna_def_modifier_grease_pencil_hook(brna);
    rna_def_modifier_grease_pencil_lineart(brna);
    rna_def_modifier_grease_pencil_armature(brna);
    rna_def_modifier_grease_pencil_time_segment(brna);
    rna_def_modifier_grease_pencil_time(brna);
    rna_def_modifier_grease_pencil_simplify(brna);
    rna_def_modifier_grease_pencil_envelope(brna);
    rna_def_modifier_grease_pencil_outline(brna);
    rna_def_modifier_grease_pencil_shrinkwrap(brna);
    rna_def_modifier_grease_pencil_build(brna);
    rna_def_modifier_grease_pencil_texture(brna);
}
