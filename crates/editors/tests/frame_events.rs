// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The frame reacting to the pointer, and what has to be drawn again afterwards.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenloader::BlendFile;
use editors::screen::draw::{needs_draw, window_drawn, window_paint};
use editors::screen::{edit, ops, query};
use windowmanager::screen::{AzoneKind, region_flag, region_type as rgn};
use windowmanager::space::space_type;
use windowmanager::{AreaRef, Context, RegionId, WindowId};

/// The start-up file's window at 1920x1080.
fn startup() -> (Context, WindowId) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/startup.blend");
    let mut ctx = editors::new_context();
    assert!(ctx.read_ui(&BlendFile::open(path).unwrap()));
    let win = ctx.window.unwrap();
    let w = ctx.windows.get_mut(win).unwrap();
    (w.sizex, w.sizey) = (1920, 1080);
    edit::screen_refresh(&mut ctx, win);
    (ctx, win)
}

fn find(ctx: &Context, win: WindowId, spacetype: i8, regiontype: i16) -> (AreaRef, RegionId) {
    ctx.area_refs(win)
        .into_iter()
        .find_map(|a| {
            let area = ctx.area(win, a)?;
            if area.spacetype != spacetype {
                return None;
            }
            Some((a, area.region_of_type(regiontype)?))
        })
        .unwrap()
}

#[test]
fn a_side_bar_is_pulled_out_and_back_in() {
    let (mut ctx, win) = startup();
    let (area, side_bar) = find(&ctx, win, space_type::VIEW3D, rgn::UI);
    assert!(ctx.region(win, area, side_bar).unwrap().is(region_flag::HIDDEN));
    let zone = *ctx
        .area(win, area)
        .unwrap()
        .actionzones
        .iter()
        .find(|z| matches!(z.kind, AzoneKind::Region(id, _) if id == side_bar))
        .expect("a tab to pull the hidden side bar out with");
    let from = [(zone.rect.xmin + zone.rect.xmax) / 2, (zone.rect.ymin + zone.rect.ymax) / 2];
    // The tab is what a press there uses.
    let hit = query::actionzone_find_xy(&ctx.user, ctx.area(win, area).unwrap(), from).unwrap();
    let AzoneKind::Region(id, edge) = hit.kind else { panic!("{:?}", hit.kind) };

    let mut drag = ops::RegionScale::start(&mut ctx, win, area, (id, edge), from).unwrap();
    drag.drag(&mut ctx, [from[0] - 200, from[1]]);
    edit::screen_refresh(&mut ctx, win);
    let r = ctx.region(win, area, side_bar).unwrap();
    assert!(r.runtime.visible && r.winx == 200, "{} wide", r.winx);
    // It is drawn over the main region, which keeps its size.
    let (_, main) = find(&ctx, win, space_type::VIEW3D, rgn::WINDOW);
    assert_eq!(ctx.region(win, area, main).unwrap().winx, ctx.area(win, area).unwrap().winx);

    drag.drag(&mut ctx, from);
    edit::screen_refresh(&mut ctx, win);
    assert!(ctx.region(win, area, side_bar).unwrap().is(region_flag::HIDDEN));
    drag.finish(&mut ctx, [from[0] - 1, from[1]], 3);
    // A click on the tab brings it back too.
    edit::screen_refresh(&mut ctx, win);
    assert!(!ctx.region(win, area, side_bar).unwrap().is(region_flag::HIDDEN));
}

#[test]
fn events_go_to_the_region_under_the_pointer() {
    let (ctx, win) = startup();
    let (view, main) = find(&ctx, win, space_type::VIEW3D, rgn::WINDOW);
    let r = ctx.region(win, view, main).unwrap().winrct;
    let t = query::event_target(&ctx, win, [r.xmin + 400, r.ymin + 300]).unwrap();
    assert_eq!((t.area, t.region, t.mval), (view, Some(main), [400, 300]));
    // The outliner's header.
    let (outliner, header) = find(&ctx, win, space_type::OUTLINER, rgn::HEADER);
    let r = ctx.region(win, outliner, header).unwrap().winrct;
    let t = query::event_target(&ctx, win, [r.xmin + 100, r.ymin + 5]).unwrap();
    assert_eq!((t.area, t.region), (outliner, Some(header)));
    // The status bar is an area of the window itself.
    let t = query::event_target(&ctx, win, [900, 5]).unwrap();
    assert!(matches!(t.area, AreaRef::Global(_)));
    // Between areas there is none.
    let gap = ctx.area(win, view).unwrap().totrct.xmax + 2;
    assert_eq!(query::event_target(&ctx, win, [gap, 500]), None);
}

