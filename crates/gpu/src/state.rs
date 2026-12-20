// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/GPU_state.hh and the state tables of
// gpu/vulkan/vk_graphics_pipeline.hh (v5.3.1): fixed-function state as plain values, and what each
// means to wgpu. Culling, facing and the two-sided stencil counts follow the flipped Y described
// in `lib.rs`: what the original calls counter-clockwise arrives here clockwise.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Blend {
    #[default]
    None,
    Alpha,
    AlphaPremult,
    Additive,
    AdditivePremult,
    Multiply,
    Subtract,
    Invert,
    Min,
    Max,
    /// Order-independent transparency: colour adds, alpha multiplies by one minus source alpha.
    Oit,
    Background,
    /// Dual source: adds the first output to the target times the second.
    Custom,
    AlphaUnderPremult,
    OverlayMaskFromAlpha,
    Transparency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FaceCull {
    #[default]
    None,
    Front,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DepthTest {
    /// No test and no write.
    #[default]
    None,
    Always,
    Less,
    LessEqual,
    Equal,
    Greater,
    GreaterEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StencilTest {
    #[default]
    None,
    Always,
    Equal,
    NotEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StencilOp {
    #[default]
    None,
    Replace,
    /// Counts front and back faces that pass the depth test (shadow volumes, "pass" method).
    CountDepthPass,
    /// Counts front and back faces that fail the depth test ("fail" method).
    CountDepthFail,
}

/// `GPUState` and the stencil masks of `GPUStateMutable`, which wgpu keeps in the pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct State {
    pub write_depth: bool,
    pub write_color: bool,
    pub write_stencil: bool,
    pub blend: Blend,
    pub culling: FaceCull,
    pub depth_test: DepthTest,
    pub stencil_test: StencilTest,
    pub stencil_op: StencilOp,
    pub stencil_write_mask: u8,
    pub stencil_compare_mask: u8,
    /// Draws mirrored geometry: the front of a triangle is its other winding.
    pub invert_facing: bool,
}

fn component(src: wgpu::BlendFactor, dst: wgpu::BlendFactor, operation: wgpu::BlendOperation) -> wgpu::BlendComponent {
    wgpu::BlendComponent { src_factor: src, dst_factor: dst, operation }
}

impl Blend {
    /// The blend factors, or `None` to overwrite.
    #[must_use]
    pub fn to_wgpu(self) -> Option<wgpu::BlendState> {
        use wgpu::BlendFactor as F;
        use wgpu::BlendOperation as O;
        let (cs, cd, al_s, al_d, op) = match self {
            Blend::None => return None,
            Blend::Alpha => (F::SrcAlpha, F::OneMinusSrcAlpha, F::One, F::OneMinusSrcAlpha, O::Add),
            Blend::AlphaPremult => (F::One, F::OneMinusSrcAlpha, F::One, F::OneMinusSrcAlpha, O::Add),
            Blend::Additive => (F::SrcAlpha, F::One, F::Zero, F::One, O::Add),
            Blend::AdditivePremult => (F::One, F::One, F::One, F::One, O::Add),
            Blend::Subtract => (F::One, F::One, F::One, F::One, O::ReverseSubtract),
            Blend::Min => (F::One, F::One, F::One, F::One, O::Min),
            Blend::Max => (F::One, F::One, F::One, F::One, O::Max),
            Blend::Multiply => (F::Dst, F::Zero, F::DstAlpha, F::Zero, O::Add),
            Blend::Invert => (F::OneMinusDst, F::Zero, F::Zero, F::One, O::Add),
            Blend::Oit => (F::One, F::One, F::Zero, F::OneMinusSrcAlpha, O::Add),
            Blend::Background => (F::OneMinusDstAlpha, F::SrcAlpha, F::Zero, F::SrcAlpha, O::Add),
            Blend::AlphaUnderPremult => (F::OneMinusDstAlpha, F::One, F::OneMinusDstAlpha, F::One, O::Add),
            Blend::Custom => (F::One, F::Src1, F::One, F::Src1Alpha, O::Add),
            Blend::OverlayMaskFromAlpha => (F::Zero, F::OneMinusSrcAlpha, F::Zero, F::OneMinusSrcAlpha, O::Add),
            Blend::Transparency => (F::One, F::SrcAlpha, F::Zero, F::SrcAlpha, O::Add),
        };
        Some(wgpu::BlendState { color: component(cs, cd, op), alpha: component(al_s, al_d, op) })
    }
}

impl State {
    /// The side of a triangle that counts as its front.
    #[must_use]
    pub fn front_face(&self) -> wgpu::FrontFace {
        if self.invert_facing { wgpu::FrontFace::Ccw } else { wgpu::FrontFace::Cw }
    }

    #[must_use]
    pub fn cull_mode(&self) -> Option<wgpu::Face> {
        match self.culling {
            FaceCull::None => None,
            FaceCull::Front => Some(wgpu::Face::Front),
            FaceCull::Back => Some(wgpu::Face::Back),
        }
    }

    /// The depth and stencil state for a target of `format`.
    #[must_use]
    pub fn depth_stencil(&self, format: wgpu::TextureFormat) -> wgpu::DepthStencilState {
        use wgpu::CompareFunction as C;
        use wgpu::StencilOperation as S;
        let (compare, write) = match self.depth_test {
            DepthTest::None => (C::Always, false),
            DepthTest::Always => (C::Always, self.write_depth),
            DepthTest::Less => (C::Less, self.write_depth),
            DepthTest::LessEqual => (C::LessEqual, self.write_depth),
            DepthTest::Equal => (C::Equal, self.write_depth),
            DepthTest::Greater => (C::Greater, self.write_depth),
            DepthTest::GreaterEqual => (C::GreaterEqual, self.write_depth),
        };
        let stencil = if format.has_stencil_aspect() && self.stencil_test != StencilTest::None {
            let compare = match self.stencil_test {
                StencilTest::None | StencilTest::Always => C::Always,
                StencilTest::Equal => C::Equal,
                StencilTest::NotEqual => C::NotEqual,
            };
            let face = |depth_fail_op: S, pass_op: S| wgpu::StencilFaceState {
                compare,
                fail_op: S::Keep,
                depth_fail_op,
                pass_op,
            };
            let (front, back) = match self.stencil_op {
                StencilOp::None => (face(S::Keep, S::Keep), face(S::Keep, S::Keep)),
                StencilOp::Replace => (face(S::Keep, S::Replace), face(S::Keep, S::Replace)),
                StencilOp::CountDepthPass => (face(S::Keep, S::DecrementWrap), face(S::Keep, S::IncrementWrap)),
                StencilOp::CountDepthFail => (face(S::IncrementWrap, S::Keep), face(S::DecrementWrap, S::Keep)),
            };
            wgpu::StencilState {
                front,
                back,
                read_mask: u32::from(self.stencil_compare_mask),
                write_mask: if self.write_stencil { u32::from(self.stencil_write_mask) } else { 0 },
            }
        } else {
            wgpu::StencilState::default()
        };
        wgpu::DepthStencilState {
            format,
            depth_write_enabled: Some(write),
            depth_compare: Some(compare),
            stencil,
            bias: wgpu::DepthBiasState::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_counts_are_two_sided() {
        let s = State {
            write_stencil: true,
            stencil_test: StencilTest::Always,
            stencil_op: StencilOp::CountDepthFail,
            depth_test: DepthTest::Less,
            stencil_write_mask: 0xff,
            stencil_compare_mask: 0xff,
            ..Default::default()
        };
        let d = s.depth_stencil(wgpu::TextureFormat::Depth32FloatStencil8);
        assert_eq!(d.stencil.front.depth_fail_op, wgpu::StencilOperation::IncrementWrap);
        assert_eq!(d.stencil.back.depth_fail_op, wgpu::StencilOperation::DecrementWrap);
        assert_eq!(d.depth_write_enabled, Some(false));
        // No stencil in the target: no stencil state.
        assert!(!s.depth_stencil(wgpu::TextureFormat::Depth32Float).stencil.is_enabled());
    }
}
