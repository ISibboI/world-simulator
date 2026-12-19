#!/usr/bin/env python3
"""#208 remainder: reads the snapshot blocks of `runs` outputs (DIR/seed-*/log.txt).

  longrun.py series DIR [--every 500] [--until T]
      per snapshot time (every N Myr): mean (min..max) over the seeds of every quantity below.
  longrun.py compare NEW BASE [--windows 0-100,100-300,200-1000] [--seeds 0-7]
      per window: mean of each seed's snapshot means, paired per-seed differences NEW − BASE
      (mean, range) and an exact sign-flip test (two-sided) on them; Holm over the primaries
      (land, flooded, T, T_p at the end of the window).
  longrun.py status DIR      exit, last snapshot time and runtime per seed.

Quantities (log lines of the snapshot block): mantle (T_p, heat, losses, Urey), oceanic crust
(mean, < 10 Myr), depths of < 5 and ≥ 100 Myr floor, the isostasy terms (#208 piece A), sea-floor
production, plates (speed, count, largest), continents (share, felsic and continental mass,
thickness 10/50/90%), the crust mass budget's terms, water (sea level, ocean share, land,
flooded share and freeboard of the continental crust, the sea-level budget, escape, lake water),
climate (T, ice, pCO₂, sources and sinks, solar constant, day), numerics (carbon closure,
sea-level remainder, unsettled velocity solves, wall time per 100 Myr). Standard library only."""
import itertools
import math
import re
import statistics
import sys
from datetime import datetime
from pathlib import Path

N = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|nan|inf|-inf)"
ANSI = re.compile(r"\x1b\[[0-9;]*m")
STAMP = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?)Z")
PATTERNS = [
    (re.compile(r"world_simulator: t = +" + N + r" Myr \| continental +" + N + r"% \| land +" + N
                + r"% .*mean speed +" + N + r" cm/yr \| " + N + r" plates .*largest +" + N + r"%"),
     ["time", "continental", "land", "speed", "plates", "largest"]),
    (re.compile(r"    sea level +" + N + r" m .*ocean volume " + N + r" km³ \| crust of continental "
                r"origin +" + N + r"% of the surface, " + N + r"% flooded, freeboard +" + N
                + r" m, thickness " + N + "/" + N + "/" + N),
     ["sealevel", "ocean_volume", "cont_origin", "flooded", "freeboard", "h10", "h50", "h90"]),
    (re.compile(r"    mantle: T_p " + N + r" °C \| radiogenic heat mantle " + N + r" TW, crust " + N
                + r" TW .*core " + N + r" TW \| loss oceanic " + N + r" TW, continental " + N
                + r" TW, Urey ratio " + N + r" \| surface heat flow " + N + r" TW.*oceanic crust "
                + N + r" km \(< 10 Myr " + N + r" km\), depth < 5 Myr " + N + r" m, ≥ 100 Myr " + N),
     ["Tp", "H_mantle", "H_crust", "core", "loss_oc", "loss_cont", "urey", "surface_heat",
      "oc_crust", "young_crust", "depth_young", "depth_old"]),
    (re.compile(r"sea-floor isostasy: thermal ×" + N + r", residue " + N + r" m"),
     ["iso_thermal", "iso_residue"]),
    (re.compile(r"sea floor production \(km²/yr\): kinematic " + N + r", created " + N),
     ["prod_kin", "production"]),
    (re.compile(r"crust mass budget \(Gt/yr\): new sea floor " + N + r", arcs " + N),
     ["b_newfloor", "b_arcs"]),
    (re.compile(r"crust mass budget .*subducted sediment " + N), ["b_sub_sed"]),
    (re.compile(r"crust mass budget .*subduction erosion " + N), ["b_sub_eros"]),
    (re.compile(r"crust mass budget .*eclogite foundering " + N), ["b_founder"]),
    (re.compile(r"crust mass budget .*underplating " + N), ["b_underplating"]),
    (re.compile(r"    crust mass \(Gt\): continental " + N + r", .*felsic " + N),
     ["cont_mass", "felsic"]),
    (re.compile(r"sea-level budget .*total " + N + r" \| " + N + r", unexplained " + N),
     ["sl_total", "sl_step", "sl_unexplained"]),
    (re.compile(r"escape: .*lost so far " + N + r" kg"), ["escaped_kg"]),
    (re.compile(r"inland: below sea level " + N + r"% of the surface, ocean " + N + r"%"),
     ["below_sl", "ocean"]),
    (re.compile(r"lake water " + N + r" km³"), ["lake_km3"]),
    (re.compile(r"    temperature global +" + N + r" °C.*permanently frozen +" + N
                + r"%.*solar constant " + N + r" W/m² \| day " + N + r" h"),
     ["T", "ice", "solar", "day"]),
    (re.compile(r"    carbon: pCO₂ " + N + r" bar .*sources " + N + r" Tmol/yr \(ridges " + N
                + r", arcs " + N + r", plumes " + N + r", metamorphic " + N + r"\) \| sinks " + N
                + r" \(land " + N + r", seafloor " + N),
     ["pco2", "sources", "src_ridges", "src_arcs", "src_plumes", "src_meta", "sinks",
      "sink_land", "sink_seafloor"]),
    (re.compile(r"closure residual " + N + r" mol \(" + N), ["closure_mol", "closure"]),
    (re.compile(r"unsettled velocity solves " + N), ["unsettled"]),
]
PRIMARIES = ["land", "flooded", "T", "Tp"]


