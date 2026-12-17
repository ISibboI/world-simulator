#!/usr/bin/env python3
"""#292 (extends #230's fixes.py): paired comparison of run sets (off vs variants).

Usage: fixes.py BASE VARIANT [VARIANT ...]
Each argument is a `runs` output directory with seed-S/{log.txt,cells_*.csv,mesh.csv,exit,seconds}.
Per run set: means over seeds of per-seed means over the snapshots at T_MIN..T_MAX
(env, default 200..1000 Myr); per variant: the paired difference to BASE (mean, its standard
error over seeds, and how many seeds moved the same way).

Metrics
- a16 / a15: % of the surface with strain rate >= 1e-16 / 1e-15 1/s (cell dump);
- c16: % of the continental crust (cls 0) with strain rate >= 1e-16;
- oro59 / oro90: % of the continental crust with thermotectonic deficit (`orogenic`) >= 0.59
  (weak from this term alone in the sheet) / >= 0.9 (nearly full, as a collision band marks it);
- oro_mean: mean deficit of the continental crust;
- fresh: % of the continental crust with an orogeny recorded in the last 100 Myr;
- spikes: cells per snapshot with strain rate >= 1e-13 (and the largest strain rate seen);
- from the log: T_p (C), continental % of the surface, mean plate speed (cm/yr), RMS of plates
  > 1% (cm/yr), continental speed (cm/yr);
- ovl: % of the deforming continental crust (>= 1e-16) with deficit >= 0.59;
- c16_max: the largest snapshot value of c16 per seed (runaway seeds);
- from the log also: flooded continental crust (%), crust > 50 km (% of the continental crust,
  mean and per-seed maximum), and with the #230 diagnostic build the deficit added per source
  (% of the surface fully weakened per 100 Myr: sheet weak/rigid samples shortening faster or
  slower than 1e-15 1/s, collisions by strain above/below the rate, full collision marks,
  lower-plate fronts, sutures) and the rejected strain estimates per 100 Myr;
- stability: exit codes and run time.

Added for #292:
- mom_c / mom_s: strain-rate-weighted area sum(A * strain rate) of the continental crust / of the
  whole surface (km^2/yr), resolution-robust (a localised belt gives ~ velocity jump x length);
- from the log: collision length (km), collision convergence by the plates' rotations and at the
  boundary (cm/yr), sutures and terranes per 100 Myr (counts are cumulative in the log);
- with the #292 diagnostic build: front-ring marks per 100 Myr and their shares rigid in the sheet
  (viscosity >= 1e28) and deforming (>= 1e-16) at the time of marking;
- tests: exact two-sided sign-flip permutation p of the paired differences.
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
SPIKE = 1e-13


def seeds(run):
    out = {}
    for d in glob.glob(os.path.join(run, "seed-*")):
        m = re.search(r"seed-(\d+)$", d)
        if m:
            out[int(m.group(1))] = d
    return out


def dump_metrics(path):
    strain, cls, oro, orogeny = [], [], [], []
    with open(path) as f:
        for row in csv.DictReader(f):
            strain.append(float(row["strain"]))
            cls.append(int(row["cls"]))
            oro.append(float(row["orogenic"]) if row["orogenic"] else 0.0)
            orogeny.append(float(row["orogeny"]) if row["orogeny"] else -math.inf)
    strain, cls, oro, orogeny = map(np.array, (strain, cls, oro, orogeny))
    t = float(re.search(r"cells_(\d+)", path).group(1))
    cont = cls == 0
    cell_area_km2 = 4 * math.pi * 6371.0**2 / len(strain)
    to_km2_yr = cell_area_km2 * 3.15576e7
    nc = max(cont.sum(), 1)
    return {
        "a16": 100 * (strain >= 1e-16).mean(),
        "a15": 100 * (strain >= 1e-15).mean(),
        "c16": 100 * (cont & (strain >= 1e-16)).sum() / nc,
        "oro59": 100 * (cont & (oro >= 0.59)).sum() / nc,
        "oro90": 100 * (cont & (oro >= 0.9)).sum() / nc,
        "oro_mean": oro[cont].mean() if cont.any() else 0.0,
        # Share of the deforming continental crust (>= 1e-16) with a deficit >= 0.59.
        "ovl": 100 * (cont & (strain >= 1e-16) & (oro >= 0.59)).sum()
        / max((cont & (strain >= 1e-16)).sum(), 1),
        "fresh": 100 * (cont & (orogeny > t - 100)).sum() / nc,
        "spikes": float((strain >= SPIKE).sum()),
        "mom_c": float(strain[cont].sum()) * to_km2_yr,
        "mom_s": float(strain.sum()) * to_km2_yr,
        "max_strain": float(strain.max()),
    }


NUM = r"(-?[\d.]+(?:e-?\d+)?)"


def log_metrics(path):
    out = {}  # time -> dict
    t = None
    with open(path, errors="replace") as f:
        for line in f:
            m = re.search(r"t =\s+" + NUM + r" Myr \| continental\s+" + NUM + r"%.*mean speed\s+" + NUM, line)
            if m:
                t = float(m.group(1))
                out[t] = {"cont": float(m.group(2)), "speed": float(m.group(3))}
                continue
            if t is None:
                continue
            m = re.search(r"crust of continental origin\s+" + NUM + r"% of the surface,\s+" + NUM + r"% flooded.*?,\s+" + NUM + r"% > 50 km", line)
            if m:
                out[t]["flooded"] = float(m.group(2))
                out[t]["thick50"] = float(m.group(3))
            m = re.search(r"deficit added \(#230 diagnostic.*?sheet weak fast " + NUM + " slow " + NUM + " rigid fast " + NUM + " slow " + NUM + r" \| collision strain " + NUM + " below rate " + NUM + " full " + NUM + r" \| fronts " + NUM + " sutures " + NUM + r" \| rejected strain estimates " + NUM, line)
            if m:
                for k, g in zip(["d_sw_fast", "d_sw_slow", "d_sr_fast", "d_sr_slow", "d_col", "d_col_slow", "d_col_full", "d_fronts", "d_sutures", "rejected"], m.groups()):
                    out[t][k] = float(g)
            m = re.search(r"\| rejected strain estimates " + NUM + r" \| front marks " + NUM + " rigid " + NUM + " deforming " + NUM + " unknown " + NUM, line)
            if m:
                marks = float(m.group(2))
                out[t]["f_marks"] = marks
                if marks > 0:
                    out[t]["f_rigid"] = 100 * float(m.group(3)) / marks
                    out[t]["f_def"] = 100 * float(m.group(4)) / marks
            m = re.search(r"collisions converge at " + NUM + r" cm/yr by the plates' rotations, " + NUM + " cm/yr at the boundary", line)
            if m:
                out[t]["conv_rot"] = float(m.group(1))
                out[t]["conv_bnd"] = float(m.group(2))
            m = re.search(r"collisions " + NUM + r" km \(", line)
            if m:
                out[t]["coll_km"] = float(m.group(1))
            m = re.search(r" sutures (\d+), captures", line)
            if m:
                out[t]["sutures_cum"] = float(m.group(1))
            m = re.search(r" terranes (\d+) \(", line)
            if m:
                out[t]["terranes_cum"] = float(m.group(1))
            m = re.search(r"mantle: T_p " + NUM, line)
            if m:
                out[t]["tp"] = float(m.group(1))
            m = re.search(r"speed oceanic\s+" + NUM + r", continental\s+" + NUM + r".*RMS of plates > 1%\s+" + NUM, line)
            if m:
                out[t]["v_cont"] = float(m.group(2))
                out[t]["v_rms"] = float(m.group(3))
    return out


def seed_metrics(d):
    per = []
    for p in sorted(glob.glob(os.path.join(d, "cells_*.csv"))):
        t = float(re.search(r"cells_(\d+)", p).group(1))
        if T_MIN <= t <= T_MAX:
            per.append(dump_metrics(p))
    res = {}
    if per:
        for k in per[0]:
            vals = [x[k] for x in per]
            res[k] = max(vals) if k == "max_strain" else float(np.mean(vals))
        res["c16_max"] = max(x["c16"] for x in per)
    logp = os.path.join(d, "log.txt")
    if os.path.exists(logp):
        lm = log_metrics(logp)
        rows = [v for t, v in lm.items() if T_MIN <= t <= T_MAX]
        thick = [r["thick50"] for r in rows if "thick50" in r]
        if thick:
            res["thick50_max"] = max(thick)
        for k in ("sutures_cum", "terranes_cum"):
            pts = sorted((t, r[k]) for t, r in lm.items() if T_MIN <= t <= T_MAX and k in r)
            if len(pts) >= 2 and pts[-1][0] > pts[0][0]:
                res[k.replace("_cum", "")] = 100 * (pts[-1][1] - pts[0][1]) / (pts[-1][0] - pts[0][0])
        for k in ("tp", "cont", "speed", "v_cont", "v_rms", "flooded", "thick50", "d_sw_fast",
                  "f_marks", "f_rigid", "f_def", "conv_rot", "conv_bnd", "coll_km",
                  "d_sw_slow", "d_sr_fast", "d_sr_slow", "d_col", "d_col_slow", "d_col_full",
                  "d_fronts", "d_sutures", "rejected"):
            vals = [r[k] for r in rows if k in r]
            if vals:
                res[k] = float(np.mean(vals))
        last = [v for t, v in lm.items()]
        res["t_end"] = max(lm) if lm else 0.0
        if last and "tp" in lm.get(max(lm), {}):
            res["tp_end"] = lm[max(lm)]["tp"]
    for name in ("exit", "seconds"):
        p = os.path.join(d, name)
        if os.path.exists(p):
            try:
                res[name] = float(open(p).read().strip())
            except ValueError:
                pass
    return res


KEYS = ["mom_c", "mom_s", "f_marks", "f_rigid", "f_def", "conv_rot", "conv_bnd", "coll_km",
        "sutures", "terranes", "a16", "a15", "c16", "c16_max", "ovl", "oro59", "oro90", "oro_mean", "fresh", "spikes",
        "max_strain", "tp", "tp_end", "cont", "flooded", "thick50", "thick50_max", "speed",
        "v_cont", "v_rms", "d_sw_fast", "d_sw_slow", "d_sr_fast", "d_sr_slow", "d_col",
        "d_col_slow", "d_col_full", "d_fronts", "d_sutures", "rejected", "t_end", "exit",
        "seconds"]


def fmt(x):
    if isinstance(x, float) and (abs(x) >= 1e4 or (0 < abs(x) < 1e-2)):
        return f"{x:.2e}"
    return f"{x:.3g}" if isinstance(x, float) else str(x)


def sign_flip_p(d):
    """Exact two-sided sign-flip permutation p-value of the mean of the paired differences d."""
    d = np.asarray(d, dtype=float)
    n = len(d)
    obs = abs(d.mean())
    signs = ((np.arange(2**n)[:, None] >> np.arange(n)) & 1) * 2 - 1
    means = np.abs((signs * d).mean(axis=1))
    return float((means >= obs - 1e-12).mean())


def main():
    runs = sys.argv[1:]
    data = {r: {s: seed_metrics(d) for s, d in seeds(r).items()} for r in runs}
    base = runs[0]
    print(f"T {T_MIN:.0f}..{T_MAX:.0f} Myr; per-seed means, then mean over seeds")
    for r in runs:
        print(f"\n== {r} ({len(data[r])} seeds)")
        for k in KEYS:
            vals = [data[r][s][k] for s in sorted(data[r]) if k in data[r][s]]
            if not vals:
                continue
            agg = max(vals) if k == "max_strain" else float(np.mean(vals))
            print(f"  {k:10s} {fmt(agg):>10s}   per seed: " + " ".join(fmt(v) for v in vals))
    for r in runs[1:]:
        print(f"\n== paired: {r} - {base}")
        common = sorted(set(data[r]) & set(data[base]))
        for k in KEYS:
            if k in ("max_strain", "exit", "t_end"):
                continue
            d = [data[r][s][k] - data[base][s][k] for s in common if k in data[r][s] and k in data[base][s]]
            if len(d) < 2:
                continue
            d = np.array(d)
            se = d.std(ddof=1) / math.sqrt(len(d))
            same = max((d > 0).sum(), (d < 0).sum())
            sign = "+" if (d > 0).sum() >= (d < 0).sum() else "-"
            t = d.mean() / se if se > 0 else float("inf")
            p = sign_flip_p(d)
            print(f"  {k:10s} {fmt(float(d.mean())):>10s} ± {fmt(float(se)):<9s} t={t:5.1f}  {same}/{len(d)} {sign}  p={p:.4f}")


if __name__ == "__main__":
    main()
