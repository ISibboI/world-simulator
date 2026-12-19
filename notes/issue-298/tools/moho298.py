"""#298: thermal state of continental crust from cell dumps and logs.

Usage: python3 moho298.py RUN [RUN...] [--window 500 1000] [--per-seed]

RUN: a `runs` output directory (seed-*/log.txt, seed-*/cells_*.csv). Per seed the mean over the
dumps in the window, then mean and SD over seeds. Continental = cls 0. Weights: cells (area)
unless noted.

Besides the dumped (lagged) Moho temperature, recomputes the parts of the *steady* Moho
temperature of `eclogite::moho_temperature` per cell from the dump: the basal term
scale*q_b*h/k, the half-space term of the strength age, and the radiogenic term (layers' felsic
heat from `layer_heat` with the in-layer exponential, mafic heat uniform).
"""
import csv
import glob
import math
import re
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

K = 2.5
QB = 0.030
TS = 10.0
TREF = 1350.0
KAPPA = 1e-6
SPM = 1e6 * 365.25 * 24 * 3600
DECAY_SHARE = 10.0 / (35.0 * 0.63)
MAFIC_A = 0.2e-6
ISO = [(0.3860, 0.155125e-3), (0.0168, 0.98485e-3), (0.4231, 0.049475e-3), (0.1741, 0.5543e-3)]
WET, DRY = 650.0, 800.0  # wet granite solidus ~650-700 °C; model's fluid-absent solidus 800 °C
LOWER = 0.387


def rad_factor(t):
    return sum(s * math.exp(l * (4000 - t)) for s, l in ISO)


def mean_depth(th, decay):
    if th <= 0 or decay <= 0:
        return 0.0
    x = th / decay
    if x < 1e-6:
        return 0.5 * th
    return decay * (1 - math.exp(-x) * (1 + x)) / (1 - math.exp(-x))


def parse_log(path):
    tp = {}
    cur = None
    for line in open(path, encoding="utf-8"):
        m = re.search(r"t = +([\d.]+) Myr \| continental", line)
        if m:
            cur = float(m.group(1))
        m = re.search(r"mantle: T_p ([\d.]+) °C", line)
        if m and cur is not None and cur not in tp:
            tp[cur] = float(m.group(1))
    return tp


def classify(x, t):
    """active (orogen/rift/young) or stable."""
    orog = x["orogeny"]
    recent = orog != "" and t - float(orog) < 200
    if float(x["orogenic"]) >= 0.1 or float(x["rifted"]) >= 0.1 or recent or float(x["strength_age"]) < 200:
        return "active"
    return "stable"


