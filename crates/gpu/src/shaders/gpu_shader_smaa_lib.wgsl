// SPDX-FileCopyrightText: 2013 Jorge Jimenez <jorge@iryoku.com>
// SPDX-FileCopyrightText: 2013 Jose I. Echevarria <joseignacioechevarria@gmail.com>
// SPDX-FileCopyrightText: 2013 Belen Masia <bmasia@unizar.es>
// SPDX-FileCopyrightText: 2013 Fernando Navarro <fernandn@microsoft.com>
// SPDX-FileCopyrightText: 2013 Diego Gutierrez <diegog@unizar.es>
// SPDX-FileCopyrightText: 2019-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: MIT AND GPL-2.0-or-later
//
// Ported from source/blender/gpu/shaders/common/gpu_shader_smaa_lib.glsl (v5.3.1): enhanced
// subpixel morphological anti-aliasing (http://www.iryoku.com/smaa/), the "high" preset, luma edge
// detection, without predication or reprojection. The includer gives `SMAA_RT_METRICS` (1/width,
// 1/height, width, height) as a function, and the weights of the channels in `SMAA_LUMA_WEIGHT`.
// Textures are `edges_tx`, `area_tx`, `search_tx`, `color_tx`, `blend_tx`.

const SMAA_THRESHOLD: f32 = 0.1;
const SMAA_MAX_SEARCH_STEPS: f32 = 16.0;
const SMAA_MAX_SEARCH_STEPS_DIAG: f32 = 8.0;
const SMAA_CORNER_ROUNDING_NORM: f32 = 25.0 / 100.0;
const SMAA_LOCAL_CONTRAST_ADAPTATION_FACTOR: f32 = 2.0;
const SMAA_AREATEX_MAX_DISTANCE: f32 = 16.0;
const SMAA_AREATEX_MAX_DISTANCE_DIAG: f32 = 20.0;
const SMAA_AREATEX_PIXEL_SIZE: vec2<f32> = vec2<f32>(1.0 / 160.0, 1.0 / 560.0);
const SMAA_AREATEX_SUBTEX_SIZE: f32 = 1.0 / 7.0;
const SMAA_SEARCHTEX_SIZE: vec2<f32> = vec2<f32>(66.0, 33.0);
const SMAA_SEARCHTEX_PACKED_SIZE: vec2<f32> = vec2<f32>(64.0, 16.0);

struct SmaaOffsets {
    o0: vec4<f32>,
    o1: vec4<f32>,
    o2: vec4<f32>,
};

// ---- Vertex stages ----

fn SMAAEdgeDetectionVS(texcoord: vec2<f32>) -> SmaaOffsets {
    let m = SMAA_RT_METRICS();
    var o: SmaaOffsets;
    o.o0 = fma(m.xyxy, vec4<f32>(-1.0, 0.0, 0.0, -1.0), texcoord.xyxy);
    o.o1 = fma(m.xyxy, vec4<f32>(1.0, 0.0, 0.0, 1.0), texcoord.xyxy);
    o.o2 = fma(m.xyxy, vec4<f32>(-2.0, 0.0, 0.0, -2.0), texcoord.xyxy);
    return o;
}

fn SMAABlendingWeightCalculationVS(texcoord: vec2<f32>) -> SmaaOffsets {
    let m = SMAA_RT_METRICS();
    var o: SmaaOffsets;
    // `@PSEUDO_GATHER4` in the original: offsets that read several texels through one sample.
    o.o0 = fma(m.xyxy, vec4<f32>(-0.25, -0.125, 1.25, -0.125), texcoord.xyxy);
    o.o1 = fma(m.xyxy, vec4<f32>(-0.125, -0.25, -0.125, 1.25), texcoord.xyxy);
    // Where the searches end.
    o.o2 = fma(m.xxyy, vec4<f32>(-2.0, 2.0, -2.0, 2.0) * SMAA_MAX_SEARCH_STEPS, vec4<f32>(o.o0.xz, o.o1.yw));
    return o;
}

fn SMAANeighborhoodBlendingVS(texcoord: vec2<f32>) -> vec4<f32> {
    return fma(SMAA_RT_METRICS().xyxy, vec4<f32>(1.0, 0.0, 0.0, 1.0), texcoord.xyxy);
}

#ifdef SMAA_STAGE_0
// ---- Edge detection ----

fn smaa_luma(uv: vec2<f32>) -> f32 {
    return dot(textureSampleLevel(color_tx, color_tx_samp, uv, 0.0), SMAA_LUMA_WEIGHT);
}

