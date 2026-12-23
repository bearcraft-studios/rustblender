// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/constructor.cc (v5.3.1).

//! The constructors of the builtin types, as functions named like the type.

use super::symbol_table::{BuiltinFunc, BuiltinType, ClsId, SymbolTable};

impl SymbolTable<'_> {
    /// Generates every single legal BSL constructor dynamically.
    pub(super) fn generate_all_constructors(&self, types: &[BuiltinType]) -> Vec<BuiltinFunc> {
        let mut funcs = Vec::new();
        let mut add = |cls: ClsId, arg_types: &[ClsId]| {
            let id = self.cls(cls).identifier.clone();
            funcs.push(BuiltinFunc { return_type: cls, id, arg_types: arg_types.to_vec() });
        };
        let make_type = |base: ClsId, size: i32| {
            let cls = self.make_type(base, size);
            debug_assert!(cls.is_some());
            cls.unwrap_or(self.err_cls)
        };

        add(self.str_cls, &[self.uint_cls]);

        // Vector and Scalar Constructors (restricted to matching component types).
        for BuiltinType { type_, base } in types {
            let s = *base;
            let v2 = make_type(s, 2);
            let v3 = make_type(s, 3);
            let v4 = make_type(s, 4);

            match self.cls(*type_).comp_len {
                1 => {
                    // Scalar Copy: float(float)
                    add(s, &[s]);
                }
                2 => {
                    // Copy: float2(float2)
                    add(v2, &[v2]);
                    // Broadcast: float2(float)
                    add(v2, &[s]);
                    // Component-wise (1+1): float2(float, float)
                    add(v2, &[s, s]);
                }
                3 => {
                    // Copy: float3(float3)
                    add(v3, &[v3]);
                    // Broadcast: float3(float)
                    add(v3, &[s]);
                    // 1 + 1 + 1: float3(float, float, float)
                    add(v3, &[s, s, s]);
                    // 1 + 2: float3(float, float2)
                    add(v3, &[s, v2]);
                    // 2 + 1: float3(float2, float)
                    add(v3, &[v2, s]);
                }
                4 => {
                    // Copy: float4(float4)
                    add(v4, &[v4]);
                    // Broadcast: float4(float)
                    add(v4, &[s]);
                    // 1 + 1 + 1 + 1: float4(float, float, float, float)
                    add(v4, &[s, s, s, s]);
                    // 1 + 3: float4(float, float3)
                    add(v4, &[s, v3]);
                    // 3 + 1: float4(float3, float)
                    add(v4, &[v3, s]);
                    // 2 + 2: float4(float2, float2)
                    add(v4, &[v2, v2]);
                    // 2 + 1 + 1: float4(float2, float, float)
                    add(v4, &[v2, s, s]);
                    // 1 + 2 + 1: float4(float, float2, float)
                    add(v4, &[s, v2, s]);
                    // 1 + 1 + 2: float4(float, float, float2)
                    add(v4, &[s, s, v2]);
                }
                _ => {}
            }
        }

        // Matrix Constructors (restricted to matching "float" component type).
        for n in 2..=4_u8 {
            for m in 2..=4_u8 {
                let row = make_type(self.float_cls, i32::from(m));
                let mat = make_type(row, i32::from(n));
                // Broadcast: float3x3(float)
                add(mat, &[self.float_cls]);
                // All-Scalar: float3x3(float, float, ...) [N*N scalars]
                add(mat, &vec![self.float_cls; usize::from(n * m)]);
                // All-Vector: float3x3(float3, float3, float3) [N vectors]
                add(mat, &vec![row; usize::from(n)]);
            }
        }

        funcs
    }
}
