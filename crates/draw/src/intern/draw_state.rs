// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_state.hh (v5.3.1): the state of a pass as one set of
// flags, and what it means to the GPU layer.

use gpu::state::{Blend, DepthTest, FaceCull, State, StencilOp, StencilTest};
use std::ops::{BitOr, BitOrAssign};

/// `DRWState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DrawState(pub u32);

impl BitOr for DrawState {
    type Output = Self;
    fn bitor(self, o: Self) -> Self {
        Self(self.0 | o.0)
    }
}

impl BitOrAssign for DrawState {
    fn bitor_assign(&mut self, o: Self) {
        self.0 |= o.0;
    }
}

impl DrawState {
    pub const NO_DRAW: Self = Self(0);
    pub const WRITE_DEPTH: Self = Self(1 << 0);
    pub const WRITE_COLOR: Self = Self(1 << 1);
    pub const WRITE_STENCIL: Self = Self(1 << 2);
    pub const WRITE_STENCIL_SHADOW_PASS: Self = Self(2 << 2);
    pub const WRITE_STENCIL_SHADOW_FAIL: Self = Self(3 << 2);
    pub const DEPTH_ALWAYS: Self = Self(1 << 4);
    pub const DEPTH_LESS: Self = Self(2 << 4);
    pub const DEPTH_LESS_EQUAL: Self = Self(3 << 4);
    pub const DEPTH_EQUAL: Self = Self(4 << 4);
    pub const DEPTH_GREATER: Self = Self(5 << 4);
    pub const DEPTH_GREATER_EQUAL: Self = Self(6 << 4);
    pub const CULL_BACK: Self = Self(1 << 7);
    pub const CULL_FRONT: Self = Self(1 << 8);
    pub const STENCIL_ALWAYS: Self = Self(1 << 9);
    pub const STENCIL_EQUAL: Self = Self(2 << 9);
    pub const STENCIL_NEQUAL: Self = Self(3 << 9);
    pub const BLEND_ADD: Self = Self(1 << 11);
    pub const BLEND_ADD_FULL: Self = Self(2 << 11);
    pub const BLEND_ALPHA: Self = Self(3 << 11);
    pub const BLEND_ALPHA_PREMUL: Self = Self(4 << 11);
    pub const BLEND_BACKGROUND: Self = Self(5 << 11);
    pub const BLEND_OIT: Self = Self(6 << 11);
    pub const BLEND_MUL: Self = Self(7 << 11);
    pub const BLEND_SUB: Self = Self(8 << 11);
    pub const BLEND_CUSTOM: Self = Self(9 << 11);
    pub const LOGIC_INVERT: Self = Self(10 << 11);
    pub const BLEND_ALPHA_UNDER_PREMUL: Self = Self(11 << 11);
    pub const BLEND_TRANSPARENCY: Self = Self(12 << 11);
    pub const CLIP_PLANES: Self = Self(1 << 29);

    const STENCIL_WRITES: u32 = 3 << 2;
    const DEPTH_TESTS: u32 = 7 << 4;
    const STENCIL_TESTS: u32 = 3 << 9;
    const BLENDS: u32 = 15 << 11;

    /// The fixed-function state, with stencil masks of 0xff and 0xff until `state_stencil` says
    /// otherwise.
    #[must_use]
    pub fn to_gpu(self) -> State {
        let has = |f: Self| self.0 & f.0 != 0;
        State {
            write_depth: has(Self::WRITE_DEPTH),
            write_color: has(Self::WRITE_COLOR),
            write_stencil: self.0 & Self::STENCIL_WRITES != 0,
            blend: match self.0 & Self::BLENDS {
                x if x == Self::BLEND_ADD.0 => Blend::Additive,
                x if x == Self::BLEND_ADD_FULL.0 => Blend::AdditivePremult,
                x if x == Self::BLEND_ALPHA.0 => Blend::Alpha,
                x if x == Self::BLEND_ALPHA_PREMUL.0 => Blend::AlphaPremult,
                x if x == Self::BLEND_BACKGROUND.0 => Blend::Background,
                x if x == Self::BLEND_OIT.0 => Blend::Oit,
                x if x == Self::BLEND_MUL.0 => Blend::Multiply,
                x if x == Self::BLEND_SUB.0 => Blend::Subtract,
                x if x == Self::BLEND_CUSTOM.0 => Blend::Custom,
                x if x == Self::LOGIC_INVERT.0 => Blend::Invert,
                x if x == Self::BLEND_ALPHA_UNDER_PREMUL.0 => Blend::AlphaUnderPremult,
                x if x == Self::BLEND_TRANSPARENCY.0 => Blend::Transparency,
                _ => Blend::None,
            },
            culling: if has(Self::CULL_BACK) {
                FaceCull::Back
            } else if has(Self::CULL_FRONT) {
                FaceCull::Front
            } else {
                FaceCull::None
            },
            depth_test: match self.0 & Self::DEPTH_TESTS {
                x if x == Self::DEPTH_ALWAYS.0 => DepthTest::Always,
                x if x == Self::DEPTH_LESS.0 => DepthTest::Less,
                x if x == Self::DEPTH_LESS_EQUAL.0 => DepthTest::LessEqual,
                x if x == Self::DEPTH_EQUAL.0 => DepthTest::Equal,
                x if x == Self::DEPTH_GREATER.0 => DepthTest::Greater,
                x if x == Self::DEPTH_GREATER_EQUAL.0 => DepthTest::GreaterEqual,
                _ => DepthTest::None,
            },
            stencil_test: match self.0 & Self::STENCIL_TESTS {
                x if x == Self::STENCIL_ALWAYS.0 => StencilTest::Always,
                x if x == Self::STENCIL_EQUAL.0 => StencilTest::Equal,
                x if x == Self::STENCIL_NEQUAL.0 => StencilTest::NotEqual,
                _ => StencilTest::None,
            },
            stencil_op: match self.0 & Self::STENCIL_WRITES {
                x if x == Self::WRITE_STENCIL.0 => StencilOp::Replace,
                x if x == Self::WRITE_STENCIL_SHADOW_PASS.0 => StencilOp::CountDepthPass,
                x if x == Self::WRITE_STENCIL_SHADOW_FAIL.0 => StencilOp::CountDepthFail,
                _ => StencilOp::None,
            },
            stencil_write_mask: 0xff,
            stencil_compare_mask: 0xff,
            invert_facing: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_are_packed_fields() {
        let s = (DrawState::WRITE_DEPTH
            | DrawState::DEPTH_LESS_EQUAL
            | DrawState::WRITE_STENCIL_SHADOW_FAIL
            | DrawState::STENCIL_NEQUAL
            | DrawState::BLEND_OIT
            | DrawState::CULL_BACK)
            .to_gpu();
        assert!(s.write_depth && !s.write_color && s.write_stencil);
        assert_eq!(s.depth_test, DepthTest::LessEqual);
        assert_eq!(s.stencil_op, StencilOp::CountDepthFail);
        assert_eq!(s.stencil_test, StencilTest::NotEqual);
        assert_eq!(s.blend, Blend::Oit);
        assert_eq!(s.culling, FaceCull::Back);
    }
}
