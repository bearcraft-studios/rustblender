// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The menus and pop-overs that are open: what opens them, what is under the pointer in them, and
//! when they close.

use super::drag_toggle::{POPUP_EPS, to_block};
use super::{ButtonAt, Content, Program, RegionKey};
use bpy::layout::{Step, replay};
use bpy::{PanelSteps, replay_popover};
use dna::rctf;
use editors::interface::button::{Button, ButtonType, block_flag, flag};
use editors::interface::items::{Link, MenuOf};
use editors::interface::panel;
use editors::interface::popup::{self, Opener, Popup};
use windowmanager::screen::{align, region_type};

/// What a popup shows.
enum Shows {
    Menu(Vec<Step>),
    Panel(f32, PanelSteps),
    /// The items of a property; whether its name stands before the button.
    Items(Link, bool),
}

/// The button a popup opened from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum From {
    Region(ButtonAt),
    /// An item of the popup before it.
    Item(usize),
}

/// An open popup.
pub struct Open {
    pub popup: Popup,
    from: From,
    opener: Opener,
    /// What the first one opened from: its region.
    key: RegionKey,
    hover: Option<usize>,
}

/// Whether a button opens something.
fn opens(b: &Button) -> bool {
    b.menu != MenuOf::None
        && matches!(b.kind, ButtonType::Pulldown | ButtonType::Menu | ButtonType::Popover | ButtonType::Block)
}

impl Program {
    fn window_size(&self) -> [i32; 2] {
        self.ctx.windows.get(self.win).map_or([0; 2], |w| [w.sizex, w.sizey])
    }

    /// Where a button of a region is in the window, and what it opens with.
    fn opener(&self, at: ButtonAt) -> Option<(Button, Opener, bool)> {
        let (key, n, index) = at;
        let shown = self.shown.get(&key)?;
        let region = self.ctx.region(self.win, key.0, key.1)?;
        let (block, offset) = match &shown.content {
            Content::Header(b) => (b, shown.offset),
            Content::Tree(t) => (&t.block, shown.offset),
            Content::Panels(all, _) => {
                let p = *panel::flat(all).get(n)?;
                (&p.block, [shown.offset[0] + p.at[0] as f32, shown.offset[1] + p.at[1] as f32])
            }
        };
        let b = block.buttons.get(index)?;
        let named = index > 0
            && block
                .buttons
                .get(index - 1)
                .is_some_and(|p| p.kind == ButtonType::Label && !p.str.is_empty() && p.align_group == b.align_group);
        let (x, y) = (offset[0] + region.winrct.xmin as f32, offset[1] + region.winrct.ymin as f32);
        let header = region_type::is_header_any(region.regiontype);
        let upwards = if header { region.side() == align::BOTTOM } else { b.kind == ButtonType::Popover };
        let rect = rctf { xmin: b.rect.xmin + x, xmax: b.rect.xmax + x, ymin: b.rect.ymin + y, ymax: b.rect.ymax + y };
        let opener = Opener { kind: b.kind, rect, has_text: !b.drawstr.is_empty(), in_menu: false, upwards };
        Some((b.clone(), opener, named))
    }

    /// Opens what a button has, in place of the popups from `level` on.
    fn open(&mut self, level: usize, from: From, key: RegionKey, b: &Button, opener: Opener, named: bool) -> bool {
        self.popups.truncate(level);
        let place = self.place(key);
        let shows = match &b.menu {
            MenuOf::Menu(name) => self.scripts.menu(place, name).map(|m| Shows::Menu(m.1)),
            MenuOf::Panel(name) => self.scripts.popover(place, name).map(|(w, p)| Shows::Panel(w, p)),
            MenuOf::Property => b.link.as_deref().map(|l| Shows::Items(l.clone(), named)),
            MenuOf::Operator(_) | MenuOf::None => None,
        };
        let problems = self.scripts.s.problems.take();
        self.note(problems);
        let Some(shows) = shows else {
            if let MenuOf::Menu(n) | MenuOf::Panel(n) | MenuOf::Operator(n) = &b.menu {
                self.note([(format!("{n} can't be opened yet"), 1)]);
            }
            return false;
        };
        let window = self.window_size();
        let spacetype = self.ctx.area(self.win, key.0).map_or(0, |a| a.spacetype);
        let mut popup = self.with_place(&place, spacetype, region_type::TEMPORARY, window, |p| match &shows {
            Shows::Menu(steps) => popup::menu(p, "menu", &opener, window, |i, at| replay(i, at, steps)),
            Shows::Panel(w, steps) => {
                popup::popover(p, "popover", &opener, window, *w, |i, at| replay_popover(i, at, steps))
            }
            Shows::Items(link, named) => popup::menu(p, "items", &opener, window, |i, at| {
                popup::property_items(i, at, link, *named, window);
            }),
        });
        let problems = std::mem::take(&mut popup.problems);
        self.note(problems);
        self.popups.push(Open { popup, from, opener, key, hover: None });
        true
    }

