#!/usr/bin/env python3
"""#274: what keeps the deforming continental crust weak on main, and how much of it a keel
could stiffen (read-only diagnostic on cell dumps).

Usage: potential.py RUNDIR   (a `runs` output directory with seed-S/cells_*.csv)

For every continental cell (cls 0) of the snapshots T_MIN..T_MAX (env, default 200..1000 Myr)
the sheet's relative strength is recomputed from the dump as `Simulation::sheet_strength` does
(continental lid factor 1): s = max(thermal * (1 - 0.75 orogenic) * (1 - 0.5 rifted), 0.05)
* 0.5 * (35 km / h)^2 for h > 35 km; a sample is rigid at s >= (1e28 / 2e31)^(1/6) = 0.2817.
Printed, as means over seeds of per-seed means (% of the continental crust unless stated):
- deforming (strain rate >= 1e-16 1/s), weak (s < 0.2817), and their overlap;
- of the deforming crust: which single term, if removed, would make the sample rigid
  (deficit, thick crust, thermal age, rift fabric; "none alone" needs two or more);
- of the deforming crust: rigid with the plan's keel gain g(deficit, c = 1) on the sheet's
  strength (the upper bound of what any keel can stiffen; plan.md 3.5), that share restricted
  to "quiet" lithosphere (no orogeny for >= QUIET Myr, default 200, and deficit < 0.3: what
  keels formed during the run can plausibly reach), and the part of both already on the #256
  nuclei (craton >= 0.5);
- the same with a uniform continental factor F = 0.75 and 1.0 instead of 0.5, for comparison;
- the exposure to the plateau risk: crust > 50 km that the gain would make rigid.
"""
import csv, glob, math, os, re, sys
import numpy as np

T_MIN = float(os.environ.get("T_MIN", "200")); T_MAX = float(os.environ.get("T_MAX", "1000"))
QUIET = float(os.environ.get("QUIET", "200"))
RIGID = (1e28 / 2e31) ** (1 / 6)

def strength(age, oro, rift, h, factor=0.5, thick=True):
    s = np.maximum(np.minimum(np.sqrt(np.maximum(age, 0) / 100), 1) * (1 - 0.75 * oro) * (1 - 0.5 * rift), 0.05) * factor
    if thick:
        s = s * np.where(h > 35e3, (35e3 / np.maximum(h, 1)) ** 2, 1.0)
    return s

def te(L, h):
    cc = np.minimum(L * 400 / 1330, h); m = np.maximum(L * 700 / 1330 - h, 0)
    return np.cbrt(cc ** 3 + m ** 3)

def gain(oro, c):
    """continental_strength(oro, c, 35 km) / continental_strength(oro, 0, 35 km) (weak_zones.rs)."""
    def cs(c):
        ss = 110e3 + 140e3 * c
        return np.minimum(te(ss - (ss - 60e3) * oro, 35e3) / (110e3 * 700 / 1330), 1)
    return cs(c) / cs(0 * c)

