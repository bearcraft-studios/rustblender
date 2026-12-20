// SPDX-FileCopyrightText: 2016-2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shaders/gpu_shader_widget_base.bsl.hh, gpu_shader_text.bsl.hh and
// gpu_shader_widget_shadow.bsl.hh (v5.3.1). There they are separate programs; here one draws
// everything in a list in one go, and `kind` says what a quad is.

struct View {
  // The picture's size in pixels.
  size: vec2f,
  // Everything is moved this far, as in `wmOrtho2_region_pixelspace`.
  shift: f32,
  checker_size: f32,
  checker_dark: f32,
  checker_light: f32,
  pad: vec2f,
}

struct Widget {
  recti: vec4f,
  rect: vec4f,
  radsi: f32,
  rads: f32,
  faci: vec2f,
  round_corners: vec4f,
  inner1: vec4f,
  inner2: vec4f,
  edge: vec4f,
  emboss: vec4f,
  tria: vec4f,
  tria1_center: vec2f,
  tria2_center: vec2f,
  tria1_size: f32,
  tria2_size: f32,
  shade_dir: f32,
  alpha_discard: f32,
  tria_type: f32,
  pad0: f32,
  pad1: f32,
  pad2: f32,
}

struct Glyph {
  position: vec4i,
  color: vec4f,
  size: vec2i,
  offset: i32,
  // Kind of shadow, then the number of channels from bit 4.
  flags: u32,
}

