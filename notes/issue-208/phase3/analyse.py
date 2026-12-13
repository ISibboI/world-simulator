#!/usr/bin/env python3
"""Summarises #208 phase 3 runs against a baseline:
`analyse.py NEW_DIR BASE_DIR [NEW_LABEL BASE_LABEL]` (run directories of `runs`, with
seed-*/log.txt, seed-*/seconds and the `--cell-dump` CSVs). Per snapshot (mean and min–max over
seeds): mantle temperature and heat flows (new runs only; the log line is new), oceanic crust
thickness and depths of young and old sea floor (from the cell dumps), land, freeboard, flooded
continental crust, sea level, plate speed/count/largest plate, continental area and felsic mass,
eclogite foundering, arcs and new sea floor, temperature, pCO₂; means over 200–1000 Myr with
paired per-seed differences (and Welch's t on the per-seed means); closure; runtime."""
import csv
import math
import re
import statistics
import sys
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|inf|-inf)"
ANSI = re.compile(r"\x1b\[[0-9;]*m")
SNAP = re.compile(r"world_simulator: t = +" + NUM + r" Myr \| continental +" + NUM + r"% \| land +"
                  + NUM + r"% .*mean speed +" + NUM + r" cm/yr \| " + NUM
                  + r" plates .*largest " + NUM + r"%, " + NUM + r" plumes")
FREEBOARD = re.compile(r"sea level +" + NUM + r" m .*crust of continental origin +" + NUM
                       + r"% of the surface, " + NUM + r"% flooded, freeboard +" + NUM + " m")
FELSIC = re.compile(r"crust mass \(Gt\): .*felsic " + NUM)
TEMP = re.compile(r"temperature global +" + NUM + r" °C")
SNAPCARBON = re.compile(r"    carbon: pCO₂ " + NUM + r" bar .*sources " + NUM + r" Tmol/yr \(ridges "
                        + NUM + r", arcs " + NUM + r", plumes " + NUM + r", metamorphic " + NUM
                        + r"\) \| sinks " + NUM + r" \(land " + NUM + r", seafloor " + NUM)
STEPCARBON = re.compile(r"planet: carbon: pCO₂ " + NUM + r" bar .*time=" + NUM)
STEPCLIMATE = re.compile(r"climate: mean " + NUM + r" °C.*time=" + NUM)
BUDGET = re.compile(r"crust mass budget \(Gt/yr\): new sea floor " + NUM + r", arcs " + NUM)
FOUNDER = re.compile(r"eclogite foundering " + NUM)
CLOSURE = re.compile(r"closure residual " + NUM + r" mol \(" + NUM)
MANTLE = re.compile(r"mantle: T_p " + NUM + r" °C \| radiogenic heat mantle " + NUM
                    + r" TW, crust " + NUM + r" TW .*core " + NUM + r" TW \| loss oceanic " + NUM
                    + r" TW, continental " + NUM + r" TW, Urey ratio " + NUM
                    + r" \| surface heat flow " + NUM + r" TW, " + NUM + r" mW/m²")

AREA = 4 * math.pi * 6.371e6 ** 2


def gdh1_q(age):
    """GDH1 heat flow (W/m²) at the reference mantle temperature."""
    age = max(age, 0.5)
    return 1e-3 * (510 / math.sqrt(age) if age <= 55 else 48 + 96 * math.exp(-0.0278 * age))


def parse_log(path):
    snaps, steps, climate = [], {}, {}
    current = None
    for line in ANSI.sub("", path.read_text(errors="replace")).splitlines():
        if m := SNAP.search(line):
            v = [float(x) for x in m.groups()]
            current = dict(time=v[0], continental=v[1], land=v[2], speed=v[3], plates=v[4],
                           largest=v[5], plumes=v[6])
            snaps.append(current)
            continue
        if m := STEPCARBON.search(line):
            steps[float(m.group(2))] = float(m.group(1))
        if m := STEPCLIMATE.search(line):
            climate[float(m.group(2))] = float(m.group(1))
        if current is None:
            continue
        if m := FREEBOARD.search(line):
            v = [float(x) for x in m.groups()]
            current.update(sealevel=v[0], flooded=v[2], freeboard=v[3])
        if m := FELSIC.search(line):
            current["felsic"] = float(m.group(1)) / 1e9
        if m := TEMP.search(line):
            current["T"] = float(m.group(1))
        if m := SNAPCARBON.search(line):
            v = [float(x) for x in m.groups()]
            current.update(pco2=v[0], sources=v[1], ridges=v[2], arcs_c=v[3], sinks=v[6],
                           land_sink=v[7], seafloor_sink=v[8])
        if m := BUDGET.search(line):
            current.update(newfloor=float(m.group(1)), arcs=float(m.group(2)))
            fm = FOUNDER.search(line)
            current["founder"] = -float(fm.group(1)) if fm else 0.0
        if m := CLOSURE.search(line):
            current["closure"] = abs(float(m.group(2)))
        if m := MANTLE.search(line):
            v = [float(x) for x in m.groups()]
            current.update(Tp=v[0], Hm=v[1], Hc=v[2], loss_oc=v[4], loss_ct=v[5], urey=v[6],
                           surface=v[7], q=v[8])
    return snaps, steps, climate


