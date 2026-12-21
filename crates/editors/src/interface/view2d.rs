// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/view2d/view2d.cc and UI_view2d.hh (v5.3.1).

//! 2D views: the part of an endless plane (`tot`) a region shows (`cur`), its scroll bars and the
//! rules for keeping it there when the region's size changes.

use super::{azone_spot_height, azone_spot_width_left, azone_spot_width_right};
use dna::View2D;
use windowmanager::rct::{self, rcti};
use windowmanager::screen::ARegion;
use windowmanager::userdef::{UserDef, unit};

/// `eView2D_KeepZoom`.
pub mod keepzoom {
    pub const LIMITZOOM: i16 = 1 << 0;
    pub const KEEPASPECT: i16 = 1 << 1;
    pub const KEEPZOOM: i16 = 1 << 2;
    pub const LOCKZOOM_X: i16 = 1 << 8;
    pub const LOCKZOOM_Y: i16 = 1 << 9;
}

/// `eView2D_KeepOfs`.
pub mod keepofs {
    pub const LOCKOFS_X: i16 = 1 << 1;
    pub const LOCKOFS_Y: i16 = 1 << 2;
    pub const KEEPOFS_X: i16 = 1 << 3;
    pub const KEEPOFS_Y: i16 = 1 << 4;
}

/// `eView2D_KeepTot`.
pub mod keeptot {
    pub const FREE: i16 = 0;
    pub const BOUNDS: i16 = 1;
    pub const STRICT: i16 = 2;
}

/// `eView2D_Flag`.
pub mod flag {
    pub const VIEWSYNC_SCREEN_TIME: i16 = 1 << 0;
    pub const VIEWSYNC_AREA_VERTICAL: i16 = 1 << 1;
    pub const IS_NAVIGATING: i16 = 1 << 9;
    pub const IS_INIT: i16 = 1 << 10;
    pub const SNAP_TO_PAGESIZE_Y: i16 = 1 << 11;
    pub const ZOOM_IGNORE_KEEPOFS: i16 = 1 << 12;
}

/// `eView2D_Scroll`.
pub mod scroll {
    pub const LEFT: i16 = 1 << 0;
    pub const RIGHT: i16 = 1 << 1;
    pub const VERTICAL: i16 = LEFT | RIGHT;
    pub const TOP: i16 = 1 << 2;
    pub const BOTTOM: i16 = 1 << 3;
    pub const HORIZONTAL: i16 = TOP | BOTTOM;
    pub const VERTICAL_HANDLES: i16 = 1 << 5;
    pub const HORIZONTAL_HANDLES: i16 = 1 << 6;
    pub const VERTICAL_HIDE: i16 = 1 << 7;
    pub const HORIZONTAL_HIDE: i16 = 1 << 8;
    pub const VERTICAL_FULLR: i16 = 1 << 9;
    pub const HORIZONTAL_FULLR: i16 = 1 << 10;
}

/// `eView2D_Align`.
pub mod align {
    pub const FREE: i16 = 0;
    pub const NO_POS_X: i16 = 1 << 0;
    pub const NO_NEG_X: i16 = 1 << 1;
    pub const NO_POS_Y: i16 = 1 << 2;
    pub const NO_NEG_Y: i16 = 1 << 3;
}

/// `eView2D_CommonViewTypes`: the kinds of view set up by [`region_reinit`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommonView {
    /// The editor set it up itself.
    Custom,
    Standard,
    List,
    Stack,
    Header,
    PanelsUi,
}

/// `V2D_SCROLL_WIDTH` and `V2D_SCROLL_HEIGHT`.
#[must_use]
pub fn scroll_width(u: &UserDef) -> f32 {
    0.45 * unit(u) as f32 + 2.0 * u.pixelsize
}

/// `V2D_SCROLL_MIN_WIDTH`.
fn scroll_min_width(u: &UserDef) -> f32 {
    5.0 * u.scale_factor + 2.0 * u.pixelsize
}

