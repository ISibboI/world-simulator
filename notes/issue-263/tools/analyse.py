"""#263: compares runs (8 seeds x 1000 Myr, snapshots and cell dumps every 100 Myr).

Usage: python3 analyse.py RUN_DIR...   (each with seed-*/log.txt, seed-*/cells_*.csv, seconds)

Log metrics: per seed the mean over the snapshots 500-1000 Myr, then mean [min..max] over seeds.
Dump metrics: pooled over seeds and the dumps 500-1000 Myr unless noted. "Continental" = cell
class 0 (`Crust::is_continental_origin`; transitional = class 1), the same test on every branch The felsic
column is the true felsic mass fraction on the branch and the continental-type share on main
(1.0 = continental crust), so felsic figures are given as both."""
import csv, math, re, statistics as st, sys
from pathlib import Path

LOG = {
    "land %": r"\| land +([\d.]+)%",
    "continental % (log)": r"\| continental +([\d.]+)%",
    "T °C": r"temperature global +([-\d.]+) °C",
    "pCO2 bar": r"carbon: pCO₂ ([\d.]+) bar",
    "sea level m": r"sea level ([+-]\d+) m \(dry",
    "plates": r"\| (\d+) plates",
    "speed cm/yr": r"mean speed +([\d.]+) cm/yr",
    "ocean age Myr": r"mean ocean age +([\d.]+) Myr",
    "highest land m": r"elevation +-?\d+ m \.\. +(\d+) m",
    "land mean m": r"land mean +(-?\d+) m",
    "arcs Gt/yr": r"arcs ([+-][\d.]+), LIPs",
    "collision stacked Gt/yr": r"collision stacked ([+-][\d.]+)",
    "subducted transitional Gt/yr": r"subducted transitional ([+-][\d.]+)",
    "eclogite foundering Gt/yr": r"eclogite foundering ([+-][\d.]+)",
    "additions lost Gt/yr": r"additions lost ([+-][\d.]+)",
    "foundering continental Gt/yr": r"foundering from continental crust ([-\d.]+) Gt",
    "arc cumulates (implied) Gt/yr": r"arc cumulates foundered \(implied\) ([-\d.]+)",
    "felsic of continental (log)": r"felsic fraction of continental crust ([\d.]+)",
    "felsic of transitional (log)": r"of transitional crust\s+([\d.]+)",
    "buoyant (is_continental) crust mass Gt": r"crust mass \(Gt\): continental ([\d.e+]+)",
    "transitional crust mass Gt": r"crust mass \(Gt\): .*transitional ([\d.e+]+), oceanic",
    "crust lighter than 2850 kg/m³ Gt (log \"felsic\")": r"crust mass \(Gt\): .*felsic ([\d.e+]+), hidden",
    "carbon closure mol": r"closure residual ([-\d.e+]+)",
}
ZERO_IF_MISSING = {"eclogite foundering Gt/yr", "additions lost Gt/yr"}
CAP = r"thickness cap: (\d+) additions (?:lost crust|did not fit)[^,]*, (\d+) so far \| (\d+) additions without receiving crust, (\d+) so far"


def parse_log(path):
    snaps, cur, cap = [], None, None
    for line in open(path, encoding="utf-8"):
        m = re.search(r"t = +([\d.]+) Myr \| continental", line)
        if m:
            cur = {"t": float(m.group(1))}
            snaps.append(cur)
        if cur is None:
            continue
        if "crust mass budget" in line:
            cur["budget"] = True
            if "residual" in line:
                cur["residual line"] = line.strip()
        for k, p in LOG.items():
            if k not in cur:
                mm = re.search(p, line)
                if mm:
                    cur[k] = float(mm.group(1))
        mm = re.search(CAP, line)
        if mm:
            cap = tuple(int(g) for g in mm.groups())
            cur["cap"] = cap
    for s in snaps:
        if s.get("budget"):
            for k in ZERO_IF_MISSING:
                s.setdefault(k, 0.0)
    return snaps, cap


def dumps(seed):
    out = []
    for f in sorted(seed.glob("cells_*.csv")):
        out.append((float(re.search(r"(\d+)", f.stem).group(1)), f))
    return out


def q(v, p):
    return v[int(p * (len(v) - 1))] if v else float("nan")


