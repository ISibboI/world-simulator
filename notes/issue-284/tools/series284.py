"""#284: per-seed and per-snapshot series from the logs of two runs (paired by seed).

Usage: python3 series284.py REF RUN [T0 T1]    (directories with seed-*/log.txt)
Prints per-seed means over T0-T1 Myr (default 500-1000) (and differences) and 8-seed means per snapshot for the
continental Moho, felsic melt, continental surface heat flow (log line "crust heat"), the bottom
layer's heat production and the top/bottom ratio (log line "crust heat layers"), and, for runs with
it, the share of heat-aware merges whose pair the heat changed (log line "crust layer merges")."""
import re
import sys
from pathlib import Path

PATTERNS = {
    "Moho cont °C": r"\| Moho ([\d.]+) °C",
    "felsic melt Gt/yr": r"felsic melt up ([\d.]+) Gt/yr",
    "heat flow cont mW/m²": r"surface heat flow continental ([\d.]+) mW/m²",
    "bottom HP µW/m³": r"heat production top [\d.]+ µW/m³, bottom ([\d.]+) µW/m³",
    "top/bottom": r"µW/m³ \(ratio ([\d.]+)\)",
    "bottom felsic": r"bottom layer felsic ([\d.]+), restite",
    "layers/column": r"continental ([\d.]+) layers per column",
    "pair changed": r"pair changed by the heat ([\d.]+)\)",
}


def series(log):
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
    return snaps


def mean(v):
    v = [x for x in v if x == x]
    return sum(v) / len(v) if v else float("nan")


def main():
    ref, run = Path(sys.argv[1]), Path(sys.argv[2])
    t0, t1 = (float(sys.argv[3]), float(sys.argv[4])) if len(sys.argv) > 4 else (500.0, 1000.0)
    seeds = sorted(p.name for p in run.glob("seed-*") if (ref / p.name / "log.txt").exists())
    data = {s: (series(ref / s / "log.txt"), series(run / s / "log.txt")) for s in seeds}
    print(f"per-seed means {t0:g}–{t1:g} Myr: ref / run (run − ref)")
    for k in PATTERNS:
        row = []
        for s in seeds:
            a = mean([x.get(k, float("nan")) for x in data[s][0] if t0 <= x["t"] <= t1])
            b = mean([x.get(k, float("nan")) for x in data[s][1] if t0 <= x["t"] <= t1])
            row.append((a, b))
        diffs = [b - a for a, b in row]
        print(f"{k:22s} " + "  ".join(f"{b - a:+.3g}" for a, b in row)
              + f" | mean {mean([a for a, _ in row]):.4g} / {mean([b for _, b in row]):.4g}"
              + f" ({mean(diffs):+.3g}, {sum(d > 0 for d in diffs)}/{len(diffs)} up)")
    times = sorted({x["t"] for s in seeds for x in data[s][0]})
    print("\n8-seed means per snapshot: ref / run")
    print("t | " + " | ".join(PATTERNS))
    for t in times:
        cells = []
        for k in PATTERNS:
            a = mean([x.get(k, float("nan")) for s in seeds for x in data[s][0] if x["t"] == t])
            b = mean([x.get(k, float("nan")) for s in seeds for x in data[s][1] if x["t"] == t])
            cells.append(f"{a:.3g}/{b:.3g}")
        print(f"{t:g} | " + " | ".join(cells))


main()