fn SMAALumaEdgeDetectionPS(texcoord: vec2<f32>, offset: SmaaOffsets) -> vec2<f32> {
    let L = smaa_luma(texcoord);
    let Lleft = smaa_luma(offset.o0.xy);
    let Ltop = smaa_luma(offset.o0.zw);
    let delta_xy = abs(L - vec2<f32>(Lleft, Ltop));
    var edges = step(vec2<f32>(SMAA_THRESHOLD), delta_xy);
    let Lright = smaa_luma(offset.o1.xy);
    let Lbottom = smaa_luma(offset.o1.zw);
    var delta_zw = abs(L - vec2<f32>(Lright, Lbottom));
    var maxDelta = max(delta_xy, delta_zw);
    let Lleftleft = smaa_luma(offset.o2.xy);
    let Ltoptop = smaa_luma(offset.o2.zw);
    delta_zw = abs(vec2<f32>(Lleft, Ltop) - vec2<f32>(Lleftleft, Ltoptop));
    maxDelta = max(maxDelta, delta_zw);
    let finalDelta = max(maxDelta.x, maxDelta.y);
    edges *= step(vec2<f32>(finalDelta), SMAA_LOCAL_CONTRAST_ADAPTATION_FACTOR * delta_xy);
    return edges;
}
#endif

#ifdef SMAA_STAGE_1
// ---- Blending weights ----

fn smaa_edges(uv: vec2<f32>) -> vec2<f32> {
    return textureSampleLevel(edges_tx, edges_tx_samp, uv, 0.0).rg;
}

fn SMAADecodeDiagBilinearAccess2(e_in: vec2<f32>) -> vec2<f32> {
    var e = e_in;
    e.r = e.r * abs(5.0 * e.r - 5.0 * 0.75);
    return round(e);
}

fn SMAADecodeDiagBilinearAccess4(e_in: vec4<f32>) -> vec4<f32> {
    var e = e_in;
    e.r = e.r * abs(5.0 * e.r - 5.0 * 0.75);
    e.b = e.b * abs(5.0 * e.b - 5.0 * 0.75);
    return round(e);
}

// xy: how far, and how sure; zw: the last edge values.
fn SMAASearchDiag1(texcoord: vec2<f32>, dir: vec2<f32>) -> vec4<f32> {
    var coord = vec4<f32>(texcoord, -1.0, 1.0);
    var e = vec2<f32>(0.0);
    let t = vec3<f32>(SMAA_RT_METRICS().xy, 1.0);
    while (coord.z < SMAA_MAX_SEARCH_STEPS_DIAG - 1.0 && coord.w > 0.9) {
        let p = fma(t, vec3<f32>(dir, 1.0), coord.xyz);
        e = smaa_edges(p.xy);
        coord = vec4<f32>(p, dot(e, vec2<f32>(0.5)));
    }
    return vec4<f32>(coord.zw, e);
}

fn SMAASearchDiag2(texcoord: vec2<f32>, dir: vec2<f32>) -> vec4<f32> {
    var coord = vec4<f32>(texcoord, -1.0, 1.0);
    coord.x += 0.25 * SMAA_RT_METRICS().x;
    var e = vec2<f32>(0.0);
    let t = vec3<f32>(SMAA_RT_METRICS().xy, 1.0);
    while (coord.z < SMAA_MAX_SEARCH_STEPS_DIAG - 1.0 && coord.w > 0.9) {
        let p = fma(t, vec3<f32>(dir, 1.0), coord.xyz);
        e = SMAADecodeDiagBilinearAccess2(smaa_edges(p.xy));
        coord = vec4<f32>(p, dot(e, vec2<f32>(0.5)));
    }
    return vec4<f32>(coord.zw, e);
}

fn SMAAAreaDiag(dist: vec2<f32>, e: vec2<f32>, offset: f32) -> vec2<f32> {
    var texcoord = fma(vec2<f32>(SMAA_AREATEX_MAX_DISTANCE_DIAG), e, dist);
    texcoord = fma(SMAA_AREATEX_PIXEL_SIZE, texcoord, 0.5 * SMAA_AREATEX_PIXEL_SIZE);
    texcoord.x += 0.5;
    texcoord.y += SMAA_AREATEX_SUBTEX_SIZE * offset;
    return textureSampleLevel(area_tx, area_tx_samp, texcoord, 0.0).rg;
}

