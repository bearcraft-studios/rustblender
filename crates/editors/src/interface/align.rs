// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/interface_align.cc (v5.3.1).

//! Joining buttons of a group that lie close together: their edges meet in the middle of the gap,
//! and corners between them lose their roundness.

use super::button::{Button, ButtonType, draw};

/// The sides in the order of the arrays here: the next one clockwise is one more.
const LEFT: usize = 0;
const TOP: usize = 1;
const RIGHT: usize = 2;
const DOWN: usize = 3;
const SIDES: usize = 4;
const FLAGS: [i32; SIDES] = [draw::ALIGN_LEFT, draw::ALIGN_TOP, draw::ALIGN_RIGHT, draw::ALIGN_DOWN];

/// `ButAlign`.
struct Entry {
    button: usize,
    can_align: bool,
    neighbours: [Option<usize>; SIDES],
    borders: [f32; SIDES],
    distances: [f32; SIDES],
    /// For each side, the neighbours' sides its corners can be joined with, as bits.
    stitches: [u8; SIDES],
}

/// `button_can_align`.
#[must_use]
pub fn can_align(but: &Button) -> bool {
    use ButtonType as B;
    let kind =
        !matches!(but.kind, B::Label | B::Checkbox | B::CheckboxN | B::Tab | B::Sepr | B::SeprLine | B::SeprSpacer);
    kind && but.rect.xmax > but.rect.xmin && but.rect.ymax > but.rect.ymin
}

fn get<T: Copy + Default>(a: &[T; SIDES], i: usize) -> T {
    a.get(i).copied().unwrap_or_default()
}

fn set<T>(a: &mut [T; SIDES], i: usize, v: T) {
    if let Some(a) = a.get_mut(i) {
        *a = v;
    }
}

fn pair(entries: &mut [Entry], a: usize, b: usize) -> Option<(&mut Entry, &mut Entry)> {
    let (first, second) = entries.split_at_mut(b.max(a));
    let (low, high) = (first.get_mut(a.min(b))?, second.first_mut()?);
    Some(if a < b { (low, high) } else { (high, low) })
}

/// `block_align_proximity_compute`.
fn find_neighbours(entries: &mut [Entry], i: usize, j: usize, max_delta: f32) {
    let Some((a, b)) = pair(entries, i, j) else { return };
    let (p, q) = (a.borders, b.borders);
    // Sharing a line, sharing a column.
    let shares = [!(p[DOWN] >= q[TOP] || p[TOP] <= q[DOWN]), !(p[LEFT] >= q[RIGHT] || p[RIGHT] <= q[LEFT])];
    if !(shares[0] || shares[1]) || !(a.can_align || b.can_align) {
        return;
    }
    for first in [LEFT, TOP] {
        if !shares.get(first % 2).copied().unwrap_or(false) {
            continue;
        }
        // Both sides at once: with tiny buttons the wrong one could be near enough too. Never 0,
        // which means that it is done.
        let gap = |s: usize| (get(&p, s) - get(&q, (s + 2) % SIDES)).abs().max(f32::MIN_POSITIVE);
        let (mut side, mut opposite) = (first, first + 2);
        if gap(opposite) < gap(side) {
            (side, opposite) = (opposite, side);
        }
        let delta = gap(side);
        if delta >= max_delta {
            continue;
        }
        if delta <= get(&a.distances, side) {
            if a.can_align && b.can_align {
                set(&mut a.neighbours, side, Some(j));
                set(&mut b.neighbours, opposite, Some(i));
            } else if a.can_align && delta < get(&a.distances, side) {
                set(&mut a.neighbours, side, None);
            } else if b.can_align && delta < get(&b.distances, opposite) {
                set(&mut b.neighbours, opposite, None);
            }
            set(&mut a.distances, side, delta);
            set(&mut b.distances, opposite, delta);
            if a.can_align && b.can_align {
                for corner in [(side + 1) % SIDES, (side + 3) % SIDES] {
                    if (get(&p, corner) - get(&q, corner)).abs() < max_delta {
                        if let Some(f) = a.stitches.get_mut(corner) {
                            *f |= 1 << side;
                        }
                        if let Some(f) = b.stitches.get_mut(corner) {
                            *f |= 1 << opposite;
                        }
                    }
                }
            }
        }
        // Two buttons share one side at most.
        return;
    }
}

