# SPDX-FileCopyrightText: 2026 RustBlender authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
r"""Blender's own layout of its window: where every area and region goes, and what is under a point.

Run inside a headless Blender 5.3.1 (Windows, with its blender.pdb):

    blender -b --factory-startup -noaudio --python-exit-code 1 --python tools/dump_screens.py -- \
        OUT.jsonl [--walks N] [--steps N] [--seed N] [--sizes] [FILE.blend ...]

Every line of the output is one run: a file (none: the factory start-up, which is not quite what
assets/startup.blend is: saving a file resets the views of headers), steps, and after each
step the layout Blender's own functions make (tools/blender_internals.py calls them; no window is
opened). `--sizes` lays out every workspace of each file at several window sizes and interface
scales; `--walks N` runs N random sequences of splits, joins, swaps, drags, full-screen toggles and
so on per file. The Rust test `crates/editors/tests/blender_screens.rs` runs the same steps and
compares.
"""

import ctypes
import json
import os
import random
import sys
from ctypes import c_bool, c_float, c_int, c_void_p as P

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from blender_internals import Dna, Internals  # noqa: E402

C_INT2 = c_int * 2
WINDOW, HEADER = 0, 1
HUD, XR, QSPLIT = 8, 13, 8
NORMAL, MAXIMIZED, FULL = 0, 1, 2
# Editors with a kind of view for which Blender needs nothing but itself.
SPACES = [1, 2, 3, 4, 6, 7, 8, 9, 12, 13, 16, 18, 20, 23]
SIZES = [(1920, 1080, 1.0), (1280, 720, 1.0), (2560, 1600, 1.5), (3840, 2160, 2.0), (1024, 600, 1.25), (640, 400, 1.0)]


