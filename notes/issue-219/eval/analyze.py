"""#219 evaluation: compares runs with true polar wander against the baseline (off), from the
snapshot logs and cell dumps. Usage: analyze.py ON_DIR OFF_DIR [SEEDS] [T_MAX]"""
import csv
import math
import re
import statistics
import sys
from datetime import datetime
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?)"


def grab(pattern, line, cast=float):
    m = re.search(pattern, line)
    return cast(m.group(1)) if m else math.nan


def parse_log(path, t_max):
    snaps = {}
    current = None
    stamps = {}
    with open(path, errors="replace") as f:
        for line in f:
            m = re.search(r"INFO world_simulator: t = +([0-9.]+) Myr \| continental +" + NUM + r"% \| land +" + NUM
                          + r"% \| mean ocean age +" + NUM + r" Myr.*mean speed +" + NUM + r" cm/yr \| (\d+) plates", line)
            if m:
                t = float(m.group(1))
                if t > t_max + 1e-6:
                    break
                current = snaps.setdefault(t, {})
                current.update(cont=float(m.group(2)), land=float(m.group(3)), age_mean=float(m.group(4)),
                               speed=float(m.group(5)), plates=int(m.group(6)))
                stamps[t] = datetime.fromisoformat(line[:26])
                continue
            if current is None:
                continue
            body = line[line.find("world_simulator:") + 16:] if "world_simulator:" in line else line
            if "INFO world_simulator:     " not in line:
                continue
            if "ocean age median" in body:
                current["age_median"] = grab(r"median +" + NUM, body)
                current["speed_rms"] = grab(r"RMS of plates > 1% +" + NUM, body)
                current["speed_max"] = grab(r"max +" + NUM + r", 99%", body)
            elif body.strip().startswith("trenches"):
                current["trenches"] = grab(r"trenches " + NUM + " km", body)
                current["ridges"] = grab(r"ridges " + NUM + " km", body)
                current["collisions"] = grab(r"collisions " + NUM + " km", body)
            elif "sea-level budget" in body:
                current["sea_unexplained"] = grab(r"unexplained " + NUM, body)
            elif "crust mass budget" in body:
                current["new_floor_rate"] = grab(r"new sea floor " + NUM, body)
                current["subducted_oceanic_rate"] = grab(r"subducted oceanic " + NUM, body)
            elif body.strip().startswith("gaps filled"):
                current["gap_new"] = grab(r"filled: " + NUM + " new sea floor", body)
                current["gap_shared"] = grab(NUM + r" shared", body)
            elif body.strip().startswith("crust mass (Gt)"):
                current["mass_continental"] = grab(r"continental " + NUM, body)
                current["mass_oceanic"] = grab(r"oceanic " + NUM, body)
            elif "continental crust masses" in body:
                current["largest_continent"] = grab(r"continental crust masses \d+ \(\d+ specks, largest " + NUM, body)
            elif body.strip().startswith("temperature global"):
                current["t_global"] = grab(r"global +" + NUM, body)
                current["t_equator"] = grab(r"equator +" + NUM, body)
                current["t_poles"] = grab(r"poles +" + NUM, body)
                current["frozen"] = grab(r"permanently frozen +" + NUM, body)
            elif body.strip().startswith("land precipitation"):
                current["land_precip"] = grab(r"land precipitation " + NUM, body)
            elif body.strip().startswith("sea ice"):
                current["sea_ice"] = grab(r"area " + NUM, body)
            elif body.strip().startswith("snow on land"):
                current["snow_perennial"] = grab(r"perennial " + NUM, body)
            elif body.strip().startswith("carbon: pCO"):
                current["pco2"] = grab(r"pCO₂ " + NUM, body)
                current["sinks_land"] = grab(r"land " + NUM, body)
            elif body.strip().startswith("polar wander:"):
                for key, pat in [("pw_rate", r"rate " + NUM), ("pw_max", r"max " + NUM), ("pw_total", r"total " + NUM),
                                 ("pw_path", r"path " + NUM), ("pw_align", r"alignment " + NUM), ("pw_lag", r"lag " + NUM),
                                 ("pw_spread", r"\(C-A\)/Ma² " + NUM), ("pw_gap", r"\(C-B\)/Ma² " + NUM),
                                 ("pw_T", r"T " + NUM + " kyr")]:
                    current[key] = grab(pat, body)
            elif body.strip().startswith("latitudes"):
                current["slab_polarity"] = grab(r"slabs \(geoid-weighted\) " + NUM, body)
            elif body.strip().startswith("regolith (rock"):
                current["regolith_cold_median"] = grab(r"cold < 0 °C [0-9.]+/" + NUM, body)
    times = sorted(stamps)
    wall = (stamps[times[-1]] - stamps[times[0]]).total_seconds() if len(times) > 1 else math.nan
    return snaps, wall, times[-1] if times else 0.0


