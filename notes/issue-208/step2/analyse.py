#!/usr/bin/env python3
"""#208 step 2 analysis: `analyse.py LABEL=DIR ... [--base LABEL] [--from T0] [--to T1]`.

Per run (a `runs` output directory with seed-*/log.txt and `--cell-dump` CSVs), per seed the
mean over the snapshots T0..T1 (default 200..1000 Myr) of: mantle T_p, oceanic heat loss (TW)
and the loss normalised to the reference temperature (loss × (1350 − 10)/(T_p − 10)), mean
sea-floor age (area-weighted, oceanic cells of the dumps), plate speed, plate count, trench
cells, buoyant trench share, resisting and absolute-jam shares, land, continental area, felsic
mass, oceanic crust, new sea floor and arcs (Gt/yr), T, pCO₂, closure, runtime; also T_p at
the last snapshot. Comparisons against the base label: paired exact sign-flip permutation
test on the per-seed differences (two-sided; seeds present in both), Holm over the primary
metrics (T_p end, loss at T_ref, sea-floor age, speed)."""
import csv
import itertools
import math
import re
import sys
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|inf|-inf)"
ANSI = re.compile(r"\x1b\[[0-9;]*m")
SNAP = re.compile(r"world_simulator: t = +" + NUM + r" Myr \| continental +" + NUM + r"% \| land +"
                  + NUM + r"% .*mean speed +" + NUM + r" cm/yr \| " + NUM + r" plates")
FELSIC = re.compile(r"crust mass \(Gt\): .*felsic " + NUM)
TEMP = re.compile(r"temperature global +" + NUM + r" °C")
PCO2 = re.compile(r"    carbon: pCO₂ " + NUM + r" bar")
BUDGET = re.compile(r"crust mass budget \(Gt/yr\): new sea floor " + NUM + r", arcs " + NUM)
FOUNDER = re.compile(r"eclogite foundering " + NUM)
CLOSURE = re.compile(r"closure residual " + NUM + r" mol \(" + NUM)
MANTLE = re.compile(r"mantle: T_p " + NUM + r" °C .*loss oceanic " + NUM + r" TW, continental "
                    + NUM + r" TW.*surface heat flow " + NUM + r" TW, " + NUM
                    + r" mW/m² \| oceanic crust " + NUM)
LITHO = re.compile(r"lithosphere: .*trenches " + NUM + r" cells, buoyant " + NUM
                   + r"%, mean slab buoyancy " + NUM + r" \| lower-plate cells " + NUM
                   + r", resisting " + NUM + r"%, absolute " + NUM + "%")
STACK = re.compile(r"collision stacking \(Gt/yr\): " + NUM + r" stacked")
DEFORM = re.compile(r"    deformation: .*speed rms " + NUM + r" max " + NUM + r" cm/yr.*?" + NUM
                    + r" unconverged")
MEGA = re.compile(r"megathrust capped " + NUM + r"% .*pair " + NUM + r"% of the bending \| "
                  + r"bending " + NUM + r"% of the resisting power \| net rotation " + NUM)
UNSETTLED = re.compile(r"unsettled velocity solves " + NUM)
T_S, T_REF = 10.0, 1350.0
PRIMARY = ["Tp_end", "loss_ref", "age", "speed"]


def parse_log(path):
    snaps, current = [], None
    for line in ANSI.sub("", path.read_text(errors="replace")).splitlines():
        if m := SNAP.search(line):
            v = [float(x) for x in m.groups()]
            current = dict(time=v[0], continental=v[1], land=v[2], speed=v[3], plates=v[4])
            snaps.append(current)
            continue
        if current is None:
            continue
        if m := FELSIC.search(line):
            current["felsic"] = float(m.group(1)) / 1e9
        if m := TEMP.search(line):
            current["T"] = float(m.group(1))
        if m := PCO2.search(line):
            current["pco2"] = float(m.group(1))
        if m := BUDGET.search(line):
            current.update(newfloor=float(m.group(1)), arcs=float(m.group(2)))
            fm = FOUNDER.search(line)
            current["founder"] = -float(fm.group(1)) if fm else 0.0
        if m := CLOSURE.search(line):
            current["closure"] = abs(float(m.group(2)))
        if m := MANTLE.search(line):
            v = [float(x) for x in m.groups()]
            current.update(Tp=v[0], loss=v[1], loss_ct=v[2], surface=v[3], q=v[4], oc_km=v[5],
                           loss_ref=v[1] * (T_REF - T_S) / (v[0] - T_S))
        if m := UNSETTLED.search(line):
            current["unsettled_total"] = float(m.group(1))
        if m := STACK.search(line):
            current["stacking"] = float(m.group(1))
        if m := DEFORM.search(line):
            current.update(deform_rms=float(m.group(1)), unconverged=float(m.group(3)))
        if m := MEGA.search(line):
            v = [float(x) for x in m.groups()]
            current.update(capped=v[0], pair=v[1], bend_share=v[2], net_rot=v[3])
        if m := LITHO.search(line):
            v = [float(x) for x in m.groups()]
            current.update(trenches=v[0], buoyant=v[1], slab_b=v[2], lower=v[3], resisting=v[4],
                           absolute=v[5])
    return snaps