/// `V2D_SCROLL_HANDLE_WIDTH` and `V2D_SCROLL_HANDLE_HEIGHT`.
fn scroll_handle_width(u: &UserDef) -> f32 {
    0.6 * unit(u) as f32
}

/// `view2d_scroll_mapped`: the scroll bars that show now.
#[must_use]
pub fn scroll_mapped(mut s: i16) -> i16 {
    if s & scroll::HORIZONTAL_FULLR != 0 {
        s &= !scroll::HORIZONTAL;
    }
    if s & scroll::VERTICAL_FULLR != 0 {
        s &= !scroll::VERTICAL;
    }
    s
}

/// `view2d_scroller_size_get` for every scroll bar, shown or not.
fn scroller_size(u: &UserDef, v2d: &View2D) -> (f32, f32) {
    let min = scroll_min_width(u);
    let size = |on: bool, handles: bool, alpha: u8| {
        if !on {
            return 0.0;
        }
        let full = if handles { scroll_handle_width(u) } else { scroll_width(u) };
        // `char` is unsigned in the original's builds.
        (full - min) * (f32::from(alpha) / 255.0) + min
    };
    (
        size(v2d.scroll & scroll::VERTICAL != 0, v2d.scroll & scroll::VERTICAL_HANDLES != 0, v2d.alpha_vert),
        size(v2d.scroll & scroll::HORIZONTAL != 0, v2d.scroll & scroll::HORIZONTAL_HANDLES != 0, v2d.alpha_hor),
    )
}

/// `view2d_masks`: the view's frame and the scroll bars' places.
pub fn masks(u: &UserDef, v2d: &mut View2D) {
    // `view2d_mask_from_win`.
    v2d.mask = rcti { xmin: 0, ymin: 0, xmax: i32::from(v2d.winx) - 1, ymax: i32::from(v2d.winy) - 1 };
    let mask = v2d.mask;

    if v2d.scroll & scroll::HORIZONTAL_HIDE != 0 && v2d.scroll & scroll::HORIZONTAL_HANDLES == 0 {
        if rct::size_xf(&v2d.tot) > rct::size_xf(&v2d.cur) {
            v2d.scroll &= !scroll::HORIZONTAL_FULLR;
        } else {
            v2d.scroll |= scroll::HORIZONTAL_FULLR;
        }
    }
    if v2d.scroll & scroll::VERTICAL_HIDE != 0 && v2d.scroll & scroll::VERTICAL_HANDLES == 0 {
        if rct::size_yf(&v2d.tot) + 0.01 > rct::size_yf(&v2d.cur) {
            v2d.scroll &= !scroll::VERTICAL_FULLR;
        } else {
            v2d.scroll |= scroll::VERTICAL_FULLR;
        }
    }

    // The places are worked out for hidden scroll bars too.
    let s = v2d.scroll;
    if s == 0 {
        return;
    }
    let (width, height) = scroller_size(u, v2d);
    if s & scroll::LEFT != 0 {
        v2d.vert = mask;
        v2d.vert.xmax = (v2d.vert.xmin as f32 + width) as i32;
    } else if s & scroll::RIGHT != 0 {
        v2d.vert = mask;
        // One pixel more, or there is a small gap.
        v2d.vert.xmax += 1;
        v2d.vert.xmin = (v2d.vert.xmax as f32 - width) as i32;
    }
    if s & scroll::BOTTOM != 0 {
        v2d.hor = mask;
        v2d.hor.ymax = height as i32;
    } else if s & scroll::TOP != 0 {
        v2d.hor = mask;
        v2d.hor.ymin = (v2d.hor.ymax as f32 - height) as i32;
    }
    // Clear of the area's corners.
    if s & scroll::HORIZONTAL != 0 {
        v2d.hor.xmin = (v2d.hor.xmin as f32 + azone_spot_width_left(u)) as i32;
        v2d.hor.xmax = (v2d.hor.xmax as f32 - azone_spot_width_right(u)) as i32;
    }
    if s & scroll::VERTICAL != 0 {
        v2d.vert.ymin = (v2d.vert.ymin as f32 + azone_spot_height(u)) as i32;
        if s & scroll::BOTTOM != 0 {
            v2d.vert.ymin = v2d.hor.ymax.max(v2d.vert.ymin);
        } else if s & scroll::TOP != 0 {
            v2d.vert.ymax = v2d.hor.ymin;
        }
    }
}

