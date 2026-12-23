// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/operator.cc (v5.3.1).

//! What type an operator gives for the types of its operands, and the ways from a builtin type's id to its class.

use super::symbol_class::SymbolClass;
use super::symbol_class::builtin::{
    BASE_MASK, CLASS_FLOAT, CLASS_MAT, ClassId, FLAG_INTEGER, FLAG_NUMERIC, LEN_MASK, MATRIX_MASK, MATRIX_SHIFT,
    RANK_MASK,
};
use super::symbol_table::{BuiltinType, ClsId, SymbolTable};
use crate::lexit::TokenType;

// `OperatorType`: a set of bits.

// Operand Constraints (Bits 11..13).
const OP_NUMERIC: u16 = 0b0000_1000_0000_0000;
const OP_INTEGER: u16 = 0b0001_0000_0000_0000;
const OP_BOOL: u16 = 0b0010_0000_0000_0000;

// Operator Categories (Bits 0..5).
const OP_ARITHMETIC: u16 = 0b0000_0000_0000_0001;
const OP_BITWISE: u16 = 0b0000_0000_0000_0010;
const OP_SHIFT: u16 = 0b0000_0000_0000_0100;
const OP_EQUALITY: u16 = 0b0000_0000_0000_1000;
const OP_RELATIONAL: u16 = 0b0000_0000_0001_0000;
const OP_LOGICAL: u16 = 0b0000_0000_0010_0000;
const OP_ASSIGN: u16 = 0b0000_0000_0100_0000;

const OP_INVALID: u16 = 0b1111_1111_1111_1111;

fn to_operator_type(tok_type: TokenType) -> u16 {
    match tok_type {
        TokenType::Plus | TokenType::Minus | TokenType::Multiply | TokenType::Divide => OP_NUMERIC | OP_ARITHMETIC,
        TokenType::Increment | TokenType::Decrement => OP_NUMERIC,

        TokenType::Modulo => OP_INTEGER | OP_ARITHMETIC,
        TokenType::And | TokenType::Or | TokenType::Xor => OP_INTEGER | OP_BITWISE,
        TokenType::BitwiseNot => OP_INTEGER,

        TokenType::LShift | TokenType::RShift => OP_INTEGER | OP_SHIFT,

        TokenType::Equal | TokenType::NotEqual => OP_EQUALITY,

        TokenType::LThan | TokenType::GThan | TokenType::LEqual | TokenType::GEqual => OP_NUMERIC | OP_RELATIONAL,

        TokenType::Not => OP_BOOL,
        TokenType::LogicalAnd | TokenType::LogicalOr => OP_BOOL | OP_LOGICAL,

        TokenType::Assign
        | TokenType::AssignAdd
        | TokenType::AssignSub
        | TokenType::AssignMul
        | TokenType::AssignDiv
        | TokenType::AssignLShift
        | TokenType::AssignRShift => OP_ASSIGN,
        _ => OP_INVALID,
    }
}

/// `builtin::binary_operator_return_type`. `ClassId::INVALID` if the operator doesn't take these operands.
pub fn binary_operator_return_type(lhs: &SymbolClass<'_>, op: TokenType, rhs: &SymbolClass<'_>) -> ClassId {
    // Validate inputs and binary capability.
    if lhs.builtin_class == ClassId::INVALID || rhs.builtin_class == ClassId::INVALID {
        return ClassId::INVALID;
    }

    let l = lhs.builtin_class.0;
    let r = rhs.builtin_class.0;
    let o = to_operator_type(op);

    if o == OP_ASSIGN {
        return lhs.builtin_class;
    }

    if l & MATRIX_MASK != 0 {
        let col = (l & MATRIX_MASK) >> MATRIX_SHIFT;
        let row = l & LEN_MASK;
        return if r == (CLASS_FLOAT | col) { ClassId(CLASS_FLOAT | row) } else { ClassId::INVALID };
    }
    if r & MATRIX_MASK != 0 {
        let col = (r & MATRIX_MASK) >> MATRIX_SHIFT;
        let row = r & LEN_MASK;
        return if l == (CLASS_FLOAT | row) { ClassId(CLASS_FLOAT | col) } else { ClassId::INVALID };
    }

    let bool_if = |valid: bool| if valid { ClassId::BOOL_T } else { ClassId::INVALID };

    // Logical operators (&&, ||): scalar bool only.
    if o & OP_LOGICAL != 0 {
        return bool_if(l == ClassId::BOOL_T.0 && r == ClassId::BOOL_T.0);
    }

    // Enforce scalar base category (Numeric vs Integer).
    if o & OP_NUMERIC != 0 && (l & FLAG_NUMERIC == 0 || r & FLAG_NUMERIC == 0) {
        return ClassId::INVALID;
    }

    if o & OP_INTEGER != 0 && (l & FLAG_INTEGER == 0 || r & FLAG_INTEGER == 0) {
        return ClassId::INVALID;
    }

    let l_len = l & LEN_MASK;
    let r_len = r & LEN_MASK;
    debug_assert!(l_len != 0 && r_len != 0);

    // Bitwise Shifts (<<, >>): RHS must be scalar or match LHS length.
    if o & OP_SHIFT != 0 {
        return if r_len == 1 || r_len == l_len { ClassId(l) } else { ClassId::INVALID };
    }

    // Equality (==, !=): Scalars of exact matching base types only.
    if o & OP_EQUALITY != 0 {
        // Comparing float to int is not allowed.
        if (l & FLAG_INTEGER) != (r & FLAG_INTEGER) {
            return ClassId::INVALID;
        }
        // Comparing integers of different signedness (`FLAG_SIGN`) should not be allowed either, but the shaders
        // still do it: the original lets it pass for now, and so do we.
        return bool_if(l_len == 1 && r_len == 1);
    }

    // Relational (<, >, <=, >=): Scalar numerics only.
    if o & OP_RELATIONAL != 0 {
        return bool_if(l_len == 1 && r_len == 1);
    }

    // Vector Dimension Promotion (Scalar-Vector / Vector-Scalar).
    let target_len = if l_len == r_len || r_len == 1 {
        l_len
    } else if l_len == 1 {
        r_len
    } else {
        return ClassId::INVALID;
    };

    // Base Type Promotion: Higher rank base wins.
    let l_rank = l & RANK_MASK;
    let r_rank = r & RANK_MASK;
    let promoted_base = if l_rank > r_rank { l & BASE_MASK } else { r & BASE_MASK };

    ClassId(promoted_base | target_len)
}

