"""#277: per-seed metrics and exact tests (mafic underplating).

Usage: python3 metrics277.py REF RUN [RUN...]  [--window 500 1000]

Runs are directories with seed-*/log.txt and seed-*/cells_*.csv (`runs` output). Per seed the
mean over the window's log snapshots and cell dumps (default 500-1000 Myr), then the mean over
seeds; against REF the exact two-sided Mann-Whitney U and the Wilcoxon signed-rank test paired
by seed. Holm's correction only over the two primary metrics (marked *); the rest descriptive.

Lower crust: the lowest 38.7% of the mass of continental columns (cls 0; Rudnick & Gao's
lower-crust share), integrated over the dumps' `layer_parts` (share:felsic:restite:extracted per
layer, top first). Silica index as #267's analyse.py: fertile felsic 1, mafic 0, restite at its
mass-balance silica for its degree D, ((66.6 - 72.5 D)/(1 - D) - 50.5)/(66.6 - 50.5).
"""
import csv
import re
import statistics as st
import sys
from pathlib import Path

from scipy.stats import mannwhitneyu, wilcoxon

LOWER = 0.387
CELL_AREA = 4 * 3.141592653589793 * 6.371e6**2 / 40962  # m², 6 subdivisions

LOG = {
    "T_p °C": r"mantle: T_p ([\d.]+) °C",
    "Moho °C (cont.)": r"\| Moho (\d+) °C, > 50 km",
    "Moho °C (> 50 km)": r"> 50 km (\d+) °C \(",
    "bottom layer middle °C": r"bottom layer middle ([\d.]+) °C",
    "continental heat flow mW/m²": r"surface heat flow continental ([\d.]+) mW/m²",
    "felsic melt up Gt/yr": r"felsic melt up ([\d.]+) Gt/yr",
    "mafic (tonalite) melt Gt/yr": r"mafic melt ([\d.]+) Gt/yr",
    "eclogite foundering Gt/yr": r"eclogite foundering (-?[\d.]+), (?:underplating|surface)",
    "foundering continental Gt/yr": r"eclogite foundering from continental crust (-?[\d.]+) Gt/yr",
    "felsic of continental (log)": r"felsic fraction of continental crust ([\d.]+)",
    "continental crust 1e10 Gt": r"\| continental crust ([\d.e+]+) Gt",
    "bottom layer felsic (log)": r"bottom layer felsic ([\d.]+), restite",
    "bottom layer restite (log)": r"bottom layer felsic [\d.]+, restite ([\d.]+)",
    "lower crust felsic (log)": r"lower crust \(#277\): continental lowest [\d.]+% of the mass felsic ([\d.]+)",
    "underplating Gt/yr": r"underplating ([\d.]+) Gt/yr \(rifts",
    "underplating rifts Gt/yr": r"\(rifts ([\d.]+), foundered",
    "underplating roots Gt/yr": r"foundered roots ([\d.]+)\)",
    "underplating heat TW": r"heat at the Moho ([\d.]+) TW",
    "arcs Gt/yr": r"arcs \+([\d.]+), LIPs",
    "land %": r"\| land +([\d.]+)%",
    "sea level m": r"sea level ([+-]\d+) m \(dry",
    "T °C": r"temperature global +(-?[\d.]+) °C",
    "pCO2 bar": r"carbon: pCO₂ ([\d.]+) bar",
    "plates": r"\| (\d+) plates \(",
    "breakups (cumulative)": r"breakups (\d+),",
    "continental thickness p50 km": r"thickness \d+/(\d+)/\d+ km \(10/50/90%\)",
}


def parse_log(path):
    snaps, cur = [], None
    for line in open(path, encoding="utf-8"):
        m = re.search(r"t = +([\d.]+) Myr \| continental", line)
        if m:
            cur = {"t": float(m.group(1))}
            snaps.append(cur)
        if cur is None:
            continue
        for k, p in LOG.items():
            if k in cur:
                continue
            mm = re.search(p, line)
            if mm:
                g = next(x for x in mm.groups() if x is not None)
                cur[k] = float(g)
        mm = re.search(r"state hash ([0-9a-f]+)", line)
        if mm:
            cur["hash"] = mm.group(1)
    return snaps


