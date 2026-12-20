#!/usr/bin/env python3
"""#274: census of the keels and keel metrics from cell dumps, with paired comparisons.

Usage: keels.py BASE [VARIANT ...]
Each argument is a `runs` output directory with seed-S/cells_*.csv written with the keel columns
(keel, keel_melt, keel_initial, eff_craton, sheet_strength). BASE is the reference arm (the
passive census P); each VARIANT is compared with it seed by seed (paired: mean difference, its
standard error over seeds, seeds moving the same way). Snapshots T_MIN..T_MAX (env, default
200..1000 Myr) for the metrics; the census table uses every snapshot.

Per continental cell (cls 0) of a snapshot at time t:
- dry base D = thick + keel; steady lithosphere L_ss = clamp(D, 110, 250 km); current
  L = L_ss - (L_ss - 60 km) * orogenic (plan 3.4);
- nucleus: 35 km + keel_initial >= 150 km (the continental residue of the start alone makes a
  keel under normal crust); formed keel: L >= 150 km and not a nucleus (by current L, the
  census gate of plan 9.5); "no keel" otherwise;
- deforming: strain rate >= 1e-16 1/s; weak: sheet_strength < 0.2817 (rigid threshold);
- fresh belt: orogeny in the last 50 Myr; reworked: deficit 0.3-0.9; quiet: no orogeny for
  >= 200 Myr and deficit < 0.3.
"""
import csv
import glob
import math
import os
import re
import sys

import numpy as np

T_MIN = float(os.environ.get("T_MIN", "200"))
T_MAX = float(os.environ.get("T_MAX", "1000"))
RIGID = (1e28 / 2e31) ** (1 / 6)
RHO_M = 3300.0
COLS = ("strain", "cls", "orogenic", "orogeny", "thick", "keel", "keel_melt", "keel_initial",
        "sheet_strength", "eff_craton", "craton")


def load(path):
    cols = {k: [] for k in COLS}
    with open(path) as f:
        for row in csv.DictReader(f):
            for k in COLS:
                v = row.get(k, "")
                cols[k].append(float(v) if v not in ("", None) else -math.inf)
    return {k: np.array(v) for k, v in cols.items()}


def snapshot(path):
    t = float(re.search(r"cells_(\d+)", path).group(1))
    c = load(path)
    cont = c["cls"] == 0
    n = max(cont.sum(), 1)
    oro = np.clip(c["orogenic"], 0, 1)
    dry = np.maximum(c["thick"], 0) + np.maximum(c["keel"], 0)
    lss = np.clip(dry, 110e3, 250e3)
    L = lss - (lss - 60e3) * oro
    nucleus = cont & (35e3 + c["keel_initial"] >= 150e3)
    formed = cont & ~nucleus & (L >= 150e3)
    none = cont & ~nucleus & ~formed
    de = cont & (c["strain"] >= 1e-16)
    weak = cont & (c["sheet_strength"] < RIGID)
    fresh = cont & (c["orogeny"] > t - 50)
    rew = cont & (oro >= 0.3) & (oro < 0.9)
    quiet = cont & (c["orogeny"] < t - 200) & (oro < 0.3)
    since = t - c["orogeny"]
    pct = lambda m: 100.0 * m.sum() / n
    share = lambda a, b: 100.0 * (a & b).sum() / max(b.sum(), 1)
    keeled = cont & (lss >= 150e3)
    melt = c["keel_melt"] / np.maximum(c["keel_melt"] + RHO_M * c["keel"], 1e-9)
    out = {
        # census
        "nucleus (% cont)": pct(nucleus),
        "formed keel, L >= 150 (% cont)": pct(formed),
        "formed keel, L_ss >= 150 (% cont)": pct(cont & ~nucleus & (lss >= 150e3)),
        "L >= 150 all (% cont)": pct(cont & (L >= 150e3)),
        "L >= 200 all (% cont)": pct(cont & (L >= 200e3)),
        "L_ss >= 200 all (% cont)": pct(cont & (lss >= 200e3)),
        "non-nucleus at the cap (% non-nucleus)": share(dry >= 249e3, cont & ~nucleus),
        "mean melt fraction of keels (L_ss>=150)": float(melt[keeled].mean()) if keeled.any() else float("nan"),
        "mean residue under continents (km)": float(c["keel"][cont].mean() / 1e3),
        "mean dry base of continents (km)": float(dry[cont].mean() / 1e3),
        "median Myr since orogeny: formed": float(np.median(np.minimum(since[formed], 1e4))) if formed.any() else float("nan"),
        "median Myr since orogeny: nucleus": float(np.median(np.minimum(since[nucleus], 1e4))) if nucleus.any() else float("nan"),
        "median Myr since orogeny: no keel": float(np.median(np.minimum(since[none], 1e4))) if none.any() else float("nan"),
        # deformation (#230 metric) and its class split (points of the continental crust)
        "c16 (% cont deforming >= 1e-16)": pct(de),
        "c16 on nuclei (points)": pct(de & nucleus),
        "c16 on formed keels (points)": pct(de & formed),
        "c16 without keel (points)": pct(de & none),
        "c16 on deficit 0.3-0.9 (points)": pct(de & rew),
        "c16 of quiet interiors (points)": pct(de & quiet),
        "weak (% cont)": pct(weak),
        "fresh belts: weak (%)": share(weak, fresh),
        "fresh belts: deforming (%)": share(de, fresh),
        "fresh belts on keels: weak (%)": share(weak, fresh & (nucleus | formed)),
        "deficit 0.3-0.9: weak (%)": share(weak, rew),
        "deficit 0.3-0.9: deforming (%)": share(de, rew),
        "deficit 0.3-0.9 on keels: weak (%)": share(weak, rew & (nucleus | formed)),
        "deficit 0.3-0.9 without keel: weak (%)": share(weak, rew & none),
        "crust > 50 km (% cont)": pct(cont & (c["thick"] > 50e3)),
        "mean sheet strength of continents": float(c["sheet_strength"][cont].mean()),
        "mean effective craton of continents": float(c["eff_craton"][cont].mean()),
    }
    return t, out


