// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the tagging functions of source/blender/editors/screen/area.cc (v5.3.1).

//! What has to be drawn again. A region is drawn only when it is tagged; its picture is kept
//! otherwise.

use crate::rct::{self, rcti};
use crate::screen::{ARegion, ScrArea, region_draw as d};

impl ARegion {
    /// `ED_region_tag_redraw`: draw all of it, its layout worked out again.
    pub fn tag_redraw(&mut self) {
        if self.runtime.do_draw & d::DRAWING == 0 {
            self.runtime.do_draw &= !(d::PARTIAL | d::NO_REBUILD | d::EDITOR_OVERLAYS);
            self.runtime.do_draw |= d::DRAW;
            self.runtime.drawrct = rct::ZERO;
        }
    }

    /// `ED_region_tag_redraw_no_rebuild`: draw all of it, the layout kept.
    pub fn tag_redraw_no_rebuild(&mut self) {
        if self.runtime.do_draw & (d::DRAWING | d::DRAW) == 0 {
            self.runtime.do_draw &= !(d::PARTIAL | d::EDITOR_OVERLAYS);
            self.runtime.do_draw |= d::NO_REBUILD;
            self.runtime.drawrct = rct::ZERO;
        }
    }

    /// `ED_region_tag_redraw_editor_overlays`.
    pub fn tag_redraw_editor_overlays(&mut self) {
        if self.runtime.do_draw & (d::DRAWING | d::DRAW) == 0 {
            if self.runtime.do_draw & d::PARTIAL != 0 {
                self.tag_redraw();
            } else {
                self.runtime.do_draw |= d::EDITOR_OVERLAYS;
            }
        }
    }

    /// `ED_region_tag_redraw_partial`: draw only `rect` (window pixels) again.
    pub fn tag_redraw_partial(&mut self, rect: &rcti, rebuild: bool) {
        let draw = &mut self.runtime.do_draw;
        if *draw & d::DRAWING != 0 {
            return;
        }
        if *draw & d::PARTIAL != 0 {
            rct::union(&mut self.runtime.drawrct, rect);
            if rebuild {
                *draw &= !d::NO_REBUILD;
            }
        } else if *draw & (d::DRAW | d::NO_REBUILD) != 0 {
            if rebuild {
                *draw &= !d::NO_REBUILD;
            }
        } else {
            self.runtime.drawrct = *rect;
            *draw |= d::PARTIAL;
            if !rebuild {
                *draw |= d::NO_REBUILD;
            }
        }
    }

    /// `ED_region_tag_redraw_cursor`.
    pub fn tag_redraw_cursor(&mut self) {
        self.runtime.do_draw_paintcursor = d::DRAW;
    }

    /// `ED_region_tag_refresh_ui`: popups are made again too.
    pub fn tag_refresh_ui(&mut self) {
        self.runtime.do_draw |= d::REFRESH_UI;
    }

    /// Takes the tags as the region's drawing starts; says what to draw.
    pub fn take_draw_tags(&mut self) -> i16 {
        let tags = self.runtime.do_draw;
        self.runtime.do_draw = 0;
        self.runtime.drawrct = rct::ZERO;
        tags
    }
}

impl ScrArea {
    /// `ED_area_tag_redraw`.
    pub fn tag_redraw(&mut self) {
        self.regionbase.iter_mut().for_each(ARegion::tag_redraw);
    }

    /// `ED_area_tag_refresh`.
    pub fn tag_refresh(&mut self) {
        self.do_refresh = true;
    }

    /// `ED_area_tag_redraw_no_rebuild`.
    pub fn tag_redraw_no_rebuild(&mut self) {
        self.regionbase.iter_mut().for_each(ARegion::tag_redraw_no_rebuild);
    }

    /// `ED_area_tag_redraw_regiontype`.
    pub fn tag_redraw_regiontype(&mut self, regiontype: i16) {
        self.regionbase.iter_mut().filter(|r| r.regiontype == regiontype).for_each(ARegion::tag_redraw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::{align, region_type};

    #[test]
    fn a_full_redraw_wins_over_the_smaller_ones() {
        let mut r = ARegion::new(region_type::WINDOW, align::NONE);
        r.tag_redraw_partial(&rct::init(0, 4, 0, 4), false);
        assert_eq!(r.runtime.do_draw, d::PARTIAL | d::NO_REBUILD);
        r.tag_redraw_partial(&rct::init(2, 9, 2, 9), true);
        assert_eq!((r.runtime.do_draw, r.runtime.drawrct.xmax), (d::PARTIAL, 9));
        r.tag_redraw_no_rebuild();
        assert_eq!(r.runtime.do_draw, d::NO_REBUILD);
        r.tag_redraw();
        r.tag_redraw_no_rebuild();
        assert_eq!(r.runtime.do_draw, d::DRAW);
        assert_eq!(r.take_draw_tags(), d::DRAW);
        assert_eq!(r.runtime.do_draw, 0);
    }
}