def parse_dump(path):
    """Oceanic crust thickness (km, class 2), mean depth (m) of sea floor < 5 Myr and ≥ 100 Myr,
    mean sea-floor age, and the mantle's heat loss (TW, GDH1 of the thermal ages for oceanic
    and transitional cells, 30 mW/m² for continental, both at the reference temperature)."""
    thick, young, old, ages = [], [], [], []
    loss = 0.0
    n = 0
    with path.open() as handle:
        for row in csv.DictReader(handle):
            n += 1
            cls = int(row["cls"])
            age = float(row["age"])
            if cls == 2:
                thick.append(float(row["thick"]) / 1e3)
                ages.append(age)
                elev = float(row["elev"])
                if age < 5:
                    young.append(elev)
                elif age >= 100:
                    old.append(elev)
            loss += gdh1_q(age) if cls != 0 else 0.030
    mean = lambda xs: sum(xs) / len(xs) if xs else float("nan")
    return dict(oc_thick=mean(thick), ridge_depth=mean(young), old_depth=mean(old),
                ocean_age=mean(ages), loss_ref=loss * AREA / n / 1e12)


def load(run):
    seeds = {}
    for d in sorted(Path(run).glob("seed-*")):
        log = d / "log.txt"
        if not log.exists():
            continue
        snaps, steps, climate = parse_log(log)
        for s in snaps:
            dump = d / f"cells_{int(s['time']):05d}.csv"
            if dump.exists():
                s.update(parse_dump(dump))
        secs = d / "seconds"
        seeds[int(d.name.split("-")[1])] = dict(
            snaps={s["time"]: s for s in snaps}, steps=steps, climate=climate,
            seconds=float(secs.read_text()) if secs.exists() else float("nan"))
    return seeds


def stat(values):
    values = [v for v in values if v is not None and not math.isnan(v)]
    if not values:
        return "–"
    m = statistics.mean(values)
    return f"{m:.4g} ({min(values):.4g}–{max(values):.4g})"


def welch(a, b):
    if len(a) < 2 or len(b) < 2:
        return float("nan")
    va, vb = statistics.variance(a), statistics.variance(b)
    se = math.sqrt(va / len(a) + vb / len(b))
    return (statistics.mean(a) - statistics.mean(b)) / se if se > 0 else float("nan")


KEYS = ["Tp", "Hm", "Hc", "loss_oc", "loss_ct", "urey", "surface", "q", "loss_ref", "oc_thick",
        "ridge_depth", "old_depth", "ocean_age", "land", "freeboard", "flooded", "sealevel",
        "speed", "plates", "largest", "continental", "felsic", "founder", "arcs", "newfloor",
        "T", "pco2", "ridges", "arcs_c", "sources", "land_sink", "seafloor_sink"]


def main():
    new, base = load(sys.argv[1]), load(sys.argv[2])
    labels = sys.argv[3:5] if len(sys.argv) >= 5 else ["new", "base"]
    times = sorted({t for s in new.values() for t in s["snaps"]})
    for key in KEYS:
        print(f"\n## {key}  ({labels[0]} | {labels[1]})")
        for t in times:
            a = [s["snaps"][t].get(key) for s in new.values() if t in s["snaps"]]
            b = [s["snaps"][t].get(key) for s in base.values() if t in s["snaps"]]
            print(f"{t:6.0f}  {stat(a):32s} | {stat(b)}")
    print("\n## means over 200–1000 Myr (per-seed means of the snapshots; paired difference, Welch t)")
    for key in KEYS:
        def per_seed(seeds):
            out = {}
            for k, s in seeds.items():
                vals = [v.get(key) for t, v in s["snaps"].items() if 200 <= t <= 1000]
                vals = [x for x in vals if x is not None and not math.isnan(x)]
                if vals:
                    out[k] = statistics.mean(vals)
            return out
        a, b = per_seed(new), per_seed(base)
        if not a:
            continue
        paired = [a[k] - b[k] for k in a if k in b]
        line = f"{key:14s} {stat(list(a.values())):30s} | {stat(list(b.values())):30s}"
        if paired:
            line += f" | Δ {statistics.mean(paired):+.4g} (seeds {min(paired):+.4g}..{max(paired):+.4g}), t {welch(list(a.values()), list(b.values())):+.2f}"
        print(line)
    for label, seeds in zip(labels, (new, base)):
        steps_t = [statistics.mean([c for t, c in s["climate"].items() if 200 <= t <= 1000])
                   for s in seeds.values() if s["climate"]]
        co2 = [statistics.mean([c for t, c in s["steps"].items() if 200 <= t <= 1000])
               for s in seeds.values() if s["steps"]]
        cold = [min(s["climate"].values()) for s in seeds.values() if s["climate"]]
        hot = [max(s["climate"].values()) for s in seeds.values() if s["climate"]]
        closure = [max((v.get("closure", 0) for v in s["snaps"].values()), default=0)
                   for s in seeds.values()]
        print(f"\n{label}: T 200–1000 (steps) {stat(steps_t)}, coldest {stat(cold)}, warmest "
              f"{stat(hot)}, pCO₂ 200–1000 {stat(co2)}, max closure {max(closure):.2g}, runtime s "
              f"{stat([s['seconds'] for s in seeds.values()])}")


if __name__ == "__main__":
    main()
