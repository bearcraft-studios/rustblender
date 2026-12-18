# SPDX-FileCopyrightText: 2026 BlenderCraft authors
#
# SPDX-License-Identifier: GPL-3.0-or-later
"""Round trips judged by the original: Blender's file -> BlenderCraft -> Blender.

    python round_trip.py --blender BLENDER_EXE --ours BLENDERCRAFT_EXE --work DIR FILE...
                         [--modes asis,plain,upgrade] [--batch 40] [--list FILES.txt]

For every file, BlenderCraft writes it again (`blendercraft save`):
  asis     as it was (same form; compressed when the file was),
  plain    uncompressed,
  upgrade  every struct in the current DNA, the ported versioning steps applied, with the
           current version numbers (`--upgrade`); upgrade-raw: the same without the steps.
Then Blender opens the original and each of our files in the background and dumps what it read
(tools/blend_digest.py). The result is the number of checks that differ from the original's
read: the parity count, which only goes down. Floats compare exactly for asis/plain and within
a relative 1e-5 for upgrade (versioning computes them).

Blender runs one process per batch of files; when a process dies, the files it left undone are
run one per process, so a file that crashes Blender is found and counted. The original is read
from a copy in the same folder as ours, so paths relative to the file resolve alike.
"""

import argparse
import json
import math
import os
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


def digest(blender, jobs, out_dir, work, batch):
    """Runs blend_digest.py over (key, path) jobs; returns {key: result or None}."""
    env = blender_env(work)
    script = os.path.join(HERE, "blend_digest.py")

    def go(chunk, timeout):
        fd, listing = tempfile.mkstemp(suffix=".txt", dir=work)
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            for key, path in chunk:
                f.write("%s\t%s\n" % (key, path))
        code, log = run([blender, "-b", "--factory-startup", "-noaudio", "--python-exit-code", "1",
                         "--python", script, "--", out_dir, listing], timeout, env)
        os.remove(listing)
        return code, log

    pending = [j for j in jobs if not os.path.exists(os.path.join(out_dir, j[0] + ".json"))]
    for i in range(0, len(pending), batch):
        go(pending[i:i + batch], 60 * 30)
    left = [j for j in jobs if not os.path.exists(os.path.join(out_dir, j[0] + ".json"))]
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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--blender", required=True)
    ap.add_argument("--ours", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--modes", default="asis,plain,upgrade")
    ap.add_argument("--batch", type=int, default=40)
    ap.add_argument("--list", help="a text file with one input path per line")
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
    flags = {"asis": [], "plain": ["--plain"], "upgrade": ["--upgrade"],
             "upgrade-raw": ["--upgrade", "--no-versioning"]}
    for i, path in enumerate(files):
        key = "%05d_%s" % (i, os.path.splitext(os.path.basename(path))[0])
        # The original is read from a copy beside our files, so paths relative to the file
        # (images, libraries, caches: `//...`) resolve the same way for both.
        orig_copy = os.path.join(out_dir, key + ".orig.blend")
        if not os.path.exists(orig_copy):
            shutil.copyfile(path, orig_copy)
        jobs.append((key + ".orig", orig_copy))
        for m in modes:
            target = os.path.join(out_dir, "%s.%s.blend" % (key, m))
            if not os.path.exists(target):
                code, log = run([a.ours, "save", path, target] + flags[m], 600)
                if code != 0:
                    ours_failed["%s.%s" % (key, m)] = log.strip().splitlines()[-1:] if log.strip() else "?"
                    continue
            jobs.append(("%s.%s" % (key, m), target))
    t_ours = time.time() - t0

    results = digest(a.blender, jobs, dig_dir, a.work, a.batch)
    t_all = time.time() - t0

    summary = {"files": len(files), "modes": {}, "ours_failed": ours_failed, "seconds_ours": round(t_ours, 1),
               "seconds_total": round(t_all, 1)}
    per_file = {}
    for m in modes:
        tol = 1e-5 if m.startswith("upgrade") else 0.0
        s = {"compared": 0, "identical": 0, "differing_files": 0, "differing_checks": 0, "checks": 0,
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
                continue
            d = diff(orig["checks"], mine["checks"], tol)
            s["compared"] += 1
            s["checks"] += len(orig["checks"])
            if d:
                s["differing_files"] += 1
                s["differing_checks"] += len(d)
                per_file.setdefault(path, {})[m] = {"differing": len(d), "first": d[:20]}
            else:
                s["identical"] += 1
        summary["modes"][m] = s
    with open(os.path.join(a.work, "summary.json"), "w", encoding="utf-8") as f:
        json.dump({"summary": summary, "files": per_file}, f, indent=1, sort_keys=True)
    print(json.dumps(summary, indent=1, sort_keys=True))
    for m in modes:
        s = summary["modes"][m]
        print("%-8s %d compared: %d identical, %d differ (%d of %d checks); ours failed %d; Blender failed ours %d; "
              "Blender refused the original %d" % (m, s["compared"], s["identical"], s["differing_files"],
                                                  s["differing_checks"], s["checks"], s["ours_failed"],
                                                  s["blender_failed_ours"], s["blender_refused_original"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
