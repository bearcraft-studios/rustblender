# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later

"""Fixtures for clicks in the Outliner (space_outliner/outliner_select.cc, outliner_edit.cc),
written by Blender.

blender.exe -b --factory-startup --python tools/outliner_select_reference.py -- OUT.json [--list]

For each file: opens it with its interface, lays its window out at 1920x1080 (as
tools/dump_screens.py does; no window is opened), and clicks in its Outliner one place after
another. A click runs what the key map runs for it: `outliner.item_activate` (ctrl: extend,
shift: extend_range, always deselect_all), and `outliner.item_openclose` (shift: all) when the
first passes the click on. Both are Blender's own invoke, given an event at that place.

Background mode never draws, and drawing is where the Outliner builds its tree and gives each line
its place. So before each click this does what `draw_outliner` does before it draws, through
Blender's own functions: `outliner_build_tree`, flagging the Outliners for a selection sync and
`outliner_sync_selection`. The places `outliner_draw_tree` gives the lines (`TreeElement::xs`,
`ys`) follow its rules here; the icons a closed line shows of what is inside it are not placed, so
the clicks stay off them (on the name, the icon, the arrow, the columns or below the lines).

After each click: what the operators answered, the view layer's selected objects, the active
object and collection, the Outliner's view, and the lines marked TSE_SELECTED (1) or TSE_ACTIVE
(2) by their path of names. Each file also lists all its lines before the first click.
`--list` prints the lines instead, to choose the clicks.
"""

import ctypes
import json
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_internals import Dna  # noqa: E402
from dump_screens import Blender  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
P = ctypes.c_void_p

UNIT = 20  # UI_UNIT_X and UI_UNIT_Y at scale 1.
OL_Y_OFFSET = 2
TSE_CLOSED, TSE_SELECTED, TSE_ACTIVE = 1 << 0, 1 << 1, 1 << 9
TSE_R_LAYER, TSE_VIEW_COLLECTION_BASE = 20, 40
SO_SYNC_SELECT, SO_SCROLL_TO_ACTIVE = 1 << 5, 1 << 7
SO_FILTER_NO_COLLECTION, SO_FILTER_NO_VIEW_LAYERS = 1 << 17, 1 << 18
SO_VIEW_LAYER = 15
LEFTMOUSE, KM_CLICK = 1, 3

# Structs that are not DNA, as 64-bit MSVC lays them out.
# TreeElement (outliner_intern.hh): next, prev, parent, unique_ptr, ListBase subtree, xs, ys,
# store_elem, flag (int), index, idcode, xend, name.
TE_SUBTREE, TE_XS, TE_YS, TE_STORE, TE_XEND, TE_NAME = 32, 48, 52, 56, 72, 80
# SpaceOutliner_Runtime: two unique_ptr, then the tree.
RT_TREE = 16
# bke::WindowRuntime: ListBase, ime_data, optional<int8>, bool, std::string (32), ghostwin,
# gpuctx, four ListBases, event_last_handled, eventstate.
WR_EVENTSTATE = 152
# wmEvent: next, prev, type (i16), val (i16), xy, mval.
EV_TYPE, EV_VAL, EV_XY = 16, 18, 20

