// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/bsl/symbol_class.hh, symbol_class.cc (v5.3.1).

//! `SymbolClass`: a class, struct, union, enum or builtin type, with its size and layout rules.

use crate::ast::ClassDecl;
use crate::lexit::TokenType;
use crate::token::Token;
use crate::utils::pad;

use super::diagnostic::{Diag, NodeErrorHandler, Result, TokenException};
use super::resource::ResourceTableType;
use super::symbol_scope::{SymbolScope, SymbolScopeType};
use super::symbol_table::{ClsId, ClsTmpId, FunId, ScopeId, SymbolTable};

pub mod builtin {
    //! What a builtin type is, packed in 16 bits: `ClassId`, and the masks of its parts (`ClassFlag`).
    //!
    //! `binary_operator_return_type` and the like, declared here in the original, are defined in `operator.cc`.

    pub const RANK_SHIFT: u16 = 3;
    pub const MATRIX_SHIFT: u16 = 9;
    /// Bits 0..2: Component length (1..4).
    pub const LEN_MASK: u16 = 0b0000_0000_0000_0111;
    /// Bits 3..6: Type promotion rank.
    pub const RANK_MASK: u16 = 0b0000_0000_0111_1000;
    /// Bit 7: Numeric flag.
    pub const FLAG_NUMERIC: u16 = 0b0000_0000_1000_0000;
    /// Bit 8: Integer flag.
    pub const FLAG_INTEGER: u16 = 0b0000_0001_0000_0000;
    /// Bit 9..11: Matrix column length (2..4).
    pub const MATRIX_MASK: u16 = 0b0000_1110_0000_0000;
    /// Bit 12: Signedness bit.
    pub const FLAG_SIGN: u16 = 0b0001_0000_0000_0000;

    pub const BASE_MASK: u16 = FLAG_NUMERIC | FLAG_INTEGER | MATRIX_MASK | FLAG_SIGN | RANK_MASK;

