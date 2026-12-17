"""Compares runs (#228): per-seed means over the snapshots from 500 to 1000 Myr of the log metrics.

Usage: python3 compare.py RUN_DIR...  (each with seed-*/log.txt and seed-*/seconds)"""
import re, statistics as st, sys
from pathlib import Path

PATTERNS = {
    "land %": r"\| land +([\d.]+)%",
    "continental %": r"\| continental +([\d.]+)%",
    "T °C": r"temperature global +([-\d.]+) °C",
    "pCO2 bar": r"carbon: pCO₂ ([\d.]+) bar",
    "sea level m": r"sea level ([+-]\d+) m \(dry",
    "plates": r"\| (\d+) plates",
    "speed cm/yr": r"mean speed +([\d.]+) cm/yr",
    "ocean age Myr": r"mean ocean age +([\d.]+) Myr",
    "land max m": r"elevation +-?\d+ m \.\. +(\d+) m",
    "land mean m": r"land mean +(-?\d+) m",
    "collision stacked Gt/yr": r"collision stacked ([+-][\d.]+)",
    "subducted transitional Gt/yr": r"subducted transitional ([+-][\d.]+)",
    "eclogite foundering Gt/yr": r"eclogite foundering ([+-][\d.]+)",
    "LIPs Gt/yr": r"LIPs ([+-][\d.]+),",
    "arcs Gt/yr": r"arcs ([+-][\d.]+), LIPs",
    "transitional crust Gt": r"crust mass \(Gt\): .*transitional ([\d.e+]+), oceanic",
    "cont >50 km %": r"(\d+)% > 50 km",
    "carbon closure": r"closure residual ([-\d.e+]+)",
    "altered lost 1e18": r"altered sea floor \(#234\): reservoir [\d.e+]+ mol \(initial [\d.e+]+, lost ([-\d.e+]+)e18",
    "altered subducted Tmol/yr": r"subducted ([\d.]+) \(",
}

def parse(log):
    snaps, cur = [], None
    for line in open(log, encoding="utf-8"):
        m = re.search(r"t = +([\d.]+) Myr \| continental", line)
        if m:
            cur = {"t": float(m.group(1))}
            snaps.append(cur)
        if cur is None:
            continue
        for k, p in PATTERNS.items():
            if k not in cur:
                mm = re.search(p, line)
                if mm:
                    cur[k] = float(mm.group(1))
    residual = None
    for line in open(log, encoding="utf-8"):
        m = re.search(r"residual ([+-][\d.e+-]+)", line)
        if m and "crust mass budget" in line:
            residual = float(m.group(1))
    return snaps

def summary(run):
    per = {}
    secs = []
    for sd in sorted(Path(run).glob("seed-*")):
        snaps = [s for s in parse(sd / "log.txt") if 500 <= s["t"] <= 1000]
        for k in PATTERNS:
            vals = [s[k] for s in snaps if k in s]
            if vals:
                per.setdefault(k, []).append(st.mean(vals))
        try:
            secs.append(float(open(sd / "seconds").read()))
        except Exception:
            pass
    return per, secs

runs = [(r, *summary(r)) for r in sys.argv[1:]]
print("metric (mean over seeds of 500–1000 Myr means; [min..max] over seeds) | " + " | ".join(Path(r).name for r, _, _ in runs))
for k in PATTERNS:
    cells = []
    for _, per, _ in runs:
        v = per.get(k)
        cells.append(f"{st.mean(v):.4g} [{min(v):.3g}..{max(v):.3g}]" if v else "–")
    print(f"{k} | " + " | ".join(cells))
print("runtime s | " + " | ".join(f"{st.mean(s):.0f} [{min(s):.0f}..{max(s):.0f}]" for _, _, s in runs))