/// `block_align_stitch_neighbors`: gives the same edge to all that go on in one line.
fn stitch(
    entries: &mut [Entry],
    buttons: &mut [Button],
    start: usize,
    side: usize,
    along: usize,
    back: usize,
    at: f32,
) {
    let opposite = (side + 2) % SIDES;
    let mut i = start;
    loop {
        let Some(e) = entries.get(i) else { return };
        if get(&e.stitches, side) & 1 << along == 0 {
            return;
        }
        let Some(next) = get(&e.neighbours, along) else { return };
        let Some(e) = entries.get_mut(next) else { return };
        if get(&e.stitches, side) & 1 << back == 0 {
            return;
        }
        let neighbour = get(&e.neighbours, side);
        let mut mark = |button: usize, flags: i32| {
            if let Some(b) = buttons.get_mut(button) {
                b.drawflag |= flags;
            }
        };
        if neighbour.is_some() {
            mark(e.button, get(&FLAGS, side));
        } else if side == LEFT {
            mark(e.button, draw::ALIGN_STITCH_LEFT);
        } else if side == TOP {
            mark(e.button, draw::ALIGN_STITCH_TOP);
        }
        set(&mut e.borders, side, at);
        set(&mut e.distances, side, 0.0);
        // Enough to not come here again.
        if let Some(f) = e.stitches.get_mut(side) {
            *f &= !(1 << back);
        }
        if let Some(n) = neighbour.and_then(|n| entries.get_mut(n)) {
            mark(n.button, get(&FLAGS, opposite));
            set(&mut n.borders, opposite, at);
            set(&mut n.distances, opposite, 0.0);
        }
        i = next;
    }
}

/// Where a tab goes: to the border of its region its alignment names (`block_align_but_to_region`).
fn tab_to_region(but: &mut Button, region: [i32; 2], line: f32, scale: f32) {
    let r = &mut but.rect;
    let (w, h) = (r.xmax - r.xmin, r.ymax - r.ymin);
    match but.drawflag & draw::ALIGN {
        draw::ALIGN_TOP => (r.ymin, r.ymax) = (region[1] as f32 + line - h, region[1] as f32 + line),
        draw::ALIGN_DOWN => (r.ymin, r.ymax) = (-line, -line + h),
        draw::ALIGN_LEFT => (r.xmin, r.xmax) = (-line, -line + w),
        draw::ALIGN_RIGHT => (r.xmin, r.xmax) = (region[0] as f32 + line - w, region[0] as f32 + line),
        // Like other buttons elsewhere.
        _ => (r.ymin, r.ymax) = (r.ymin + scale, r.ymax + scale),
    }
}

/// `block_align_calc`: `region` is the region's size, `line` a line's width, `unit` the widget
/// unit.
pub fn align_buttons(buttons: &mut [Button], region: [i32; 2], line: f32, scale: f32, unit: i32) {
    let mut entries: Vec<Entry> = Vec::new();
    for (i, but) in buttons.iter_mut().enumerate() {
        if but.kind == ButtonType::Tab {
            tab_to_region(but, region, line, scale);
        } else {
            but.drawflag &= !draw::ALIGN_ALL;
        }
        if but.align_group != 0 {
            let r = but.rect;
            entries.push(Entry {
                button: i,
                can_align: can_align(but),
                neighbours: [None; SIDES],
                borders: [r.xmin, r.ymax, r.xmax, r.ymin],
                distances: [f32::MAX; SIDES],
                stitches: [0; SIDES],
            });
        }
    }
    if entries.len() < 2 {
        return;
    }
    let group = |buttons: &[Button], e: &Entry| buttons.get(e.button).map_or(0, |b| b.align_group);
    // By group, from the top down, from left to right.
    entries.sort_by(|a, b| {
        let by_group = group(buttons, a).cmp(&group(buttons, b));
        by_group.then(b.borders[TOP].total_cmp(&a.borders[TOP])).then(a.borders[LEFT].total_cmp(&b.borders[LEFT]))
    });
    let max_delta = 0.45 * unit as f32;
    for i in 0..entries.len() {
        for j in i + 1..entries.len() {
            let (Some(a), Some(b)) = (entries.get(i), entries.get(j)) else { break };
            if group(buttons, a) != group(buttons, b) || a.borders[DOWN] - b.borders[TOP] > max_delta {
                break;
            }
            find_neighbours(&mut entries, i, j, max_delta);
        }
    }
    for i in 0..entries.len() {
        for side in 0..SIDES {
            let Some(other) = entries.get(i).and_then(|e| get(&e.neighbours, side)) else { continue };
            let opposite = (side + 2) % SIDES;
            let Some((e, o)) = pair(&mut entries, i, other) else { continue };
            for (button, side) in [(e.button, side), (o.button, opposite)] {
                if let Some(b) = buttons.get_mut(button) {
                    b.drawflag |= get(&FLAGS, side);
                }
            }
            let mut at = get(&e.borders, side);
            let distance = get(&e.distances, side);
            if distance.abs() >= f32::EPSILON {
                // To the middle of the gap.
                let half = if at < get(&o.borders, opposite) { 0.5 } else { -0.5 };
                at += distance * half;
                set(&mut e.borders, side, at);
                set(&mut e.distances, side, 0.0);
                if get(&o.distances, opposite).abs() >= f32::EPSILON {
                    set(&mut o.borders, opposite, at);
                    set(&mut o.distances, opposite, 0.0);
                }
            }
            let (one, two) = ((side + 1) % SIDES, (side + 3) % SIDES);
            stitch(&mut entries, buttons, i, side, one, two, at);
            stitch(&mut entries, buttons, i, side, two, one, at);
        }
    }
    for e in entries {
        if let Some(b) = buttons.get_mut(e.button) {
            [b.rect.xmin, b.rect.ymax, b.rect.xmax, b.rect.ymin] = e.borders;
        }
    }
}