def parse_dump(path):
    """Mean sea-floor age (Myr) of the oceanic cells (class 2)."""
    total = n = 0
    with path.open() as handle:
        for row in csv.DictReader(handle):
            if int(row["cls"]) == 2:
                total += float(row["age"])
                n += 1
    return total / n if n else float("nan")


def load(run, t0, t1):
    seeds = {}
    for d in sorted(Path(run).glob("seed-*")):
        log = d / "log.txt"
        if not log.exists() or not (d / "exit").exists() or (d / "exit").read_text().strip() != "0":
            continue
        snaps = parse_log(log)
        # The known hydrology failure (the ocean taken for a lake for one step: the climate
        # blows up, the carbon budget turns NaN): such seeds are excluded and counted.
        if any(math.isnan(s.get("pco2", 0.0)) or s.get("T", 0.0) > 200.0 for s in snaps):
            print(f"excluded (climate failure): {d}", file=sys.stderr)
            continue
        window = [s for s in snaps if t0 <= s["time"] <= t1]
        for s in window:
            dump = d / f"cells_{int(s['time']):05d}.csv"
            if dump.exists():
                s["age"] = parse_dump(dump)
        if not window:
            continue
        keys = set().union(*(s.keys() for s in window)) - {"time"}
        means = {}
        for k in keys:
            values = [s[k] for s in window if k in s and not math.isnan(s[k])]
            if values:
                means[k] = sum(values) / len(values)
        means["Tp_end"] = snaps[-1].get("Tp", float("nan"))
        # Unsettled torque balances per 100 Myr over the whole run (the log's count is
        # cumulative).
        if snaps[-1]["time"] > 0 and "unsettled_total" in snaps[-1]:
            means["unsettled"] = 100.0 * snaps[-1]["unsettled_total"] / snaps[-1]["time"]
        means["closure"] = max((s.get("closure", 0.0) for s in snaps), default=float("nan"))
        secs = d / "seconds"
        means["seconds"] = float(secs.read_text()) if secs.exists() else float("nan")
        seeds[int(d.name.split("-")[1])] = means
    return seeds


def sign_flip_p(diffs):
    """Two-sided exact paired permutation test (sign flips) of the mean difference."""
    n = len(diffs)
    if n == 0:
        return float("nan")
    observed = abs(sum(diffs))
    count = 0
    for signs in itertools.product((1, -1), repeat=n):
        if abs(sum(s * d for s, d in zip(signs, diffs))) >= observed - 1e-12:
            count += 1
    return count / 2 ** n


def holm(pvalues):
    order = sorted(range(len(pvalues)), key=lambda i: pvalues[i])
    adjusted, running = [0.0] * len(pvalues), 0.0
    for rank, i in enumerate(order):
        running = max(running, min(1.0, (len(pvalues) - rank) * pvalues[i]))
        adjusted[i] = running
    return adjusted


METRICS = ["Tp", "Tp_end", "loss", "loss_ref", "loss_ct", "q", "age", "speed", "plates",
           "trenches", "buoyant", "slab_b", "resisting", "absolute", "land", "continental",
           "felsic", "oc_km", "newfloor", "arcs", "founder", "stacking", "deform_rms", "unconverged", "unsettled",
           "capped", "pair", "bend_share", "net_rot", "T", "pco2", "closure", "seconds"]


def main():
    args = sys.argv[1:]
    base, t0, t1 = None, 200.0, 1000.0
    runs = {}
    i = 0
    while i < len(args):
        if args[i] == "--base":
            base = args[i + 1]
            i += 2
        elif args[i] == "--from":
            t0 = float(args[i + 1])
            i += 2
        elif args[i] == "--to":
            t1 = float(args[i + 1])
            i += 2
        else:
            label, run = args[i].split("=", 1)
            runs[label] = load(run, t0, t1)
            i += 1
    print(f"per-seed means over {t0:.0f}–{t1:.0f} Myr; mean (min–max) [n]")
    for metric in METRICS:
        row = [f"{metric:>10}"]
        for label, seeds in runs.items():
            values = [s[metric] for s in seeds.values() if metric in s]
            if values:
                row.append(f"{label}: {sum(values)/len(values):.4g} ({min(values):.3g}–"
                           f"{max(values):.3g}) [{len(values)}]")
        print(" | ".join(row))
    if base is None:
        return
    print(f"\npaired differences against {base} (sign-flip permutation p; Holm over {PRIMARY})")
    for label, seeds in runs.items():
        if label == base:
            continue
        primary_p, lines = [], []
        for metric in METRICS:
            common = sorted(k for k in seeds if k in runs[base] and metric in seeds[k]
                            and metric in runs[base][k])
            if not common:
                continue
            diffs = [seeds[k][metric] - runs[base][k][metric] for k in common]
            p = sign_flip_p(diffs)
            if metric in PRIMARY:
                primary_p.append((metric, p))
            lines.append((metric, sum(diffs) / len(diffs), min(diffs), max(diffs), p, len(common)))
        adjusted = dict(zip([m for m, _ in primary_p], holm([p for _, p in primary_p])))
        print(f"{label}:")
        for metric, mean, lo, hi, p, n in lines:
            extra = f", Holm {adjusted[metric]:.3f}" if metric in adjusted else ""
            print(f"  {metric:>10}: Δ {mean:+.4g} ({lo:+.3g}…{hi:+.3g}) p {p:.4f}{extra} [n={n}]")


if __name__ == "__main__":
    main()
