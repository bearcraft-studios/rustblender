float3 tmp2;
world_normals_get(sd, tmp2);

float3 tmp4;
world_normals_get(sd, tmp4);

bool tmp6;
set_bool(node_tree.u5, tmp6);

float cons16 = float(uintBitsToFloat(0u));
float3 cons25 = float3(uintBitsToFloat(0u), uintBitsToFloat(0u), uintBitsToFloat(0u));
float cons26 = float(uintBitsToFloat(0u));
float cons29 = float(uintBitsToFloat(0u));
float cons41 = float(uintBitsToFloat(1065353216u));
float cons42 = float(uintBitsToFloat(1095307227u));
Closure tmp45;
node_bsdf_principled(node_tree.u7, node_tree.u8, node_tree.u9, node_tree.u10, node_tree.u11, tmp6, tmp2, node_tree.u14, node_tree.u15, cons16, node_tree.u17, node_tree.u18, node_tree.u19, node_tree.u20, node_tree.u21, node_tree.u22, node_tree.u23, node_tree.u24, cons25, cons26, node_tree.u27, node_tree.u28, cons29, node_tree.u30, node_tree.u31, node_tree.u32, tmp4, node_tree.u34, node_tree.u35, node_tree.u36, node_tree.u37, node_tree.u38, node_tree.u39, node_tree.u40, cons41, cons42, kg, sd, tmp45);

Closure tmp47;
node_output_material_surface(tmp45, tmp47);

return tmp47;
