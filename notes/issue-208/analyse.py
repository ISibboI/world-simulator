#!/usr/bin/env python3
"""Summarises #208 runs against a baseline: `analyse.py NEW_DIR BASE_DIR [END]` (run directories
of `runs`, with seed-*/log.txt; END is the run's length in Myr, 1000 by default). Based on
#232's script: the early trajectory (0–200 Myr), the coldest state and the most ice per seed,
means per 100 Myr, means over 200–END and the state at the end, reservoirs and closure, and
the runtime; plus the tectonic state per snapshot (continental crust, land, freeboard, flooded
continental crust, felsic mass, plates, plumes, speed)."""
import re
import statistics
import sys
from pathlib import Path

NUM = r"([-+]?[0-9.]+(?:e[-+]?[0-9]+)?|NaN|inf|-inf)"

CARBON = re.compile(
    r"planet: carbon: pCO₂ " + NUM + r" bar .*? forcing " + NUM + r" W/m² \| sources " + NUM
    + r" Tmol/yr \(ridges " + NUM + r", arcs " + NUM + r", plumes " + NUM + r", metamorphic "
    + NUM + r"\) \| sinks " + NUM + r" \(land " + NUM + r", seafloor " + NUM + r"\) \| φ " + NUM
    + r".*exogenic carbon " + NUM + r" mol.*time=" + NUM
)
CLIMATE = re.compile(
    r"climate: mean " + NUM + r" °C, permanent ice " + NUM + r"% of the surface \| forcing of "
    r"the reduced gases " + NUM + r" W/m², volcanic aerosol source " + NUM + r" × Earth time="
    + NUM
)
SNAP = re.compile(r"world_simulator: t = +" + NUM + r" Myr")
TEMP = re.compile(r"temperature global +" + NUM + r" °C, equator +" + NUM + r" °C.*permanently "
                  r"frozen +" + NUM + "%")
RES = re.compile(
    r"carbon reservoirs \(10¹⁸ mol\): exogenic " + NUM + r", sediment carbonate " + NUM
    + r", altered sea floor " + NUM + r", in crust \(marble, wedges\) " + NUM
    + r".*closure residual " + NUM + r" mol \(" + NUM
)
AEROSOL = re.compile(r"aerosol: sources volcanic " + NUM)
TECT = re.compile(r"t = +" + NUM + r" Myr \| continental +" + NUM + r"% \| land +" + NUM
                  + r"% .*land mean +" + NUM + r" m \| mean speed +" + NUM + r" cm/yr \| "
                  + NUM + r" plates .*, " + NUM + r" plumes")
FREEBOARD = re.compile(r"sea level +" + NUM + r" m .*crust of continental origin +" + NUM
                       + r"% of the surface, " + NUM + r"% flooded, freeboard +" + NUM + " m")
FELSIC = re.compile(r"crust mass \(Gt\): .*felsic " + NUM)
STOCK = re.compile(r"sediment stock \(Gt\) continental " + NUM + r", transitional " + NUM
                   + r", oceanic " + NUM)
SEDPART = re.compile(r"  sea level +" + NUM + r" m \(dry offset.*sediment part +" + NUM + " m")


def f(text):
    return float(text)


