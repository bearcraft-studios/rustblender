// SPDX-FileCopyrightText: 2016 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_manager_text.cc, and `ED_view3d_project_short_ex` from
// source/blender/editors/space_view3d/view3d_project.cc (v5.3.1).

//! Words in a 3D view: names of objects and bones. They are gathered here and placed in the window;
//! their letters are the interface's to draw, with its fonts, over the finished view.
//!
//! The measurements of the edit mode (lengths, angles, areas, numbers) are not here yet.

use blenlib::Float4x4;

/// `ViewCachedString`
#[derive(Debug, Clone, PartialEq)]
pub struct CachedString {
    /// In the world.
    pub co: [f32; 3],
    pub color: [u8; 4],
    /// Pixels to the right of there, and up.
    pub offset: [i16; 2],
    /// With an outline, dark for light letters and light for dark ones.
    pub shadow: bool,
    pub text: String,
}

/// `DRWTextStore`
#[derive(Debug, Clone, Default)]
pub struct TextStore {
    pub strings: Vec<CachedString>,
}

/// A string and where in the region it starts: pixels from its lower left corner.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedText {
    pub at: [f32; 2],
    pub color: [u8; 4],
    /// The outline's colour, if it has one.
    pub outline: Option<[f32; 4]>,
    pub text: String,
}

/// `srgb_to_grayscale_byte`
fn lightness(color: [u8; 4]) -> u8 {
    let [r, g, b, _] = color.map(u32::from);
    ((54 * r + 182 * g + 19 * b) / 255) as u8
}

impl TextStore {
    pub fn clear(&mut self) {
        self.strings.clear();
    }

    /// `DRW_text_cache_add`
    pub fn add(&mut self, co: [f32; 3], text: &str, offset: [i16; 2], color: [u8; 4], shadow: bool) {
        self.strings.push(CachedString { co, color, offset, shadow, text: text.to_owned() });
    }

    /// `DRW_text_cache_draw`: the strings the view shows, in its pixels.
    #[must_use]
    pub fn placed(&self, viewmat: &Float4x4, winmat: &Float4x4, size: (u32, u32)) -> Vec<PlacedText> {
        let persmat = winmat.mul(viewmat);
        let (w, h) = (size.0 as f32, size.1 as f32);
        self.strings
            .iter()
            .filter_map(|s| {
                let [x, y, z] = s.co;
                let [px, py, pz, pw] = persmat.mul_v4([x, y, z, 1.0]);
                let pw = pw.abs();
                // Nothing nearer than the near plane.
                if pz <= -pw {
                    return None;
                }
                let at = [w / 2.0 * (1.0 + px / pw), h / 2.0 * (1.0 + py / pw)];
                let [ax, ay] = at;
                if ax <= 0.0 || ax >= w || ay <= 0.0 || ay >= h {
                    return None;
                }
                let [ox, oy] = s.offset.map(f32::from);
                let outline = if lightness(s.color) > 96 { [0.0, 0.0, 0.0, 0.8] } else { [1.0, 1.0, 1.0, 0.8] };
                Some(PlacedText {
                    at: [ax.floor() + ox, ay.floor() + oy],
                    color: s.color,
                    outline: s.shadow.then_some(outline),
                    text: s.text.clone(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_placed_where_the_view_has_them() {
        let mut store = TextStore::default();
        store.add([0.0, 0.0, 0.0], "middle", [10, 0], [255; 4], true);
        store.add([2.0, 0.0, 0.0], "outside", [10, 0], [0; 4], false);
        let i = Float4x4::IDENTITY;
        let placed = store.placed(&i, &i, (101, 50));
        let expected = PlacedText {
            at: [60.0, 25.0],
            color: [255; 4],
            outline: Some([0.0, 0.0, 0.0, 0.8]),
            text: "middle".to_owned(),
        };
        assert_eq!(placed, [expected]);
    }
}