/// `builtin::unary_prefix_operator_return_type`.
pub fn unary_prefix_operator_return_type(op: TokenType, rhs: &SymbolClass<'_>) -> ClassId {
    let r = rhs.builtin_class.0;
    let o = to_operator_type(op);

    if rhs.builtin_class == ClassId::INVALID {
        return ClassId::INVALID;
    }

    if r & CLASS_MAT != 0 && op == TokenType::Minus {
        return rhs.builtin_class;
    }
    if o & OP_BOOL != 0 {
        return if rhs.builtin_class == ClassId::BOOL_T { ClassId::BOOL_T } else { ClassId::INVALID };
    }
    if o & OP_NUMERIC != 0 && r & FLAG_NUMERIC == 0 {
        return ClassId::INVALID;
    }
    if o & OP_INTEGER != 0 && r & FLAG_INTEGER == 0 {
        return ClassId::INVALID;
    }

    rhs.builtin_class
}

/// `builtin::unary_suffix_operator_return_type`.
pub fn unary_suffix_operator_return_type(lhs: &SymbolClass<'_>, op: TokenType) -> ClassId {
    let l = lhs.builtin_class.0;
    let o = to_operator_type(op);

    if lhs.builtin_class == ClassId::INVALID {
        return ClassId::INVALID;
    }

    if o & OP_NUMERIC != 0 && l & FLAG_NUMERIC == 0 {
        return ClassId::INVALID;
    }

    lhs.builtin_class
}