# (file, [(path of names, part, modifiers)]): part is "name", "icon", "arrow", "right" (past the
# name, before the columns), "columns" (in the restriction columns) or "below" (under the lines).
FILES = [
    ("assets/startup.blend", [
        ("Collection/Cube", "name", ""), ("Collection/Light", "name", ""), ("Collection/Camera", "name", "ctrl"),
        ("Collection/Cube", "name", "shift"), ("Collection/Camera", "name", "ctrl"), ("Collection/Light", "name", "ctrl"),
        ("Collection", "name", ""), ("Collection/Light", "name", "shift"), ("", "below", ""),
        ("Collection/Cube", "arrow", ""), ("Collection/Cube/Cube", "name", ""), ("Collection/Cube/Cube", "arrow", ""),
        ("Collection/Cube/Cube/Material", "name", ""), ("Collection/Camera", "name", "ctrl shift"),
        ("Scene Collection", "name", ""), ("Collection/Cube", "icon", ""), ("Collection/Light", "icon", "ctrl"),
        ("Collection/Light", "right", ""), ("Collection/Camera", "columns", ""), ("Collection", "arrow", "shift"),
        ("Collection/Camera/Camera", "name", ""), ("Collection", "arrow", "shift"), ("Collection", "arrow", ""),
        ("Collection/Light", "name", ""), ("", "below", "ctrl"), ("Collection/Camera", "name", "shift"),
        ("Collection/Cube", "name", "ctrl"), ("Collection/Cube", "name", "ctrl"),
    ]),
    ("tests/data/v503_scene.blend", [
        ("Collection/Sphere", "name", ""), ("Collection/Light", "name", "shift"), ("Extra", "name", "ctrl"),
        ("Collection", "arrow", ""), ("Extra/Monkey", "name", "shift"), ("CubeTwin", "name", "ctrl"),
        ("Extra", "name", ""), ("CubeTwin", "name", "ctrl shift"), ("Collection", "name", "ctrl"),
        ("Scene Collection", "name", "shift"), ("", "below", ""), ("Extra/Monkey", "name", "ctrl"),
        ("Extra/Monkey", "name", "ctrl"), ("CubeTwin", "right", ""), ("Extra", "arrow", ""),
        ("CubeTwin", "name", "shift"), ("Collection", "arrow", ""), ("Collection/Cube", "name", "ctrl"),
        ("Collection/NgonDisc", "icon", ""),
    ]),
    ("tests/data/v503_depsgraph.blend", [
        ("A/B/C/InC.0", "name", ""), ("A/B/InB.0", "name", "shift"), ("A/B/C/InTwo", "name", "ctrl"),
        ("A/B", "name", ""), ("A/B/C/InTwo", "name", "ctrl shift"), ("A/B/C/InC.child", "name", "ctrl"),
        ("A/B/C", "arrow", ""), ("A/B/InB.1", "name", "shift"), ("A/NoRender", "name", "ctrl"),
        ("A", "name", "ctrl"), ("A/B/C", "arrow", "shift"), ("A/B/C/InC.0", "name", "ctrl"),
        ("Scene Collection", "name", "ctrl"), ("A/B/C/InC.child", "icon", "shift"), ("A/B/C/InC.child", "icon", ""),
        ("A/B", "arrow", ""), ("A/NoRender", "name", "shift"),
    ]),
]