/// `view2d_region_reinit`: fits the view to its region's new size. Called whenever the region
/// may have changed; a view seen for the first time gets its kind's settings.
pub fn region_reinit(u: &UserDef, v2d: &mut View2D, kind: CommonView, winx: i32, winy: i32) {
    use keepzoom::{KEEPASPECT, KEEPZOOM, LIMITZOOM, LOCKZOOM_X, LOCKZOOM_Y};
    let do_init = v2d.flag & flag::IS_INIT == 0;
    let mut tot_changed = false;
    let (w, h) = (winx as f32, winy as f32);
    let locked = LOCKZOOM_X | LOCKZOOM_Y | LIMITZOOM | KEEPASPECT;
    match kind {
        CommonView::Custom => {}
        CommonView::Standard => {
            v2d.keepzoom = KEEPASPECT | LIMITZOOM;
            v2d.minzoom = 0.01;
            v2d.maxzoom = 1000.0;
            v2d.align = align::NO_NEG_X | align::NO_NEG_Y;
            v2d.keeptot = keeptot::BOUNDS;
            if do_init {
                v2d.tot = dna::rctf { xmin: 0.0, ymin: 0.0, xmax: w - 1.0, ymax: h - 1.0 };
                v2d.cur = v2d.tot;
            }
        }
        CommonView::List | CommonView::Stack => {
            v2d.keepzoom = locked;
            v2d.minzoom = 1.0;
            v2d.maxzoom = 1.0;
            let y = if kind == CommonView::List { align::NO_POS_Y } else { align::NO_NEG_Y };
            v2d.align = align::NO_NEG_X | y;
            v2d.keeptot = keeptot::STRICT;
            tot_changed = do_init;
        }
        CommonView::Header => {
            v2d.keepzoom = locked;
            v2d.minzoom = 1.0;
            v2d.maxzoom = 1.0;
            if do_init {
                v2d.tot = dna::rctf { xmin: 0.0, ymin: 0.0, xmax: w, ymax: h };
                v2d.cur = v2d.tot;
                v2d.min = [w - 1.0, h - 1.0];
                v2d.max = v2d.min;
            }
            v2d.align = align::NO_NEG_X | align::NO_NEG_Y;
            v2d.keeptot = keeptot::STRICT;
            tot_changed = do_init;
            v2d.keepofs = keepofs::LOCKOFS_Y;
            v2d.scroll = 0;
        }
        CommonView::PanelsUi => {
            v2d.keepzoom = KEEPASPECT | LIMITZOOM | KEEPZOOM;
            v2d.minzoom = 0.5;
            v2d.maxzoom = 2.0;
            v2d.align = align::NO_NEG_X | align::NO_POS_Y;
            v2d.keeptot = keeptot::BOUNDS;
            v2d.scroll |= scroll::HORIZONTAL_HIDE | scroll::VERTICAL_HIDE;
            if do_init {
                // The style's panel zoom is 1 in every style.
                v2d.tot = dna::rctf { xmin: 0.0, xmax: w, ymin: -h, ymax: 0.0 };
                v2d.cur = v2d.tot;
            }
        }
    }
    v2d.flag |= flag::IS_INIT;
    v2d.winx = winx as i16;
    v2d.winy = winy as i16;
    masks(u, v2d);
    if do_init {
        v2d.alpha_hor = u8::MAX;
        v2d.alpha_vert = u8::MAX;
    }
    if tot_changed {
        tot_rect_set_resize(u, v2d, winx, winy, !do_init);
    } else {
        cur_rect_validate_resize(u, v2d, !do_init);
    }
}