def parse(log):
    steps, climate, snaps = {}, {}, []
    current = None
    for line in log.read_text(errors="replace").splitlines():
        if m := CARBON.search(line):
            v = [f(x) for x in m.groups()]
            steps[v[-1]] = dict(pco2=v[0], forcing=v[1], sources=v[2], ridges=v[3], arcs=v[4],
                                plumes=v[5], metamorphic=v[6], sinks=v[7], land=v[8],
                                seafloor=v[9], phi=v[10], exogenic=v[11])
        elif m := CLIMATE.search(line):
            v = [f(x) for x in m.groups()]
            climate[v[4]] = dict(t=v[0], ice=v[1], gases=v[2], volcanic=v[3])
        elif m := SNAP.search(line):
            current = dict(time=f(m.group(1)))
            snaps.append(current)
            if t := TECT.search(line):
                v = [f(x) for x in t.groups()]
                current.update(continental=v[1], landshare=v[2], landmean=v[3], speed=v[4],
                               plates=v[5], plumes=v[6])
        elif current is not None and (m := FREEBOARD.search(line)):
            v = [f(x) for x in m.groups()]
            current.update(sealevel=v[0], origin=v[1], flooded=v[2], freeboard=v[3])
        elif current is not None and (m := FELSIC.search(line)):
            current.update(felsic=f(m.group(1)) / 1e9)
        if current is not None and (m := STOCK.search(line)):
            v = [f(x) for x in m.groups()]
            current.update(sedcont=v[0] / 1e8, sedocean=(v[1] + v[2]) / 1e8)
        if current is not None and (m := SEDPART.search(line)):
            current.update(sedpart=f(m.group(2)))
        elif current is not None and (m := TEMP.search(line)):
            current.update(t=f(m.group(1)), equator=f(m.group(2)), frozen=f(m.group(3)))
        elif current is not None and (m := RES.search(line)):
            v = [f(x) for x in m.groups()]
            current.update(exogenic=v[0], sediment=v[1], altered=v[2], crust=v[3],
                           residual=v[4], relative=v[5])
        elif current is not None and (m := AEROSOL.search(line)):
            current.update(volcanic=f(m.group(1)))
    return steps, climate, snaps


def load(directory):
    runs = {}
    for seed in sorted(Path(directory).glob("seed-*"), key=lambda p: int(p.name[5:])):
        log = seed / "log.txt"
        if not log.exists():
            continue
        steps, climate, snaps = parse(log)
        seconds = (seed / "seconds").read_text().strip() if (seed / "seconds").exists() else "?"
        where = (seed / "where").read_text().strip() if (seed / "where").exists() else "?"
        runs[int(seed.name[5:])] = dict(steps=steps, climate=climate, snaps=snaps,
                                        seconds=seconds, where=where)
    return runs


def ms(values):
    values = [v for v in values if v == v]
    if not values:
        return "–"
    if len(values) == 1:
        return f"{values[0]:.3g}"
    return f"{statistics.mean(values):.3g} ± {statistics.stdev(values):.2g}"


def rng(values):
    values = [v for v in values if v == v]
    if not values:
        return "–"
    return f"{statistics.mean(values):.3g} ({min(values):.3g}–{max(values):.3g})"


def at(steps, time, key):
    return steps[time][key] if time in steps else float("nan")


def snap_at(snaps, time, key):
    for s in snaps:
        if abs(s["time"] - time) < 1e-6:
            return s.get(key, float("nan"))
    return float("nan")


def window(steps, lo, hi, key):
    values = [s[key] for t, s in steps.items() if lo < t <= hi]
    return statistics.mean(values) if values else float("nan")


def snap_window(snaps, lo, hi, key):
    values = [s[key] for s in snaps if lo < s["time"] <= hi and key in s]
    return statistics.mean(values) if values else float("nan")