class Referee:
    def __init__(self, b):
        self.b = b
        f = b.i.function
        self.d = Dna("SpaceOutliner", "TreeStoreElem", "wmWindowManager", "wmWindow", "View2D", "ARegion")
        self.build = f("ed::outliner::outliner_build_tree", None, P, P, P, P, P, P)
        self.tvc_init = f("ed::outliner::outliner_viewcontext_init", None, P, P)
        self.sync = f("ed::outliner::outliner_sync_selection", ctypes.c_bool, P, P, P, P)
        self.flag_outliners = f("ED_outliner_select_sync_flag_outliners", None, P)
        self.sync_is_dirty = f("ED_outliner_select_sync_is_dirty", ctypes.c_bool, P)
        self.mode_column = f("ed::outliner::outliner_shows_mode_column", ctypes.c_bool, P)
        self.warning_column = f("ed::outliner::outliner_has_element_warnings", ctypes.c_bool, P)
        self.tot_rect_set = f("ui::view2d_totRect_set", None, P, ctypes.c_int, ctypes.c_int)
        self.scroll_to_active = f("ed::outliner::outliner_scroll_to_active", None, P, P, ctypes.c_short)
        self.tvc = ctypes.create_string_buffer(128)
        self.event = ctypes.create_string_buffer(256)

    def open(self, path):
        b = self.b
        b.load(path)
        b.resize(1920, 1080, 1.0)
        b.refresh()
        self.win = bpy.context.window_manager.windows[0]
        self.area = next(a for a in self.win.screen.areas if a.type == "OUTLINER")
        self.region = next(r for r in self.area.regions if r.type == "WINDOW")
        self.space = self.area.spaces[0].as_pointer()
        # Background mode gives windows no event state; the operators' invoke reads ours. Taken
        # back before Blender frees it (`close`).
        self.eventstate = ctypes.c_uint64.from_address(self.d.get("wmWindow", b.win, "runtime") + WR_EVENTSTATE)
        if self.eventstate.value != 0:
            raise SystemExit("the window has an event state already: WR_EVENTSTATE may be wrong")
        self.eventstate.value = ctypes.addressof(self.event)
        flag = self.d.get("SpaceOutliner", self.space, "flag")
        if flag & SO_SYNC_SELECT == 0:
            raise SystemExit("the Outliner needs Sync Selection")
        if self.d.get("SpaceOutliner", self.space, "outlinevis") != SO_VIEW_LAYER:
            raise SystemExit("not a View Layer Outliner")

    def close(self):
        self.eventstate.value = 0

    def override(self):
        return bpy.context.temp_override(window=self.win, area=self.area, region=self.region)

    # The tree.

    def roots(self):
        return self.b.walk(self.space_runtime() + RT_TREE)

    def space_runtime(self):
        return self.d.get("SpaceOutliner", self.space, "runtime")

    def children(self, te):
        return self.b.walk(te + TE_SUBTREE)

    def store(self, te):
        return ctypes.c_uint64.from_address(te + TE_STORE).value

    def store_flag(self, te):
        return self.d.get("TreeStoreElem", self.store(te), "flag")

    def name(self, te):
        return ctypes.string_at(ctypes.c_uint64.from_address(te + TE_NAME).value).decode("utf-8")

    def lines(self, tes=None, prefix=""):
        """(path, element) of all elements, depth first."""
        out = []
        for te in self.roots() if tes is None else tes:
            path = prefix + self.name(te)
            out.append((path, te))
            out += self.lines(self.children(te), path + "/")
        return out

    def draw(self):
        """`draw_outliner` with a rebuild, up to drawing, and the places of the lines."""
        b, win = self.b, self.win
        with self.override():
            self.build(bpy.data.as_pointer(), win.workspace.as_pointer(), win.scene.as_pointer(),
                       win.view_layer.as_pointer(), self.space, self.region.as_pointer())
            if self.sync_is_dirty(b.c):
                self.flag_outliners(b.c)
            if self.d.get("SpaceOutliner", self.space, "flag") & SO_SYNC_SELECT:
                self.tvc_init(b.c, ctypes.addressof(self.tvc))
                idcode = ctypes.c_short(0)
                new_active = self.sync(b.c, ctypes.addressof(self.tvc), self.space, ctypes.addressof(idcode))
                if new_active and self.d.get("SpaceOutliner", self.space, "flag") & SO_SCROLL_TO_ACTIVE:
                    self.scroll_to_active(self.space, self.region.as_pointer(), idcode.value)
        self.place()
        self.end_draw()

    def end_draw(self):
        """The end of `draw_outliner` (`outliner_update_viewable_area`): the view takes the tree's size, which
        moves one that was never drawn. The names end where only drawing knows; all of them fit into the region,
        so the width isn't looked at."""
        if self.region.width < 16 * UNIT:
            raise SystemExit("the region is so narrow that the width of the tree matters")
        v2d = self.region.as_pointer() + self.d.members["ARegion"]["v2d"][0]
        tree = self.d.get("View2D", v2d, "tot")[3] - (self.starty + UNIT + OL_Y_OFFSET)
        self.tot_rect_set(v2d, 10 * UNIT, int(tree) + int(0.45 * UNIT + 2.0) + OL_Y_OFFSET)
        self.place()

    def place(self):
        """The places `outliner_draw_tree` gives the lines (`outliner_draw_tree_element`)."""
        v2d = self.region.as_pointer() + self.d.members["ARegion"]["v2d"][0]
        tot, cur = self.d.get("View2D", v2d, "tot"), self.d.get("View2D", v2d, "cur")
        flt = self.d.get("SpaceOutliner", self.space, "filter")
        offset = UNIT if self.mode_column(self.space) else 0
        if flt & SO_FILTER_NO_COLLECTION == 0 and flt & SO_FILTER_NO_VIEW_LAYERS:
            offset -= UNIT
        if self.warning_column(self.space):
            offset += UNIT
        self.starty = int(tot[3]) - UNIT - OL_Y_OFFSET
        self.shown = []
        for te in self.roots():
            self.place_element(te, offset, cur)

    def place_element(self, te, startx, cur):
        ctypes.c_int.from_address(te + TE_XS).value = startx
        ctypes.c_int.from_address(te + TE_YS).value = self.starty
        ctypes.c_short.from_address(te + TE_XEND).value = startx
        if self.starty + 2 * UNIT >= cur[2] and self.starty <= cur[3]:
            self.shown.append(te)
        if self.store_flag(te) & TSE_CLOSED == 0:
            self.starty -= UNIT
            for c in self.children(te):
                self.place_element(c, startx + UNIT, cur)
        else:
            for _, c in self.lines(self.children(te)):
                for at, kind in ((TE_XS, ctypes.c_int), (TE_YS, ctypes.c_int), (TE_XEND, ctypes.c_short)):
                    kind.from_address(c + at).value = 0
            self.starty -= UNIT

    # A click.

    def where(self, path, part):
        """The place of the window for a part of a line."""
        r = self.region
        v2d = r.as_pointer() + self.d.members["ARegion"]["v2d"][0]
        cur = self.d.get("View2D", v2d, "cur")
        if part == "below":
            last = min(ctypes.c_int.from_address(te + TE_YS).value for te in self.shown)
            vx, vy = 60, last - UNIT // 2
        else:
            te = dict(self.lines())[path if path.startswith("Scene Collection") else "Scene Collection/" + path]
            if te not in self.shown:
                raise SystemExit(f"{path} is not shown")
            xs, ys = ctypes.c_int.from_address(te + TE_XS).value, ctypes.c_int.from_address(te + TE_YS).value
            vy = ys + UNIT // 2
            vx = {"arrow": xs + UNIT // 2, "icon": xs + UNIT + UNIT // 2, "name": xs + 2 * UNIT + 8,
                  "right": xs + 9 * UNIT, "columns": cur[1] - UNIT // 2}[part]
        xy = [r.x + int(round(vx - cur[0])), r.y + int(round(vy - cur[2]))]
        if not (r.x <= xy[0] < r.x + r.width and r.y <= xy[1] < r.y + r.height):
            raise SystemExit(f"{path} {part} is outside the region")
        return xy

    def call(self, op, xy, **props):
        ctypes.c_int16.from_address(ctypes.addressof(self.event) + EV_TYPE).value = LEFTMOUSE
        ctypes.c_int16.from_address(ctypes.addressof(self.event) + EV_VAL).value = KM_CLICK
        ctypes.c_int.from_address(ctypes.addressof(self.event) + EV_XY).value = xy[0]
        ctypes.c_int.from_address(ctypes.addressof(self.event) + EV_XY + 4).value = xy[1]
        with self.override():
            return sorted(getattr(bpy.ops.outliner, op)("INVOKE_DEFAULT", **props))

    def click(self, xy, mods):
        ctrl, shift = "ctrl" in mods, "shift" in mods
        ret = {"item_activate": self.call("item_activate", xy, extend=ctrl, extend_range=shift, deselect_all=True)}
        # The key map's `outliner.item_openclose` takes what is passed on, without ctrl.
        if "PASS_THROUGH" in ret["item_activate"] and not ctrl:
            self.place()
            ret["item_openclose"] = self.call("item_openclose", xy, all=shift)
        return ret

    def state(self):
        vl = self.win.view_layer
        marks = [[p, (self.store_flag(te) & TSE_SELECTED != 0) + 2 * (self.store_flag(te) & TSE_ACTIVE != 0)]
                 for p, te in self.lines()]
        return {"selected": sorted(o.name for o in vl.objects if o.select_get(view_layer=vl)),
                "active": vl.objects.active.name if vl.objects.active else None,
                "collection": vl.active_layer_collection.name, "marks": [m for m in marks if m[1]],
                "cur": [round(x, 3) for x in self.d.get("View2D", self.region.as_pointer() + self.d.members["ARegion"]["v2d"][0], "cur")]}


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    b = Blender()
    ref = Referee(b)
    files = []
    for path, clicks in FILES:
        ref.open(os.path.join(HERE, "..", path))
        ref.draw()
        if "--list" in args:
            for p, te in ref.lines():
                print("LINE", p, ctypes.c_int.from_address(te + TE_XS).value, ctypes.c_int.from_address(te + TE_YS).value,
                      ref.store_flag(te), te in ref.shown)
            ref.close()
            continue
        steps = [{"state": ref.state()}]
        lines = [p for p, _ in ref.lines()]
        try:
            for line, part, mods in clicks:
                ref.draw()
                xy = ref.where(line, part)
                ret = ref.click(xy, mods)
                steps.append({"line": line, "part": part, "mods": mods, "xy": xy, "ret": ret, "state": ref.state()})
        finally:
            ref.close()
        files.append({"file": path, "lines": lines, "steps": steps})
    if "--list" in args:
        return
    with open(args[0], "w", encoding="utf-8", newline="\n") as f:
        json.dump({"blender": bpy.app.version_string, "window": [1920, 1080, 1.0], "files": files}, f, indent=0)
        f.write("\n")


if __name__ == "__main__":
    main()