def num(x):
    try:
        return float(x)
    except ValueError:
        return math.nan


def parse_log(path):
    snaps, current = [], None
    for raw in path.read_text(errors="replace").splitlines():
        line = ANSI.sub("", raw)
        for pattern, names in PATTERNS:
            m = pattern.search(line)
            if not m:
                continue
            values = dict(zip(names, map(num, m.groups())))
            if "time" in values:
                current = values
                s = STAMP.match(line)
                if s:
                    current["wall"] = datetime.fromisoformat(s.group(1)).timestamp()
                snaps.append(current)
            elif current is not None:
                current.update(values)
    for s in snaps:
        if "closure" in s:
            s["closure"] = abs(s["closure"])
        if "escaped_kg" in s:
            s["escaped_m"] = s["escaped_kg"] / 1000.0 / 3.61e14
    for a, b in zip(snaps, snaps[1:]):
        if "wall" in a and "wall" in b and b["time"] > a["time"]:
            b["wall_per_100"] = (b["wall"] - a["wall"]) / (b["time"] - a["time"]) * 100.0
        if "Tp" in a and "Tp" in b and b["time"] > a["time"]:
            b["dTp_per_Gyr"] = (b["Tp"] - a["Tp"]) / (b["time"] - a["time"]) * 1000.0
    return snaps


def load(directory, seeds=None):
    runs = {}
    for seed_dir in sorted(Path(directory).glob("seed-*"), key=lambda p: int(p.name[5:])):
        seed = int(seed_dir.name[5:])
        if seeds is not None and seed not in seeds:
            continue
        log = seed_dir / "log.txt"
        if log.exists():
            runs[seed] = {round(s["time"]): s for s in parse_log(log)}
    return runs


def fmt(x):
    if x is None or (isinstance(x, float) and math.isnan(x)):
        return "–"
    a = abs(x)
    if a != 0 and (a >= 1e5 or a < 1e-2):
        return f"{x:.3g}"
    if a >= 100:
        return f"{x:.0f}"
    if a >= 10:
        return f"{x:.1f}"
    return f"{x:.2f}"


def keys_of(runs):
    keys = []
    for snaps in runs.values():
        for s in snaps.values():
            for k in s:
                if k not in keys and k not in ("time", "wall"):
                    keys.append(k)
    return keys


def series(directory, every, until):
    runs = load(directory)
    times = sorted({t for snaps in runs.values() for t in snaps if t % every == 0 and t <= until})
    keys = keys_of(runs)
    print(f"# {directory}: {len(runs)} seeds; mean (min..max) [n]")
    print("| quantity | " + " | ".join(f"{t} Myr" for t in times) + " |")
    print("|---|" + "---|" * len(times))
    for k in keys:
        cells = []
        for t in times:
            vals = [runs[s][t][k] for s in runs if t in runs[s] and k in runs[s][t]
                    and not math.isnan(runs[s][t][k])]
            if not vals:
                cells.append("–")
                continue
            n = f" [{len(vals)}]" if len(vals) != len(runs) else ""
            cells.append(f"{fmt(statistics.fmean(vals))} ({fmt(min(vals))}..{fmt(max(vals))}){n}")
        print(f"| {k} | " + " | ".join(cells) + " |")


