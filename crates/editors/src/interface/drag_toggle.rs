// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_handlers.cc (v5.3.1), "Button Drag Toggle".

//! Dragging from a button that is on or off over others: they all become like the first.
//!
//! Here is which buttons a movement reaches; the program changes them (`drag_toggle_set_xy_xy`).

use super::button::{Button, flag};
use windowmanager::rct;
use windowmanager::screen::{align, region_type};

/// `uiDragToggleHandle`.
#[derive(Clone, Debug)]
pub struct DragToggle {
    /// Whether the first button is on: the others become the same.
    pub pushed_state: bool,
    but_cent_start: [f32; 2],
    pub is_xy_lock_init: bool,
    xy_lock: [bool; 2],
    xy_last: [i32; 2],
}

impl DragToggle {
    /// The part of `but_drag_init` for these buttons: the drag began at `xy` of the window, in a
    /// region of a kind and on a side of its area ([`align`]).
    #[must_use]
    pub fn new(but: &Button, pushed_state: bool, xy: [i32; 2], regiontype: i16, side: i16) -> DragToggle {
        use region_type as t;
        let mut drag = DragToggle {
            pushed_state,
            but_cent_start: [rct::cent_xf(&but.rect), rct::cent_yf(&but.rect)],
            is_xy_lock_init: false,
            xy_lock: [but.flag & flag::DRAG_LOCK_X == flag::DRAG_LOCK_X, false],
            xy_last: xy,
        };
        // Regions of a single row or column are aligned from the start; elsewhere the place of the
        // first other button tells.
        if matches!(regiontype, t::NAV_BAR | t::HEADER | t::TOOL_HEADER | t::FOOTER | t::ASSET_SHELF_HEADER) {
            let axis = match side {
                align::LEFT | align::RIGHT => 0,
                align::TOP | align::BOTTOM => 1,
                _ => return drag,
            };
            if let Some(l) = drag.xy_lock.get_mut(axis) {
                *l = true;
            }
            drag.is_xy_lock_init = true;
        }
        drag
    }

    /// The beginning of `drag_toggle_set`: from the first other button the pointer comes to, whether
    /// only the row or the column of the first is meant. `but` is what is under the pointer.
    pub fn init_lock(&mut self, but: Option<&Button>) {
        let Some(but) = but.filter(|_| !self.is_xy_lock_init) else { return };
        if !but.has(flag::DRAG_LOCK) {
            self.is_xy_lock_init = true;
            return;
        }
        let [x, y] = self.but_cent_start;
        let (dx, dy) = ((x - rct::cent_xf(&but.rect)).abs(), (y - rct::cent_yf(&but.rect)).abs());
        // Another button than the first, which may have moved a little.
        if dx + dy > 1.0 {
            let lock_x = dx < dy;
            self.xy_lock = [self.xy_lock[0] || lock_x, self.xy_lock[1] || !lock_x];
            self.is_xy_lock_init = true;
        }
    }

    /// The way of the pointer to look along, from where it was to `xy`; what is locked stays.
    pub fn advance(&mut self, xy: [i32; 2]) -> [[i32; 2]; 2] {
        let from = self.xy_last;
        let to = [if self.xy_lock[0] { from[0] } else { xy[0] }, if self.xy_lock[1] { from[1] } else { xy[1] }];
        self.xy_last = to;
        [from, to]
    }

    /// Whether the way from `a` to `b` (in the block's units) passes over a button that takes part.
    #[must_use]
    pub fn passes(&self, but: &Button, a: [f32; 2], b: [f32; 2]) -> bool {
        but.is_interactive(true)
            && (but.flag & flag::DRAG_LOCK_X != flag::DRAG_LOCK_X || self.xy_lock[0])
            && rct::isect_segmentf(&but.rect, a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::button::ButtonType;
    use dna::rctf;

    fn but(x: f32, y: f32, flag: i64) -> Button {
        let mut b = Button::new(ButtonType::IconToggle, "", rctf { xmin: x, xmax: x + 20.0, ymin: y, ymax: y + 20.0 });
        b.flag = flag;
        b
    }

    #[test]
    fn the_first_other_button_chooses_the_axis() {
        let new = |r| DragToggle::new(&but(0.0, 0.0, flag::DRAG_LOCK), true, [5, 5], r, align::TOP);
        let mut d = new(region_type::WINDOW);
        // The first button itself and nothing at all leave it open.
        d.init_lock(None);
        d.init_lock(Some(&but(0.5, 0.0, flag::DRAG_LOCK)));
        assert!(!d.is_xy_lock_init);
        assert_eq!(d.advance([6, 7]), [[5, 5], [6, 7]]);
        // One below: x stays where it was last.
        d.init_lock(Some(&but(0.0, -20.0, flag::DRAG_LOCK)));
        assert_eq!(d.advance([90, -9]), [[6, 7], [6, -9]]);
        // Equally far both ways: y stays.
        let mut d = new(region_type::WINDOW);
        d.init_lock(Some(&but(20.0, -20.0, flag::DRAG_LOCK)));
        assert_eq!(d.advance([90, -9]), [[5, 5], [90, 5]]);
        // One that doesn't lock: free from then on.
        let mut d = new(region_type::WINDOW);
        d.init_lock(Some(&but(0.0, -20.0, 0)));
        d.init_lock(Some(&but(0.0, -40.0, flag::DRAG_LOCK)));
        assert_eq!(d.advance([90, -9]), [[5, 5], [90, -9]]);
        // Headers are one row.
        let mut d = new(region_type::HEADER);
        assert_eq!(d.advance([90, -9]), [[5, 5], [90, 5]]);
    }

    #[test]
    fn tabs_that_lock_x_need_the_lock() {
        let tab = but(0.0, 0.0, flag::DRAG_LOCK_X);
        let (a, b) = ([5.0, 50.0], [5.0, -50.0]);
        assert!(DragToggle::new(&tab, true, [0; 2], region_type::UI, align::NONE).passes(&tab, a, b));
        let d = DragToggle::new(&but(0.0, 40.0, 0), true, [0; 2], region_type::UI, align::NONE);
        assert!(!d.passes(&tab, a, b));
        assert!(d.passes(&but(0.0, 0.0, 0), a, b));
        assert!(!d.passes(&but(0.0, 0.0, flag::HIDDEN), a, b));
    }
}
