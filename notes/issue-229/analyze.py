#!/usr/bin/env python3
"""Compare the #229 arms: per-step carbon/climate lines and per-snapshot magmatism/O₂ lines.

usage: analyze.py NAME=DIR [NAME=DIR ...]   (DIR holds seed-*/log.txt)
"""
import glob, re, statistics as st, sys

CARBON = re.compile(r"carbon: pCO₂ ([\d.]+) bar .*?sources ([\d.]+) Tmol/yr \(ridges ([\d.]+), arcs ([\d.]+), plumes ([\d.]+), metamorphic ([\d.]+)\) \| sinks ([\d.]+) .*time=([\d.]+)")
CLIMATE = re.compile(r"climate: mean ([-\d.]+) °C.*reduced gases ([-\d.]+) W/m², volcanic aerosol source ([\d.]+) .*time=([\d.]+)")
SNAP = re.compile(r"t = +([\d.]+) Myr")
TAILS = re.compile(r"plume tails ([\d.]+) \|.*?([\d.e+]+) km³ tail crust")
VOLC = re.compile(r"O₂ sinks .*?volcanic [\d.]+ of ([\d.]+)")
WINDOWS = [(0, 100), (100, 500), (500, 1000)]
KEYS = ["pco2", "src", "plumes", "arcs", "ridges", "T", "redgas", "aerosol"]

def read(path):
    steps, snaps, t = {}, {}, 0.0
    for line in open(path, errors="replace"):
        if m := CARBON.search(line):
            p, s, r, a, pl, me, si, time = map(float, m.groups())
            steps.setdefault(time, {}).update(pco2=p, src=s, ridges=r, arcs=a, plumes=pl)
        elif m := CLIMATE.search(line):
            T, g, ae, time = map(float, m.groups())
            steps.setdefault(time, {}).update(T=T, redgas=g, aerosol=ae)
        elif m := SNAP.search(line):
            t = float(m.group(1))
        elif m := TAILS.search(line):
            snaps.setdefault(t, {})["tails"] = float(m.group(1))
        elif m := VOLC.search(line):
            snaps.setdefault(t, {})["volc_o2"] = float(m.group(1))
    return steps, snaps

def window_mean(steps, key, lo, hi):
    v = [d[key] for t, d in steps.items() if lo < t <= hi and key in d]
    return st.mean(v) if v else float("nan")

def fmt(v):
    return f"{st.mean(v):.3g} ± {st.stdev(v):.2g}" if len(v) > 1 else (f"{v[0]:.3g}" if v else "–")

arms = dict(a.split("=", 1) for a in sys.argv[1:])
data = {n: [read(f) for f in sorted(glob.glob(f"{d}/seed-*/log.txt"))] for n, d in arms.items()}
for lo, hi in WINDOWS:
    print(f"\n### {lo}–{hi} Myr (mean over steps, then mean ± sd over seeds)\n")
    print("| quantity | " + " | ".join(f"{n} (n={len(data[n])})" for n in arms) + " |")
    print("|---|" + "---|" * len(arms))
    for k in KEYS:
        print(f"| {k} | " + " | ".join(fmt([window_mean(s, k, lo, hi) for s, _ in data[n]]) for n in arms) + " |")
    for k in ["tails", "volc_o2"]:
        row = []
        for n in arms:
            v = [st.mean([d[k] for t, d in sn.items() if lo < t <= hi and k in d] or [float("nan")]) for _, sn in data[n]]
            row.append(fmt(v))
        print(f"| {k} (snapshots) | " + " | ".join(row) + " |")
print("\n### per seed, 500–1000 Myr: pCO₂ (bar), plumes (Tmol/yr), T (°C)\n")
for n in arms:
    print(n, [(round(window_mean(s, "pco2", 500, 1000), 3), round(window_mean(s, "plumes", 500, 1000), 3), round(window_mean(s, "T", 500, 1000), 2)) for s, _ in data[n]])
