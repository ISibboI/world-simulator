#!/usr/bin/env python3
"""Compares #186 runs: `analyse.py ON_DIR OFF_DIR [MAIN_DIR]` (run directories of `runs`, with
seed-*/log.txt). Per seed the mean over the snapshots of 100–1000 Myr, then ensemble mean and
the paired difference on − off (mean ± standard error over seeds); a time series of ensemble
means per snapshot; and whether "off" reproduces main on the lines both log."""
import math
import re
import sys
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|inf|-inf)"
PATTERNS = {
    "P": (r"global precipitation " + NUM + r", evaporation " + NUM, [0]),
    "E": (r"global precipitation " + NUM + r", evaporation " + NUM, [1]),
    "land P": (r"land precipitation " + NUM, [0]),
    "runoff": (r"\), runoff " + NUM + " m/yr", [0]),
    "sea-ice area %oc": (r"sea ice \(#186\): area " + NUM, [0]),
    "extent N Mar %oc": (r"extent north Mar/Sep " + NUM + "/" + NUM, [0]),
    "extent N Sep %oc": (r"extent north Mar/Sep " + NUM + "/" + NUM, [1]),
    "extent S Mar %oc": (r"south Mar/Sep " + NUM + "/" + NUM, [0]),
    "extent S Sep %oc": (r"south Mar/Sep " + NUM + "/" + NUM, [1]),
    "E prevented m/yr": (r"evaporation it prevents " + NUM, [0]),
    "P >60°": (r"poleward of 60°: precipitation " + NUM, [0]),
    "E >60°": (r"poleward of 60°: precipitation " + NUM + r", evaporation " + NUM, [1]),
    "E ocean >60°": (r"m/yr \(ocean " + NUM + r"\)", [0]),
    "T global": (r"temperature global +" + NUM, [0]),
    "T poles": (r"poles +" + NUM + " °C", [0]),
    "frozen %": (r"permanently frozen +" + NUM, [0]),
    "albedo": (r"planetary albedo " + NUM, [0]),
    "pCO2 bar": (r"carbon: pCO₂ " + NUM, [0]),
    "land weathering Tmol/yr": (r"sinks " + NUM + r" \(land " + NUM, [1]),
    "carbon closure |mol|": (r"closure residual " + NUM + " mol", [0]),
    "lake evap km3/yr": (r"lake evaporation " + NUM + r" km³/yr \(into the air " + NUM, [0]),
    "lake evap to air km3/yr": (r"lake evaporation " + NUM + r" km³/yr \(into the air " + NUM, [1]),
    "snow stored km3": (r"stored " + NUM + " km³", [0]),
    "perennial snow % land": (r"perennial " + NUM + "% of land", [0]),
}
COMPILED = {k: (re.compile(p), i) for k, (p, i) in PATTERNS.items()}
SNAP = re.compile(r"t = +" + NUM + r" Myr")


def parse(log):
    rows, time, row = [], None, {}
    for line in log.read_text(errors="replace").splitlines():
        if m := SNAP.search(line):
            if time is not None:
                rows.append((time, row))
            time, row = float(m.group(1)), {}
            continue
        for key, (rx, idx) in COMPILED.items():
            if key not in row and (m := rx.search(line)):
                row[key] = float(m.groups()[idx[0]])
    if time is not None:
        rows.append((time, row))
    return rows


def seeds(d):
    return {p.parent.name: parse(p) for p in sorted(Path(d).glob("seed-*/log.txt"))}


def window_mean(rows, key):
    vals = [r[key] for t, r in rows if 100 <= t <= 1000 and key in r and r[key] == r[key]]
    if key == "carbon closure |mol|":
        vals = [abs(v) for v in vals]
    return sum(vals) / len(vals) if vals else float("nan")


def stats(values):
    values = [v for v in values if v == v]
    n = len(values)
    if n == 0:
        return float("nan"), float("nan")
    m = sum(values) / n
    se = math.sqrt(sum((v - m) ** 2 for v in values) / (n - 1) / n) if n > 1 else float("nan")
    return m, se


def fmt(x):
    return f"{x:.4g}"


def main():
    on, off = seeds(sys.argv[1]), seeds(sys.argv[2])
    common = sorted(set(on) & set(off))
    print(f"seeds: {len(common)}; window 100–1000 Myr; ± standard error over seeds\n")
    print("| metric | on (#186) | off (= main physics) | on − off |\n|---|---|---|---|")
    for key in PATTERNS:
        a = [window_mean(on[s], key) for s in common]
        b = [window_mean(off[s], key) for s in common]
        d = [x - y for x, y in zip(a, b)]
        (ma, _), (mb, _), (md, sd) = stats(a), stats(b), stats(d)
        print(f"| {key} | {fmt(ma)} | {fmt(mb)} | {fmt(md)} ± {fmt(sd)} |")
    print("\nTime series (ensemble means): t | sea-ice area on/off | E prevented | P>60° on/off "
          "| E ocean>60° on/off | T global on/off | pCO2 on/off")
    times = sorted({t for s in common for t, _ in on[s]})
    for t in times:
        if t % 100:
            continue
        def ens(runs, key):
            v = [r[key] for s in common for tt, r in runs[s] if tt == t and key in r]
            return sum(v) / len(v) if v else float("nan")
        print(f"{t:5.0f} | {fmt(ens(on,'sea-ice area %oc'))}/{fmt(ens(off,'sea-ice area %oc'))} | "
              f"{fmt(ens(on,'E prevented m/yr'))} | {fmt(ens(on,'P >60°'))}/{fmt(ens(off,'P >60°'))} | "
              f"{fmt(ens(on,'E ocean >60°'))}/{fmt(ens(off,'E ocean >60°'))} | "
              f"{fmt(ens(on,'T global'))}/{fmt(ens(off,'T global'))} | "
              f"{fmt(ens(on,'pCO2 bar'))}/{fmt(ens(off,'pCO2 bar'))}")
    # Worst-case water budget: |P − E| / E over all snapshots.
    worst = max((abs(r["P"] - r["E"]) / max(r["E"], 1e-9) for runs in (on, off) for s in common
                 for _, r in runs[s] if "P" in r and "E" in r), default=float("nan"))
    print(f"\nlargest |P − E|/E at a snapshot (2-decimal log rounding): {worst:.4f}")
    if len(sys.argv) > 3:
        main_runs = seeds(sys.argv[3])
        same = diff = 0
        for s in sorted(set(main_runs) & set(off)):
            for (t1, r1), (t2, r2) in zip(main_runs[s], off[s]):
                for key in ("P", "T global", "pCO2 bar", "land P"):
                    if key in r1 and key in r2:
                        if r1[key] == r2[key]:
                            same += 1
                        else:
                            diff += 1
        print(f"off vs main on shared log values: {same} identical, {diff} different")


main()