fn SMAACalculateDiagWeights(texcoord: vec2<f32>, e: vec2<f32>, subsampleIndices: vec4<f32>) -> vec2<f32> {
    var weights = vec2<f32>(0.0);
    let m = SMAA_RT_METRICS();
    var d = vec4<f32>(0.0);
    if (e.r > 0.0) {
        let s = SMAASearchDiag1(texcoord, vec2<f32>(-1.0, 1.0));
        d.x = s.x + select(0.0, 1.0, s.w > 0.9);
        d.z = s.y;
    }
    var s = SMAASearchDiag1(texcoord, vec2<f32>(1.0, -1.0));
    d.y = s.x;
    d.w = s.y;
    if (d.x + d.y > 2.0) {
        let coords = fma(vec4<f32>(-d.x + 0.25, d.x, d.y, -d.y - 0.25), m.xyxy, texcoord.xyxy);
        var c = vec4<f32>(
            textureSampleLevel(edges_tx, edges_tx_samp, coords.xy, 0.0, vec2<i32>(-1, 0)).rg,
            textureSampleLevel(edges_tx, edges_tx_samp, coords.zw, 0.0, vec2<i32>(1, 0)).rg);
        c = SMAADecodeDiagBilinearAccess4(c).yxwz;
        var cc = fma(vec2<f32>(2.0), c.xz, c.yw);
        // Nothing where an end was not found.
        cc = select(cc, vec2<f32>(0.0), vec2<f32>(0.9) <= d.zw);
        weights += SMAAAreaDiag(d.xy, cc, subsampleIndices.z);
    }
    s = SMAASearchDiag2(texcoord, vec2<f32>(-1.0, -1.0));
    d.x = s.x;
    d.z = s.y;
    if (textureSampleLevel(edges_tx, edges_tx_samp, texcoord, 0.0, vec2<i32>(1, 0)).r > 0.0) {
        s = SMAASearchDiag2(texcoord, vec2<f32>(1.0, 1.0));
        d.y = s.x + select(0.0, 1.0, s.w > 0.9);
        d.w = s.y;
    } else {
        d.y = 0.0;
        d.w = 0.0;
    }
    if (d.x + d.y > 2.0) {
        let coords = fma(vec4<f32>(-d.x, -d.x, d.y, d.y), m.xyxy, texcoord.xyxy);
        let c = vec4<f32>(
            textureSampleLevel(edges_tx, edges_tx_samp, coords.xy, 0.0, vec2<i32>(-1, 0)).g,
            textureSampleLevel(edges_tx, edges_tx_samp, coords.xy, 0.0, vec2<i32>(0, -1)).r,
            textureSampleLevel(edges_tx, edges_tx_samp, coords.zw, 0.0, vec2<i32>(1, 0)).gr);
        var cc = fma(vec2<f32>(2.0), c.xz, c.yw);
        cc = select(cc, vec2<f32>(0.0), vec2<f32>(0.9) <= d.zw);
        weights += SMAAAreaDiag(d.xy, cc, subsampleIndices.w).gr;
    }
    return weights;
}

fn SMAASearchLength(e: vec2<f32>, offset: f32) -> f32 {
    // The texture is flipped vertically, with left and right cases taking half of it each.
    var scale = SMAA_SEARCHTEX_SIZE * vec2<f32>(0.5, -1.0);
    var bias = SMAA_SEARCHTEX_SIZE * vec2<f32>(offset, 1.0);
    // Scale and bias to reach texel centres, then to the packed size.
    scale += vec2<f32>(-1.0, 1.0);
    bias += vec2<f32>(0.5, -0.5);
    scale *= 1.0 / SMAA_SEARCHTEX_PACKED_SIZE;
    bias *= 1.0 / SMAA_SEARCHTEX_PACKED_SIZE;
    return textureSampleLevel(search_tx, search_tx_samp, fma(scale, e, bias), 0.0).r;
}

fn SMAASearchXLeft(texcoord_in: vec2<f32>, end: f32) -> f32 {
    let m = SMAA_RT_METRICS();
    var texcoord = texcoord_in;
    var e = vec2<f32>(0.0, 1.0);
    // While there is an edge, and no crossing edge breaks it.
    while (texcoord.x > end && e.g > 0.8281 && e.r == 0.0) {
        e = smaa_edges(texcoord);
        texcoord = fma(-vec2<f32>(2.0, 0.0), m.xy, texcoord);
    }
    let offset = fma(-(255.0 / 127.0), SMAASearchLength(e, 0.0), 3.25);
    return fma(m.x, offset, texcoord.x);
}