    // Base Type Encodings.
    pub const CLASS_BOOL: u16 = 0 << RANK_SHIFT;
    pub const CLASS_CHAR: u16 = (1 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN;
    pub const CLASS_UCHAR: u16 = (2 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER;
    pub const CLASS_SHORT: u16 = (3 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN;
    pub const CLASS_USHORT: u16 = (4 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER;
    pub const CLASS_INT: u16 = (5 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER | FLAG_SIGN;
    pub const CLASS_UINT: u16 = (6 << RANK_SHIFT) | FLAG_NUMERIC | FLAG_INTEGER;
    pub const CLASS_HALF: u16 = (7 << RANK_SHIFT) | FLAG_NUMERIC;
    pub const CLASS_FLOAT: u16 = (8 << RANK_SHIFT) | FLAG_NUMERIC;
    pub const CLASS_MAT: u16 = 9 << RANK_SHIFT;

    /// A base type encoding with a number of components, and of columns for a matrix. Any other bits may be made of
    /// it, as the original casts them to the enum: compare with the constants.
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
    pub struct ClassId(pub u16);

    impl ClassId {
        pub const BOOL_T: ClassId = ClassId(CLASS_BOOL | 1);
        pub const BOOL2_T: ClassId = ClassId(CLASS_BOOL | 2);
        pub const BOOL3_T: ClassId = ClassId(CLASS_BOOL | 3);
        pub const BOOL4_T: ClassId = ClassId(CLASS_BOOL | 4);

        pub const CHAR_T: ClassId = ClassId(CLASS_CHAR | 1);
        pub const CHAR2_T: ClassId = ClassId(CLASS_CHAR | 2);
        pub const CHAR3_T: ClassId = ClassId(CLASS_CHAR | 3);
        pub const CHAR4_T: ClassId = ClassId(CLASS_CHAR | 4);

        pub const FLOAT_T: ClassId = ClassId(CLASS_FLOAT | 1);
        pub const FLOAT2_T: ClassId = ClassId(CLASS_FLOAT | 2);
        pub const FLOAT3_T: ClassId = ClassId(CLASS_FLOAT | 3);
        pub const FLOAT4_T: ClassId = ClassId(CLASS_FLOAT | 4);

        pub const HALF_T: ClassId = ClassId(CLASS_HALF | 1);
        pub const HALF2_T: ClassId = ClassId(CLASS_HALF | 2);
        pub const HALF3_T: ClassId = ClassId(CLASS_HALF | 3);
        pub const HALF4_T: ClassId = ClassId(CLASS_HALF | 4);

        pub const INT_T: ClassId = ClassId(CLASS_INT | 1);
        pub const INT2_T: ClassId = ClassId(CLASS_INT | 2);
        pub const INT3_T: ClassId = ClassId(CLASS_INT | 3);
        pub const INT4_T: ClassId = ClassId(CLASS_INT | 4);

        pub const SHORT_T: ClassId = ClassId(CLASS_SHORT | 1);
        pub const SHORT2_T: ClassId = ClassId(CLASS_SHORT | 2);
        pub const SHORT3_T: ClassId = ClassId(CLASS_SHORT | 3);
        pub const SHORT4_T: ClassId = ClassId(CLASS_SHORT | 4);

        pub const UCHAR_T: ClassId = ClassId(CLASS_UCHAR | 1);
        pub const UCHAR2_T: ClassId = ClassId(CLASS_UCHAR | 2);
        pub const UCHAR3_T: ClassId = ClassId(CLASS_UCHAR | 3);
        pub const UCHAR4_T: ClassId = ClassId(CLASS_UCHAR | 4);

        pub const UINT_T: ClassId = ClassId(CLASS_UINT | 1);
        pub const UINT2_T: ClassId = ClassId(CLASS_UINT | 2);
        pub const UINT3_T: ClassId = ClassId(CLASS_UINT | 3);
        pub const UINT4_T: ClassId = ClassId(CLASS_UINT | 4);

        pub const USHORT_T: ClassId = ClassId(CLASS_USHORT | 1);
        pub const USHORT2_T: ClassId = ClassId(CLASS_USHORT | 2);
        pub const USHORT3_T: ClassId = ClassId(CLASS_USHORT | 3);
        pub const USHORT4_T: ClassId = ClassId(CLASS_USHORT | 4);

        pub const FLOAT2X2_T: ClassId = ClassId(CLASS_MAT | (2 << MATRIX_SHIFT) | 2);
        pub const FLOAT2X3_T: ClassId = ClassId(CLASS_MAT | (2 << MATRIX_SHIFT) | 3);
        pub const FLOAT2X4_T: ClassId = ClassId(CLASS_MAT | (2 << MATRIX_SHIFT) | 4);
        pub const FLOAT3X2_T: ClassId = ClassId(CLASS_MAT | (3 << MATRIX_SHIFT) | 2);
        pub const FLOAT3X3_T: ClassId = ClassId(CLASS_MAT | (3 << MATRIX_SHIFT) | 3);
        pub const FLOAT3X4_T: ClassId = ClassId(CLASS_MAT | (3 << MATRIX_SHIFT) | 4);
        pub const FLOAT4X2_T: ClassId = ClassId(CLASS_MAT | (4 << MATRIX_SHIFT) | 2);
        pub const FLOAT4X3_T: ClassId = ClassId(CLASS_MAT | (4 << MATRIX_SHIFT) | 3);
        pub const FLOAT4X4_T: ClassId = ClassId(CLASS_MAT | (4 << MATRIX_SHIFT) | 4);

        /// Not a builtin type.
        pub const INVALID: ClassId = ClassId(Self::FLOAT4X4_T.0 + 1);
    }
}

/// Container for a class symbol and its metadata.
#[derive(Clone, Debug)]
pub struct SymbolClass<'a> {
    pub scope: SymbolScope<'a>,

    pub srt_type: ResourceTableType,

    pub template_data: Option<ClsTmpId>,

    pub operator_subscript: Option<FunId>,

    /// -1 is for not computed yet.
    pub size: i32,
    /// -1 is for not computed yet.
    pub align: i32,

    pub builtin_class: builtin::ClassId,

    /// For builtin types, number of components.
    pub comp_len: i8,

    pub is_anonymous: bool,
    pub is_union: bool,
    pub is_enum: bool,
    pub is_std140_compatible: bool,
    pub is_std430_compatible: bool,
    pub is_error: bool,
    /// e.g. image2D, sampler2d, string_t ...
    pub is_opaque: bool,
}

impl<'a> std::ops::Deref for SymbolClass<'a> {
    type Target = SymbolScope<'a>;
    fn deref(&self) -> &SymbolScope<'a> {
        &self.scope
    }
}

impl<'a> std::ops::DerefMut for SymbolClass<'a> {
    fn deref_mut(&mut self) -> &mut SymbolScope<'a> {
        &mut self.scope
    }
}

/// `SymbolClass::MemberNode`: the flattened member data.
#[derive(Clone, Debug)]
pub struct MemberNode {
    pub type_: ClsId,
    pub path: String,
    pub absolute_offset: i32,
}

impl<'a> SymbolClass<'a> {
    /// `SymbolClass(parent, ClassDecl, suffix)`. An anonymous class is named by the number of classes in `parent`.
    pub fn from_decl(parent: ScopeId, decl: ClassDecl<'a>, suffix: &str, table: &SymbolTable<'a>) -> Self {
        let is_anonymous = !decl.identifier().is_valid();
        let identifier = if is_anonymous {
            format!("a{}", table.scope(parent).classes.len())
        } else {
            format!("{}{suffix}", decl.identifier().name().str())
        };
        let mut cls = Self::new(parent, decl.front(), &identifier, -1, -1, builtin::ClassId::INVALID);
        cls.is_anonymous = is_anonymous;
        cls.is_union = decl.front() == TokenType::Union;
        cls.is_enum = decl.front() == TokenType::Enum;
        cls
    }

    /// `SymbolClass(parent, tok, builtin_id, size_in_bytes = 1, align_in_bytes = 1, builtin_class = Invalid)`.
    pub fn new(
        parent: ScopeId,
        tok: Token<'a>,
        builtin_id: &str,
        size_in_bytes: i32,
        align_in_bytes: i32,
        builtin_class: builtin::ClassId,
    ) -> Self {
        SymbolClass {
            scope: SymbolScope::new(parent, tok, builtin_id, SymbolScopeType::CLASS),
            srt_type: ResourceTableType::NONE,
            template_data: None,
            operator_subscript: None,
            size: size_in_bytes,
            align: align_in_bytes,
            builtin_class,
            comp_len: 0,
            is_anonymous: false,
            is_union: false,
            is_enum: false,
            is_std140_compatible: false,
            is_std430_compatible: false,
            is_error: false,
            is_opaque: false,
        }
    }

    pub fn is_srt(&self) -> bool {
        self.srt_type != ResourceTableType::NONE
    }

    pub fn is_builtin(&self) -> bool {
        self.builtin_class != builtin::ClassId::INVALID
    }
}

impl ClsId {
    /// Every builtin member, also those inside of member classes and of each array element.
    pub fn get_all_members_flat<'a>(self, table: &SymbolTable<'a>) -> Result<Vec<MemberNode>, TokenException<'a>> {
        let mut value = Vec::new();
        let err = self.get_flat_members_recursive(table, "", 0, &mut value);
        Result { value, err }
    }