    /// Opens what a button of a region has.
    pub(super) fn open_from(&mut self, at: ButtonAt) -> bool {
        let Some((b, opener, named)) = self.opener(at).filter(|o| opens(&o.0)) else { return false };
        self.open(0, From::Region(at), at.0, &b, opener, named)
    }

    /// The popup and its button at a place.
    pub(super) fn item_at(&self, xy: [i32; 2]) -> Option<(usize, Option<usize>)> {
        let (level, o) = self.popups.iter().enumerate().rev().find(|(_, o)| o.popup.contains(xy))?;
        let at = [xy[0] - o.popup.region.xmin, xy[1] - o.popup.region.ymin];
        let at = to_block(&o.popup.block, [0.0; 2], POPUP_EPS, at.map(|v| v as f32));
        Some((level, super::find_button(&o.popup.block, at)))
    }

    /// The pointer moved with something open. `None`: nothing is, and the window is to answer.
    pub(super) fn popup_pointer(&mut self, xy: [i32; 2]) -> Option<bool> {
        if self.popups.is_empty() {
            return None;
        }
        let Some((level, item)) = self.item_at(xy) else {
            // Over another menu of the same header that one opens instead.
            let at = self.button_at(xy)?;
            let first = self.popups.first()?;
            let pulldown = |p: &Program, at| p.opener(at).is_some_and(|o| o.0.kind == ButtonType::Pulldown);
            if first.from != From::Region(at) && first.key == at.0 && pulldown(self, at) {
                let same = matches!(first.from, From::Region(old) if pulldown(self, old));
                return Some(same && self.open_from(at));
            }
            return Some(false);
        };
        if self.popups.get(level).is_some_and(|o| o.hover == item) {
            return Some(false);
        }
        let Some(o) = self.popups.get_mut(level) else { return Some(false) };
        for (i, on) in [(o.hover, false), (item, true)] {
            if let Some(b) = i.and_then(|i| o.popup.block.buttons.get_mut(i)) {
                b.active = on;
                b.flag = if on { b.flag | flag::HOVER } else { b.flag & !flag::HOVER };
            }
        }
        o.hover = item;
        let key = o.key;
        let sub = item.and_then(|i| o.popup.block.buttons.get(i).map(|b| (i, b.clone())));
        // A menu in a menu opens at once, and closes when the pointer goes to another item.
        if self.popups.get(level + 1).is_some_and(|o| item.is_some_and(|i| o.from != From::Item(i))) {
            self.popups.truncate(level + 1);
        }
        if let Some((i, b)) = sub.filter(|s| opens(&s.1) && s.1.kind == ButtonType::Pulldown)
            && self.popups.len() == level + 1
        {
            self.open_item(level, i, key, &b);
        }
        Some(true)
    }

    fn open_item(&mut self, level: usize, item: usize, key: RegionKey, b: &Button) -> bool {
        let Some(o) = self.popups.get(level) else { return false };
        let (x, y) = (o.popup.region.xmin as f32, o.popup.region.ymin as f32);
        let r = b.rect;
        let opener = Opener {
            kind: b.kind,
            rect: rctf { xmin: r.xmin + x, xmax: r.xmax + x, ymin: r.ymin + y, ymax: r.ymax + y },
            has_text: !b.drawstr.is_empty(),
            in_menu: o.popup.block.is_menu(),
            upwards: false,
        };
        self.open(level + 1, From::Item(item), key, b, opener, false)
    }

    /// A press with something open. `None`: nothing is.
    pub(super) fn popup_click(&mut self, xy: [i32; 2]) -> Option<bool> {
        if self.popups.is_empty() {
            return None;
        }
        let Some((level, item)) = self.item_at(xy) else {
            // Beside it: closed, and the press is gone.
            self.close_popups();
            return Some(true);
        };
        self.popups.truncate(level + 1);
        let o = self.popups.get(level)?;
        let (key, menu) = (o.key, o.popup.block.flag & block_flag::KEEP_OPEN == 0);
        let Some(item) = item else { return Some(false) };
        let b = o.popup.block.buttons.get(item)?.clone();
        if opens(&b) {
            return Some(self.open_item(level, item, key, &b));
        }
        let done = self.press(&b);
        if menu {
            self.close_popups();
        } else if done {
            self.refresh(level);
        }
        Some(true)
    }

    /// Lays out a pop-over again after something in it changed, where it is.
    pub(super) fn refresh(&mut self, level: usize) {
        let Some(o) = self.popups.get(level) else { return };
        let (from, key, opener) = (o.from, o.key, o.opener.clone());
        let b = match from {
            From::Region(at) => self.opener(at).map(|o| o.0),
            From::Item(i) => {
                let above = level.checked_sub(1).and_then(|l| self.popups.get(l));
                above.and_then(|o| o.popup.block.buttons.get(i)).cloned()
            }
        };
        if let Some(b) = b {
            self.open(level, from, key, &b, opener, false);
        }
    }

    /// Closes everything that is open; whether something was.
    pub fn close_popups(&mut self) -> bool {
        let was = !self.popups.is_empty();
        self.popups.clear();
        self.popups_changed |= was;
        was
    }
}