fn SMAASearchXRight(texcoord_in: vec2<f32>, end: f32) -> f32 {
    let m = SMAA_RT_METRICS();
    var texcoord = texcoord_in;
    var e = vec2<f32>(0.0, 1.0);
    while (texcoord.x < end && e.g > 0.8281 && e.r == 0.0) {
        e = smaa_edges(texcoord);
        texcoord = fma(vec2<f32>(2.0, 0.0), m.xy, texcoord);
    }
    let offset = fma(-(255.0 / 127.0), SMAASearchLength(e, 0.5), 3.25);
    return fma(-m.x, offset, texcoord.x);
}

fn SMAASearchYUp(texcoord_in: vec2<f32>, end: f32) -> f32 {
    let m = SMAA_RT_METRICS();
    var texcoord = texcoord_in;
    var e = vec2<f32>(1.0, 0.0);
    while (texcoord.y > end && e.r > 0.8281 && e.g == 0.0) {
        e = smaa_edges(texcoord);
        texcoord = fma(-vec2<f32>(0.0, 2.0), m.xy, texcoord);
    }
    let offset = fma(-(255.0 / 127.0), SMAASearchLength(e.gr, 0.0), 3.25);
    return fma(m.y, offset, texcoord.y);
}

fn SMAASearchYDown(texcoord_in: vec2<f32>, end: f32) -> f32 {
    let m = SMAA_RT_METRICS();
    var texcoord = texcoord_in;
    var e = vec2<f32>(1.0, 0.0);
    while (texcoord.y < end && e.r > 0.8281 && e.g == 0.0) {
        e = smaa_edges(texcoord);
        texcoord = fma(vec2<f32>(0.0, 2.0), m.xy, texcoord);
    }
    let offset = fma(-(255.0 / 127.0), SMAASearchLength(e.gr, 0.5), 3.25);
    return fma(-m.y, offset, texcoord.y);
}

fn SMAAArea(dist: vec2<f32>, e1: f32, e2: f32, offset: f32) -> vec2<f32> {
    // Rounding prevents precision errors of bilinear filtering.
    var texcoord = fma(vec2<f32>(SMAA_AREATEX_MAX_DISTANCE), round(4.0 * vec2<f32>(e1, e2)), dist);
    texcoord = fma(SMAA_AREATEX_PIXEL_SIZE, texcoord, 0.5 * SMAA_AREATEX_PIXEL_SIZE);
    texcoord.y = fma(SMAA_AREATEX_SUBTEX_SIZE, offset, texcoord.y);
    return textureSampleLevel(area_tx, area_tx_samp, texcoord, 0.0).rg;
}

fn smaa_rounding(d: vec2<f32>) -> vec2<f32> {
    let leftRight = step(d.xy, d.yx);
    // Reduces the blending of pixels in the middle of a line.
    return (1.0 - SMAA_CORNER_ROUNDING_NORM) * leftRight / (leftRight.x + leftRight.y);
}

fn SMAADetectHorizontalCornerPattern(weights: vec2<f32>, texcoord: vec4<f32>, d: vec2<f32>) -> vec2<f32> {
    let rounding = smaa_rounding(d);
    var factor = vec2<f32>(1.0);
    factor.x -= rounding.x * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.xy, 0.0, vec2<i32>(0, 1)).r;
    factor.x -= rounding.y * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.zw, 0.0, vec2<i32>(1, 1)).r;
    factor.y -= rounding.x * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.xy, 0.0, vec2<i32>(0, -2)).r;
    factor.y -= rounding.y * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.zw, 0.0, vec2<i32>(1, -2)).r;
    return weights * saturate(factor);
}

fn SMAADetectVerticalCornerPattern(weights: vec2<f32>, texcoord: vec4<f32>, d: vec2<f32>) -> vec2<f32> {
    let rounding = smaa_rounding(d);
    var factor = vec2<f32>(1.0);
    factor.x -= rounding.x * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.xy, 0.0, vec2<i32>(1, 0)).g;
    factor.x -= rounding.y * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.zw, 0.0, vec2<i32>(1, 1)).g;
    factor.y -= rounding.x * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.xy, 0.0, vec2<i32>(-2, 0)).g;
    factor.y -= rounding.y * textureSampleLevel(edges_tx, edges_tx_samp, texcoord.zw, 0.0, vec2<i32>(-2, 1)).g;
    return weights * saturate(factor);
}