def analyse_dump(path, t, tp):
    r = defaultdict(float)
    rows = [x for x in csv.DictReader(open(path)) if x["cls"] == "0"]
    scale = (tp - TS) / (TREF - TS)
    mafic = MAFIC_A * rad_factor(t)
    n = len(rows)
    bins = [(0, 30), (30, 40), (40, 50), (50, 60), (60, 999)]
    cnt = defaultdict(float)
    for x in rows:
        h = float(x["thick"])
        f = float(x["felsic"])
        tm = float(x["moho_t"])
        if not math.isfinite(tm) or h <= 0:
            continue
        age = max(float(x["strength_age"]), 1.0) * SPM
        basal = scale * QB * h / K
        cool = (tp - TS) * math.erf(h / (2 * math.sqrt(KAPPA * age)))
        parts = [tuple(float(v) for v in p.split(":")) for p in x["layer_parts"].split(";")]
        lh = [float(v) * 1e-6 for v in x["layer_heat"].split(";")]
        decay = DECAY_SHARE * h * f
        top, fel = 0.0, 0.0
        layer_a = []
        for (sh, ff, _, _), a in zip(parts, lh):
            th = sh * h
            fel += th * a * (top + mean_depth(th, decay))
            layer_a.append(a + (1 - ff) * mafic)
            top += th
        hf = h * f
        radk = (fel + mafic * (h * h - hf * hf) / 2) / K
        steady = min(TS + max(basal, cool) + radk, tp)
        cls = classify(x, t)
        hb = next(f"{a}-{b}" for a, b in bins if a <= h / 1e3 < b)
        q = float(x["heat_flow"]) * 1e3
        crust_q = sum(sh * h * a for (sh, *_), a in zip(parts, layer_a)) * 1e3
        for key in ("all", cls, "h" + hb, cls + ":h" + hb):
            cnt[key] += 1
            r[f"moho_t[{key}]"] += tm
            r[f"steady[{key}]"] += steady
            r[f"basal_K[{key}]"] += basal
            r[f"cool_K[{key}]"] += cool
            r[f"cool>basal[{key}]"] += 1.0 if cool > basal else 0.0
            r[f"rad_K[{key}]"] += radk
            r[f"q_surf_mW[{key}]"] += q
            r[f"q_crust_mW[{key}]"] += crust_q
            r[f"thick_km[{key}]"] += h / 1e3
            r[f"moho>800[{key}]"] += 1.0 if tm > DRY else 0.0
            r[f"moho>650[{key}]"] += 1.0 if tm > WET else 0.0
            # Share of the lower crust (lowest 38.7% of the thickness) above each solidus,
            # with the model's linear geotherm.
            for name, sol in (("lc>650", WET), ("lc>800", DRY)):
                depth = (sol - TS) / max(tm - TS, 1e-9)  # relative depth of the solidus
                r[f"{name}[{key}]"] += min(max(1 - depth, 0.0), LOWER) / LOWER
            r[f"A_top_uW[{key}]"] += layer_a[0] * 1e6
            r[f"A_bot_uW[{key}]"] += layer_a[-1] * 1e6
            r[f"A_bulk_uW[{key}]"] += sum(sh * a for (sh, *_), a in zip(parts, layer_a)) * 1e6
    out = {}
    for k, v in r.items():
        key = k[k.index("[") + 1 : -1]
        out[k] = v / cnt[key] if cnt[key] else float("nan")
    for key, c in cnt.items():
        out[f"share[{key}]"] = c / n
    return out


def run_seed(seed_dir, window):
    tp = parse_log(seed_dir / "log.txt")
    acc = defaultdict(list)
    for path in sorted(seed_dir.glob("cells_*.csv")):
        m = re.search(r"cells_0*([\d.]+)\.csv", path.name)
        t = float(m.group(1)) if m else None
        if t is None or not (window[0] <= t <= window[1]) or t not in tp:
            continue
        for k, v in analyse_dump(path, t, tp[t]).items():
            if math.isfinite(v):
                acc[k].append(v)
    return {k: st.mean(v) for k, v in acc.items()}


def main():
    args = sys.argv[1:]
    window = (500.0, 1000.0)
    if "--window" in args:
        i = args.index("--window")
        window = (float(args[i + 1]), float(args[i + 2]))
        del args[i : i + 3]
    per_seed = "--per-seed" in args
    args = [a for a in args if a != "--per-seed"]
    for run in args:
        seeds = sorted(Path(run).glob("seed-*"), key=lambda p: int(p.name[5:]))
        res = [run_seed(s, window) for s in seeds]
        res = [x for x in res if x]
        print(f"## {run}  ({len(res)} seeds, window {window[0]:.0f}-{window[1]:.0f} Myr)")
        keys = sorted({k for x in res for k in x}, key=lambda k: (k[k.index("["):], k))
        for k in keys:
            vals = [x[k] for x in res if k in x]
            sd = st.stdev(vals) if len(vals) > 1 else 0.0
            line = f"{k:40s} {st.mean(vals):10.3f}  sd {sd:8.3f}"
            if per_seed:
                line += "  | " + " ".join(f"{v:.1f}" for v in vals)
            print(line)


if __name__ == "__main__":
    main()