impl SymbolTable<'_> {
    /// The error class for an id that is no builtin type's.
    pub fn to_class(&self, id: ClassId) -> ClsId {
        match id {
            ClassId::BOOL_T => self.bool_cls,
            ClassId::BOOL2_T => self.bool2_cls,
            ClassId::BOOL3_T => self.bool3_cls,
            ClassId::BOOL4_T => self.bool4_cls,
            ClassId::CHAR_T => self.char_cls,
            ClassId::CHAR2_T => self.char2_cls,
            ClassId::CHAR3_T => self.char3_cls,
            ClassId::CHAR4_T => self.char4_cls,
            ClassId::FLOAT_T => self.float_cls,
            ClassId::FLOAT2_T => self.float2_cls,
            ClassId::FLOAT3_T => self.float3_cls,
            ClassId::FLOAT4_T => self.float4_cls,
            ClassId::HALF_T => self.half_cls,
            ClassId::HALF2_T => self.half2_cls,
            ClassId::HALF3_T => self.half3_cls,
            ClassId::HALF4_T => self.half4_cls,
            ClassId::INT_T => self.int_cls,
            ClassId::INT2_T => self.int2_cls,
            ClassId::INT3_T => self.int3_cls,
            ClassId::INT4_T => self.int4_cls,
            ClassId::SHORT_T => self.short_cls,
            ClassId::SHORT2_T => self.short2_cls,
            ClassId::SHORT3_T => self.short3_cls,
            ClassId::SHORT4_T => self.short4_cls,
            ClassId::UCHAR_T => self.uchar_cls,
            ClassId::UCHAR2_T => self.uchar2_cls,
            ClassId::UCHAR3_T => self.uchar3_cls,
            ClassId::UCHAR4_T => self.uchar4_cls,
            ClassId::UINT_T => self.uint_cls,
            ClassId::UINT2_T => self.uint2_cls,
            ClassId::UINT3_T => self.uint3_cls,
            ClassId::UINT4_T => self.uint4_cls,
            ClassId::USHORT_T => self.ushort_cls,
            ClassId::USHORT2_T => self.ushort2_cls,
            ClassId::USHORT3_T => self.ushort3_cls,
            ClassId::USHORT4_T => self.ushort4_cls,
            ClassId::FLOAT2X2_T => self.float2x2_cls,
            ClassId::FLOAT2X3_T => self.float2x3_cls,
            ClassId::FLOAT2X4_T => self.float2x4_cls,
            ClassId::FLOAT3X2_T => self.float3x2_cls,
            ClassId::FLOAT3X3_T => self.float3x3_cls,
            ClassId::FLOAT3X4_T => self.float3x4_cls,
            ClassId::FLOAT4X2_T => self.float4x2_cls,
            ClassId::FLOAT4X3_T => self.float4x3_cls,
            ClassId::FLOAT4X4_T => self.float4x4_cls,
            _ => self.err_cls,
        }
    }

    /// `size` times `base`: a vector of a scalar, a matrix with `size` columns of a float vector. `None` (a null
    /// pointer in the original) if there is no such type.
    pub fn make_type(&self, base: ClsId, size: i32) -> Option<ClsId> {
        // Size 1 corresponds to the scalar base type itself.
        if size == 1 {
            return Some(base);
        }

        // The types of size 2, 3 and 4 for each base.
        let types = [
            (self.float_cls, [self.float2_cls, self.float3_cls, self.float4_cls]),
            (self.int_cls, [self.int2_cls, self.int3_cls, self.int4_cls]),
            (self.uint_cls, [self.uint2_cls, self.uint3_cls, self.uint4_cls]),
            (self.bool_cls, [self.bool2_cls, self.bool3_cls, self.bool4_cls]),
            (self.half_cls, [self.half2_cls, self.half3_cls, self.half4_cls]),
            (self.char_cls, [self.char2_cls, self.char3_cls, self.char4_cls]),
            (self.uchar_cls, [self.uchar2_cls, self.uchar3_cls, self.uchar4_cls]),
            (self.short_cls, [self.short2_cls, self.short3_cls, self.short4_cls]),
            (self.ushort_cls, [self.ushort2_cls, self.ushort3_cls, self.ushort4_cls]),
            (self.float2_cls, [self.float2x2_cls, self.float3x2_cls, self.float4x2_cls]),
            (self.float3_cls, [self.float2x3_cls, self.float3x3_cls, self.float4x3_cls]),
            (self.float4_cls, [self.float2x4_cls, self.float3x4_cls, self.float4x4_cls]),
        ];
        let (_, [size_2, size_3, size_4]) = types.into_iter().find(|(cls, _)| *cls == base)?;
        match size {
            2 => Some(size_2),
            3 => Some(size_3),
            4 => Some(size_4),
            _ => None,
        }
    }

    /// Generates all scalar and vector types (e.g. int, int2, int3, int4).
    pub(super) fn generate_builtin_types(&self) -> Vec<BuiltinType> {
        [
            (self.bool_cls, self.bool_cls),
            (self.char_cls, self.char_cls),
            (self.short_cls, self.short_cls),
            (self.int_cls, self.int_cls),
            (self.uchar_cls, self.uchar_cls),
            (self.ushort_cls, self.ushort_cls),
            (self.uint_cls, self.uint_cls),
            (self.half_cls, self.half_cls),
            (self.float_cls, self.float_cls),
            (self.bool2_cls, self.bool_cls),
            (self.char2_cls, self.char_cls),
            (self.short2_cls, self.short_cls),
            (self.int2_cls, self.int_cls),
            (self.uchar2_cls, self.uchar_cls),
            (self.ushort2_cls, self.ushort_cls),
            (self.uint2_cls, self.uint_cls),
            (self.half2_cls, self.half_cls),
            (self.float2_cls, self.float_cls),
            (self.bool3_cls, self.bool_cls),
            (self.char3_cls, self.char_cls),
            (self.short3_cls, self.short_cls),
            (self.int3_cls, self.int_cls),
            (self.uchar3_cls, self.uchar_cls),
            (self.ushort3_cls, self.ushort_cls),
            (self.uint3_cls, self.uint_cls),
            (self.half3_cls, self.half_cls),
            (self.float3_cls, self.float_cls),
            (self.bool4_cls, self.bool_cls),
            (self.char4_cls, self.char_cls),
            (self.short4_cls, self.short_cls),
            (self.int4_cls, self.int_cls),
            (self.uchar4_cls, self.uchar_cls),
            (self.ushort4_cls, self.ushort_cls),
            (self.uint4_cls, self.uint_cls),
            (self.half4_cls, self.half_cls),
            (self.float4_cls, self.float_cls),
        ]
        .into_iter()
        .map(|(type_, base)| BuiltinType { type_, base })
        .collect()
    }
}
