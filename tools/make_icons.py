# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Copies Blender's icons into assets/icons and writes the table of them.

    py -3 tools/make_icons.py <blender-src>

The table (crates/blenfont/src/icon_table.rs) has every icon in the order of
source/blender/editors/include/UI_icons.hh, so an icon's number is the original's. The two pictures
that are the Blender logo are not copied: ours stay in their place. The tools' icons go to
assets/icons_geometry, with crates/blenfont/src/geometry_table.rs.
"""

import os
import re
import shutil
import sys

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LOGOS = {"blender", "blender_logo_large"}
KINDS = {"": "Plain", "_BLANK": "Blank", "_COLOR": "Color", "_VECTOR": "Vector", "_MODIFIER": "Modifier",
         "_OBJECT_DATA": "ObjectData", "_SCENE": "Scene", "_SHADING": "Shading", "_COLLECTION": "Collection",
         "_OBJECT": "Object", "_FOLDER": "Folder", "_FUND": "Fund"}


def main():
    src = sys.argv[1]
    with open(os.path.join(src, "source/blender/editors/include/UI_icons.hh"), encoding="utf-8") as f:
        text = f.read()
    items = re.findall(r"^DEF_ICON(\w*)\((\w+)\)", text, re.M)
    folder = os.path.join(src, "release/datafiles/icons_svg")
    out = os.path.join(HERE, "assets", "icons")
    os.makedirs(out, exist_ok=True)
    rows = []
    for kind, name in items:
        svg = name.lower()
        if os.path.exists(os.path.join(folder, svg + ".svg")):
            if svg not in LOGOS:
                # With the line ends this repository has for text.
                with open(os.path.join(folder, svg + ".svg"), "rb") as f:
                    data = f.read().replace(b"\r\n", b"\n")
                with open(os.path.join(out, svg + ".svg"), "wb") as f:
                    f.write(data)
            picture = 'include_str!("../../../assets/icons/%s.svg")' % svg
        else:
            picture = '""'
        rows.append('    ("%s", Kind::%s, %s),\n' % (name, KINDS[kind], picture))
    with open(os.path.join(HERE, "crates/blenfont/src/icon_table.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Every icon's name, kind and picture (from editors/include/UI_icons.hh and
//! release/datafiles/icons_svg, v5.3.1). Written by tools/make_icons.py; don't edit.

use crate::icons::{Icon, Kind};

/// Every icon by its name.
#[rustfmt::skip]
#[allow(missing_docs)]
impl Icon {
""" + "".join("    pub const %s: Icon = Icon(%d);\n" % (name, n) for n, (_, name) in enumerate(items)) + """}

#[rustfmt::skip]
pub(crate) const ICONS: &[(&str, Kind, &str)] = &[
""" + "".join(rows) + "];\n")
    print(len(rows), "icons")
    geometry(src)


def geometry(src):
    folder = os.path.join(src, "release/datafiles/icons")
    out = os.path.join(HERE, "assets", "icons_geometry")
    os.makedirs(out, exist_ok=True)
    names = sorted(f[:-4] for f in os.listdir(folder) if f.endswith(".dat"))
    for name in names:
        shutil.copyfile(os.path.join(folder, name + ".dat"), os.path.join(out, name + ".dat"))
    line = '    ("%s", include_bytes!("../../../assets/icons_geometry/%s.dat")),\n'
    with open(os.path.join(HERE, "crates/blenfont/src/geometry_table.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write("""// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The tools' icons by name (release/datafiles/icons, v5.3.1). Written by tools/make_icons.py; don't
//! edit.

#[rustfmt::skip]
pub(crate) const GEOMETRY: &[(&str, &[u8])] = &[
""" + "".join(line % (n, n) for n in names) + "];\n")
    print(len(names), "tools' icons")


main()