def sign_flip(diffs):
    """Exact two-sided sign-flip test of mean(diffs) = 0."""
    observed = abs(sum(diffs))
    count = total = 0
    for signs in itertools.product((1, -1), repeat=len(diffs)):
        total += 1
        if abs(sum(s * d for s, d in zip(signs, diffs))) >= observed - 1e-12:
            count += 1
    return count / total


def window_mean(snaps, k, lo, hi):
    vals = [s[k] for t, s in snaps.items() if lo <= t <= hi and k in s and not math.isnan(s[k])]
    return statistics.fmean(vals) if vals else None


def compare(new_dir, base_dir, windows, seeds):
    new, base = load(new_dir, seeds), load(base_dir, seeds)
    common = sorted(set(new) & set(base))
    keys = [k for k in keys_of(new) if k in keys_of(base)]
    print(f"# {new_dir} − {base_dir}: seeds {common}")
    for lo, hi in windows:
        print(f"\n## window {lo}–{hi} Myr (mean of the snapshots in it; T_p at its end)")
        print("| quantity | new | base | new − base (min..max) | p (sign flip) |")
        print("|---|---|---|---|---|")
        pvals = {}
        for k in keys:
            pairs = []
            for s in common:
                if k == "Tp":
                    a, b = new[s].get(hi, {}).get(k), base[s].get(hi, {}).get(k)
                else:
                    a, b = window_mean(new[s], k, lo, hi), window_mean(base[s], k, lo, hi)
                if a is not None and b is not None:
                    pairs.append((a, b))
            if not pairs:
                continue
            diffs = [a - b for a, b in pairs]
            p = sign_flip(diffs) if len(diffs) <= 16 else math.nan
            if k in PRIMARIES:
                pvals[k] = p
            print(f"| {k} | {fmt(statistics.fmean(a for a, _ in pairs))} | "
                  f"{fmt(statistics.fmean(b for _, b in pairs))} | {fmt(statistics.fmean(diffs))} "
                  f"({fmt(min(diffs))}..{fmt(max(diffs))}) [{len(diffs)}] | {p:.3f} |")
        if pvals:
            ordered = sorted(pvals.items(), key=lambda kv: kv[1])
            m, adjusted, running = len(ordered), [], 0.0
            for i, (k, p) in enumerate(ordered):
                running = max(running, min(1.0, (m - i) * p))
                adjusted.append(f"{k} {running:.3f}")
            print("\nHolm-adjusted p of the primaries: " + ", ".join(adjusted))


def status(directory):
    for seed_dir in sorted(Path(directory).glob("seed-*"), key=lambda p: int(p.name[5:])):
        log = seed_dir / "log.txt"
        snaps = parse_log(log) if log.exists() else []
        read = lambda name: (seed_dir / name).read_text().strip() if (seed_dir / name).exists() else "?"
        last = snaps[-1]["time"] if snaps else None
        print(f"{seed_dir.name}: exit {read('exit')}, {read('seconds')} s, {read('where')}, "
              f"last snapshot {last} Myr")


def parse_windows(text):
    return [tuple(int(x) for x in w.split("-")) for w in text.split(",")]


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    opts = dict(zip(argv[3::2], argv[4::2])) if argv[1] == "series" else {}
    if argv[1] == "series":
        series(argv[2], int(opts.get("--every", 500)), float(opts.get("--until", 1e9)))
    elif argv[1] == "compare":
        opts = dict(zip(argv[4::2], argv[5::2]))
        windows = parse_windows(opts.get("--windows", "0-100,100-300,200-1000"))
        seeds = None
        if "--seeds" in opts:
            lo, hi = opts["--seeds"].split("-")
            seeds = set(range(int(lo), int(hi) + 1))
        compare(argv[2], argv[3], windows, seeds)
    elif argv[1] == "status":
        status(argv[2])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
