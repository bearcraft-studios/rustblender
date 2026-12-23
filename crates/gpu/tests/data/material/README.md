The code Blender 5.3.1 writes for the default material of its start-up scene, cut from what
`blender -b --factory-startup --debug-gpu-shader-source "*"` leaves in `Shaders/` after an EEVEE
render (`MADefault_Surface_deferred_mesh_fragment.glsl`): the `NodeTree` struct and the body of
`nodetree_surface`. `tests/material_codegen.rs` compares ours with them to the letter.
