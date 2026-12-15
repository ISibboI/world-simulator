#!/usr/bin/env python3
"""#273 plate and dispersal analysis: `plates.py LABEL=DIR ... [--base LABEL] [--from T0] [--to T1]`.

Per run (a `runs` output directory with seed-*/cells_*.csv and seed-*/log.txt), per seed over
the snapshots T0..T1 (default 200..1000 Myr):
  P1  share of continental-origin cells (cls 0) on the plate carrying most of them (mean, %)
  P2  largest plate's share of the sphere (mean, %)
  above50  fraction of snapshots with P1 > 50 %;  tenure  longest run of P1 > 50 % (Myr)
  dispersals  number of times P1 falls below 40 % after having been above 60 %
  plates  plate count (from the dumps)
  thick  median thickness of continental-origin crust (km); flooded  share of it under the ocean
  big_breaks  stress breakups (log, debug) of parents >= 15 % of the sphere; deep  of those with
  a piece >= 25 % of the parent
Comparisons against the base label: paired exact sign-flip permutation test (two-sided), Holm
over P1 and P2."""
import csv, itertools, re, statistics, sys
from pathlib import Path

ANSI = re.compile(r"\x1b\[[0-9;]*m")
BROKE = re.compile(r"Overloaded plate broke.*?cells=(\d+) parent=(\d+).*?time=([0-9.e+-]+)")


def dump_stats(path):
    plates, cont, n = {}, {}, 0
    thick, flooded = [], 0
    with open(path) as f:
        for row in csv.DictReader(f):
            n += 1
            p = row["plate"]
            plates[p] = plates.get(p, 0) + 1
            if row["cls"] == "0":
                cont[p] = cont.get(p, 0) + 1
                thick.append(float(row["thick"]) / 1e3)
                flooded += row["ocean"] in ("1", "true")
    ctot = sum(cont.values())
    return dict(P1=100 * max(cont.values()) / ctot if ctot else 0.0,
                P2=100 * max(plates.values()) / n, plates=len(plates),
                thick=statistics.median(thick) if thick else 0.0,
                flooded=100 * flooded / ctot if ctot else 0.0)


def seed_stats(seed_dir, t0, t1, cache):
    snaps = []
    for path in sorted(seed_dir.glob("cells_*.csv")):
        t = int(path.stem.split("_")[1])
        if t0 <= t <= t1:
            key = str(path)
            if key not in cache:
                cache[key] = dump_stats(path)
            snaps.append((t, cache[key]))
    if not snaps:
        return None
    out = {k: statistics.mean(s[k] for _, s in snaps) for k in ("P1", "P2", "plates", "thick", "flooded")}
    p1 = [s["P1"] for _, s in snaps]
    step = snaps[1][0] - snaps[0][0] if len(snaps) > 1 else 0
    out["above50"] = 100 * sum(x > 50 for x in p1) / len(p1)
    out["P1max"] = max(p1)
    out["P1min"] = min(p1)
    out["series"] = [(t, s["P1"], s["P2"]) for t, s in snaps]
    run = best = 0  # tenure: longest run of consecutive snapshots with P1 > 50 %
    for x in p1:
        run = run + 1 if x > 50 else 0
        best = max(best, run)
    out["tenure"] = best * step
    disp, high = 0, False
    for x in p1:
        if x > 60:
            high = True
        elif x < 40 and high:
            disp += 1
            high = False
    out["dispersals"] = disp
    big = deep = 0
    log = seed_dir / "log.txt"
    if log.exists():
        cells = 0
        for line in ANSI.sub("", log.read_text(errors="replace")).splitlines():
            if m := BROKE.search(line):
                piece, parent, t = int(m.group(1)), int(m.group(2)), float(m.group(3))
                if not (t0 <= t <= t1):
                    continue
                if cells == 0:
                    cells = len(list((seed_dir).glob("cells_*.csv"))) and sum(1 for _ in open(next(seed_dir.glob("cells_*.csv")))) - 1
                if parent >= 0.15 * cells:
                    big += 1
                    deep += piece >= 0.25 * parent
    out["big_breaks"], out["deep"] = big, deep
    return out


def signflip(diffs):
    n = len(diffs)
    obs = abs(sum(diffs))
    count = sum(abs(sum(d * s for d, s in zip(diffs, signs))) >= obs - 1e-12
                for signs in itertools.product((1, -1), repeat=n))
    return count / 2 ** n


def main():
    args, base, t0, t1 = [], None, 200, 1000
    it = iter(sys.argv[1:])
    for a in it:
        if a == "--base":
            base = next(it)
        elif a == "--from":
            t0 = float(next(it))
        elif a == "--to":
            t1 = float(next(it))
        else:
            args.append(a.split("=", 1))
    cache, runs = {}, {}
    for label, d in args:
        runs[label] = {}
        for sd in sorted(Path(d).glob("seed-*")):
            s = seed_stats(sd, t0, t1, cache)
            if s:
                runs[label][int(sd.name.split("-")[1])] = s
    keys = ["P1", "P1max", "P1min", "P2", "above50", "tenure", "dispersals", "plates", "big_breaks", "deep", "thick", "flooded"]
    print(f"means over {t0:.0f}-{t1:.0f} Myr; per-seed values in brackets")
    for label, seeds in runs.items():
        print(f"\n== {label} ({len(seeds)} seeds)")
        for k in keys:
            vals = [seeds[s][k] for s in sorted(seeds)]
            line = f"  {k:11s} {statistics.mean(vals):8.2f}  [" + " ".join(f"{v:.1f}" for v in vals) + "]"
            if base and label != base:
                common = sorted(set(seeds) & set(runs[base]))
                diffs = [seeds[s][k] - runs[base][s][k] for s in common]
                if diffs:
                    line += f"  diff {statistics.mean(diffs):+.2f} p {signflip(diffs):.4f}"
            print(line)
    with open("plates-series.csv", "w") as f:
        f.write("label,seed,time,P1,P2\n")
        for label, seeds in runs.items():
            for seed in sorted(seeds):
                for t, a, b in seeds[seed]["series"]:
                    f.write(f"{label},{seed},{t},{a:.2f},{b:.2f}\n")
    if base:
        print("\nHolm over P1, P2 per variant:")
        for label, seeds in runs.items():
            if label == base:
                continue
            common = sorted(set(seeds) & set(runs[base]))
            ps = sorted((signflip([seeds[s][k] - runs[base][s][k] for s in common]), k) for k in ("P1", "P2"))
            holm = [min(1.0, ps[0][0] * 2), min(1.0, max(ps[0][0] * 2, ps[1][0]))]
            print(f"  {label}: " + ", ".join(f"{k} Holm p {h:.4f}" for (p, k), h in zip(ps, holm)))


if __name__ == "__main__":
    main()