fn SMAABlendingWeightCalculationPS(
    texcoord: vec2<f32>,
    pixcoord: vec2<f32>,
    offset: SmaaOffsets,
    subsampleIndices: vec4<f32>,
) -> vec4<f32> {
    let m = SMAA_RT_METRICS();
    var weights = vec4<f32>(0.0);
    var e = smaa_edges(texcoord);
    // An edge at north.
    if (e.g > 0.0) {
        // Diagonals have both north and west edges, so searching for them in one of the
        // boundaries is enough.
        let diag = SMAACalculateDiagWeights(texcoord, e, subsampleIndices);
        weights = vec4<f32>(diag, weights.zw);
        // Diagonals have priority over horizontal and vertical patterns.
        if (weights.r == -weights.g) {
            var coords: vec3<f32>;
            coords.x = SMAASearchXLeft(offset.o0.xy, offset.o2.x);
            coords.y = offset.o1.y;
            let e1 = smaa_edges(coords.xy).r;
            coords.z = SMAASearchXRight(offset.o0.zw, offset.o2.y);
            var d = vec2<f32>(coords.x, coords.z);
            d = abs(round(fma(m.zz, d, -pixcoord.xx)));
            let sqrt_d = sqrt(d);
            let e2 = textureSampleLevel(edges_tx, edges_tx_samp, coords.zy, 0.0, vec2<i32>(1, 0)).r;
            let area = SMAAArea(sqrt_d, e1, e2, subsampleIndices.y);
            coords.y = texcoord.y;
            let w = SMAADetectHorizontalCornerPattern(area, coords.xyzy, d);
            weights = vec4<f32>(w, weights.zw);
        } else {
            // Skips the vertical processing.
            e.r = 0.0;
        }
    }
    // An edge at west.
    if (e.r > 0.0) {
        var coords: vec3<f32>;
        coords.y = SMAASearchYUp(offset.o1.xy, offset.o2.z);
        coords.x = offset.o0.x;
        let e1 = smaa_edges(coords.xy).g;
        coords.z = SMAASearchYDown(offset.o1.zw, offset.o2.w);
        var d = vec2<f32>(coords.y, coords.z);
        d = abs(round(fma(m.ww, d, -pixcoord.yy)));
        let sqrt_d = sqrt(d);
        let e2 = textureSampleLevel(edges_tx, edges_tx_samp, coords.xz, 0.0, vec2<i32>(0, 1)).g;
        let area = SMAAArea(sqrt_d, e1, e2, subsampleIndices.x);
        coords.x = texcoord.x;
        let w = SMAADetectVerticalCornerPattern(area, coords.xyxz, d);
        weights = vec4<f32>(weights.xy, w);
    }
    return weights;
}
#endif

#ifdef SMAA_STAGE_2
// ---- Neighbourhood blending ----

fn SMAANeighborhoodBlendingPS(texcoord: vec2<f32>, offset: vec4<f32>) -> vec4<f32> {
    let m = SMAA_RT_METRICS();
    var a: vec4<f32>;
    a.x = textureSampleLevel(blend_tx, blend_tx_samp, offset.xy, 0.0).a;
    a.y = textureSampleLevel(blend_tx, blend_tx_samp, offset.zw, 0.0).g;
    let here = textureSampleLevel(blend_tx, blend_tx_samp, texcoord, 0.0);
    a.w = here.x;
    a.z = here.z;
    if (dot(a, vec4<f32>(1.0)) < 1e-5) {
        return textureSampleLevel(color_tx, color_tx_samp, texcoord, 0.0);
    }
    let h = max(a.x, a.z) > max(a.y, a.w);
    var blendingOffset = vec4<f32>(0.0, a.y, 0.0, a.w);
    var blendingWeight = a.yw;
    if (h) {
        blendingOffset = vec4<f32>(a.x, 0.0, a.z, 0.0);
        blendingWeight = a.xz;
    }
    blendingWeight /= dot(blendingWeight, vec2<f32>(1.0));
    let blendingCoord = fma(blendingOffset, vec4<f32>(m.xy, -m.xy), texcoord.xyxy);
    var color = blendingWeight.x * textureSampleLevel(color_tx, color_tx_samp, blendingCoord.xy, 0.0);
    color += blendingWeight.y * textureSampleLevel(color_tx, color_tx_samp, blendingCoord.zw, 0.0);
    return color;
}
#endif
