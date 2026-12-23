// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the `build_multi_function` of source/blender/nodes/shader/nodes/node_shader_*.cc and
// nodes/function/nodes/node_fn_*.cc, with source/blender/functions/intern/multi_function_common.cc
// (v5.3.1).

//! What a node gives when all its inputs are known: it is worked out before the shader is made.

use super::converters::curve_tables;
use super::names_generated as n;
use crate::intern::shader_nodes_inline::Primitive;
use blenkernel::colorband::colorband_evaluate;
use blenkernel::node::{Node, NodeTree, SOCK_FLOAT, SOCK_VECTOR, SocketValue};

/// What [`fold`] gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Folded {
    /// The values of the outputs in use.
    Values(Vec<Primitive>),
    /// The original works it out, this port does not yet.
    NotPorted,
    /// The type has no multi-function: the node stays.
    Never,
}

type V3 = [f32; 3];

fn map2(a: V3, b: V3, f: impl Fn(f32, f32) -> f32) -> V3 {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [f(ax, bx), f(ay, by), f(az, bz)]
}

fn map3(a: V3, b: V3, c: V3, f: impl Fn(f32, f32, f32) -> f32) -> V3 {
    let ([ax, ay, az], [bx, by, bz], [cx, cy, cz]) = (a, b, c);
    [f(ax, bx, cx), f(ay, by, cy), f(az, bz, cz)]
}

fn dot([ax, ay, az]: V3, [bx, by, bz]: V3) -> f32 {
    ax * bx + ay * by + az * bz
}

fn normalize(v: V3) -> V3 {
    let squared = dot(v, v);
    if squared > 1.0e-35 {
        let length = squared.sqrt();
        v.map(|c| c / length)
    } else {
        [0.0; 3]
    }
}

fn safe_divide(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}

fn wrapf(value: f32, max: f32, min: f32) -> f32 {
    let range = max - min;
    if range != 0.0 { value - (range * ((value - min) / range).floor()) } else { min }
}

fn smoothminf(a: f32, b: f32, c: f32) -> f32 {
    if c != 0.0 {
        let h = (c - (a - b).abs()).max(0.0) / c;
        a.min(b) - h * h * h * c * (1.0 / 6.0)
    } else {
        a.min(b)
    }
}

/// `safe_powf`, and the exponents `PowFunction` has a way of its own for.
fn power(base: f32, exponent: f32) -> f32 {
    if exponent == 0.0 {
        1.0
    } else if exponent == 1.0 {
        base
    } else if exponent == 2.0 {
        base * base
    } else if exponent == 3.0 {
        base * base * base
    } else if base < 0.0 && exponent != exponent.trunc() {
        0.0
    } else {
        base.powf(exponent)
    }
}

fn sign(a: f32) -> f32 {
    if a > 0.0 {
        1.0
    } else if a < 0.0 {
        -1.0
    } else {
        0.0
    }
}

fn number(is: bool) -> f32 {
    f32::from(u8::from(is))
}

/// `get_base_multi_function` of the Math node, by the name of the operation.
fn math(name: &str, a: f32, b: f32, c: f32) -> Option<f32> {
    Some(match name.strip_prefix("math_")? {
        "add" => a + b,
        "subtract" => a - b,
        "multiply" => a * b,
        "divide" => safe_divide(a, b),
        "sine" => a.sin(),
        "cosine" => a.cos(),
        "tangent" => a.tan(),
        "arcsine" => a.clamp(-1.0, 1.0).asin(),
        "arccosine" => a.clamp(-1.0, 1.0).acos(),
        "arctangent" => a.atan(),
        "power" => power(a, b),
        "logarithm" if a <= 0.0 || b <= 0.0 => 0.0,
        "logarithm" => safe_divide(a.ln(), b.ln()),
        "minimum" => a.min(b),
        "maximum" => a.max(b),
        "round" => (a + 0.5).floor(),
        "less_than" => number(a < b),
        "greater_than" => number(a > b),
        "modulo" if b == 0.0 => 0.0,
        "modulo" => a % b,
        "floored_modulo" if b == 0.0 => 0.0,
        "floored_modulo" => a - (a / b).floor() * b,
        "absolute" => a.abs(),
        "arctan2" => a.atan2(b),
        "floor" => a.floor(),
        "ceil" => a.ceil(),
        "fraction" => a - a.floor(),
        "sqrt" => a.max(0.0).sqrt(),
        "inversesqrt" => {
            if a > 0.0 {
                1.0 / a.sqrt()
            } else {
                0.0
            }
        }
        "sign" => sign(a),
        "exponent" => a.exp(),
        "radians" => (f64::from(a) * (std::f64::consts::PI / 180.0)) as f32,
        "degrees" => (f64::from(a) * (180.0 / std::f64::consts::PI)) as f32,
        "sinh" => a.sinh(),
        "cosh" => a.cosh(),
        "tanh" => a.tanh(),
        "trunc" => a.trunc(),
        "snap" => safe_divide(a, b).floor() * b,
        "wrap" => wrapf(a, b, c),
        "compare" => number(a == b || (a - b).abs() <= c.max(f32::EPSILON)),
        "multiply_add" => a * b + c,
        "pingpong" if b == 0.0 => 0.0,
        "pingpong" => {
            let part = (a - b) / (b * 2.0);
            ((part - part.floor()) * b * 2.0 - b).abs()
        }
        "smoothmin" => smoothminf(a, b, c),
        "smoothmax" => -smoothminf(-a, -b, c),
        _ => return None,
    })
}

