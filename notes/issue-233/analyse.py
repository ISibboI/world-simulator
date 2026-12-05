#!/usr/bin/env python3
"""Summarises #233 runs: `analyse.py NEW_DIR [BASE_DIR]` (run directories of `runs`, with
seed-*/log.txt). Means over 200–1000 Myr per seed, then the ensemble mean ± SD over seeds;
time series of ensemble means per 100 Myr; the correlation of the marble's metamorphic CO₂
with collision stacking per snapshot."""
import re
import statistics
import sys
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|inf|-inf)"

CARBON = re.compile(
    r"carbon: pCO₂ " + NUM + r" bar .*? sources " + NUM + r" Tmol/yr \(ridges " + NUM
    + r", arcs " + NUM + r", plumes " + NUM + r", metamorphic " + NUM + r"\) \| sinks " + NUM
    + r" \(land " + NUM + r", seafloor " + NUM + r"\) \| φ " + NUM + r".*time=" + NUM
)
SNAP = re.compile(r"t = +" + NUM + r" Myr")
TEMP = re.compile(r"temperature global +" + NUM)
STACK = re.compile(r"collision stacking \(Gt/yr\): " + NUM + " stacked")
RES = re.compile(
    r"carbon reservoirs \(10¹⁸ mol\): exogenic " + NUM + r", sediment carbonate " + NUM
    + r", altered sea floor " + NUM + r", in crust \(marble, wedges\) " + NUM
    + r", source buffers " + NUM + r" \| since the start: from the mantle " + NUM
    + r", into the mantle " + NUM + r" \(lost with crust " + NUM + r"\).*closure residual " + NUM
    + r" mol \(" + NUM
)
MARBLE = re.compile(
    r"marble \(#233\): reservoir " + NUM + r"e18 mol \(" + NUM + r"% on crust of continental "
    r"origin; " + NUM + r"% of the crust's carbonate\), lost " + NUM + r"e18 \| formed " + NUM
    + r" Tmol/yr \(burial " + NUM + r", collisions " + NUM + r", wedges " + NUM
    + r"\) \| heated again in collisions " + NUM + r", decarbonated " + NUM + r" \| subducted "
    + NUM + r", eroded " + NUM + r" \| mol/kg: continental " + NUM + r", other " + NUM
    + r", max sample " + NUM + r"; carbonate in land bedrock " + NUM + "%"
)
FINISHED = re.compile(r"Finished in " + NUM + "s")
M_NAMES = ["marble", "continental_share", "crust_carbonate_share", "lost", "formed", "burial",
           "collisions", "wedges", "heated", "decarbonated", "subducted", "eroded",
           "conc_continental", "conc_other", "conc_max", "land_bedrock_pct"]


def mean(values):
    values = [v for v in values if v == v]
    return sum(values) / len(values) if values else float("nan")