/// Keeps `cur` inside `tot` along one axis by moving it, its lower end first
/// (the last case of step 3 in the original, the same for x and y).
fn shift_inside(cur: (&mut f32, &mut f32), tot: (f32, f32)) {
    let (min, max) = cur;
    let size = *max - *min;
    let offset = if *min < tot.0 && *max > tot.1 {
        // Out on both sides: around the middle.
        let half = size * 0.5;
        let middle = (tot.0 + tot.1) / 2.0;
        *min = middle - half;
        *max = middle + half;
        return;
    } else if *min < tot.0 {
        tot.0 - *min
    } else if *max > tot.1 {
        -(*max - tot.1)
    } else {
        return;
    };
    *min += offset;
    *max += offset;
}

/// As [`shift_inside`] for x, where the lower end never passes `tot`'s.
fn shift_inside_x(cur: (&mut f32, &mut f32), tot: (f32, f32)) {
    let (min, max) = cur;
    if *min < tot.0 {
        let d = tot.0 - *min;
        *min += d;
        *max += d;
    } else if *max > tot.1 {
        let mut d = *max - tot.1;
        if *min - d < tot.0 {
            d = *min - tot.0;
        }
        *min -= d;
        *max -= d;
    }
}

/// `view2d_curRect_validate_resize`: puts `cur` right after a change, by the view's rules.
/// `resize` says the region's size changed rather than the view.
pub fn cur_rect_validate_resize(u: &UserDef, v2d: &mut View2D, resize: bool) {
    use keepzoom::{KEEPASPECT, KEEPZOOM, LIMITZOOM, LOCKZOOM_X, LOCKZOOM_Y};
    let mut winx = (rct::size_x(&v2d.mask) + 1) as f32;
    let mut winy = (rct::size_y(&v2d.mask) + 1) as f32;

    // Step 1: the new size.
    let (curwidth, curheight) = (rct::size_xf(&v2d.cur), rct::size_yf(&v2d.cur));
    let (mut width, mut height) = (curwidth, curheight);
    if v2d.keepzoom & LOCKZOOM_X != 0 {
        width = winx;
    }
    if v2d.keepzoom & LOCKZOOM_Y != 0 {
        height = winy;
    }
    if width < f32::MIN_POSITIVE {
        width = 1.0;
    }
    if height < f32::MIN_POSITIVE {
        height = 1.0;
    }
    winx = winx.max(1.0);
    winy = winy.max(1.0);
    if v2d.oldwinx == 0 {
        v2d.oldwinx = winx as i16;
    }
    if v2d.oldwiny == 0 {
        v2d.oldwiny = winy as i16;
    }
    let (oldwinx, oldwiny) = (f32::from(v2d.oldwinx), f32::from(v2d.oldwiny));

    if resize && v2d.keepzoom & KEEPZOOM != 0 {
        if v2d.keepzoom & LOCKZOOM_X == 0 {
            let (zoom, oldzoom) = (winx / width, oldwinx / curwidth);
            if oldzoom != zoom {
                width *= zoom / oldzoom;
            }
        }
        if v2d.keepzoom & LOCKZOOM_Y == 0 {
            let (zoom, oldzoom) = (winy / height, oldwiny / curheight);
            if oldzoom != zoom {
                height *= zoom / oldzoom;
            }
        }
    } else if v2d.keepzoom & LIMITZOOM != 0 {
        let limit = |size: f32, win: f32| {
            let zoom = win / size;
            if zoom < v2d.minzoom {
                win / v2d.minzoom
            } else if zoom > v2d.maxzoom {
                win / v2d.maxzoom
            } else {
                size
            }
        };
        if v2d.keepzoom & LOCKZOOM_X == 0 {
            width = limit(width, winx);
        }
        if v2d.keepzoom & LOCKZOOM_Y == 0 {
            height = limit(height, winy);
        }
    } else {
        width = clamp(width, v2d.min[0], v2d.max[0]);
        height = clamp(height, v2d.min[1], v2d.max[1]);
    }

    if v2d.keepzoom & KEEPASPECT != 0 {
        let (mut do_x, do_y) = (winx != oldwinx, winy != oldwiny);
        let (cur_ratio, win_ratio) = (height / width, winy / winx);
        if do_x && do_y {
            // Both sizes changed: the one that changed more leads.
            do_x = (winx - oldwinx).abs() > (winy - oldwiny).abs();
        } else if !do_x && !do_y {
            do_x = win_ratio <= cur_ratio;
        }
        if do_x {
            if v2d.keeptot == keeptot::STRICT && winx != oldwinx {
                // Lists move left so nothing is pushed out when the view shrinks.
                if winx < oldwinx {
                    let d = oldwinx - winx;
                    v2d.cur.xmin -= d;
                    v2d.cur.xmax -= d;
                }
            } else {
                width = height / win_ratio;
            }
        } else {
            height = width * win_ratio;
        }
    }
    v2d.oldwinx = winx as i16;
    v2d.oldwiny = winy as i16;

    // Step 2: the new size in place.
    let do_keepofs = resize || v2d.flag & flag::ZOOM_IGNORE_KEEPOFS == 0;
    if width != curwidth || height != curheight {
        let cur = &mut v2d.cur;
        if width != curwidth {
            let grow = width - rct::size_xf(cur);
            if v2d.keepofs & keepofs::LOCKOFS_X != 0 {
                cur.xmax += grow;
            } else if v2d.keepofs & keepofs::KEEPOFS_X != 0 && do_keepofs {
                if v2d.align & align::NO_POS_X != 0 {
                    cur.xmin -= grow;
                } else {
                    cur.xmax += grow;
                }
            } else {
                let (middle, half) = (rct::cent_xf(cur), width * 0.5);
                cur.xmin = middle - half;
                cur.xmax = middle + half;
            }
        }
        if height != curheight {
            let grow = height - rct::size_yf(cur);
            if v2d.keepofs & keepofs::LOCKOFS_Y != 0 {
                cur.ymax += grow;
            } else if v2d.keepofs & keepofs::KEEPOFS_Y != 0 && do_keepofs {
                if v2d.align & align::NO_POS_Y != 0 {
                    cur.ymin -= grow;
                } else {
                    cur.ymax += grow;
                }
            } else {
                let (middle, half) = (rct::cent_yf(cur), height * 0.5);
                cur.ymin = middle - half;
                cur.ymax = middle + half;
            }
        }
    }

    // Step 3: inside `tot`.
    let (totwidth, totheight) = (rct::size_xf(&v2d.tot), rct::size_yf(&v2d.tot));
    if v2d.keeptot != keeptot::FREE {
        let tot = v2d.tot;
        let cur = &mut v2d.cur;
        let (curwidth, curheight) = (rct::size_xf(cur), rct::size_yf(cur));
        if curwidth > totwidth && v2d.keepzoom & (KEEPZOOM | LOCKZOOM_X | LIMITZOOM) == 0 {
            cur.xmin = cur.xmin.max(tot.xmin);
            cur.xmax = cur.xmax.min(tot.xmax);
        } else if v2d.keeptot == keeptot::STRICT || !(cur.xmin < tot.xmin && cur.xmax > tot.xmax) {
            shift_inside_x((&mut cur.xmin, &mut cur.xmax), (tot.xmin, tot.xmax));
        } else {
            shift_inside((&mut cur.xmin, &mut cur.xmax), (tot.xmin, tot.xmax));
        }
        if curheight > totheight && v2d.keepzoom & (KEEPZOOM | LOCKZOOM_Y | LIMITZOOM) == 0 {
            cur.ymin = cur.ymin.max(tot.ymin);
            cur.ymax = cur.ymax.min(tot.ymax);
        } else {
            shift_inside((&mut cur.ymin, &mut cur.ymax), (tot.ymin, tot.ymax));
        }
    }

    // Step 4: the sides the view may not go to.
    if v2d.align != 0 {
        let cur = &mut v2d.cur;
        match v2d.align & (align::NO_POS_X | align::NO_NEG_X) {
            align::NO_POS_X if cur.xmax > 0.0 => {
                cur.xmin -= cur.xmax;
                cur.xmax = 0.0;
            }
            align::NO_NEG_X if cur.xmin < 0.0 => {
                cur.xmax -= cur.xmin;
                cur.xmin = 0.0;
            }
            _ => {}
        }
        match v2d.align & (align::NO_POS_Y | align::NO_NEG_Y) {
            align::NO_POS_Y if cur.ymax > 0.0 => {
                cur.ymin -= cur.ymax;
                cur.ymax = 0.0;
            }
            align::NO_NEG_Y if cur.ymin < 0.0 => {
                cur.ymax -= cur.ymin;
                cur.ymin = 0.0;
            }
            _ => {}
        }
    }
    masks(u, v2d);
}