/// `get_multi_function` of the Vector Math node.
fn vector_math(name: &str, a: V3, b: V3, c: V3, scale: f32) -> Option<Primitive> {
    let one = |f: fn(f32) -> f32| a.map(f);
    let vector = match name.strip_prefix("vector_math_")? {
        "dot" => return Some(Primitive::Float(dot(a, b))),
        "distance" => {
            let d = map2(a, b, |a, b| a - b);
            return Some(Primitive::Float(dot(d, d).sqrt()));
        }
        "length" => return Some(Primitive::Float(dot(a, a).sqrt())),
        "add" => map2(a, b, |a, b| a + b),
        "subtract" => map2(a, b, |a, b| a - b),
        "multiply" => map2(a, b, |a, b| a * b),
        "divide" => map2(a, b, safe_divide),
        "cross" => {
            let ([ax, ay, az], [bx, by, bz]) = (a, b);
            [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
        }
        "project" => {
            let squared = dot(b, b);
            if squared == 0.0 { [0.0; 3] } else { b.map(|v| (dot(a, b) / squared) * v) }
        }
        "reflect" => {
            let normal = normalize(b);
            let d = dot(normal, a);
            map2(a, normal, |a, n| a - ((2.0 * f64::from(d)) as f32) * n)
        }
        "refract" => {
            let normal = normalize(b);
            let d = dot(normal, a);
            let k = 1.0 - scale * scale * (1.0 - d * d);
            if k < 0.0 { [0.0; 3] } else { map2(a, normal, |a, n| scale * a - (scale * d + k.sqrt()) * n) }
        }
        "faceforward" => {
            if dot(c, b) < 0.0 {
                a
            } else {
                a.map(|v| -v)
            }
        }
        "scale" => a.map(|v| v * scale),
        "normalize" => normalize(a),
        "snap" => map2(a, b, |a, b| safe_divide(a, b).floor() * b),
        "round" => one(|v| (v + 0.5).floor()),
        "floor" => one(f32::floor),
        "ceil" => one(f32::ceil),
        "modulo" => map2(a, b, |a, b| if b != 0.0 { a % b } else { 0.0 }),
        "fraction" => one(|v| v - v.floor()),
        "absolute" => one(f32::abs),
        "minimum" => map2(a, b, f32::min),
        "maximum" => map2(a, b, f32::max),
        "wrap" => map3(a, b, c, wrapf),
        "sine" => one(f32::sin),
        "cosine" => one(f32::cos),
        "tangent" => one(f32::tan),
        "multiply_add" => map3(a, b, c, |a, b, c| a * b + c),
        "power" => map2(a, b, |a, b| if a < 0.0 && b != b.trunc() { 0.0 } else { a.powf(b) }),
        "sign" => one(sign),
        _ => return None,
    };
    Some(Primitive::Vector(vector))
}

fn map_range_one(mode: i32, clamp: bool, [value, from_min, from_max, to_min, to_max, steps]: [f32; 6]) -> f32 {
    let mut factor = safe_divide(value - from_min, from_max - from_min);
    let is_smooth = matches!(mode, n::NODE_MAP_RANGE_SMOOTHSTEP | n::NODE_MAP_RANGE_SMOOTHERSTEP);
    match mode {
        1 => factor = safe_divide((factor * (steps + 1.0)).floor(), steps),
        n::NODE_MAP_RANGE_SMOOTHSTEP => {
            factor = factor.clamp(0.0, 1.0);
            factor = (3.0 - 2.0 * factor) * (factor * factor);
        }
        n::NODE_MAP_RANGE_SMOOTHERSTEP => {
            factor = factor.clamp(0.0, 1.0);
            factor = factor * factor * factor * (factor * (factor * 6.0 - 15.0) + 10.0);
        }
        _ => {}
    }
    let result = to_min + factor * (to_max - to_min);
    if clamp && !is_smooth { result.max(to_min.min(to_max)).min(to_min.max(to_max)) } else { result }
}

/// `build_multi_function` of a node, called with the values of its inputs in use, by identifier.
pub fn fold(tree: &NodeTree, node: &Node, inputs: &[(&str, Primitive)]) -> Folded {
    let nth = |index: usize| inputs.get(index).map(|(_, value)| value.clone());
    let float = |index| match nth(index) {
        Some(Primitive::Float(v)) => v,
        _ => 0.0,
    };
    let vector = |index| match nth(index) {
        Some(Primitive::Vector(v)) => v,
        _ => [0.0; 3],
    };
    let color = |index| match nth(index) {
        Some(Primitive::Color(v)) => v,
        _ => [0.0; 4],
    };
    let boolean = |index| matches!(nth(index), Some(Primitive::Bool(true)));
    let int = |index| match nth(index) {
        Some(Primitive::Int(v)) => v,
        _ => 0,
    };
    let mode = i32::from(node.custom1);
    let one = |value: Option<Primitive>| value.map_or(Folded::NotPorted, |v| Folded::Values(vec![v]));
    let first_output = || node.outputs.first().map(|s| &tree.socket(*s).value);
    match &*node.idname {
        "ShaderNodeValue" => match first_output() {
            Some(SocketValue::Float(v)) => one(Some(Primitive::Float(*v))),
            _ => Folded::NotPorted,
        },
        "FunctionNodeInputBool" => one(Some(Primitive::Bool(node.storage::<dna::NodeInputBool>().boolean != 0))),
        "FunctionNodeInputInt" => one(Some(Primitive::Int(node.storage::<dna::NodeInputInt>().integer))),
        "FunctionNodeInputVector" => {
            let [x, y, z, _] = node.storage::<dna::NodeInputVector>().vector;
            one(Some(Primitive::Vector([x, y, z])))
        }
        "ShaderNodeMath" => {
            let value = n::math(mode).and_then(|name| math(name, float(0), float(1), float(2)));
            let clamps = i32::from(node.custom2) & n::SHD_MATH_CLAMP != 0;
            one(value.map(|v| Primitive::Float(if clamps { v.clamp(0.0, 1.0) } else { v })))
        }
        "ShaderNodeVectorMath" => {
            let named = |name: &str| inputs.iter().find(|(id, _)| *id == name).map(|(_, v)| v.clone());
            let scale = match named("Scale") {
                Some(Primitive::Float(v)) => v,
                _ => 0.0,
            };
            one(n::vector_math(mode).and_then(|name| vector_math(name, vector(0), vector(1), vector(2), scale)))
        }
        "ShaderNodeClamp" => {
            let (value, a, b) = (float(0), float(1), float(2));
            let clamp = |min: f32, max: f32| value.max(min).min(max);
            one(Some(Primitive::Float(if mode == n::NODE_CLAMP_MINMAX || a < b { clamp(a, b) } else { clamp(b, a) })))
        }
        "ShaderNodeMapRange" => {
            let storage: dna::NodeMapRange = node.storage();
            let (interpolation, clamp) = (i32::from(storage.interpolation_type), storage.clamp != 0);
            if i32::from(storage.data_type) == n::CD_PROP_FLOAT3 {
                let all = [0, 1, 2, 3, 4, 5].map(vector);
                let axis = |i: fn(V3) -> f32| map_range_one(interpolation, clamp, all.map(i));
                return one(Some(Primitive::Vector([axis(|v| v[0]), axis(|v| v[1]), axis(|v| v[2])])));
            }
            one(Some(Primitive::Float(map_range_one(interpolation, clamp, [0, 1, 2, 3, 4, 5].map(float)))))
        }
        "ShaderNodeMix" => {
            let storage: dna::NodeShaderMix = node.storage();
            let clamped = |t: f32| if storage.clamp_factor != 0 { t.clamp(0.0, 1.0) } else { t };
            match storage.data_type {
                SOCK_FLOAT => {
                    let t = clamped(float(0));
                    one(Some(Primitive::Float(float(1) * (1.0 - t) + float(2) * t)))
                }
                SOCK_VECTOR => {
                    let is_uniform = i32::from(storage.factor_mode) != n::NODE_MIX_MODE_NON_UNIFORM;
                    let t = if is_uniform { [float(0); 3] } else { vector(0) }.map(clamped);
                    one(Some(Primitive::Vector(map3(vector(1), vector(2), t, |a, b, t| a * (1.0 - t) + b * t))))
                }
                // `ramp_blend` and the rotations.
                _ => Folded::NotPorted,
            }
        }
        "ShaderNodeSeparateXYZ" => Folded::Values(vector(0).map(Primitive::Float).to_vec()),
        "ShaderNodeCombineXYZ" => one(Some(Primitive::Vector([float(0), float(1), float(2)]))),
        "ShaderNodeGamma" => {
            let ([r, g, b, a], gamma) = (color(0), float(1));
            let safe_pow = |v: f32| if v < 0.0 && gamma != gamma.trunc() { 0.0 } else { v.powf(gamma) };
            one(Some(Primitive::Color([safe_pow(r), safe_pow(g), safe_pow(b), a])))
        }
        "ShaderNodeValToRGB" => {
            let color = colorband_evaluate(&node.storage(), float(0));
            let Some(color @ [_, _, _, alpha]) = color else { return Folded::NotPorted };
            Folded::Values(vec![Primitive::Color(color), Primitive::Float(alpha)])
        }
        "ShaderNodeFloatCurve" => {
            let (fac, value) = (float(0), float(1));
            one(curve_tables(node).map(|t| {
                let out = t.evaluate_f(value);
                Primitive::Float(if fac != 1.0 { (1.0 - fac) * value + fac * out } else { out })
            }))
        }
        "ShaderNodeVectorCurve" | "ShaderNodeRGBCurve" => {
            let Some(tables) = curve_tables(node) else { return Folded::NotPorted };
            let fac = float(0);
            let mix = |from: V3, to: V3| if fac != 1.0 { map2(from, to, |a, b| (1.0 - fac) * a + fac * b) } else { to };
            if &*node.idname == "ShaderNodeVectorCurve" {
                return one(Some(Primitive::Vector(mix(vector(1), tables.evaluate_3f(vector(1))))));
            }
            let [r, g, b, _] = color(1);
            let [r, g, b] = mix([r, g, b], tables.evaluate_rgbf([r, g, b]));
            one(Some(Primitive::Color([r, g, b, 1.0])))
        }
        "ShaderNodeBlackbody" => {
            one(Some(Primitive::Color(crate::shader::colormanagement::blackbody_temperature_to_rgb(float(0)))))
        }
        "FunctionNodeBooleanMath" => {
            let (a, b) = (boolean(0), boolean(1));
            let value = n::boolean_math(mode).and_then(|name| {
                Some(match name.strip_prefix("boolean_math_")? {
                    "and" => a && b,
                    "or" => a || b,
                    "not" => !a,
                    "nand" => !(a && b),
                    "nor" => !(a || b),
                    "xnor" => a == b,
                    "xor" => a != b,
                    "imply" => !a || b,
                    "nimply" => a && !b,
                    _ => return None,
                })
            });
            one(value.map(Primitive::Bool))
        }
        "FunctionNodeIntegerMath" => {
            let (a, b, c) = (int(0), int(1), int(2));
            let value = n::integer_math(mode).and_then(|name| {
                Some(match name.strip_prefix("integer_math_")? {
                    "add" => a.wrapping_add(b),
                    "subtract" => a.wrapping_sub(b),
                    "multiply" => a.wrapping_mul(b),
                    "multiply_add" => a.wrapping_mul(b).wrapping_add(c),
                    "absolute" => a.wrapping_abs(),
                    "minimum" => a.min(b),
                    "maximum" => a.max(b),
                    "negate" => a.wrapping_neg(),
                    "sign" => a.signum(),
                    // Those that divide, and the powers.
                    _ => return None,
                })
            });
            one(value.map(Primitive::Int))
        }
        "ShaderNodeMixRGB"
        | "ShaderNodeVectorRotate"
        | "ShaderNodeRadialTiling"
        | "ShaderNodeTexBrick"
        | "ShaderNodeTexChecker"
        | "ShaderNodeTexGabor"
        | "ShaderNodeTexGradient"
        | "ShaderNodeTexMagic"
        | "ShaderNodeTexNoise"
        | "ShaderNodeTexVoronoi"
        | "ShaderNodeTexWave"
        | "ShaderNodeTexWhiteNoise"
        | "FunctionNodeGetVectorComponent"
        | "FunctionNodeRandomValue"
        | "FunctionNodeFormatString" => Folded::NotPorted,
        _ => Folded::Never,
    }
}
