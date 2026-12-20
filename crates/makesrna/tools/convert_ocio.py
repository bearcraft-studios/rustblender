# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Collects the names colour management offers from the program's own configuration: displays and
their views, looks, colour spaces and interop IDs.

    py -3 convert_ocio.py BLENDER_SRC

Output: ../src/runtime/color_names.rs
"""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def rust_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def config(src):
    """(displays: {name: [(view, colour space)]}, colour spaces in order, looks, description of each)."""
    text = open(os.path.join(src, "release/datafiles/colormanagement/config.ocio"), encoding="utf-8").read()
    displays, spaces, looks, section, entry, block = {}, [], [], "", None, None
    for line in text.split("\n"):
        if block is not None:
            if line.startswith("      ") or not line.strip():
                block.append(line.strip())
                continue
            entry["description"] = " ".join(block).strip()
            block = None
        if m := re.match(r"(\w+):", line):
            section, entry = m[1], None
        elif section == "displays" and (m := re.match(r"  (\S.*):$", line)):
            display = displays.setdefault(m[1], [])
        elif section == "displays" and (m := re.match(r"    - !<View> \{(.*)\}$", line)):
            f = dict(re.findall(r"(\w+): ((?:[^,()]|\([^)]*\))+)", m[1]))
            display.append((f["name"], f.get("display_colorspace", f.get("colorspace"))))
        elif m := re.match(r"  - !<(ColorSpace|Look)>", line):
            entry = {}
            (spaces if m[1] == "ColorSpace" else looks).append(entry)
        elif entry is not None and (m := re.match(r"    (\w+): ?(.*)$", line)):
            if m[2].startswith("|"):
                block = []
            entry[m[1]] = m[2].strip()
    inactive = re.search(r"^inactive_colorspaces: \[(.*)\]", text, re.M)[1].split(", ")
    return displays, [s for s in spaces if s["name"] not in inactive], looks


def main():
    displays, spaces, looks = config(sys.argv[1])
    by_name = {s["name"]: s for s in spaces}
    out, views = "", []
    for d, vs in displays.items():
        rows = ""
        for v, cs in vs:
            if v not in views:
                views.append(v)
            hdr = by_name.get(cs, {}).get("encoding", "") in ("hdr-video", "edr-video")
            shown = any(x[1] in by_name and x[1] != "Non-Color" for x in vs)
            rows += f"        ({rust_str(v)}, {str(hdr).lower()}, {str(shown).lower()}),\n"
        out += f"    ({rust_str(d)}, &[\n{rows}    ]),\n"
    looked = ""
    for k in looks:
        view, sep, name = k["name"].rpartition(" - ")
        looked += f"    ({rust_str(k['name'])}, {rust_str(name)}, {rust_str(view)}),\n"
    spaced = ""
    for s in sorted(spaces, key=lambda s: s["name"]):
        names = [a.strip() for a in s.get("aliases", "").strip("[]").split(", ") if a.strip()]
        id_ = s.get("interop_id", "")
        # `initialize_alternate_interop_id`: for a scene as for a display, when both are known.
        stem, _, kind = id_.rpartition("_")
        other = stem + {"scene": "_display", "display": "_scene"}.get(kind, "")
        spaced += (f"    ColorSpace {{\n        name: {rust_str(s['name'])},\n        interop_id: {rust_str(id_)},\n"
                   f"        alternate_id: {rust_str(other if other in names else '')},\n"
                   f"        description: {rust_str(s.get('description', ''))},\n"
                   f"        aliases: &[{', '.join(map(rust_str, names))}],\n    }},\n")
    with open(os.path.join(HERE, "../src/runtime/color_names.rs"), "w", encoding="utf-8", newline="\n") as f:
        f.write(f"""// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Collected from release/datafiles/colormanagement/config.ocio (v5.3.1) by tools/convert_ocio.py;
// run it again rather than change this.

//! The names colour management offers.

/// A display: its name, and its views with whether they are HDR and can be shown on another.
pub type Display = (&'static str, &'static [(&'static str, bool, bool)]);

pub static DISPLAYS: &[Display] = &[
{out}];

/// Every view by its number.
pub static VIEWS: &[&str] = &[{", ".join(map(rust_str, views))}];

/// The looks after "None": name, name shown, and the view they are for.
pub static LOOKS: &[(&str, &str, &str)] = &[
{looked}];

/// A colour space, with the names other programs know it by.
pub struct ColorSpace {{
    pub name: &'static str,
    pub interop_id: &'static str,
    pub alternate_id: &'static str,
    pub description: &'static str,
    pub aliases: &'static [&'static str],
}}

/// The colour spaces by name.
pub static COLOR_SPACES: &[ColorSpace] = &[
{spaced}];
""")
    print(len(displays), "displays,", len(views), "views,", len(looks), "looks,", len(spaces), "colour spaces")


if __name__ == "__main__":
    main()