def one(path):
    t = float(re.search(r"cells_(\d+)", path).group(1))
    cols = {k: [] for k in ("strain", "cls", "orogenic", "rifted", "strength_age", "thick", "orogeny", "craton")}
    with open(path) as f:
        for row in csv.DictReader(f):
            for k in cols:
                v = row[k]
                cols[k].append(float(v) if v else -math.inf)
    c = {k: np.array(v) for k, v in cols.items()}
    cont = c["cls"] == 0
    n = max(cont.sum(), 1)
    oro = np.maximum(c["orogenic"], 0); rift = np.maximum(c["rifted"], 0)
    age, h = c["strength_age"], c["thick"]
    s = strength(age, oro, rift, h)
    de = cont & (c["strain"] >= 1e-16)
    nd = max(de.sum(), 1)
    weak = cont & (s < RIGID)
    zero = np.zeros_like(oro)
    fix = {
        "deficit": strength(age, zero, rift, h) >= RIGID,
        "thick": strength(age, oro, rift, h, thick=False) >= RIGID,
        "thermal": strength(np.full_like(age, 1e4), oro, rift, h) >= RIGID,
        "fabric": strength(age, oro, zero, h) >= RIGID,
    }
    any_one = np.zeros_like(de)
    out = {"deforming": 100 * de.sum() / n, "weak": 100 * weak.sum() / n,
           "deforming & weak (% of deforming)": 100 * (de & weak).sum() / nd,
           "weak & deforming (% of weak)": 100 * (de & weak).sum() / max(weak.sum(), 1)}
    for k, m in fix.items():
        out[f"deforming: rigid without {k} (% of deforming)"] = 100 * (de & weak & m).sum() / nd
        any_one |= m
    out["deforming: no single term (% of deforming)"] = 100 * (de & weak & ~any_one).sum() / nd
    quiet = (c["orogeny"] < t - QUIET) & (oro < 0.3)
    out[f"quiet (no orogeny {QUIET:.0f} Myr, deficit < 0.3)"] = 100 * (cont & quiet).sum() / n
    out["deforming & quiet (% of deforming)"] = 100 * (de & quiet).sum() / nd
    nucleus = c["craton"] >= 0.5
    rg = np.minimum(strength(age, oro, rift, h) * gain(oro, np.ones_like(oro)), 1) >= RIGID
    out["deforming: rigid with the gain g(o, c=1) (% of deforming)"] = 100 * (de & weak & rg).sum() / nd
    out["  ... in points of the continental crust"] = 100 * (de & weak & rg).sum() / n
    out["  ... and quiet (% of deforming)"] = 100 * (de & weak & rg & quiet).sum() / nd
    out["  ... and quiet, not on a nucleus (% of deforming)"] = 100 * (de & weak & rg & quiet & ~nucleus).sum() / nd
    out["  ... on a nucleus (% of deforming)"] = 100 * (de & weak & rg & nucleus).sum() / nd
    out["continent > 50 km made rigid by the gain (% of continent)"] = 100 * (cont & weak & rg & (h > 50e3)).sum() / n
    out["weak share of cells with deficit 0.3-0.9"] = 100 * (cont & weak & (oro >= 0.3) & (oro < 0.9)).sum() / max((cont & (oro >= 0.3) & (oro < 0.9)).sum(), 1)
    out["  ... with the gain g(o, c=1)"] = 100 * (cont & ~rg & weak & (oro >= 0.3) & (oro < 0.9)).sum() / max((cont & (oro >= 0.3) & (oro < 0.9)).sum(), 1)
    fresh = c["orogeny"] > t - 50
    out["weak share of cells with an orogeny in the last 50 Myr"] = 100 * (cont & weak & fresh).sum() / max((cont & fresh).sum(), 1)
    out["  ... with the gain g(o, c=1)"+" "] = 100 * (cont & weak & ~rg & fresh).sum() / max((cont & fresh).sum(), 1)
    for F in (0.75, 1.0):
        r = strength(age, oro, rift, h, factor=F) >= RIGID
        out[f"deforming: rigid at factor {F} (% of deforming)"] = 100 * (de & weak & r).sum() / nd
        out[f"deforming: rigid at factor {F} and quiet (% of deforming)"] = 100 * (de & weak & r & quiet).sum() / nd
        out[f"continent > 50 km made rigid at factor {F} (% of continent)"] = 100 * (cont & weak & r & (h > 50e3)).sum() / n
    out["thick > 50 km"] = 100 * (cont & (h > 50e3)).sum() / n
    out["deforming with crust > 46.6 km (% of deforming)"] = 100 * (de & (h > 46.6e3)).sum() / nd
    out["craton tracer >= 0.5"] = 100 * (cont & (c["craton"] >= 0.5)).sum() / n
    out["deforming with craton >= 0.5 (% of deforming)"] = 100 * (de & (c["craton"] >= 0.5)).sum() / nd
    return t, out

def main():
    run = sys.argv[1]
    per_seed = []
    for d in sorted(glob.glob(os.path.join(run, "seed-*"))):
        rows = [one(p) for p in sorted(glob.glob(os.path.join(d, "cells_*.csv")))]
        rows = [o for t, o in rows if T_MIN <= t <= T_MAX]
        if rows:
            per_seed.append({k: np.mean([r[k] for r in rows]) for k in rows[0]})
    print(f"{len(per_seed)} seeds, snapshots {T_MIN:.0f}..{T_MAX:.0f} Myr")
    for k in per_seed[0]:
        v = np.array([p[k] for p in per_seed])
        print(f"{k:62s} {v.mean():6.1f}  (seeds {v.min():.1f}..{v.max():.1f})")

main()