struct Solid {
  points: array<vec2f, 4>,
  colors: array<vec4f, 4>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> widgets: array<Widget>;
@group(0) @binding(2) var<storage, read> glyphs: array<Glyph>;
@group(0) @binding(3) var<storage, read> solids: array<Solid>;
// The glyphs' pixels one after another, four to a word.
@group(0) @binding(4) var<storage, read> texels: array<u32>;

const WIDGET = 0u;
const TRIA1 = 1u;
const TRIA2 = 2u;
const GLYPH = 3u;
const SOLID = 4u;
const SHADOW = 5u;

struct Varying {
  @builtin(position) position: vec4f,
  @location(0) @interpolate(flat) item: u32,
  @location(1) @interpolate(linear) uv: vec2f,
  // Widgets: the inner colour. Solids: the colour. Shadows: strength, how far out, opacity.
  @location(2) @interpolate(linear) color: vec4f,
  // Widgets: the place across, negative without a checker board; -2 for signs.
  @location(3) @interpolate(linear) but_co: f32,
  @location(4) @interpolate(flat) rect_size: vec2f,
  @location(5) @interpolate(flat) corners: vec4f,
  @location(6) @interpolate(flat) line_width: f32,
}

fn widget_quad(w: Widget, corner: u32, out: ptr<function, Varying>) -> vec2f {
  (*out).line_width = abs(w.rect.x - w.recti.x);
  // Out by half a pixel, and down by the emboss, so that no pixel is missed.
  let ofs = vec2f(0.5, -0.5);
  let emboss_ofs = vec2f(0.0, -(*out).line_width);
  var pos: vec2f;
  switch corner {
    case 1u: { pos = w.rect.xw + ofs.yx; }
    case 2u: { pos = w.rect.yz + emboss_ofs + ofs.xy; }
    case 3u: { pos = w.rect.yw + ofs.xx; }
    default: { pos = w.rect.xz + emboss_ofs + ofs.yy; }
  }
  (*out).uv = pos - w.rect.xz;
  (*out).rect_size = w.rect.yw - w.rect.xz;
  (*out).corners = w.rads * w.round_corners;
  let uv = (*out).uv / (*out).rect_size;
  let fac = clamp(select(uv.x, uv.y, w.shade_dir > 0.0), 0.0, 1.0);
  if w.alpha_discard < 0.0 {
    (*out).color = w.inner1;
    (*out).but_co = uv.x;
  } else {
    (*out).color = mix(w.inner2, w.inner1, fac);
    (*out).but_co = -abs(uv.x);
  }
  return pos;
}

fn tria_quad(w: Widget, corner: u32, second: bool, out: ptr<function, Varying>) -> vec2f {
  var arrow_pos = array<vec2f, 4>(vec2f(0.0, 0.6), vec2f(0.6, 0.0), vec2f(-0.6, 0.0), vec2f(0.0, -0.6));
  // Turned by 45 degrees and mirrored.
  var arrow_uvs = array<vec2f, 4>(vec2f(0.0, 0.85), vec2f(0.85, 0.85), vec2f(0.0, 0.0), vec2f(0.0, 0.85));
  var point_pos = array<vec2f, 4>(vec2f(-1.0, -1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));
  var point_uvs = array<vec2f, 4>(vec2f(0.0, 0.0), vec2f(0.0, 1.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0));

  var pos = vec2f(0.0);
  var size = select(w.tria1_size, -w.tria2_size, second);
  var center = select(w.tria1_center, w.tria2_center, second);
  var uv = vec2f(0.0);
  var rect_size = vec2f(0.0);
  var corners = vec4f(0.01);

  // The signs are made of the same round boxes as the widgets.
  if w.tria_type == 1.0 {
    // Arrows to both sides.
    pos = arrow_pos[corner];
    uv = arrow_uvs[corner] - vec2f(0.05, 0.63);
    rect_size = vec2f(0.74, 0.17);
    corners = vec4f(0.08);
  } else if w.tria_type == 2.0 {
    // Dots at the ends of a scroll bar.
    pos = point_pos[corner];
    uv = point_uvs[corner];
    rect_size = vec2f(1.0);
    corners = vec4f(0.5);
  } else if w.tria_type == 3.0 {
    // An arrow down.
    pos = select(arrow_pos[corner], vec2f(0.0), second);
    pos = vec2f(pos.y, -pos.x) + vec2f(-0.05, 0.0);
    size *= 0.8;
    uv = arrow_uvs[corner] - vec2f(0.05, 0.63);
    rect_size = vec2f(0.74, 0.17);
  } else if w.tria_type == 4.0 {
    // A check mark: both sides from one triangle each.
    pos = arrow_pos[min(corner, 2u)];
    if second {
      pos.y = -pos.y;
    }
    pos = pos.x * vec2f(0.0872, -0.996) + pos.y * vec2f(0.996, 0.0872) + vec2f(-0.1, 0.2);
    center = w.tria1_center;
    size = w.tria1_size * 1.7;
    uv = arrow_uvs[corner] - select(vec2f(0.08, 0.65), vec2f(0.4, 0.65), second);
    rect_size = vec2f(0.74, 0.14);
  } else if w.tria_type == 5.0 {
    // The corner that says more comes from holding: half a round box.
    pos = select(arrow_pos[min(corner, 2u)], vec2f(0.0), second);
    pos = pos.x * vec2f(0.707, 0.707) + pos.y * vec2f(-0.707, 0.707) + vec2f(-1.7, 2.4);
    size *= 0.4;
    uv = arrow_uvs[corner] - vec2f(0.05, 0.05);
    rect_size = vec2f(0.75);
  } else if w.tria_type == 6.0 {
    // A dash.
    pos = point_pos[corner];
    uv = point_uvs[corner] - vec2f(0.2, 0.45);
    rect_size = vec2f(0.6, 0.1);
  }
  (*out).uv = uv * abs(size);
  (*out).rect_size = rect_size * abs(size);
  (*out).corners = corners * abs(size);
  (*out).color = w.tria * vec4f(w.tria.aaa, 1.0);
  (*out).line_width = 0.0;
  (*out).but_co = -2.0;
  return pos * size + center;
}

fn glyph_quad(g: Glyph, corner: u32, out: ptr<function, Varying>) -> vec2f {
  // Blurs and outlines reach out of the glyph.
  let shadow = g.flags & 0xfu;
  var reach = 0;
  if shadow > 4u {
    reach = 2;
  } else if shadow > 0u {
    reach = 1;
  }
  let quad = vec2f(f32(corner & 1u), f32(corner >> 1u));
  let pos = vec4f(g.position);
  let uv_reach = f32(reach) / abs(pos.zw - pos.xy);
  (*out).uv = mix(-uv_reach, 1.0 + uv_reach, quad) * vec2f(g.size) + vec2f(0.5);
  return mix(
    vec2f(g.position.xy + vec2i(-reach, reach)),
    vec2f(g.position.zw + vec2i(reach, -reach)),
    quad,
  );
}

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32, @location(0) item: u32) -> Varying {
  var out: Varying;
  out.item = item;
  // Two triangles: 0 1 2 and 2 1 3.
  var order = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u);
  let corner = order[vertex];
  let kind = item >> 28u;
  let index = item & 0x0fffffffu;
  var pos = vec2f(0.0);
  if kind == WIDGET {
    pos = widget_quad(widgets[index], corner, &out);
  } else if kind == TRIA1 || kind == TRIA2 {
    pos = tria_quad(widgets[index], corner, kind == TRIA2, &out);
  } else if kind == GLYPH {
    pos = glyph_quad(glyphs[index], corner, &out);
  } else {
    pos = solids[index].points[corner];
    out.color = solids[index].colors[corner];
  }
  out.position = vec4f((pos + view.shift) / view.size * 2.0 - 1.0, 0.0, 1.0);
  return out;
}