/// `CLAMP`, which does not mind limits in the wrong order.
fn clamp(a: f32, lo: f32, hi: f32) -> f32 {
    if a < lo {
        lo
    } else if a > hi {
        hi
    } else {
        a
    }
}

/// `view2d_curRect_validate`.
pub fn cur_rect_validate(u: &UserDef, v2d: &mut View2D) {
    cur_rect_validate_resize(u, v2d, false);
}

/// `view2d_totRect_set_resize`: a new size for the whole plane, placed by the view's alignment.
pub fn tot_rect_set_resize(u: &UserDef, v2d: &mut View2D, width: i32, height: i32, resize: bool) {
    let (w, h) = (width.abs() as f32, height.abs() as f32);
    if w == 0.0 || h == 0.0 {
        return;
    }
    let span = |size: f32, no_pos: bool, no_neg: bool| match (no_pos, no_neg) {
        (true, false) => (-size, 0.0),
        (false, true) => (0.0, size),
        _ => (-size / 2.0, size / 2.0),
    };
    let on = |f: i16| v2d.align & f != 0;
    let (xmin, xmax) = span(w, on(align::NO_POS_X), on(align::NO_NEG_X));
    let (ymin, ymax) = span(h, on(align::NO_POS_Y), on(align::NO_NEG_Y));
    v2d.tot = dna::rctf { xmin, xmax, ymin, ymax };
    cur_rect_validate_resize(u, v2d, resize);
}