class Blender:
    def __init__(self):
        i = self.i = Internals()
        self.d = Dna("View2D", "wmWindow", "WorkSpaceInstanceHook", "WorkSpace", "WorkSpaceLayout", "bScreen", "ScrArea", "ScrVert",
                     "ScrEdge", "ARegion", "View2D", "ScrGlobalAreaData", "UserDef")
        f = i.function
        self.global_refresh = f("ED_screen_global_areas_refresh", None, P)
        self.vertices_scale = f("screen_geom_vertices_scale", None, P, P)
        self.types_init = f("ED_area_and_region_types_init", None, P)
        self.area_init = f("ED_area_init", None, P, P, P)
        self.ctx_window = f("CTX_wm_window_set", None, P, P)
        self.ctx_area = f("CTX_wm_area_set", None, P, P)
        self.area_split = f("area_split", P, P, P, P, c_int, c_float)
        self.area_join = f("screen_area_join", c_int, P, P, P, P, P)
        self.area_close = f("screen_area_close", c_bool, P, P, P, P, P)
        self.clean = [f(n, None, P) for n in ("BKE_screen_remove_double_scredges", "BKE_screen_remove_unused_scredges",
                                              "BKE_screen_remove_unused_scrverts")]
        self.swap = f("ED_area_swapspace", None, P, P, P)
        self.newspace = f("ED_area_newspace", None, P, P, c_int, c_bool)
        self.toggle = f("region_toggle_hidden", None, P, P, c_bool)
        self.state_toggle = f("ED_screen_state_toggle", P, P, P, P, c_int)
        self.workspace_change = f("ED_workspace_change", c_bool, P, P, P, P)
        self.find_edge = f("screen_geom_find_active_scredge", P, P, P, c_int, c_int)
        self.can_extend = f("screen_geom_edge_can_extend", c_bool, P, P)
        self.merge = f("screen_geom_edge_aligned_merge", None, P, P)
        self.find_region = f("ED_area_find_region_xy_visual", P, P, c_int, C_INT2)
        self.find_azone = f("ED_area_actionzone_find_xy", P, P, C_INT2)
        self.set_active = f("ED_screen_set_active_region", None, P, P, C_INT2)
        self.u = bpy.context.preferences.as_pointer()

    def load(self, path):
        if path:
            bpy.ops.wm.open_mainfile(filepath=path, load_ui=True)
        else:
            bpy.ops.wm.read_factory_settings()
        self.c = bpy.context.as_pointer()
        self.wm = bpy.context.window_manager.as_pointer()
        self.win = bpy.context.window_manager.windows[0].as_pointer()
        self.ctx_window(self.c, self.win)

    def screen(self):
        hook = self.d.get("wmWindow", self.win, "workspace_hook")
        layout = self.d.get("WorkSpaceInstanceHook", hook, "act_layout")
        return self.d.get("WorkSpaceLayout", layout, "screen")

    def global_map(self):
        return self.win + self.d.members["wmWindow"]["global_areas"][0]

    def walk(self, at):
        """The addresses of a ListBase at `at`."""
        out = []
        item = ctypes.c_uint64.from_address(at).value
        while item:
            out.append(item)
            item = ctypes.c_uint64.from_address(item).value
        return out

    def areas(self):
        """(address, is a bar) in the order of ED_screen_areas_iter."""
        bars = []
        for a in self.walk(self.global_map() + 32):
            g = self.d.get("ScrArea", a, "global")
            if self.d.get("ScrGlobalAreaData", g, "flag") & 1 == 0:
                bars.append((a, True))
        return bars + [(a, False) for a in self.d.list("bScreen", self.screen(), "areabase")]

    def screen_areas(self):
        return self.d.list("bScreen", self.screen(), "areabase")

    def regions(self, area):
        return self.d.list("ScrArea", area, "regionbase")

    # Steps.

    def resize(self, w, h, scale):
        """The window's size, and what WM_window_dpi_set_userdef makes of the interface's scale."""
        self.d.set("wmWindow", self.win, "sizex", w)
        self.d.set("wmWindow", self.win, "sizey", h)
        dpi = int(96.0 * scale * (72.0 / 96.0))
        px = max(1, dpi // 64)
        factor = ctypes.c_float(dpi / 72.0).value
        for member, value in (("ui_scale", scale), ("dpi", dpi), ("pixelsize", float(px)), ("scale_factor", factor),
                              ("inv_scale_factor", 1.0 / factor),
                              ("widget_unit", int(18.0 * factor + 0.5) + 2 * px)):
            self.d.set("UserDef", self.u, member, value)

    def refresh(self):
        """The part of screen_refresh_if_needed that background mode leaves out."""
        self.ctx_window(self.c, self.win)
        for a, _ in self.areas():
            self.types_init(a)
        self.global_refresh(self.win)
        self.vertices_scale(self.win, self.screen())
        for a, _ in self.areas():
            self.area_init(self.c, self.win, a)

    def step(self, s):
        kind, args = s[0], s[1:]
        screen = self.screen()
        areas = self.screen_areas()
        if kind == "size":
            self.resize(*args)
        elif kind == "workspace":
            ws = sorted(bpy.data.workspaces, key=lambda w: w.name)[args[0]].as_pointer()
            # The change of object mode that goes with some workspaces needs more than a screen.
            hook = self.d.get("wmWindow", self.win, "workspace_hook")
            now = self.d.get("WorkSpace", self.d.get("WorkSpaceInstanceHook", hook, "active"), "object_mode")
            mode = self.d.get("WorkSpace", ws, "object_mode")
            self.d.set("WorkSpace", ws, "object_mode", now)
            self.workspace_change(ws, self.c, self.wm, self.win)
            self.d.set("WorkSpace", ws, "object_mode", mode)
        elif kind == "split":
            self.area_split(self.win, screen, areas[args[0]], ord(args[1]), args[2])
        elif kind == "join":
            self.area_join(self.c, None, screen, areas[args[0]], areas[args[1]])
            for f in self.clean:
                f(screen)
        elif kind == "close":
            self.area_close(self.c, None, screen, areas[args[0]], None)
        elif kind == "swap":
            self.swap(self.c, areas[args[0]], areas[args[1]])
        elif kind == "type":
            # -1: the kind of view the editor had last.
            self.d.set("ScrArea", areas[args[0]], "butspacetype_subtype", -1)
            self.newspace(self.c, areas[args[0]], args[1], False)
        elif kind == "toggle":
            self.ctx_area(self.c, areas[args[0]])
            self.toggle(self.c, self.regions(areas[args[0]])[args[1]], False)
        elif kind == "flip":
            r = self.regions(areas[args[0]])[args[1]]
            side = self.d.get("ARegion", r, "alignment")
            self.d.set("ARegion", r, "alignment", {1: 2, 2: 1, 3: 4, 4: 3}.get(side, side))
        elif kind == "region_size":
            r = self.regions(areas[args[0]])[args[1]]
            self.d.set("ARegion", r, "sizex", args[2])
            self.d.set("ARegion", r, "sizey", args[3])
        elif kind == "full":
            self.state_toggle(self.c, self.win, areas[args[0]], args[1])
        elif kind == "move":
            bpy.ops.screen.area_move("EXEC_DEFAULT", x=args[0], y=args[1], delta=args[2])
        elif kind == "merge":
            e = self.find_edge(self.win, screen, args[0], args[1])
            if e and self.can_extend(self.win, e):
                self.merge(self.win, e)
        elif kind == "quad":
            w = bpy.context.window_manager.windows[0]
            area = w.screen.areas[args[0]]
            with bpy.context.temp_override(window=w, screen=w.screen, area=area, region=area.regions[args[1]]):
                bpy.ops.screen.region_quadview()
        else:
            raise SystemExit("unknown step " + kind)

    # What came out.

    def state(self, detail):
        d = self.d
        out = {"verts": len(d.list("bScreen", self.screen(), "vertbase")),
               "edges": len(d.list("bScreen", self.screen(), "edgebase")), "areas": []}
        for a, bar in self.areas():
            v1 = d.get("ScrVert", d.get("ScrArea", a, "v1"), "vec")
            v3 = d.get("ScrVert", d.get("ScrArea", a, "v3"), "vec")
            regions = []
            for r in self.regions(a):
                row = [d.get("ARegion", r, k) for k in ("regiontype", "alignment", "flag", "sizex", "sizey", "overlap")]
                regions.append(row + list(d.get("ARegion", r, "winrct")))
            area = {"a": [int(bar), d.get("ScrArea", a, "spacetype"), *v1, *v3, *d.get("ScrArea", a, "totrct")],
                    "r": regions}
            if detail:
                area["v"] = [self.view(r) for r in self.regions(a)]
                area["z"] = self.zones(a)
            out["areas"].append(area)
        return out

    def view(self, region):
        v = region + self.d.members["ARegion"]["v2d"][0]
        get = lambda m: self.d.get("View2D", v, m)
        r3 = lambda t: [round(x, 3) for x in t]
        return [get("scroll"), get("flag"), *get("vert"), *get("hor"), *r3(get("tot")), *r3(get("cur"))]

    def zones(self, area):
        """AZone (BKE_screen.hh): next, prev, region, type, edge or direction, x1 y1 x2 y2, rect."""
        regions = self.regions(area)
        out = []
        for z in self.d.list("ScrArea", area, "actionzones"):
            region = ctypes.c_uint64.from_address(z + 16).value
            kind, edge = (ctypes.c_int * 2).from_address(z + 24)
            at = regions.index(region) if region in regions else -1
            out.append([kind, at, edge if kind in (2, 5) else 0] + list((ctypes.c_short * 4).from_address(z + 32)))
        return out

    def under(self, xy):
        """[area, region, edge, action zone, active region] at a point; -1 for none. Edges of the
        window's bars count from 1000."""
        d = self.d
        areas = self.areas()
        p = C_INT2(*xy)
        hit = -1
        for n, (a, _) in enumerate(areas):
            x0, x1, y0, y1 = d.get("ScrArea", a, "totrct")
            if x0 <= xy[0] <= x1 and y0 <= xy[1] <= y1:
                hit = n
                break
        region = zone = -1
        if hit >= 0:
            a = areas[hit][0]
            r = self.find_region(a, -1, p)
            region = self.regions(a).index(r) if r else -1
            z = self.find_azone(a, p)
            zone = d.list("ScrArea", a, "actionzones").index(z) if z else -1
        e = self.find_edge(self.win, self.screen(), *xy)
        edges = d.list("bScreen", self.screen(), "edgebase")
        bars = self.walk(self.global_map() + 16)
        edge = -1 if not e else edges.index(e) if e in edges else 1000 + bars.index(e)
        return [hit, region, edge, zone]


def points(b, rng, n):
    w, h = (b.d.get("wmWindow", b.win, m) for m in ("sizex", "sizey"))
    out = []
    while len(out) < n:
        a = rng.choice(b.areas())[0]
        x0, x1, y0, y1 = b.d.get("ScrArea", a, "totrct")
        kind = rng.random()
        if kind < 0.4:
            xy = [rng.randint(0, w - 1), rng.randint(0, h - 1)]
        elif kind < 0.7:
            # Near an area's border, where edges and corners are.
            xy = [rng.choice((x0, x1)) + rng.randint(-8, 8), rng.randint(min(y0, y1), max(y0, y1))]
        else:
            rs = b.regions(a)
            x0, x1, y0, y1 = b.d.get("ARegion", rng.choice(rs), "winrct")
            xy = [rng.choice((x0, x1)) + rng.randint(-9, 9), rng.choice((y0, y1)) + rng.randint(-9, 9)]
        out.append(xy)
    return [xy + b.under(xy) for xy in out]


def random_step(b, rng):
    d = b.d
    screen = b.screen()
    areas = b.screen_areas()
    n = len(areas)
    state = d.get("bScreen", screen, "state")
    if state != NORMAL:
        # Only the way back, or what works on an area alone.
        kind = rng.choice(["full", "full", "toggle", "size", "type"])
    else:
        kind = rng.choice(["split"] * 4 + ["join"] * 2 + ["close", "swap", "toggle", "toggle", "flip", "region_size",
                          "full", "move", "move", "move", "merge", "quad", "type", "type", "size", "workspace"])
    a = rng.randrange(n)
    regions = b.regions(areas[a])
    if kind == "split":
        return ["split", a, rng.choice("hv"), round(rng.uniform(0.02, 0.98), 3)]
    if kind in ("join", "swap") and n > 1:
        other = rng.choice([i for i in range(n) if i != a])
        return [kind, a, other]
    if kind == "close" and n > 1:
        return ["close", a]
    if kind in ("toggle", "flip", "region_size"):
        usable = [i for i, r in enumerate(regions)
                  if d.get("ARegion", r, "alignment") & 15 in (1, 2, 3, 4) and d.get("ARegion", r, "regiontype") != HUD]
        if not usable:
            return None
        r = rng.choice(usable)
        if kind == "region_size":
            return ["region_size", a, r, rng.choice([0, 20, 60, 160, 300, 700]), rng.choice([0, 30, 100, 260])]
        return [kind, a, r]
    if kind == "full":
        return ["full", a, state or rng.choice([MAXIMIZED, FULL])]
    if kind in ("move", "merge"):
        x0, x1, y0, y1 = d.get("ScrArea", areas[a], "totrct")
        if rng.random() < 0.5:
            xy = [rng.choice((x0 - 2, x1 + 2)), (y0 + y1) // 2]
        else:
            xy = [(x0 + x1) // 2, rng.choice((y0 - 2, y1 + 2))]
        return ["merge", *xy] if kind == "merge" else ["move", *xy, rng.randint(-400, 400)]
    if kind == "quad":
        if d.get("ScrArea", areas[a], "spacetype") != 1:
            return None
        return ["quad", a, len(regions) - 1]
    if kind == "type":
        return ["type", a, rng.choice(SPACES)]
    if kind == "size":
        return ["size", *rng.choice(SIZES)]
    if kind == "workspace":
        return ["workspace", rng.randrange(len(bpy.data.workspaces))]
    return None


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    out_path, opts, files = argv[0], {"walks": 0, "steps": 25, "seed": 1}, []
    sizes = False
    it = iter(argv[1:])
    for a in it:
        if a == "--sizes":
            sizes = True
        elif a.startswith("--"):
            opts[a[2:]] = int(next(it))
        else:
            files.append(os.path.abspath(a))
    b = Blender()
    with open(out_path, "w", encoding="utf-8", newline="\n") as out:
        def run(path, steps, rng, detail):
            """`steps` yields the next step, or None to stop."""
            b.load(path)
            log = []
            for s in steps:
                b.step(s)
                b.refresh()
                entry = {"do": s, **b.state(detail)}
                if detail:
                    entry["points"] = points(b, rng, 40)
                log.append(entry)
            name = os.path.basename(path) if path else ""
            out.write(json.dumps({"file": name, "steps": log}, separators=(",", ":")) + "\n")
            out.flush()
            print("run", name or "factory", len(log), flush=True)

        for path in files or [None]:
            rng = random.Random(opts["seed"])
            if sizes:
                b.load(path)
                for n in range(len(bpy.data.workspaces)):
                    run(path, [["size", *SIZES[0]], ["workspace", n]], rng, False)
                for size in SIZES:
                    run(path, [["size", *size]], rng, size in SIZES[:2] or size[2] == 1.5)
            for walk in range(opts["walks"]):
                rng = random.Random(opts["seed"] * 1000 + walk)

                def steps():
                    yield ["size", *rng.choice(SIZES[:4])]
                    done = 0
                    while done < opts["steps"]:
                        s = random_step(b, rng)
                        if s is not None:
                            print("  ", s, flush=True)
                            yield s
                            done += 1

                run(path, steps(), rng, False)


if __name__ == "__main__":
    main()