def seed(path):
    out = {"series": {}}
    carbon, res, temps, marbles, stacks = [], [], [], [], []
    time = 0.0
    for line in path.read_text().splitlines():
        if m := CARBON.search(line):
            carbon.append([float(x) for x in m.groups()])
        elif m := SNAP.search(line):
            time = float(m.group(1))
        elif m := TEMP.search(line):
            temps.append((time, float(m.group(1))))
        elif m := STACK.search(line):
            stacks.append((time, float(m.group(1))))
        elif m := RES.search(line):
            res.append((time, [float(x) for x in m.groups()]))
        elif m := MARBLE.search(line):
            marbles.append((time, [float(x) for x in m.groups()]))
        elif m := FINISHED.search(line):
            out["seconds"] = float(m.group(1))
    late = [c for c in carbon if 200 <= c[-1] <= 1000]
    names = ["pco2", "sources", "ridges", "arcs", "plumes", "metamorphic", "sinks", "land",
             "seafloor", "phi"]
    for i, name in enumerate(names):
        out[name] = mean([c[i] for c in late])
    out["temperature"] = mean([v for t, v in temps if t >= 200])
    if carbon:
        out["pco2_1000"] = carbon[-1][0]
    if res:
        out["crust_1000"] = res[-1][1][3]
        out["sediment_1000"] = res[-1][1][1]
        out["exogenic_1000"] = res[-1][1][0]
        out["altered_1000"] = res[-1][1][2]
        out["max_residual_rel"] = max(abs(r[1][9]) for r in res)
        out["lost_1000"] = res[-1][1][7]
    late = [a for t, a in marbles if t >= 200]
    for i, name in enumerate(M_NAMES):
        out["m_" + name] = mean([a[i] for a in late])
    if marbles:
        out["marble_1000"] = marbles[-1][1][0]
        out["marble_lost_1000"] = marbles[-1][1][3]
        out["continental_share_1000"] = marbles[-1][1][1]
        out["crust_carbonate_share_1000"] = marbles[-1][1][2]
        out["conc_continental_1000"] = marbles[-1][1][12]
        # Turnover time: reservoir / (decarbonated + subducted + eroded) over 500–1000 Myr.
        tail = [a for t, a in marbles if t >= 500]
        out_flux = mean([a[9] + a[10] + a[11] for a in tail])
        out["turnover_myr"] = mean([a[0] for a in tail]) * 1e18 / (out_flux * 1e12) / 1e6
    # Time series per 100 Myr bin (snapshot values): pCO₂ and metamorphic from the carbon line
    # of the snapshot step, temperature, crust reservoir.
    def binned(pairs):
        bins = {}
        for t, v in pairs:
            if t <= 0:
                continue
            b = int((t - 1e-9) // 100)
            bins.setdefault(b, []).append(v)
        return {b: mean(v) for b, v in bins.items()}
    out["series"]["pco2"] = binned([(c[-1], c[0]) for c in carbon])
    out["series"]["metamorphic"] = binned([(c[-1], c[5]) for c in carbon])
    out["series"]["arcs"] = binned([(c[-1], c[3]) for c in carbon])
    out["series"]["temperature"] = binned(temps)
    out["series"]["crust"] = binned([(t, r[3]) for t, r in res])
    out["series"]["decarbonated"] = binned([(t, a[9]) for t, a in marbles])
    out["series"]["eroded"] = binned([(t, a[11]) for t, a in marbles])
    out["series"]["subducted"] = binned([(t, a[10]) for t, a in marbles])
    out["series"]["formed"] = binned([(t, a[4]) for t, a in marbles])
    # Snapshot pairs (collision stacking Gt/yr, marble decarbonated Tmol/yr) after 200 Myr.
    stack = dict(stacks)
    out["pairs"] = [(stack[t], a[9], a[8]) for t, a in marbles if t >= 200 and t in stack]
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


def corr(xs, ys):
    mx, my = mean(xs), mean(ys)
    sxy = sum((x - mx) * (y - my) for x, y in zip(xs, ys))
    sx = sum((x - mx) ** 2 for x in xs) ** 0.5
    sy = sum((y - my) ** 2 for y in ys) ** 0.5
    return sxy / (sx * sy) if sx > 0 and sy > 0 else float("nan")


def main():
    new = ensemble(sys.argv[1])
    base = ensemble(sys.argv[2]) if len(sys.argv) > 2 else []
    print(f"seeds: new {len(new)}, base {len(base)}")
    print("| quantity (200–1000 Myr) | base | new |")
    print("|---|---|---|")
    for key in ["pco2", "pco2_1000", "temperature", "phi", "sources", "ridges", "arcs",
                "plumes", "metamorphic", "sinks", "land", "seafloor", "crust_1000",
                "sediment_1000", "exogenic_1000", "altered_1000", "lost_1000",
                "max_residual_rel", "seconds"]:
        fmt = "{:.3g}" if key == "max_residual_rel" else "{:.3f}"
        print(f"| {key} | {show(base, key, fmt)} | {show(new, key, fmt)} |")
    print()
    print("| marble (new, 200–1000 Myr mean unless _1000) | value |")
    print("|---|---|")
    for key in ["m_" + n for n in M_NAMES] + ["marble_1000", "marble_lost_1000",
                                              "continental_share_1000",
                                              "crust_carbonate_share_1000",
                                              "conc_continental_1000", "turnover_myr"]:
        print(f"| {key} | {show(new, key, '{:.4g}')} |")
    print()
    print("time series, ensemble means per 100 Myr bin: base / new")
    keys = ["pco2", "temperature", "metamorphic", "arcs", "crust"]
    print("| Myr | " + " | ".join(keys) + " | marble formed / decarb. / subd. / eroded |")
    print("|---" * (len(keys) + 2) + "|")
    for b in range(10):
        cells = []
        for k in keys:
            bv = mean([r["series"][k].get(b, float("nan")) for r in base]) if base else float("nan")
            nv = mean([r["series"][k].get(b, float("nan")) for r in new])
            cells.append(f"{bv:.3f} / {nv:.3f}")
        flows = " / ".join(
            f"{mean([r['series'][k].get(b, float('nan')) for r in new]):.3f}"
            for k in ["formed", "decarbonated", "subducted", "eroded"])
        print(f"| {b * 100}–{b * 100 + 100} | " + " | ".join(cells) + f" | {flows} |")
    print()
    pairs = [p for r in new for p in r["pairs"]]
    if pairs:
        print(f"snapshots ≥ 200 Myr: corr(collision stacking Gt/yr, marble decarbonated) = "
              f"{corr([p[0] for p in pairs], [p[1] for p in pairs]):.2f}; "
              f"corr(stacking, marble heated again) = "
              f"{corr([p[0] for p in pairs], [p[2] for p in pairs]):.2f} (n = {len(pairs)})")
        within = []
        for r in new:
            xs, ys = [p[0] for p in r["pairs"]], [p[1] for p in r["pairs"]]
            within.append(corr(xs, ys))
        print("per seed:", " ".join(f"{c:.2f}" for c in within))
    print()
    print("per seed: seed | base φ pCO₂ T metamorphic | new φ pCO₂ T metamorphic marble_1000 "
          "lost seconds")
    for i in range(max(len(new), len(base))):
        b = base[i] if i < len(base) else {}
        n = new[i] if i < len(new) else {}
        row = [f"{b.get(k, float('nan')):.3f}" for k in ["phi", "pco2", "temperature",
                                                         "metamorphic"]]
        row += [f"{n.get(k, float('nan')):.3f}" for k in ["phi", "pco2", "temperature",
                                                         "metamorphic", "marble_1000",
                                                         "marble_lost_1000", "seconds"]]
        print(i, "|", " ".join(row[:4]), "|", " ".join(row[4:]))


if __name__ == "__main__":
    main()