fn texel(index: i32) -> f32 {
  return f32((texels[index >> 2u] >> (u32(index & 3) * 8u)) & 0xffu) / 255.0;
}

// A pixel of a glyph's coverage, nothing outside of it.
fn coverage(g: Glyph, p: vec2i) -> f32 {
  if any(p < vec2i(0)) || any(p >= g.size) {
    return 0.0;
  }
  return texel(g.offset + p.y * g.size.x + p.x);
}

// A filter's weight, moved by the place between the pixels.
fn weight(size: i32, x: i32, y: i32) -> f32 {
  if x < 0 || y < 0 || x >= size || y >= size {
    return 0.0;
  }
  if size == 3 {
    var blur = array<f32, 9>(1.0, 2.0, 1.0, 2.0, 4.0, 2.0, 1.0, 2.0, 1.0);
    return blur[y * 3 + x];
  }
  var blur = array<f32, 25>(
    1.0, 2.0, 2.0, 2.0, 1.0,
    2.0, 5.0, 6.0, 5.0, 2.0,
    2.0, 6.0, 8.0, 6.0, 2.0,
    2.0, 5.0, 6.0, 5.0, 2.0,
    1.0, 2.0, 2.0, 2.0, 1.0,
  );
  return blur[y * 5 + x];
}

fn glyph_color(g: Glyph, uv: vec2f) -> vec4f {
  let shadow = g.flags & 0xfu;
  if (g.flags >> 4u) == 4u {
    // Colours are not filtered.
    let p = vec2i(round(uv)) - 1;
    if any(p < vec2i(0)) || any(p >= g.size) {
      return vec4f(0.0);
    }
    let at = g.offset + (p.y * g.size.x + p.x) * 4;
    return vec4f(texel(at), texel(at + 1), texel(at + 2), texel(at + 3) * g.color.a);
  }
  let f = fract(uv);
  let p = vec2i(floor(uv)) - 1;
  var a = 0.0;
  if shadow == 0u {
    let low = mix(coverage(g, p), coverage(g, p + vec2i(1, 0)), f.x);
    let high = mix(coverage(g, p + vec2i(0, 1)), coverage(g, p + vec2i(1, 1)), f.x);
    a = mix(low, high, f.y);
  } else if shadow == 6u {
    // The brightest around: an outline.
    for (var y = 0; y < 4; y++) {
      for (var x = 0; x < 4; x++) {
        let w00 = f32(x < 3 && y < 3);
        let w10 = f32(x > 0 && y < 3);
        let w01 = f32(x < 3 && y > 0);
        let w11 = f32(x > 0 && y > 0);
        let w = mix(mix(w00, w10, f.x), mix(w01, w11, f.x), f.y);
        a = max(a, coverage(g, p + vec2i(x - 1, y - 1)) * w);
      }
    }
  } else {
    let size = select(5, 3, shadow <= 4u);
    for (var y = 0; y <= size; y++) {
      for (var x = 0; x <= size; x++) {
        let low = mix(weight(size, x, y), weight(size, x - 1, y), f.x);
        let high = mix(weight(size, x, y - 1), weight(size, x - 1, y - 1), f.x);
        a += coverage(g, p + vec2i(x, y) - size / 2) * mix(low, high, f.y);
      }
    }
    a *= select(1.0 / 80.0, 1.0 / 16.0, size == 3);
  }
  return vec4f(g.color.rgb, a * g.color.a);
}