/// `view2d_totRect_set`.
pub fn tot_rect_set(u: &UserDef, v2d: &mut View2D, width: i32, height: i32) {
    tot_rect_set_resize(u, v2d, width, height, false);
}

/// `view2d_page_size_y`: the view's page, or the height of its mask.
#[must_use]
pub fn page_size_y(v2d: &View2D) -> f32 {
    if v2d.page_size_y != 0.0 { v2d.page_size_y } else { rct::size_y(&v2d.mask) as f32 }
}

/// `view2d_offset_y_snap_to_closest_page`.
pub fn offset_y_snap_to_closest_page(u: &UserDef, v2d: &mut View2D) {
    let cur_size_y = rct::size_yf(&v2d.cur);
    let page = page_size_y(v2d);
    v2d.cur.ymax = (v2d.cur.ymax / page).round() * page;
    v2d.cur.ymin = v2d.cur.ymax - cur_size_y;
    cur_rect_validate(u, v2d);
}

/// `view2d_region_to_view_x`.
#[must_use]
pub fn region_to_view_x(v2d: &View2D, x: f32) -> f32 {
    v2d.cur.xmin + rct::size_xf(&v2d.cur) * (x - v2d.mask.xmin as f32) / rct::size_x(&v2d.mask) as f32
}

/// `view2d_region_to_view_y`.
#[must_use]
pub fn region_to_view_y(v2d: &View2D, y: f32) -> f32 {
    v2d.cur.ymin + rct::size_yf(&v2d.cur) * (y - v2d.mask.ymin as f32) / rct::size_y(&v2d.mask) as f32
}

/// `view2d_view_to_region_x`.
#[must_use]
pub fn view_to_region_x(v2d: &View2D, x: f32) -> f32 {
    v2d.mask.xmin as f32 + ((x - v2d.cur.xmin) / rct::size_xf(&v2d.cur)) * (rct::size_x(&v2d.mask) + 1) as f32
}