def main():
    new, base = load(sys.argv[1]), load(sys.argv[2])
    end = float(sys.argv[3]) if len(sys.argv) > 3 else 1000.0
    E = int(end)

    print("\n## Tectonic state per snapshot (mean (min–max)): continental %, land %, flooded % of "
          "continental crust, freeboard m, felsic 10⁹ Gt, plates, plumes, speed cm/yr, sea level (dry "
          "offset) m, sediment part of it m, sediment stock on continental / other crust 10⁸ Gt")
    keys = ["continental", "landshare", "flooded", "freeboard", "landmean", "felsic", "plates",
            "plumes", "speed", "sealevel", "sedpart", "sedcont", "sedocean"]
    print("| Myr | run | " + " | ".join(keys) + " |")
    print("|---|---|" + "---|" * len(keys))
    for time in [0, 20, 50, 100, 200, 300, 400, 500, 600, 800, 1000]:
        if time > end:
            continue
        for name, runs in [("base", base), ("new", new)]:
            cells = [rng([snap_at(r["snaps"], float(time), k) for r in runs.values()]) for k in keys]
            print(f"| {time} | {name} | " + " | ".join(cells) + " |")
    print(f"seeds: new {sorted(new)}, base {sorted(base)}")

    print("\n## Early trajectory: pCO₂ (bar), ensemble mean (min–max)")
    print("| Myr | base | new | new T (°C, per step) | new ice % | gases W/m² | volcanic |")
    print("|---|---|---|---|---|---|---|")
    for time in [1, 2, 5, 10, 20, 30, 40, 50, 75, 100, 125, 150, 200]:
        t = float(time)
        print(f"| {time} | {rng([at(r['steps'], t, 'pco2') for r in base.values()])} | "
              f"{rng([at(r['steps'], t, 'pco2') for r in new.values()])} | "
              f"{rng([r['climate'].get(t, {}).get('t', float('nan')) for r in new.values()])} | "
              f"{rng([r['climate'].get(t, {}).get('ice', float('nan')) for r in new.values()])} | "
              f"{ms([r['climate'].get(t, {}).get('gases', float('nan')) for r in new.values()])} | "
              f"{ms([r['climate'].get(t, {}).get('volcanic', float('nan')) for r in new.values()])} |")

    print("\n## Snapshots 0–200 Myr: global T (°C) and permanently frozen (%), mean (min–max)")
    print("| Myr | base T | new T | base frozen | new frozen | base sources/sinks | new sources/sinks |")
    print("|---|---|---|---|---|---|---|")
    for time in range(0, 201, 20):
        t = float(time)
        def ss(runs):
            src = statistics.mean([at(r["steps"], t, "sources") for r in runs.values()]) if time else float("nan")
            snk = statistics.mean([at(r["steps"], t, "sinks") for r in runs.values()]) if time else float("nan")
            return f"{src:.2f} / {snk:.2f}"
        print(f"| {time} | {rng([snap_at(r['snaps'], t, 't') for r in base.values()])} | "
              f"{rng([snap_at(r['snaps'], t, 't') for r in new.values()])} | "
              f"{rng([snap_at(r['snaps'], t, 'frozen') for r in base.values()])} | "
              f"{rng([snap_at(r['snaps'], t, 'frozen') for r in new.values()])} | "
              f"{ss(base)} | {ss(new)} |")

    print("\n## Coldest state and most ice per seed")
    print("| seed | base φ | base min T @Myr (snap) | new min T @Myr (snap) | new min T @Myr (step) "
          "| base max frozen % (snap) | new max frozen % (snap) | new max ice % (step) | new min equator T |")
    print("|---|---|---|---|---|---|---|---|---|")
    for seed in sorted(new):
        n, b = new[seed], base.get(seed)
        def mins(snaps):
            s = min((s for s in snaps if "t" in s and s["time"] > 0), key=lambda s: s["t"])
            return f"{s['t']:.1f} @{s['time']:.0f}"
        def maxf(snaps):
            s = max((s for s in snaps if "frozen" in s and s["time"] > 0), key=lambda s: s["frozen"])
            return f"{s['frozen']:.1f} @{s['time']:.0f}"
        cmin = min(n["climate"].items(), key=lambda kv: kv[1]["t"]) if n["climate"] else (0, dict(t=float("nan")))
        cice = max(n["climate"].items(), key=lambda kv: kv[1]["ice"]) if n["climate"] else (0, dict(ice=float("nan")))
        eq = min(s.get("equator", 99) for s in n["snaps"])
        phi = at(b["steps"], end, "phi") if b else float("nan")
        print(f"| {seed} | {phi:.3f} | {mins(b['snaps']) if b else '–'} | {mins(n['snaps'])} | "
              f"{cmin[1]['t']:.2f} @{cmin[0]:.0f} | {maxf(b['snaps']) if b else '–'} | "
              f"{maxf(n['snaps'])} | {cice[1]['ice']:.1f} @{cice[0]:.0f} | {eq:.1f} |")

    print("\n## Means per 100 Myr (ensemble mean ± SD): pCO₂ (per step), T (snapshots)")
    print("| Myr | base pCO₂ | new pCO₂ | base T | new T | base frozen | new frozen |")
    print("|---|---|---|---|---|---|---|")
    for lo in range(0, E, 100):
        hi = lo + 100
        print(f"| {lo}–{hi} | {ms([window(r['steps'], lo, hi, 'pco2') for r in base.values()])} | "
              f"{ms([window(r['steps'], lo, hi, 'pco2') for r in new.values()])} | "
              f"{ms([snap_window(r['snaps'], lo, hi, 't') for r in base.values()])} | "
              f"{ms([snap_window(r['snaps'], lo, hi, 't') for r in new.values()])} | "
              f"{ms([snap_window(r['snaps'], lo, hi, 'frozen') for r in base.values()])} | "
              f"{ms([snap_window(r['snaps'], lo, hi, 'frozen') for r in new.values()])} |")

    print(f"\n## 200–{E} Myr means and the state at {E} Myr (ensemble mean ± SD)")
    print("| | base | new |")
    print("|---|---|---|")
    for key in ["pco2", "forcing", "sources", "ridges", "arcs", "plumes", "metamorphic", "sinks",
                "land", "seafloor"]:
        print(f"| {key} (200–{E}) | {ms([window(r['steps'], 200, end, key) for r in base.values()])} | "
              f"{ms([window(r['steps'], 200, end, key) for r in new.values()])} |")
    for key in ["t", "frozen", "volcanic"]:
        print(f"| {key} (200–{E}, snapshots) | {ms([snap_window(r['snaps'], 200, end, key) for r in base.values()])} | "
              f"{ms([snap_window(r['snaps'], 200, end, key) for r in new.values()])} |")
    for key in ["pco2", "sources", "sinks"]:
        print(f"| {key} at {E} | {ms([at(r['steps'], end, key) for r in base.values()])} | "
              f"{ms([at(r['steps'], end, key) for r in new.values()])} |")
    for key in ["t", "frozen", "exogenic", "sediment", "altered", "crust"]:
        print(f"| {key} at {E} | {ms([snap_at(r['snaps'], end, key) for r in base.values()])} | "
              f"{ms([snap_at(r['snaps'], end, key) for r in new.values()])} |")

    print(f"\n## Per seed: base φ, Δ (new − base) of pCO₂ at {E} and T over 200–{E}")
    for seed in sorted(new):
        n, b = new[seed], base.get(seed)
        if not b:
            continue
        print(f"seed {seed}: φ {at(b['steps'], end, 'phi'):.3f}, ΔpCO₂({E}) "
              f"{at(n['steps'], end, 'pco2') - at(b['steps'], end, 'pco2'):+.3f} bar, "
              f"ΔT(200–{E}) {snap_window(n['snaps'], 200, end, 't') - snap_window(b['snaps'], 200, end, 't'):+.2f} K")

    print("\n## Reservoirs and closure (new)")
    for seed in sorted(new):
        snaps = [s for s in new[seed]["snaps"] if "altered" in s]
        print(f"seed {seed}: altered min {min(s['altered'] for s in snaps):.1f}e18, "
              f"marble/wedges at end {snaps[-1]['crust']:.1f}e18, max |closure| "
              f"{max(abs(s['relative']) for s in snaps):.1e} of the reservoirs")

    print("\n## Runtime (s, where)")
    for seed in sorted(new):
        b = base.get(seed)
        print(f"seed {seed}: new {new[seed]['seconds']} ({new[seed]['where']}), base "
              f"{b['seconds'] if b else '–'} ({b['where'] if b else '–'})")


if __name__ == "__main__":
    main()