fn checkerboard(p: vec2f) -> vec4f {
  let phase = p % (view.checker_size * 2.0);
  let odd = (phase.x > view.checker_size) != (phase.y > view.checker_size);
  return vec4f(vec3f(select(view.checker_light, view.checker_dark, odd)), 1.0);
}

fn widget_color(in: Varying, w: Widget, sign: bool, ratio_in: f32, uv_width: f32) -> vec4f {
  if min(1.0, -in.but_co) > abs(w.alpha_discard) {
    discard;
  }
  let upper = in.uv.y > in.rect_size.y * 0.5;
  let right = in.uv.x > in.rect_size.x * 0.5;
  let ratio = select(ratio_in, 1.0, sign);
  var p = in.uv;
  p.x *= ratio;
  if right {
    p.x = in.rect_size.x * ratio - p.x;
  }
  var radius = 0.0;
  if upper {
    p.y = in.rect_size.y - p.y;
    radius = select(in.corners.w, in.corners.z, right);
  } else {
    radius = select(in.corners.x, in.corners.y, right);
  }
  // The emboss fades out to the sides.
  let emboss_size = select(min(1.0, p.x / (radius * ratio)), 0.0, upper);

  // The distance from the edge: straight inside, round at the corner.
  p -= radius;
  let sdf = max(0.0, min(p.x, p.y)) - length(min(p, vec2f(0.0))) + radius;

  // Lines stay at least a pixel wide.
  let line_width = select(0.0, max(uv_width, in.line_width), in.line_width > 0.0);
  let inner = smoothstep(-0.5, 0.5, sdf - line_width);
  let edge = max(0.0, smoothstep(-0.5, 0.5, sdf) - inner);
  let emboss = max(0.0, smoothstep(-0.5, 0.5, sdf + line_width * emboss_size) - smoothstep(-0.5, 0.5, sdf));

  var color = in.color * vec4f(in.color.aaa, 1.0);
  if in.but_co > 0.0 {
    color = in.color;
    if in.but_co > 0.5 {
      color = mix(checkerboard(vec2f(in.position.x, view.size.y - in.position.y)), in.color, in.color.a);
    }
    color.a = 1.0;
  }
  color *= inner;
  if !sign {
    color += edge * w.edge * vec4f(w.edge.aaa, 1.0);
    color += emboss * w.emboss * vec4f(w.emboss.aaa, 1.0);
  }
  // Blending multiplies with the opacity again.
  if color.a > 0.0 {
    color = vec4f(color.rgb / color.a, color.a);
  }
  return color;
}

@fragment
fn fs_main(in: Varying) -> @location(0) vec4f {
  // Taken for all kinds alike: they must not depend on which one it is.
  let ratio = abs(dpdy(in.uv.y) / dpdx(in.uv.x));
  let uv_width = fwidth(in.uv.y);
  let kind = in.item >> 28u;
  let index = in.item & 0x0fffffffu;
  if kind == GLYPH {
    return glyph_color(glyphs[index], in.uv);
  }
  if kind == SOLID {
    return in.color;
  }
  if kind == SHADOW {
    let falloff = in.color.x;
    let strength = in.color.z * (falloff * falloff * 0.722 + falloff * 0.277);
    return vec4f(0.0, 0.0, 0.0, smoothstep(0.0, 0.05, in.color.y) * strength);
  }
  return widget_color(in, widgets[index], kind != WIDGET, ratio, uv_width);
}
