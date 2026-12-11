"""Thick mafic crust in cell dumps (#228).

Usage: python3 mafic.py RUN_DIR [RUN_DIR2]
RUN_DIR holds seed-*/ with cells_*.csv dumps and log.txt (from `runs submit ... --cell-dump`).
Mafic thickness of a column: thickness x (1 - felsic) (the felsic mass fraction; the issue's
measure). "Mafic column": felsic < 0.3 (as in #106)."""
import csv, statistics as st, sys, re
from pathlib import Path

def dumps(seed_dir):
    files = sorted(seed_dir.glob("**/cells*.csv"))
    out = []
    for f in files:
        m = re.search(r"(\d+(?:\.\d+)?)", f.stem.replace("cells", ""))
        out.append((float(m.group(1)) if m else -1, f))
    return sorted(out)

def analyse(path):
    rows = list(csv.DictReader(open(path)))
    n = len(rows)
    r = {}
    def mafic(x):
        return float(x["thick"]) * (1 - float(x["felsic"]))
    over40 = [x for x in rows if mafic(x) > 40e3]
    over40_col = [x for x in rows if float(x["felsic"]) < 0.3 and float(x["thick"]) > 40e3]
    r["n"] = n
    r["mafic40"] = len(over40) / n
    r["col40"] = len(over40_col) / n
    r["mafic30"] = sum(1 for x in rows if mafic(x) > 30e3) / n
    r["max_mafic"] = max(mafic(x) for x in rows) / 1e3
    # Origin heuristics for the > 40 km mafic cells.
    r["o40_cls"] = [sum(1 for x in over40 if x["cls"] == c) for c in "012"]
    r["o40_orog"] = sum(1 for x in over40 if x["orogeny"] != "")
    r["o40_floor"] = sum(1 for x in over40 if x["floor_age"] not in ("", "NaN"))
    r["o40_land"] = sum(1 for x in over40 if x["ocean"] != "1")
    r["o40_elev"] = st.mean(float(x["elev"]) for x in over40) if over40 else None
    r["o40_felsic"] = st.mean(float(x["felsic"]) for x in over40) if over40 else None
    r["o40_thick"] = st.mean(float(x["thick"]) for x in over40) / 1e3 if over40 else None
    # Plateaus: mafic (felsic < 0.3) and thicker than 12 km.
    plateau = [x for x in rows if float(x["felsic"]) < 0.3 and float(x["thick"]) > 12e3]
    r["plateau"] = len(plateau) / n
    # Orogens: land elevation quantiles, and of continental-origin crust thicker than 45 km.
    land = sorted(float(x["elev"]) for x in rows if x["ocean"] != "1")
    q = lambda v, p: v[int(p * (len(v) - 1))] if v else float("nan")
    r["land_p99"] = q(land, 0.99)
    r["land_max"] = land[-1] if land else float("nan")
    thick = [x for x in rows if float(x["thick"]) > 45e3]
    r["thick45"] = len(thick) / n
    r["thick45_elev"] = st.mean(float(x["elev"]) for x in thick) if thick else None
    th = sorted(float(x["thick"]) for x in rows)
    r["thick_p99"] = q(th, 0.99) / 1e3
    r["thick_max"] = th[-1] / 1e3
    # Mafic thickness of continental-class columns (felsic > 0.5, thick > 20 km).
    cont = [x for x in rows if float(x["felsic"]) > 0.5 and float(x["thick"]) > 20e3]
    r["cont_mafic_mean"] = st.mean(mafic(x) for x in cont) / 1e3 if cont else None
    r["cont_frac"] = len(cont) / n
    return r

def fmt(v):
    if isinstance(v, float):
        return f"{v:.4g}"
    return str(v)

for run in sys.argv[1:]:
    print(f"== {run}")
    finals = []
    for seed_dir in sorted(Path(run).glob("seed-*")):
        ds = dumps(seed_dir)
        series = []
        for t, f in ds:
            a = analyse(f)
            series.append((t, a))
        if not series:
            continue
        mx = max(a["mafic40"] for _, a in series)
        print(f"{seed_dir.name}: mafic>40km by time: " + " ".join(f"{t:.0f}:{a['mafic40']*100:.3f}%" for t, a in series) + f" | max {mx*100:.3f}%")
        finals.append(series)
    keys = ["mafic40", "col40", "mafic30", "max_mafic", "o40_cls", "o40_orog", "o40_floor", "o40_land", "o40_elev", "o40_felsic", "o40_thick", "plateau", "land_p99", "land_max", "thick45", "thick45_elev", "thick_p99", "thick_max", "cont_mafic_mean", "cont_frac"]
    # Averages over seeds and dumps after 100 Myr.
    print("-- mean over seeds and dumps (t >= 100 Myr); per-seed last dump")
    for k in keys:
        vals = [a[k] for s in finals for t, a in s if t >= 100 and a[k] is not None]
        last = [s[-1][1][k] for s in finals]
        if vals and isinstance(vals[0], list):
            tot = [sum(v[i] for v in vals) for i in range(len(vals[0]))]
            print(f"  {k}: sum {tot}")
        elif vals:
            print(f"  {k}: mean {st.mean(vals):.4g} max {max(vals):.4g} | last " + " ".join(fmt(v) for v in last))