def analyse_dump(path, run_is_main):
    rows = list(csv.DictReader(open(path)))
    n = len(rows)
    r = {}
    cont = [x for x in rows if x["cls"] == "0"]
    mass = lambda x: float(x["thick"]) * float(x["dens"])
    fel = lambda x: float(x["felsic"]) * (0.63 if run_is_main else 1.0)
    cm = sum(mass(x) for x in cont)
    r["felsic of continental (true units)"] = sum(mass(x) * fel(x) for x in cont) / cm if cm else float("nan")
    r["continental cells %"] = 100 * len(cont) / n
    r["continental volume (km·cells)"] = sum(float(x["thick"]) for x in cont) / 1e3
    tm = lambda x: float(x["thick"]) * (1 - fel(x))
    r["> 40 km mafic %"] = 100 * sum(1 for x in rows if tm(x) > 40e3) / n
    r["continental > 50 km %"] = 100 * sum(1 for x in cont if float(x["thick"]) > 50e3) / n
    r["continental > 60 km %"] = 100 * sum(1 for x in cont if float(x["thick"]) > 60e3) / n
    r["> 75 km %"] = 100 * sum(1 for x in rows if float(x["thick"]) > 75e3) / n
    r["> 80 km %"] = 100 * sum(1 for x in rows if float(x["thick"]) > 80e3) / n
    r["thickest km"] = max(float(x["thick"]) for x in rows) / 1e3
    r["_land"] = [float(x["elev"]) for x in rows if x["ocean"] != "1"]
    # Felsic distribution of transitional (cls 1) crust thicker than 15 km (arcs).
    arcs = [fel(x) for x in rows if x["cls"] == "1" and float(x["thick"]) > 15e3]
    r["transitional >15 km: median felsic (true)"] = st.median(arcs) if arcs else float("nan")
    return r


def run_summary(run):
    run = Path(run)
    is_main = run.name.startswith("base")
    per_seed_log, caps, secs, series, pooled_land, dump_vals = {}, [], [], {}, [], {}
    residual_lines = 0
    for seed in sorted(run.glob("seed-*")):
        snaps, cap = parse_log(seed / "log.txt")
        residual_lines += sum(1 for s in snaps if "residual line" in s)
        late = [s for s in snaps if 500 <= s["t"] <= 1000]
        for k in LOG:
            v = [s[k] for s in late if k in s]
            if v:
                per_seed_log.setdefault(k, []).append(st.mean(v))
        if cap:
            caps.append(cap)
        try:
            secs.append(float((seed / "seconds").read_text()))
        except Exception:
            pass
        for t, f in dumps(seed):
            a = analyse_dump(f, is_main)
            for k, v in a.items():
                if k.startswith("_"):
                    continue
                series.setdefault(k, {}).setdefault(t, []).append(v)
                if 500 <= t <= 1000:
                    dump_vals.setdefault(k, []).append(v)
            if 500 <= t <= 1000:
                pooled_land += a["_land"]
    pooled_land.sort()
    return dict(log=per_seed_log, caps=caps, secs=secs, series=series, land=pooled_land,
                dump=dump_vals, residual_lines=residual_lines)


def cell(v):
    return f"{st.mean(v):.4g} [{min(v):.3g}..{max(v):.3g}]" if v else "–"


runs = [(Path(r).name, run_summary(r)) for r in sys.argv[1:]]
names = [n for n, _ in runs]
print("| metric | " + " | ".join(names) + " |")
print("|---" * (len(names) + 1) + "|")
for k in LOG:
    print(f"| {k} | " + " | ".join(cell(s['log'].get(k)) for _, s in runs) + " |")
print("| runtime s | " + " | ".join(cell(s["secs"]) for _, s in runs) + " |")
print("| cap: additions over the cap per run (sum over seeds) | " + " | ".join(f"{sum(c[1] for c in s['caps'])} ({cell([c[1] for c in s['caps']])})" for _, s in runs) + " |")
print("| additions without receiving crust per run (sum) | " + " | ".join(str(sum(c[3] for c in s["caps"])) for _, s in runs) + " |")
print("| snapshots with a ledger residual ≥ 0.005 Gt/yr | " + " | ".join(str(s["residual_lines"]) for _, s in runs) + " |")
for k in runs[0][1]["dump"]:
    print(f"| {k} (dumps 500–1000) | " + " | ".join(cell(s['dump'].get(k)) for _, s in runs) + " |")
for p in (0.5, 0.9, 0.99):
    print(f"| land p{int(p*100)} m (pooled 500–1000) | " + " | ".join(f"{q(s['land'], p):.0f}" for _, s in runs) + " |")
print()
for k in ("felsic of continental (true units)", "continental volume (km·cells)", "continental > 50 km %", "> 75 km %", "thickest km"):
    print(f"\n{k} by time (mean over seeds)")
    print("| t | " + " | ".join(names) + " |")
    print("|---" * (len(names) + 1) + "|")
    ts = sorted(runs[0][1]["series"].get(k, {}))
    for t in ts:
        print(f"| {t:.0f} | " + " | ".join(f"{st.mean(s['series'][k][t]):.4g}" if t in s['series'].get(k, {}) else "–" for _, s in runs) + " |")
