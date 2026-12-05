#!/usr/bin/env python3
"""Summarises #240 runs (from #234's script, plus the seafloor cap): `analyse.py NEW_DIR [BASE_DIR]` (run directories of `runs`, with
seed-*/log.txt). Means over 200–1000 Myr per seed, then the ensemble mean ± SD over seeds;
per seed the minimum of the altered-crust reservoir over the snapshots."""
import re
import statistics
import sys
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|inf|-inf)"


def f(x):
    return float(x)


CARBON = re.compile(
    r"carbon: pCO₂ " + NUM + r" bar .*? sources " + NUM + r" Tmol/yr \(ridges " + NUM
    + r", arcs " + NUM + r", plumes " + NUM + r", metamorphic " + NUM + r"\) \| sinks " + NUM
    + r" \(land " + NUM + r", seafloor " + NUM + r"\) \| φ " + NUM + r".*time=" + NUM
)
SNAP = re.compile(r"t = +" + NUM + r" Myr")
TEMP = re.compile(r"temperature global +" + NUM)
RES = re.compile(
    r"carbon reservoirs \(10¹⁸ mol\): exogenic " + NUM + r", sediment carbonate " + NUM
    + r", altered sea floor " + NUM + r", in crust \(marble, wedges\) " + NUM
    + r", source buffers " + NUM + r" \| since the start: from the mantle " + NUM
    + r", into the mantle " + NUM + r" \(lost with crust " + NUM + r"\).*closure residual " + NUM
    + r" mol \(" + NUM
)
ALT = re.compile(
    r"altered sea floor \(#234\): reservoir " + NUM + r"e18 mol \(initial " + NUM + r"e18, lost "
    + NUM + r"e18\) \| uptake " + NUM + r" Tmol/yr, eroded " + NUM + r", subducted " + NUM
    + r" \(" + NUM + r" mol/kg of " + NUM + r" Gt/yr crust\), stacked " + NUM
    + r" \| arcs: wedge " + NUM + r", sediment carbonate " + NUM + r", altered crust " + NUM
    + r" Tmol/yr; altered crust to the mantle " + NUM + r" \| oceanic crust mol/kg: < 20 Myr "
    + NUM + r", 20–60 " + NUM + r", ≥ 60 " + NUM + r", max sample " + NUM
)
CAP = re.compile(r"seafloor cap: alteration depth " + NUM + r" m, " + NUM + r" mol/m² \(" + NUM
                 + r" mol/kg\), uptake " + NUM + r" mol/m², unplaced " + NUM + r" Tmol/yr.*time=" + NUM)
PERM2 = re.compile(
    r"altered sea floor per m² \(#240\): oceanic crust 10⁶ mol/m²: < 20 Myr " + NUM + r", 20–60 "
    + NUM + r", ≥ 60 " + NUM + r", max sample " + NUM + r"; fullest sample " + NUM
    + r" of its capacity \(alteration depth " + NUM + r" m\) \| since the last snapshot: spilled "
    + NUM + r" mol in " + NUM + r" of " + NUM + r" steps, left in the reservoir " + NUM
    + r" mol in " + NUM + r" steps, samples thinner than the alteration depth in " + NUM + r" steps"
)
WARN_THIN = re.compile(r"WARN.*seafloor alteration: ")
INIT = re.compile(r"uptake=" + NUM + r" mol/(?:kg|m²) carbon=" + NUM + r" mol")
FINISHED = re.compile(r"Finished in " + NUM + "s")
ALT_NAMES = ["reservoir", "initial", "lost", "uptake", "eroded", "subducted", "conc_subducted",
             "crust_subducted", "stacked", "arc_wedge", "arc_carbonate", "arc_altered",
             "altered_to_mantle", "conc_young", "conc_mid", "conc_old", "conc_max"]


def mean(values):
    values = [v for v in values if v == v]
    return sum(values) / len(values) if values else float("nan")