def seeds(run):
    out = {}
    for d in glob.glob(os.path.join(run, "seed-*")):
        m = re.search(r"seed-(\d+)$", d)
        if m and glob.glob(os.path.join(d, "cells_*.csv")):
            out[int(m.group(1))] = d
    return out


def per_seed(run):
    """{seed: {time: metrics}}"""
    res = {}
    for s, d in sorted(seeds(run).items()):
        res[s] = dict(snapshot(p) for p in sorted(glob.glob(os.path.join(d, "cells_*.csv"))))
    return res


def window_mean(series):
    rows = [o for t, o in series.items() if T_MIN <= t <= T_MAX]
    return {k: float(np.nanmean([r[k] for r in rows])) for k in rows[0]} if rows else None


def census(name, data):
    times = sorted(set(t for s in data.values() for t in s))
    keys = ["nucleus (% cont)", "formed keel, L >= 150 (% cont)", "formed keel, L_ss >= 150 (% cont)",
            "L >= 150 all (% cont)", "L >= 200 all (% cont)", "non-nucleus at the cap (% non-nucleus)",
            "mean melt fraction of keels (L_ss>=150)", "mean residue under continents (km)",
            "median Myr since orogeny: formed"]
    print(f"\n## census {name} ({len(data)} seeds; means over seeds)\n")
    print("| Myr | " + " | ".join(keys) + " |")
    print("|---" * (len(keys) + 1) + "|")
    for t in times:
        vals = []
        for k in keys:
            v = [data[s][t][k] for s in data if t in data[s]]
            vals.append(f"{np.nanmean(v):.3g}")
        print(f"| {t:.0f} | " + " | ".join(vals) + " |")
    # gate (plan 9.5), at the last common time
    last = max(t for t in times if all(t in data[s] for s in data))
    formed = np.array([data[s][last]["formed keel, L >= 150 (% cont)"] for s in data])
    peak = np.array([max(data[s][t]["formed keel, L >= 150 (% cont)"] for t in data[s]) for s in data])
    cap = np.array([data[s][last]["non-nucleus at the cap (% non-nucleus)"] for s in data])
    print(f"\ngate at {last:.0f} Myr: formed keels by L {formed.mean():.1f}% (seeds {formed.min():.1f}..{formed.max():.1f}; band 10-80) | "
          f"non-nucleus at cap {cap.mean():.2f}% (<= 5) | formed/maximum {formed.mean() / max(peak.mean(), 1e-9):.2f} (>= 0.5)")


def compare(base, variants):
    b = {s: window_mean(v) for s, v in base.items()}
    b = {s: v for s, v in b.items() if v}
    print(f"\n## metrics, {T_MIN:.0f}-{T_MAX:.0f} Myr (means over seeds of per-seed means; paired differences to the first)\n")
    names = [n for n, _ in variants]
    print("| metric | base | " + " | ".join(f"{n} | Δ ± se (n/N)" for n in names) + " |")
    print("|---|---|" + "---|---|" * len(names))
    vs = [{s: window_mean(v) for s, v in data.items()} for _, data in variants]
    for k in next(iter(b.values())):
        row = [f"{np.nanmean([b[s][k] for s in b]):.3g}"]
        for v in vs:
            common = [s for s in b if v.get(s)]
            d = np.array([v[s][k] - b[s][k] for s in common])
            mean = np.nanmean([v[s][k] for s in common]) if common else float("nan")
            if len(d) > 1:
                se = np.nanstd(d, ddof=1) / math.sqrt(len(d))
                same = max((d > 0).sum(), (d < 0).sum())
                row += [f"{mean:.3g}", f"{np.nanmean(d):+.3g} ± {se:.2g} ({same}/{len(d)})"]
            else:
                row += [f"{mean:.3g}", "-"]
        print(f"| {k} | " + " | ".join(row) + " |")


def main():
    runs = sys.argv[1:]
    data = [(os.path.basename(r.rstrip("/")), per_seed(r)) for r in runs]
    for name, d in data:
        census(name, d)
    if len(data) > 1:
        compare(data[0][1], data[1:])


main()