def parse_cells(path):
    land, land_sum, tropical, cont, cont_sum = 0, 0.0, 0, 0, 0.0
    with open(path) as f:
        for row in csv.DictReader(f):
            s = math.sin(math.radians(float(row["lat"])))
            if row["ocean"] == "0":
                land += 1
                land_sum += s * s
                tropical += abs(float(row["lat"])) < 30.0
            if row["cls"] == "0":
                cont += 1
                cont_sum += s * s
    nan = math.nan
    return {"land_sin2": land_sum / land if land else nan, "cont_sin2": cont_sum / cont if cont else nan,
            "tropical_land": tropical / land if land else nan}


def load(arm_dir, seeds, t_max):
    data = {}
    for seed in seeds:
        d = Path(arm_dir) / f"seed-{seed}"
        if not (d / "log.txt").exists():
            continue
        snaps, wall, last = parse_log(d / "log.txt", t_max)
        for t, values in snaps.items():
            cells = d / f"cells_{int(round(t)):05d}.csv"
            if cells.exists() and t > 0:
                values.update(parse_cells(cells))
        data[seed] = (snaps, wall, last)
    return data


def summary(values):
    values = [v for v in values if not math.isnan(v)]
    if not values:
        return "—"
    values.sort()
    q = statistics.quantiles(values, n=4) if len(values) > 1 else [values[0]] * 3
    return f"{statistics.median(values):.4g} [{q[0]:.4g}, {q[2]:.4g}]"


def main():
    on_dir, off_dir = sys.argv[1], sys.argv[2]
    seeds = range(int(sys.argv[3])) if len(sys.argv) > 3 else range(8)
    t_max = float(sys.argv[4]) if len(sys.argv) > 4 else 1000.0
    arms = {"on": load(on_dir, seeds, t_max), "off": load(off_dir, seeds, t_max)}
    for name, data in arms.items():
        print(f"{name}: seeds {sorted(data)}, last snapshot {[data[s][2] for s in sorted(data)]}, "
              f"wall s to the last {[round(data[s][1]) for s in sorted(data)]}")
    keys = ["cont", "land", "age_mean", "age_median", "speed", "speed_rms", "speed_max", "plates", "trenches",
            "ridges", "collisions", "largest_continent", "mass_continental", "mass_oceanic", "new_floor_rate",
            "subducted_oceanic_rate", "sea_unexplained", "t_global", "t_equator", "t_poles", "frozen", "sea_ice",
            "snow_perennial", "land_precip", "pco2", "sinks_land", "regolith_cold_median", "land_sin2", "cont_sin2",
            "tropical_land", "slab_polarity", "pw_rate", "pw_max", "pw_total", "pw_path", "pw_align", "pw_lag",
            "pw_spread", "pw_gap", "pw_T"]
    print("\nper seed: time mean over snapshots 100..T (median [IQR] of the seeds) | value at T")
    print(f"{'metric':24s} {'on (time mean)':>30s} {'off (time mean)':>30s} | {'on at T':>26s} {'off at T':>26s}")
    for key in keys:
        cols = []
        for at_end in (False, True):
            for name in ("on", "off"):
                per_seed = []
                for seed, (snaps, _, last) in arms[name].items():
                    times = [t for t in snaps if 0 < t <= t_max and key in snaps[t]]
                    if not times:
                        continue
                    if at_end:
                        if t_max in snaps and key in snaps[t_max]:
                            per_seed.append(snaps[t_max][key])
                    else:
                        per_seed.append(statistics.fmean(snaps[t][key] for t in times))
                cols.append(summary(per_seed))
        print(f"{key:24s} {cols[0]:>30s} {cols[1]:>30s} | {cols[2]:>26s} {cols[3]:>26s}")
    # Gap fills per Myr between the first and last snapshot (cumulative counters).
    print("\ngap fills per Myr (100..T): new sea floor / shared")
    for name in ("on", "off"):
        rows = []
        for seed, (snaps, _, _) in arms[name].items():
            if 100.0 in snaps and t_max in snaps:
                dt = t_max - 100.0
                rows.append((snaps[t_max]["gap_new"] - snaps[100.0]["gap_new"]) / dt)
                rows.append((snaps[t_max]["gap_shared"] - snaps[100.0]["gap_shared"]) / dt)
        print(f"  {name}: new {summary(rows[0::2])}, shared {summary(rows[1::2])}")
    # Mean polar wander rate per seed from the path.
    print("\npolar wander per seed: mean rate (path / time), max rate, net total at T, initial alignment, lag samples")
    for seed, (snaps, _, last) in arms["on"].items():
        s = snaps.get(last, {})
        if "pw_path" not in s:
            continue
        lags = [snaps[t].get("pw_lag", math.nan) for t in sorted(snaps) if t > 0]
        totals = [snaps[t].get("pw_total", math.nan) for t in sorted(snaps) if t > 0]
        print(f"  seed {seed}: {s.get('pw_path', math.nan) / max(last - 2, 1):.3f} °/Myr, max {s.get('pw_max', math.nan):.2f}, "
              f"total {s.get('pw_total', math.nan):.1f}°, path {s.get('pw_path', math.nan):.0f}°, alignment "
              f"{s.get('pw_align', math.nan):.1f}°, lag mean {statistics.fmean(lags):.2f}° max {max(lags):.2f}°, "
              f"total by snapshot {[round(x) for x in totals]}")


if __name__ == "__main__":
    main()