def seed(path):
    out = {}
    carbon, res, temps, alts, caps, perm2 = [], [], [], [], [], []
    out["thin_warnings"] = 0
    time = 0.0
    for line in path.read_text().splitlines():
        if m := CARBON.search(line):
            carbon.append([f(x) for x in m.groups()])
            if c := CAP.search(line):
                caps.append([f(x) for x in c.groups()])
        elif m := PERM2.search(line):
            perm2.append((time, [f(x) for x in m.groups()]))
        elif WARN_THIN.search(line):
            out["thin_warnings"] += 1
        elif m := SNAP.search(line):
            time = f(m.group(1))
        elif m := TEMP.search(line):
            temps.append((time, f(m.group(1))))
        elif m := RES.search(line):
            res.append((time, [f(x) for x in m.groups()]))
        elif m := ALT.search(line):
            alts.append((time, [f(x) for x in m.groups()]))
        elif m := INIT.search(line):
            out["init_uptake"], out["init_carbon"] = f(m.group(1)), f(m.group(2))
        elif m := FINISHED.search(line):
            out["seconds"] = f(m.group(1))
    late = [c for c in carbon if 200 <= c[-1] <= 1000]
    names = ["pco2", "sources", "ridges", "arcs", "plumes", "metamorphic", "sinks", "land",
             "seafloor", "phi"]
    for i, name in enumerate(names):
        out[name] = mean([c[i] for c in late])
    late_caps = [c for c in caps if 200 <= c[-1] <= 1000]
    if late_caps:
        out["d_alt"] = mean([c[0] for c in late_caps])
        out["u_max"] = mean([c[1] for c in late_caps])
        out["c_max"] = mean([c[2] for c in late_caps])
        out["u_law"] = mean([c[3] for c in late_caps])
        out["unplaced_rate"] = mean([c[4] for c in late_caps])
        out["d_alt_min"] = min(c[0] for c in caps if c[-1] > 0)
        out["d_alt_max"] = max(c[0] for c in caps if c[-1] > 0)
        out["c_max_min"] = min(c[2] for c in caps if c[-1] > 0)
        out["c_max_max"] = max(c[2] for c in caps if c[-1] > 0)
    late_p = [v for t, v in perm2 if t >= 200]
    if perm2:
        for i, name in enumerate(["m2_young", "m2_mid", "m2_old", "m2_max", "fullest"]):
            out[name] = mean([v[i] for v in late_p])
        out["m2_max_run"] = max(v[3] for t, v in perm2)
        out["fullest_run"] = max(v[4] for t, v in perm2)
        out["spilled_total"] = sum(v[6] for t, v in perm2)
        out["spill_steps"] = sum(v[7] for t, v in perm2)
        out["steps"] = sum(v[8] for t, v in perm2)
        out["unplaced_total"] = sum(v[9] for t, v in perm2)
        out["unplaced_steps"] = sum(v[10] for t, v in perm2)
        out["thin_steps"] = sum(v[11] for t, v in perm2)
    out["seafloor_share"] = out["seafloor"] / out["sinks"] if out["sinks"] else float("nan")
    if carbon:
        out["pco2_1000"] = carbon[-1][0]
        out["pco2_min"] = min(c[0] for c in carbon)
        out["pco2_max"] = max(c[0] for c in carbon)
    out["temperature"] = mean([v for t, v in temps if t >= 200])
    if res:
        out["altered_min"] = min(r[1][2] for r in res)
        out["altered_1000"] = res[-1][1][2]
        out["exogenic_1000"] = res[-1][1][0]
        out["sediment_1000"] = res[-1][1][1]
        out["to_mantle_1000"] = res[-1][1][6]
        out["from_mantle_1000"] = res[-1][1][5]
        out["lost_1000"] = res[-1][1][7]
        out["max_residual_rel"] = max(abs(r[1][9]) for r in res)
        # Net mantle uptake over 200–1000 Myr (Tmol/yr).
        r200 = [r for r in res if r[0] >= 200]
        if len(r200) > 1:
            span = (r200[-1][0] - r200[0][0]) * 1e6
            out["to_mantle_rate"] = (r200[-1][1][6] - r200[0][1][6]) * 1e18 / span / 1e12
            out["from_mantle_rate"] = (r200[-1][1][5] - r200[0][1][5]) * 1e18 / span / 1e12
    late = [a for t, a in alts if t >= 200]
    for i, name in enumerate(ALT_NAMES):
        out[name] = mean([a[i] for a in late])
    if alts:
        out["reservoir_min"] = min(a[0] for t, a in alts)
        out["lost_end"] = alts[-1][1][2]
        out["initial_end"] = alts[-1][1][1]
    return out


