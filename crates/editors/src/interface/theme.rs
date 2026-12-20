// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/interface/resources.cc (v5.3.1).

//! Theme colours: which colour of the theme a thing in a region is drawn with.

use crate::screen::area::region_is_overlap;
use dna::{ThemeSpace, bTheme};
use windowmanager::screen::region_type as rgn;
use windowmanager::space::space_type;
use windowmanager::userdef::UserDef;

/// A colour as the theme stores it: red, green, blue and opacity in 0..255 display values.
pub type Rgba8 = [u8; 4];

/// `ThemeColorID`: the ones used so far.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeColor {
    /// `TH_BACK`: a region's background, by the kind of region.
    Back,
    Header,
    PreviewBack,
    Text,
    TextHi,
    /// The space between areas.
    EditorBorder,
    EditorOutline,
    EditorOutlineActive,
    /// What text and bodies turn to when something is wrong.
    RedAlert,
}

/// The editor's own colours.
#[must_use]
pub fn theme_space(theme: &bTheme, spacetype: i8) -> &ThemeSpace {
    match spacetype {
        space_type::PROPERTIES => &theme.space_properties,
        space_type::GRAPH => &theme.space_graph,
        space_type::FILE => &theme.space_file,
        space_type::NLA => &theme.space_nla,
        space_type::ACTION => &theme.space_action,
        space_type::SEQ => &theme.space_sequencer,
        space_type::IMAGE => &theme.space_image,
        space_type::TEXT => &theme.space_text,
        space_type::OUTLINER => &theme.space_outliner,
        space_type::INFO => &theme.space_info,
        space_type::USERPREF | space_type::PROJECT => &theme.space_preferences,
        space_type::CONSOLE => &theme.space_console,
        space_type::NODE => &theme.space_node,
        space_type::CLIP => &theme.space_clip,
        space_type::TOPBAR => &theme.space_topbar,
        space_type::STATUSBAR => &theme.space_statusbar,
        space_type::SPREADSHEET => &theme.space_spreadsheet,
        _ => &theme.space_view3d,
    }
}

/// `theme_set` and `get_color_4ubv`: a colour for an editor's region.
#[must_use]
pub fn color(u: &UserDef, theme: &bTheme, spacetype: i8, regiontype: i16, id: ThemeColor) -> Rgba8 {
    let ts = theme_space(theme, spacetype);
    match id {
        ThemeColor::Back => {
            let mut back = match regiontype {
                rgn::WINDOW | rgn::PREVIEW => ts.back,
                rgn::CHANNELS => theme.regions.channels.back,
                rgn::HEADER | rgn::FOOTER => ts.header,
                rgn::NAV_BAR => theme.regions.sidebars.tab_back,
                rgn::ASSET_SHELF => theme.regions.asset_shelf.back,
                rgn::ASSET_SHELF_HEADER => theme.regions.asset_shelf.header_back,
                _ => theme.regions.sidebars.back,
            };
            if !region_is_overlap(u, theme, spacetype, regiontype) {
                back[3] = 255;
            }
            back
        }
        ThemeColor::Header => ts.header,
        ThemeColor::PreviewBack => ts.preview_back,
        ThemeColor::Text => ts.text,
        ThemeColor::TextHi => ts.text_hi,
        ThemeColor::EditorBorder => theme.tui.editor_border,
        ThemeColor::EditorOutline => theme.tui.editor_outline,
        ThemeColor::EditorOutlineActive => theme.tui.editor_outline_active,
        ThemeColor::RedAlert => theme.tui.wcol_state.error,
    }
}

/// `region_background_color_id`: what a region is cleared with.
#[must_use]
pub fn region_background(regiontype: i16) -> ThemeColor {
    match regiontype {
        rgn::HEADER | rgn::TOOL_HEADER => ThemeColor::Header,
        rgn::PREVIEW => ThemeColor::PreviewBack,
        _ => ThemeColor::Back,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::theme_default::theme_default;
    use windowmanager::userdef::factory;

    #[test]
    fn a_region_that_does_not_overlap_is_opaque() {
        let (u, t) = (factory(), theme_default());
        // The side bar's background is clear over the 3D view, solid beside a text.
        assert_eq!(color(&u, &t, space_type::VIEW3D, rgn::UI, ThemeColor::Back)[3], 0);
        assert_eq!(color(&u, &t, space_type::TEXT, rgn::UI, ThemeColor::Back), [0x30, 0x30, 0x30, 0xff]);
        assert_eq!(color(&u, &t, space_type::VIEW3D, rgn::HEADER, ThemeColor::Header)[3], 0xb3);
    }
}