    /// Recursive helper to accumulate path and offsets.
    fn get_flat_members_recursive<'a>(
        self,
        table: &SymbolTable<'a>,
        current_path: &str,
        current_offset: i32,
        out_buffer: &mut Vec<MemberNode>,
    ) -> Option<TokenException<'a>> {
        // Iterate through variables in their declaration order.
        for var in self.scope().non_static_variables_in_declaration_order(table) {
            let var = table.var(var);
            if var.bit_offset != 0 {
                continue;
            }
            // Construct the full access path.
            // If the identifier is empty (e.g., an anonymous union/struct), we skip adding the dot.
            let mut next_path = current_path.to_string();
            if !var.identifier.is_empty() {
                if !next_path.is_empty() {
                    next_path += ".";
                }
                next_path += &var.original;
            }
            // Accumulate the total offset from the root struct.
            let mut offset = current_offset + var.offset;

            if var.array_dimensions > 1 {
                return Some(TokenException::new(var.loc.tok, Diag::ArrayMultidimensionalNotSupported, &[]));
            }
            let elements = if var.array_dimensions == 0 { 1 } else { var.array_elements };
            if elements == -1 {
                return Some(TokenException::new(var.loc.tok, Diag::ArraySizeNotConstantExpression, &[]));
            }

            let type_ = table.cls(var.type_);
            for i in 0..elements {
                let path = if var.array_dimensions > 0 { format!("{next_path}[{i}]") } else { next_path.clone() };
                if type_.is_builtin() {
                    // Base case: It's a primitive/builtin type. Add to the flat buffer.
                    out_buffer.push(MemberNode { type_: var.type_, path, absolute_offset: offset });
                } else {
                    // Recursive step: It's a nested user-defined structure.
                    let err = var.type_.get_flat_members_recursive(table, &path, offset, out_buffer);
                    if err.is_some() {
                        return err;
                    }
                }
                offset += type_.size;
            }
        }
        None
    }

    /// Computes the size, the alignment and the layout compatibility, of the member classes too.
    ///
    /// With `err_handler` it does so again for a class that has them and reports what a buffer's layout doesn't allow:
    /// that of a uniform buffer (std140), or that of a storage buffer (std430) with `check_st430`.
    pub fn ensure_size_and_align<'a>(
        self,
        table: &mut SymbolTable<'a>,
        err_handler: Option<&NodeErrorHandler<'a>>,
        check_st430: bool,
    ) {
        let this = table.cls_mut(self);
        if this.size != -1 && (err_handler.is_none() || this.is_builtin()) {
            return;
        }
        let is_union = this.is_union;
        let this_tok = this.loc.tok;
        let mut size = 0;
        let mut align = 1;
        let mut is_std140_compatible = true;
        let mut is_std430_compatible = true;
        // So that a class that has itself as member ends.
        this.size = size;
        this.align = align;

        for var_id in self.scope().non_static_variables_in_declaration_order(table) {
            let var = table.var(var_id);
            if var.bit_offset != 0 {
                // Aliased to the first member of the bitfield, which is the only one taking storage.
                continue;
            }
            let cls_id = var.type_;

            match err_handler {
                Some(err_handler) if !table.cls(cls_id).is_enum => {
                    let _note = err_handler.note(
                        var.loc.tok,
                        Diag::NoteInDeclarationOfVariable,
                        &[&var.identifier, &table.cls(cls_id).identifier],
                    );
                    cls_id.ensure_size_and_align(table, Some(err_handler), check_st430);
                }
                _ => cls_id.ensure_size_and_align(table, None, false),
            }

            let var = table.var(var_id);
            let var_tok = var.loc.tok;
            let cls = table.cls(cls_id);

            let mut member_size = cls.size;
            if var.array_elements == 0 {
                // Not an array.
            } else if var.array_elements == -1 {
                // Array size need to be known at compile time for shared structs.
                is_std140_compatible = false;
                is_std430_compatible = false;
                if let Some(err_handler) = err_handler {
                    err_handler.error(var_tok, Diag::ArraySizeNotConstantExpression, &[]);
                }
            } else {
                if cls.size == 12 {
                    // Arrays of float3 padded to 16 bytes for each element for std430.
                    is_std140_compatible = false;
                    if let Some(err_handler) = err_handler {
                        err_handler.error(var_tok, Diag::ImplicitPadding12BytesArrayElement, &[]);
                    }
                } else if cls.size % 16 != 0 {
                    // Arrays are padded to 16 bytes for each element for std140.
                    is_std140_compatible = false;
                    if let Some(err_handler) = err_handler
                        && !check_st430
                    {
                        err_handler.error(var_tok, Diag::ImplicitPaddingArrayElementStd140, &[&(16 - (cls.size % 16))]);
                    }
                }
                member_size = member_size.wrapping_mul(var.array_elements);
            }

            // Inherit base compatibility from the member.
            is_std140_compatible &= cls.is_std140_compatible;
            is_std430_compatible &= cls.is_std430_compatible;

            if let Some(err_handler) = err_handler {
                let hint = if cls.is_enum {
                    " because its underlying type is not 'uint' or 'int'"
                } else {
                    match cls.identifier.as_str() {
                        "float3" => "; use 'packed_float3' instead",
                        "int3" => "; use 'packed_int3' instead",
                        "uint3" => "; use 'packed_uint3' instead",
                        "bool" => "; use 'bool32_t' instead",
                        "float3x3" => "; use 'float3x4' instead",
                        _ => "",
                    }
                };

                if !is_std140_compatible && !check_st430 {
                    err_handler.error(var_tok, Diag::TypeNotAllowedInUniformAndStorageBuffer, &[&cls.original, &hint]);
                } else if !is_std430_compatible {
                    err_handler.error(var_tok, Diag::TypeNotAllowedInStorageBuffer, &[&cls.original, &hint]);
                }
            }

            if is_union {
                size = size.max(member_size);
            } else {
                // Padding to next member alignment.
                // Force struct and arrays to all have alignment of float4.
                let member_align =
                    if (cls.is_builtin() || cls.is_enum) && var.array_dimensions == 0 { cls.align } else { 16 };
                let padded = pad(size, member_align);
                // Consider class compatible if it has no implicit padding.
                is_std140_compatible &= padded == size;
                is_std430_compatible &= padded == size;
                if let Some(err_handler) = err_handler
                    && padded != size
                {
                    err_handler.error(var_tok, Diag::ImplicitPaddingBeforeMember, &[&(padded - size), &var.original]);
                }
                // Add member size.
                size = padded.wrapping_add(member_size);
            }
            // Update the overall alignment of the current struct.
            align = align.max(cls.align);

            if !cls.is_builtin() && !cls.is_enum && cls.size % 16 != 0 {
                is_std140_compatible = false;
                if let Some(err_handler) = err_handler
                    && !check_st430
                {
                    err_handler.error(var_tok, Diag::TypeNotAllowedInUniformBufferImplicitPadding, &[&cls.original]);
                }
            }
        }

        let original = &table.cls(self).original;

        // The total size of the struct must be a multiple of its alignment.
        if align > 0 {
            let padded = pad(size, align);
            if padded != size {
                is_std140_compatible = false;
                is_std430_compatible = false;
                if let Some(err_handler) = err_handler {
                    err_handler.error(this_tok, Diag::ImplicitPaddingAtEndOfStruct, &[&(padded - size), original]);
                }
            }
            size = padded;
        }

        if size == 0 {
            is_std140_compatible = false;
            is_std430_compatible = false;

            if let Some(err_handler) = err_handler {
                err_handler.error(this_tok, Diag::EmptyClassNotSupportedInBuffer, &[]);
            }
        }
        // The overall size and alignment of a struct in std140 must be rounded up to the base alignment
        // of a vec4 (16 bytes).
        if size % 16 != 0 {
            is_std140_compatible = false;

            if let Some(err_handler) = err_handler
                && !check_st430
            {
                err_handler.error(this_tok, Diag::ImplicitPaddingAtEndOfStruct, &[&(16 - (size % 16)), original]);
            }
        }

        let this = table.cls_mut(self);
        this.size = size;
        this.align = align;
        this.is_std140_compatible = is_std140_compatible;
        this.is_std430_compatible = is_std430_compatible;
    }
}

#[cfg(test)]
mod tests {
    use super::builtin::*;

    #[test]
    fn class_ids() {
        // As the original's compiler counts them.
        assert_eq!(ClassId::BOOL_T.0, 1);
        assert_eq!(ClassId::INT3_T.0, 0b0001_0001_1010_1011);
        assert_eq!(ClassId::FLOAT4_T.0, 0b0000_0000_1100_0100);
        assert_eq!(ClassId::FLOAT4X4_T.0, 0b0000_1000_0100_1100);
        assert_eq!(ClassId::INVALID.0, 0b0000_1000_0100_1101);
    }
}