def ensemble(directory):
    seeds = sorted(Path(directory).glob("seed-*/log.txt"),
                   key=lambda p: int(p.parent.name.split("-")[1]))
    return [seed(path) for path in seeds]


def show(runs, key, fmt="{:.3f}"):
    values = [r[key] for r in runs if r.get(key) is not None and r[key] == r[key]]
    if not values:
        return "-"
    sd = statistics.pstdev(values) if len(values) > 1 else 0.0
    return (fmt + " ± " + fmt).format(mean(values), sd)


def main():
    new = ensemble(sys.argv[1])
    base = ensemble(sys.argv[2]) if len(sys.argv) > 2 else []
    print(f"seeds: new {len(new)}, base {len(base)}")
    print("| quantity (200–1000 Myr) | base | new |")
    print("|---|---|---|")
    for key in ["pco2", "pco2_1000", "pco2_min", "pco2_max", "temperature", "phi", "sources",
                "ridges", "arcs", "plumes", "metamorphic", "sinks", "land", "seafloor",
                "seafloor_share", "d_alt", "d_alt_min", "d_alt_max", "u_max", "c_max", "c_max_min",
                "c_max_max", "u_law", "unplaced_rate", "m2_young", "m2_mid", "m2_old", "m2_max",
                "m2_max_run", "fullest", "fullest_run", "spilled_total", "spill_steps", "steps",
                "unplaced_total", "unplaced_steps", "thin_steps", "thin_warnings", "init_uptake", "init_carbon", "uptake", "subducted",
                "conc_subducted", "conc_young", "conc_mid", "conc_old", "conc_max",
                "arc_altered", "reservoir_min",
                "altered_min", "altered_1000", "exogenic_1000", "sediment_1000",
                "from_mantle_rate", "to_mantle_rate", "lost_1000", "max_residual_rel",
                "seconds"]:
        fmt = "{:.3g}" if key in ("max_residual_rel", "init_carbon", "u_max", "u_law",
                                 "spilled_total", "unplaced_total") else "{:.3f}"
        print(f"| {key} | {show(base, key, fmt)} | {show(new, key, fmt)} |")
    print()
    print("| altered crust (new, 200–1000 Myr) | value |")
    print("|---|---|")
    for key in ["init_uptake", "init_carbon"] + ALT_NAMES + ["reservoir_min", "lost_end",
                                                             "initial_end"]:
        print(f"| {key} | {show(new, key, '{:.4g}')} |")
    print()
    print("per seed: seed | base: altered min, altered 1000, φ, pCO₂, T, arcs | new: reservoir "
          "min, reservoir 1000, φ, pCO₂, T, arcs, arc altered, lost")
    for i in range(max(len(new), len(base))):
        b = base[i] if i < len(base) else {}
        n = new[i] if i < len(new) else {}
        row = [f"{b.get(k, float('nan')):.3f}" for k in
               ["altered_min", "altered_1000", "phi", "pco2", "temperature", "arcs"]]
        row += [f"{n.get(k, float('nan')):.3f}" for k in
                ["reservoir_min", "altered_1000", "phi", "pco2", "temperature", "arcs",
                 "arc_altered", "lost_end"]]
        print(i, "|", " ".join(row[:6]), "|", " ".join(row[6:]))


if __name__ == "__main__":
    main()