/// `view2d_view_to_region_y`.
#[must_use]
pub fn view_to_region_y(v2d: &View2D, y: f32) -> f32 {
    v2d.mask.ymin as f32 + ((y - v2d.cur.ymin) / rct::size_yf(&v2d.cur)) * (rct::size_y(&v2d.mask) + 1) as f32
}

/// `view2d_scale_get_x`.
#[must_use]
pub fn scale_x(v2d: &View2D) -> f32 {
    rct::size_x(&v2d.mask) as f32 / rct::size_xf(&v2d.cur)
}

/// The view's zoom as the region code asks for it: how much of the plane a pixel covers, up.
#[must_use]
pub fn aspect_y(v2d: &View2D) -> f32 {
    rct::size_yf(&v2d.cur) / (rct::size_y(&v2d.mask) + 1) as f32
}

/// As [`aspect_y`], sideways.
#[must_use]
pub fn aspect_x(v2d: &View2D) -> f32 {
    rct::size_xf(&v2d.cur) / (rct::size_x(&v2d.mask) + 1) as f32
}

/// [`aspect_y`], or 1 before the view is set up.
#[must_use]
pub fn aspect_y_if_init(v2d: &View2D) -> f32 {
    if v2d.flag & flag::IS_INIT != 0 { aspect_y(v2d) } else { 1.0 }
}

/// `view2d_mouse_in_scrollers_ex`: which scroll bar the pointer is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scroller {
    Horizontal,
    Vertical,
}

#[must_use]
pub fn mouse_in_scrollers(region: &ARegion, xy: [i32; 2]) -> Option<Scroller> {
    let s = scroll_mapped(region.v2d.scroll);
    let co = [xy[0] - region.winrct.xmin, xy[1] - region.winrct.ymin];
    if s & scroll::HORIZONTAL != 0 && rct::isect_pt(&region.v2d.hor, co) {
        Some(Scroller::Horizontal)
    } else if s & scroll::VERTICAL != 0 && rct::isect_pt(&region.v2d.vert, co) {
        Some(Scroller::Vertical)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    use windowmanager::userdef::factory;

    #[test]
    fn a_header_shows_its_start_whatever_its_width() {
        let u = factory();
        let mut v = View2D::zeroed();
        region_reinit(&u, &mut v, CommonView::Header, 300, 26);
        assert_eq!((v.cur.xmin, v.cur.xmax, v.cur.ymax), (0.0, 300.0, 26.0));
        assert_eq!(aspect_y(&v), 1.0);
        region_reinit(&u, &mut v, CommonView::Header, 200, 26);
        assert_eq!((v.cur.xmin, v.cur.xmax), (0.0, 200.0));
    }

    #[test]
    fn scroll_bars_grow_with_their_alpha_up_to_255() {
        let u = factory();
        let mut v = View2D::zeroed();
        v.scroll = scroll::VERTICAL;
        let mut width = |alpha| {
            v.alpha_vert = alpha;
            scroller_size(&u, &v).0
        };
        let (min, full) = (scroll_min_width(&u), scroll_width(&u));
        assert!(min < full);
        assert_eq!((width(0), width(255)), (min, full));
        assert_eq!(width(200), (full - min) * (200.0 / 255.0) + min);
    }

    #[test]
    fn panels_keep_their_zoom_when_the_region_grows() {
        let u = factory();
        let mut v = View2D::zeroed();
        region_reinit(&u, &mut v, CommonView::PanelsUi, 200, 400);
        v.cur = dna::rctf { xmin: 0.0, xmax: 100.0, ymin: -200.0, ymax: 0.0 };
        region_reinit(&u, &mut v, CommonView::PanelsUi, 200, 600);
        assert!((aspect_y(&v) - 0.5).abs() < 1e-6, "{}", aspect_y(&v));
        assert_eq!(region_to_view_x(&v, 0.0), 0.0);
    }
}
