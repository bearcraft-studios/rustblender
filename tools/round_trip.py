# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Round trips judged by the original: Blender's file -> BlenderCraft -> Blender.

    python round_trip.py --blender BLENDER_EXE --ours BLENDERCRAFT_EXE --work DIR FILE...
                         [--modes asis,plain,upgrade] [--batch 40] [--list FILES.txt]
                         [--originals CACHE_DIR] [--eval] [--resaved]

For every file, BlenderCraft writes it again (`blendercraft save`):
  asis     as it was (same form; compressed when the file was),
  plain    uncompressed,
  upgrade  every struct in the current DNA, the ported versioning steps applied, with the
           current version numbers (`--upgrade`); upgrade-raw: the same without the steps.
Then Blender opens the original and each of our files in the background and dumps what it read
(tools/blend_digest.py). The result is the number of checks that differ from the original's
read: the parity count, which only goes down. Floats compare exactly for asis/plain and within
a relative 1e-5 for upgrade (versioning computes them).

With --eval the evaluated objects (final meshes' counts, position and normal sums) are compared
too. The differences are counted by file, by theme (a file named vNNN_THEME) and version, and by
struct (the RNA type holding the property, and the property); WORK/parity.json has the tables and
WORK/diffs/ every differing check of every file. --originals keeps what Blender read from the
originals between runs (keyed by the file's and the digest script's contents), so a second run
only reads our files.

With --resaved Blender also saves a copy of each original itself and reads that: some things are only
made when a file is read or only while it is versioned in memory, so a file that Blender upgraded and
saved differs from the original too. Checks where ours equals that are counted apart ("as after
Blender's own save"), not as differing.

Blender runs one process per batch of files; when a process dies, the files it left undone are
run one per process, so a file that crashes Blender is found and counted. The original is read
from a copy in the same folder as ours, so paths relative to the file resolve alike.
"""

import argparse
import collections
import hashlib
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
BELOW_NORMAL = 0x00004000


def run(cmd, timeout, env=None):
    flags = BELOW_NORMAL if os.name == "nt" else 0
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, env=env, creationflags=flags,
                           encoding="utf-8", errors="replace")
        return p.returncode, p.stdout + p.stderr
    except subprocess.TimeoutExpired:
        return -1, "timeout"


def blender_env(work):
    env = dict(os.environ)
    user = os.path.join(work, "blender-user")
    for var, sub in (("BLENDER_USER_RESOURCES", ""), ("BLENDER_USER_CONFIG", "config"),
                     ("BLENDER_USER_SCRIPTS", "scripts"), ("BLENDER_USER_DATAFILES", "datafiles"),
                     ("BLENDER_USER_EXTENSIONS", "extensions")):
        env[var] = os.path.join(user, sub)
    return env


def digest(blender, jobs, out_dir, work, batch, evaluate=False):
    """Runs blend_digest.py over (key, path) jobs; returns {key: result or None}."""
    env = blender_env(work)
    script = os.path.join(HERE, "blend_digest.py")

    def go(chunk, timeout):
        fd, listing = tempfile.mkstemp(suffix=".txt", dir=work)
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            for key, path in chunk:
                f.write("%s\t%s\n" % (key, path))
        code, log = run([blender, "-b", "--factory-startup", "-noaudio", "--python-exit-code", "1",
                         "--python", script, "--", out_dir, listing] + (["eval"] if evaluate else []), timeout, env)
        os.remove(listing)
        return code, log

    pending = [j for j in jobs if not os.path.exists(os.path.join(out_dir, j[0] + ".json"))]
    for i in range(0, len(pending), batch):
        go(pending[i:i + batch], 60 * 30)
    left = [j for j in jobs if not os.path.exists(os.path.join(out_dir, j[0] + ".json"))]
    if evaluate:
        # A file can damage the memory of the Blender that opens the next one: each whose evaluation
        # crashed is judged again alone.
        for job in jobs:
            target = os.path.join(out_dir, job[0])
            if os.path.exists(target + ".json") and not os.path.exists(target + ".eval.json"):
                with open(target + ".json", encoding="utf-8") as f:
                    ok = json.load(f).get("ok")
                if ok:
                    os.remove(target + ".json")
                    left.append(job)
    crashes = {}
    for job in left:
        code, log = go([job], 600)
        if not os.path.exists(os.path.join(out_dir, job[0] + ".json")):
            crashes[job[0]] = "exit %s: %s" % (code, log.strip().splitlines()[-1:] if log.strip() else "")
    results = {}
    for key, _ in jobs:
        p = os.path.join(out_dir, key + ".json")
        if os.path.exists(p):
            with open(p, encoding="utf-8") as f:
                results[key] = json.load(f)
            p = os.path.join(out_dir, key + ".eval.json")
            if os.path.exists(p):
                with open(p, encoding="utf-8") as f:
                    results[key]["checks"].update(json.load(f)["checks"])
            elif evaluate and results[key].get("ok"):
                results[key]["checks"]["<evaluated>"] = "Blender crashed"
        else:
            results[key] = {"ok": False, "error": "Blender crashed: " + crashes.get(key, "?"), "checks": {}}
    return results


def close(a, b, tol):
    if a == b:
        return True
    if tol and isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return math.isclose(float(a), float(b), rel_tol=tol, abs_tol=tol)
    if tol and isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return all(close(x, y, tol) for x, y in zip(a, b))
    return False


def diff(orig, ours, tol):
    """Checks that differ: values not equal, or present in one only."""
    out = []
    for k in sorted(set(orig) | set(ours)):
        if k not in ours:
            out.append((k, "missing"))
        elif k not in orig:
            out.append((k, "extra"))
        elif not close(orig[k], ours[k], tol):
            out.append((k, "differs"))
    return out


def as_resaved(differing, resaved, ours, tol):
    """The differing checks where ours is not what Blender reads after saving the file itself."""
    absent = object()

    def same(k):
        a, b = resaved.get(k, absent), ours.get(k, absent)
        return a is b if absent in (a, b) else close(a, b, tol)
    return [(k, how) for k, how in differing if not same(k)]


def struct_of(structs, check):
    """The RNA type and property behind a check: the longest walked path that starts it."""
    path = check
    while path:
        if path in structs:
            rest = check[len(path):]
            m = re.match(r"\.?([A-Za-z_0-9<>]+|\[)", rest)
            return structs[path], ("custom property" if m and m.group(1) == "[" else m.group(1) if m else "")
        cut = max(path.rfind("."), path.rfind("["))
        if cut <= 0:
            break
        path = path[:cut]
    return check.split("[")[0], ""


def theme_of(path):
    """(version, theme) of a test file named vNNN_THEME.blend."""
    m = re.match(r"v(\d{3})_(.+)$", os.path.splitext(os.path.basename(path))[0])
    return (m.group(1), m.group(2)) if m else ("?", os.path.splitext(os.path.basename(path))[0])


def sha(path, *more):
    h = hashlib.sha1()
    for p in (path,) + more:
        with open(p, "rb") as f:
            h.update(f.read())
    return h.hexdigest()[:20]


def copy_libraries(path, out_dir):
    """The library files a test file links to sit beside it (vNNN_THEME_lib.blend)."""
    lib = os.path.splitext(path)[0] + "_lib.blend"
    if os.path.exists(lib):
        shutil.copyfile(lib, os.path.join(out_dir, os.path.basename(lib)))


def print_tables(tables):
    for m, t in tables.items():
        versions = sorted({v for row in t["themes"].values() for v in row})
        print("\n%s: differing checks by theme and version" % m)
        print("%-18s" % "theme" + "".join("%9s" % v for v in versions) + "%9s" % "all")
        for theme in sorted(t["themes"]):
            row = t["themes"][theme]
            cells = ["crash" if row.get(v) == -1 else str(row.get(v, "-")) for v in versions]
            print("%-18s" % theme + "".join("%9s" % c for c in cells) + "%9d" % sum(x for x in row.values() if x > 0))
        print("\n%s: by struct (top 40)" % m)
        for name, n in sorted(t["structs"].items(), key=lambda x: -x[1])[:40]:
            print("%9d  %s" % (n, name))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--blender", required=True)
    ap.add_argument("--ours", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--modes", default="asis,plain,upgrade")
    ap.add_argument("--batch", type=int, default=40)
    ap.add_argument("--list", help="a text file with one input path per line")
    ap.add_argument("--originals", help="a folder that keeps Blender's read of the originals between runs")
    ap.add_argument("--eval", action="store_true", help="also compare the evaluated objects")
    ap.add_argument("--resaved", action="store_true", help="allow what Blender's own save changes")
    ap.add_argument("files", nargs="*")
    a = ap.parse_args()
    files = list(a.files)
    if a.list:
        with open(a.list, encoding="utf-8") as f:
            files += [line.strip() for line in f if line.strip()]
    modes = [m for m in a.modes.split(",") if m]
    os.makedirs(a.work, exist_ok=True)
    out_dir = os.path.join(a.work, "ours")
    dig_dir = os.path.join(a.work, "digests")
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs(dig_dir, exist_ok=True)

    t0 = time.time()
    jobs = []
    ours_failed = {}
    kept = {}
    flags = {"asis": [], "plain": ["--plain"], "upgrade": ["--upgrade", "--force"],
             "upgrade-raw": ["--upgrade", "--no-versioning"]}
    for i, path in enumerate(files):
        key = "%05d_%s" % (i, os.path.splitext(os.path.basename(path))[0])
        # The original is read from a copy beside our files, so paths relative to the file
        # (images, libraries, caches: `//...`) resolve the same way for both.
        orig_copy = os.path.join(out_dir, key + ".orig.blend")
        if not os.path.exists(orig_copy):
            shutil.copyfile(path, orig_copy)
        copy_libraries(path, out_dir)
        if a.originals:
            os.makedirs(a.originals, exist_ok=True)
            name = os.path.splitext(os.path.basename(path))[0]
            cached = os.path.join(a.originals, "%s-%s" % (name, sha(path, os.path.join(HERE, "blend_digest.py"))))
            for kind in (".orig", ".resaved") if a.resaved else (".orig",):
                store = cached + (kind if kind == ".resaved" else "")
                for ext in (".json", ".eval.json"):
                    if os.path.exists(store + ext):
                        shutil.copyfile(store + ext, os.path.join(dig_dir, key + kind + ext))
                kept[key + kind] = store
        jobs.append((key + ".orig", orig_copy))
        if a.resaved:
            copy = os.path.join(out_dir, key + ".resaved.blend")
            if not os.path.exists(copy):
                shutil.copyfile(path, copy)
            jobs.append((key + ".resaved", copy))
        for m in modes:
            target = os.path.join(out_dir, "%s.%s.blend" % (key, m))
            if not os.path.exists(target):
                code, log = run([a.ours, "save", path, target] + flags[m], 600)
                if code != 0:
                    ours_failed["%s.%s" % (key, m)] = log.strip().splitlines()[-1:] if log.strip() else "?"
                    continue
            jobs.append(("%s.%s" % (key, m), target))
    t_ours = time.time() - t0

    results = digest(a.blender, jobs, dig_dir, a.work, a.batch, a.eval)
    for key, cached in kept.items():
        for ext in (".json", ".eval.json"):
            made = os.path.join(dig_dir, key + ext)
            if os.path.exists(made) and not os.path.exists(cached + ext):
                shutil.copyfile(made, cached + ext)
    t_all = time.time() - t0

    summary = {"files": len(files), "modes": {}, "ours_failed": ours_failed, "seconds_ours": round(t_ours, 1),
               "seconds_total": round(t_all, 1)}
    per_file = {}
    tables = {}
    diff_dir = os.path.join(a.work, "diffs")
    os.makedirs(diff_dir, exist_ok=True)
    for m in modes:
        t = tables[m] = {"files": {}, "themes": {}, "structs": collections.Counter(),
                         "properties": collections.Counter()}
        tol = 1e-5 if m.startswith("upgrade") else 0.0
        s = {"compared": 0, "identical": 0, "as_resaved": 0, "differing_files": 0, "differing_checks": 0, "checks": 0,
             "ours_failed": 0, "blender_refused_original": 0, "blender_failed_ours": 0}
        for i, path in enumerate(files):
            key = "%05d_%s" % (i, os.path.splitext(os.path.basename(path))[0])
            orig = results.get(key + ".orig")
            mine = results.get("%s.%s" % (key, m))
            if "%s.%s" % (key, m) in ours_failed:
                s["ours_failed"] += 1
                continue
            if not orig or not orig.get("ok"):
                s["blender_refused_original"] += 1
                continue
            if not mine or not mine.get("ok"):
                s["blender_failed_ours"] += 1
                per_file.setdefault(path, {})[m] = {"error": (mine or {}).get("error", "?")}
                version, theme = theme_of(path)
                t["files"][os.path.basename(path)] = -1
                t["themes"].setdefault(theme, {})[version] = -1
                continue
            d = diff(orig["checks"], mine["checks"], tol)
            again = results.get(key + ".resaved")
            if again and again.get("ok") and m.startswith("upgrade"):
                left = as_resaved(d, again["checks"], mine["checks"], tol)
                s["as_resaved"] += len(d) - len(left)
                d = left
            s["compared"] += 1
            s["checks"] += len(orig["checks"])
            version, theme = theme_of(path)
            t["files"][os.path.basename(path)] = len(d)
            t["themes"].setdefault(theme, {})[version] = len(d)
            structs = dict(mine.get("structs", {}), **orig.get("structs", {}))
            with open(os.path.join(diff_dir, "%s.%s.txt" % (os.path.splitext(os.path.basename(path))[0], m)), "w",
                      encoding="utf-8") as f:
                for check, how in d:
                    struct, prop = struct_of(structs, check)
                    t["structs"][struct] += 1
                    t["properties"]["%s.%s" % (struct, prop)] += 1
                    f.write("%s\t%s.%s\t%s\t%s\t%s\n" % (how, struct, prop, check, json.dumps(orig["checks"].get(check)),
                                                          json.dumps(mine["checks"].get(check))))
            if d:
                s["differing_files"] += 1
                s["differing_checks"] += len(d)
                per_file.setdefault(path, {})[m] = {"differing": len(d), "first": d[:20]}
            else:
                s["identical"] += 1
        summary["modes"][m] = s
    with open(os.path.join(a.work, "summary.json"), "w", encoding="utf-8") as f:
        json.dump({"summary": summary, "files": per_file}, f, indent=1, sort_keys=True)
    with open(os.path.join(a.work, "parity.json"), "w", encoding="utf-8") as f:
        json.dump(tables, f, indent=1, sort_keys=True)
    print(json.dumps(summary, indent=1, sort_keys=True))
    print_tables(tables)
    for m in modes:
        s = summary["modes"][m]
        print("%-8s %d compared: %d identical, %d differ (%d of %d checks); ours failed %d; Blender failed ours %d; "
              "Blender refused the original %d; %d more are as after Blender's own save" % (
                  m, s["compared"], s["identical"], s["differing_files"],
                                                  s["differing_checks"], s["checks"], s["ours_failed"],
                  s["blender_failed_ours"], s["blender_refused_original"], s["as_resaved"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