def silica(f, r, e):
    d = e / (r + e) if r + e > 0 else 0.0
    res = ((66.6 - 72.5 * d) / (1 - d) - 50.5) / (66.6 - 50.5) if d < 1 else 0.0
    return (f - r) + r * res


def lower_part(parts):
    """Felsic, restite and silica index of the lowest LOWER of the mass."""
    left, fel, res, si = LOWER, 0.0, 0.0, 0.0
    for p in reversed(parts):
        sh, f, r, e = p
        t = min(sh, left)
        fel += t * f
        res += t * r
        si += t * silica(f, r, e)
        left -= t
        if left <= 0:
            break
    taken = LOWER - max(left, 0.0)
    if taken <= 0:
        return None
    return fel / taken, res / taken, si / taken


def analyse_dump(path):
    rows = list(csv.DictReader(open(path)))
    n = len(rows)
    cont = [x for x in rows if x["cls"] == "0"]
    mass = lambda x: float(x["thick"]) * float(x["dens"])
    cm = sum(mass(x) for x in cont)
    r = {}
    r["felsic of continental (dumps)"] = sum(mass(x) * float(x["felsic"]) for x in cont) / cm
    r["continental cells %"] = 100 * len(cont) / n
    r["continental volume (km·cells)"] = sum(float(x["thick"]) for x in cont) / 1e3
    r["continental mass 1e10 Gt"] = cm * CELL_AREA / 1e12 / 1e10
    r["continental > 50 km %"] = 100 * sum(1 for x in cont if float(x["thick"]) > 50e3) / n
    r["continental > 60 km %"] = 100 * sum(1 for x in cont if float(x["thick"]) > 60e3) / n
    r["thickest km"] = max(float(x["thick"]) for x in rows) / 1e3
    th = sorted(float(x["thick"]) for x in cont)
    r["continental thickness p50 km (dumps)"] = th[len(th) // 2] / 1e3 if th else float("nan")
    r["continental felsic < 0.5 (% of cont.)"] = 100 * sum(1 for x in cont if float(x["felsic"]) < 0.5) / max(1, len(cont))
    r["land %"] = 100 * sum(1 for x in rows if x["ocean"] != "1") / n
    # Flooded share of continental crust (#299: below sea level, ocean cell).
    r["continental flooded % (dumps)"] = 100 * sum(1 for x in cont if x["ocean"] == "1") / max(1, len(cont))
    acc = [0.0, 0.0, 0.0, 0.0]
    bot = [0.0, 0.0, 0.0, 0.0]
    for x in cont:
        parts = [tuple(float(v) for v in p.split(":")) for p in x["layer_parts"].split(";")]
        m = mass(x)
        lp = lower_part(parts)
        if lp:
            acc[0] += m
            acc[1] += m * lp[0]
            acc[2] += m * lp[1]
            acc[3] += m * lp[2]
        if len(parts) > 1:
            sh, f, rr, e = parts[-1]
            bm = m * sh
            bot[0] += bm
            bot[1] += bm * f
            bot[2] += bm * rr
            bot[3] += bm * silica(f, rr, e)
    r["*lower crust felsic (dumps)"] = acc[1] / acc[0]
    r["lower crust restite (dumps)"] = acc[2] / acc[0]
    r["*lower crust silica index (dumps)"] = acc[3] / acc[0]
    r["bottom layer felsic, by its mass (dumps)"] = bot[1] / max(bot[0], 1e-9)
    r["bottom layer restite, by its mass (dumps)"] = bot[2] / max(bot[0], 1e-9)
    r["bottom layer silica index (dumps)"] = bot[3] / max(bot[0], 1e-9)
    mt = [float(x["moho_t"]) for x in cont if x["moho_t"] not in ("NaN", "nan", "")]
    mtw = [(mass(x), float(x["moho_t"])) for x in cont if x["moho_t"] not in ("NaN", "nan", "")]
    r["Moho °C of continental (dumps, mass-weighted)"] = sum(a * b for a, b in mtw) / max(1e-9, sum(a for a, _ in mtw))
    for lo, hi in [(0, 40e3), (40e3, 50e3), (50e3, 1e9)]:
        v = [float(x["moho_t"]) for x in cont if lo <= float(x["thick"]) < hi and x["moho_t"] not in ("NaN", "nan", "")]
        r[f"Moho °C of continental {lo/1e3:.0f}-{min(hi,1e8)/1e3:.0f} km (dumps)"] = st.mean(v) if v else float("nan")
    # Rifted (extension fabric ≥ 0.25) continental crust: Moho temperature.
    v = [float(x["moho_t"]) for x in cont if float(x["rifted"] or 0) >= 0.25 and x["moho_t"] not in ("NaN", "nan", "")]
    r["Moho °C of rifted continental (dumps)"] = st.mean(v) if v else float("nan")
    return r


def seed_values(seed, window):
    lo, hi = window
    out = {}
    snaps = [s for s in parse_log(seed / "log.txt") if lo <= s["t"] <= hi and s["t"] > 0]
    for k in LOG:
        v = [s[k] for s in snaps if k in s]
        out[k] = st.mean(v) if v else float("nan")
    dumps = []
    for f in sorted(seed.glob("cells_*.csv")):
        t = float(re.search(r"(\d+)", f.stem).group(1))
        if lo <= t <= hi:
            dumps.append(analyse_dump(f))
    for k in dumps[0] if dumps else []:
        v = [d[k] for d in dumps if d[k] == d[k]]
        out[k] = st.mean(v) if v else float("nan")
    return out


def run_values(run, window):
    run = Path(run)
    return {int(s.name.split("-")[1]): seed_values(s, window) for s in sorted(run.glob("seed-*")) if (s / "log.txt").exists()}


def holm(ps):
    order = sorted(range(len(ps)), key=lambda i: ps[i])
    adj, best = [0.0] * len(ps), 0.0
    for rank, i in enumerate(order):
        best = max(best, min(1.0, (len(ps) - rank) * ps[i]))
        adj[i] = best
    return adj


def main():
    args = sys.argv[1:]
    window = (500.0, 1000.0)
    if "--window" in args:
        i = args.index("--window")
        window = (float(args[i + 1]), float(args[i + 2]))
        del args[i : i + 3]
    ref, runs = args[0], args[1:]
    rv = run_values(ref, window)
    print(f"window {window[0]:.0f}-{window[1]:.0f} Myr; ref {ref}")
    for run in runs:
        vv = run_values(run, window)
        seeds = sorted(set(rv) & set(vv))
        print(f"\n## {run} vs {ref} (seeds {seeds})\n")
        print("| metric | ref | run | diff | MW p | paired p | Holm |")
        print("|---|---|---|---|---|---|---|")
        keys = [k for k in rv[seeds[0]] if k in vv[seeds[0]]]
        rows, primary = [], []
        for k in keys:
            a = [rv[s][k] for s in seeds]
            b = [vv[s][k] for s in seeds]
            if any(x != x for x in a + b):
                rows.append((k, a, b, float("nan"), float("nan")))
                continue
            try:
                mw = mannwhitneyu(a, b, alternative="two-sided", method="exact").pvalue
            except ValueError:
                mw = float("nan")
            d = [y - x for x, y in zip(a, b)]
            pw = wilcoxon(d, method="exact").pvalue if any(d) else 1.0
            rows.append((k, a, b, mw, pw))
            if k.startswith("*"):
                primary.append((k, mw))
        hp = dict(zip([k for k, _ in primary], holm([p for _, p in primary])))
        for k, a, b, mw, pw in rows:
            ma, mb = st.mean(a), st.mean(b)
            print(f"| {k} | {ma:.4g} | {mb:.4g} | {mb - ma:+.3g} | {mw:.3g} | {pw:.3g} | {hp.get(k, ''):{'.3g' if k in hp else ''}} |")


if __name__ == "__main__":
    main()