#[test]
fn only_what_changed_is_drawn_again() {
    let (mut ctx, win) = startup();
    assert!(needs_draw(&ctx, win));
    window_drawn(&mut ctx, win);
    assert!(!needs_draw(&ctx, win));
    let tagged = |ctx: &Context| -> Vec<(i8, i16)> {
        let p = window_paint(ctx, win);
        p.regions.iter().filter(|r| r.do_draw != 0).map(|r| (r.spacetype, r.regiontype)).collect()
    };
    let (outliner, main) = find(&ctx, win, space_type::OUTLINER, rgn::WINDOW);
    ctx.region_mut(win, outliner, main).unwrap().tag_redraw();
    assert_eq!(tagged(&ctx), [(space_type::OUTLINER, rgn::WINDOW)]);
    window_drawn(&mut ctx, win);

    // Laid out again at the same size: nothing to draw but the frame.
    edit::screen_refresh(&mut ctx, win);
    assert_eq!(tagged(&ctx), []);

    // The pointer goes from the 3D view to the outliner: their headers show it.
    let place = |ctx: &Context, (a, r): (AreaRef, RegionId)| {
        let r = ctx.region(win, a, r).unwrap().winrct;
        [(r.xmin + r.xmax) / 2, (r.ymin + r.ymax) / 2]
    };
    let view = find(&ctx, win, space_type::VIEW3D, rgn::WINDOW);
    let at = place(&ctx, view);
    assert_eq!(query::set_active_region(&mut ctx, win, at), None);
    window_drawn(&mut ctx, win);
    let at = place(&ctx, (outliner, main));
    query::set_active_region(&mut ctx, win, at);
    let mut now = tagged(&ctx);
    now.sort_unstable();
    assert_eq!(
        now,
        [
            (space_type::VIEW3D, rgn::HEADER),
            (space_type::VIEW3D, rgn::TOOL_HEADER),
            (space_type::OUTLINER, rgn::HEADER),
        ]
    );
    assert_eq!(ctx.active_screen(win).unwrap().active_region, Some((outliner, main)));
}

#[test]
fn an_area_shown_alone_comes_back_as_it_was() {
    let (mut ctx, win) = startup();
    let before: Vec<_> =
        window_paint(&ctx, win).regions.iter().map(|r| (r.rect.xmin, r.rect.ymax, r.regiontype)).collect();
    let (AreaRef::Screen(area), _) = find(&ctx, win, space_type::VIEW3D, rgn::WINDOW) else { panic!() };
    let full = windowmanager::screen::ScreenState::Full;
    let alone = edit::screen_state_toggle(&mut ctx, win, area, full).unwrap();
    // One region fills the window: no bars, no headers.
    let p = window_paint(&ctx, win);
    let shown: Vec<_> = p.regions.iter().map(|r| (r.regiontype, r.rect.xmax, r.rect.ymax)).collect();
    assert_eq!(shown, [(rgn::WINDOW, 1919, 1079)]);
    assert!(p.borders.is_empty());
    assert!(edit::screen_state_toggle(&mut ctx, win, alone, full).is_some());
    let after: Vec<_> =
        window_paint(&ctx, win).regions.iter().map(|r| (r.rect.xmin, r.rect.ymax, r.regiontype)).collect();
    assert_eq!(before, after);
    assert_eq!(ctx.screens.len(), ctx.workspaces.iter().map(|w| w.layouts.len()).sum::<usize>());
}
